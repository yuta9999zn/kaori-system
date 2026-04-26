package com.kaorisystem.auth.service;

import com.kaorisystem.auth.dto.AuthDtos.*;
import com.kaorisystem.auth.model.PasswordResetToken;
import com.kaorisystem.auth.model.User;
import com.kaorisystem.auth.repository.PasswordResetTokenRepository;
import com.kaorisystem.auth.repository.UserRepository;
import com.kaorisystem.auth.security.JwtUtil;
import io.jsonwebtoken.Claims;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.data.redis.core.StringRedisTemplate;
import org.springframework.mail.javamail.JavaMailSender;
import org.springframework.mail.javamail.MimeMessageHelper;
import org.springframework.security.crypto.password.PasswordEncoder;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.time.Instant;
import java.util.HexFormat;
import java.util.Optional;
import java.util.UUID;
import java.util.concurrent.TimeUnit;

@Service
@RequiredArgsConstructor
@Slf4j
public class AuthService {

    private final UserRepository userRepository;
    private final PasswordResetTokenRepository resetTokenRepository;
    private final PasswordEncoder passwordEncoder;
    private final JwtUtil jwtUtil;
    private final StringRedisTemplate redis;
    private final JavaMailSender mailSender;
    private final PlatformKeyService platformKeyService;
    /** Optional — only called when a platform token is being logged out. */
    private final org.springframework.beans.factory.ObjectProvider<com.kaorisystem.auth.repository.AdminSessionRepository> adminSessionRepoProvider;
    private final org.springframework.beans.factory.ObjectProvider<SessionValidator> sessionValidatorProvider;
    /** 3.1.b — best-effort audit emitter for platform session revoke. Optional. */
    private final org.springframework.beans.factory.ObjectProvider<PlatformAdminAuditService> auditServiceProvider;
    /** 3.1.b — fetch admin email/role for the audit row when present. Optional. */
    private final org.springframework.beans.factory.ObjectProvider<com.kaorisystem.auth.repository.PlatformAdminRepository> adminRepoProvider;

    @Value("${kaori.login-lockout-attempts:5}")
    private int lockoutAttempts;

    @Value("${kaori.login-lockout-duration-seconds:900}")
    private long lockoutDurationSeconds;

    @Value("${kaori.password-reset-token-ttl-seconds:3600}")
    private long resetTokenTtlSeconds;

    @Value("${kaori.frontend-url:http://localhost:3000}")
    private String frontendUrl;

    // ---- Login ----

    public LoginResponse login(LoginRequest req) {
        String lockoutKey = "lockout:" + req.getEmail().toLowerCase();
        String countKey = "login_attempts:" + req.getEmail().toLowerCase();

        // Check lockout
        String locked = redis.opsForValue().get(lockoutKey);
        if (locked != null) {
            Long ttl = redis.getExpire(lockoutKey, TimeUnit.SECONDS);
            throw new LockoutException("Account locked. Try again in " + ttl + " seconds.", ttl);
        }

        Optional<User> userOpt = userRepository.findByEmailIgnoreCase(req.getEmail());

        if (userOpt.isEmpty() || !passwordEncoder.matches(req.getPassword(), userOpt.get().getPasswordHash())) {
            // Atomically increment and use the returned post-increment value
            // (a separate GET would race with concurrent failed attempts).
            // INCR on a missing key creates it with value 1, so a result of 1
            // marks the FIRST failure of a fresh window.
            Long attempts = redis.opsForValue().increment(countKey);
            long count = attempts != null ? attempts : 1L;

            // Set the window TTL exactly once — when the counter is first
            // created. Refreshing it on every failure (the previous behaviour)
            // turned the fixed 15-min lockout window into a sliding one that
            // could keep the counter alive indefinitely as long as the
            // attacker kept probing within the TTL.
            if (count == 1L) {
                redis.expire(countKey, lockoutDurationSeconds, TimeUnit.SECONDS);
            }

            if (count >= lockoutAttempts) {
                redis.opsForValue().set(lockoutKey, "1", lockoutDurationSeconds, TimeUnit.SECONDS);
                redis.delete(countKey);
            }

            throw new InvalidCredentialsException("Invalid email or password.");
        }

        User user = userOpt.get();
        if (!"active".equals(user.getStatus())) {
            throw new InvalidCredentialsException("Account is inactive.");
        }

        // Clear lockout counters on success
        redis.delete(lockoutKey);
        redis.delete(countKey);
        userRepository.updateLastLogin(user.getUserId(), Instant.now());

        String accessToken = jwtUtil.generateAccessToken(user.getUserId(), user.getEnterpriseId(), user.getRole());
        String refreshToken = jwtUtil.generateRefreshToken(user.getUserId(), user.getEnterpriseId());

        // Store refresh token in Redis
        String refreshKey = "refresh:" + user.getUserId();
        redis.opsForValue().set(refreshKey, refreshToken,
                jwtUtil.getRefreshTokenTtlMs(), TimeUnit.MILLISECONDS);

        LoginResponse resp = new LoginResponse();
        resp.setAccessToken(accessToken);
        resp.setRefreshToken(refreshToken);
        resp.setRole(user.getRole());
        resp.setEnterpriseId(user.getEnterpriseId().toString());
        resp.setUserId(user.getUserId().toString());
        return resp;
    }

    // ---- Logout ----

    public void logout(String accessToken) {
        logout(accessToken, null);
    }

    public void logout(String accessToken, String ipAddress) {
        if (jwtUtil.isValid(accessToken)) {
            Claims claims = jwtUtil.validateAndParse(accessToken);
            // Blacklist access token until its expiry
            long ttl = claims.getExpiration().toInstant().toEpochMilli() - System.currentTimeMillis();
            if (ttl > 0) {
                redis.opsForValue().set("blacklist:" + accessToken, "1", ttl, TimeUnit.MILLISECONDS);
            }

            // Branch on token_kind: platform tokens revoke the admin_sessions
            // row + drop the per-session refresh; enterprise tokens keep the
            // legacy "refresh:{userId}" key (pre-3.1.a behaviour, unchanged).
            if ("platform".equals(claims.get("token_kind"))) {
                Object sid = claims.get("session_id");
                if (sid != null) {
                    UUID sessionId = UUID.fromString(sid.toString());
                    UUID adminId   = UUID.fromString(claims.getSubject());
                    var repo = adminSessionRepoProvider.getIfAvailable();
                    if (repo != null) {
                        repo.revokeBySessionId(sessionId, Instant.now(), "logout");
                    }
                    var validator = sessionValidatorProvider.getIfAvailable();
                    if (validator != null) validator.invalidateCache(sessionId);
                    redis.delete("platform_refresh:" + sessionId);

                    // 3.1.b — best-effort audit row. AuditService swallows
                    // exceptions internally so a logging failure can't break
                    // logout.
                    var audit = auditServiceProvider.getIfAvailable();
                    if (audit != null) {
                        var adminRepo = adminRepoProvider.getIfAvailable();
                        String email = null, role = null;
                        if (adminRepo != null) {
                            var found = adminRepo.findById(adminId);
                            if (found.isPresent()) {
                                email = found.get().getEmail();
                                role  = found.get().getRole();
                            }
                        }
                        audit.recordAudit(adminId,
                                PlatformAdminAuditService.EVT_SESSION_REVOKED,
                                adminId, email, role,
                                sessionId.toString(), "reason=logout", ipAddress);
                    }
                }
            } else {
                // Enterprise users — legacy single-key refresh storage
                redis.delete("refresh:" + claims.getSubject());
            }
        }
    }

    // ---- Refresh token ----

    public LoginResponse refresh(RefreshRequest req) {
        if (!jwtUtil.isValid(req.getRefreshToken())) {
            throw new InvalidCredentialsException("Invalid or expired refresh token.");
        }
        Claims claims = jwtUtil.validateAndParse(req.getRefreshToken());
        if (!"refresh".equals(claims.get("type"))) {
            throw new InvalidCredentialsException("Not a refresh token.");
        }

        UUID userId = UUID.fromString(claims.getSubject());
        String storedToken = redis.opsForValue().get("refresh:" + userId);
        if (!req.getRefreshToken().equals(storedToken)) {
            throw new InvalidCredentialsException("Refresh token has been revoked.");
        }

        User user = userRepository.findById(userId)
                .orElseThrow(() -> new InvalidCredentialsException("User not found."));

        String newAccess = jwtUtil.generateAccessToken(user.getUserId(), user.getEnterpriseId(), user.getRole());
        String newRefresh = jwtUtil.generateRefreshToken(user.getUserId(), user.getEnterpriseId());

        redis.opsForValue().set("refresh:" + userId, newRefresh,
                jwtUtil.getRefreshTokenTtlMs(), TimeUnit.MILLISECONDS);

        LoginResponse resp = new LoginResponse();
        resp.setAccessToken(newAccess);
        resp.setRefreshToken(newRefresh);
        resp.setRole(user.getRole());
        resp.setEnterpriseId(user.getEnterpriseId().toString());
        resp.setUserId(user.getUserId().toString());
        return resp;
    }

    // ---- Forgot password (anti-enumeration: always returns 200) ----

    @Transactional
    public void forgotPassword(ForgotPasswordRequest req) {
        userRepository.findByEmailIgnoreCase(req.getEmail()).ifPresent(user -> {
            String rawToken = UUID.randomUUID().toString();
            String tokenHash = sha256(rawToken);

            PasswordResetToken token = new PasswordResetToken();
            token.setUserId(user.getUserId());
            token.setTokenHash(tokenHash);
            token.setExpiresAt(Instant.now().plusSeconds(resetTokenTtlSeconds));
            resetTokenRepository.save(token);

            sendResetEmail(user.getEmail(), rawToken, user.getFullName());
        });
        // Always return normally — do not reveal if email exists
    }

    // ---- Reset password ----

    @Transactional
    public void resetPassword(ResetPasswordRequest req) {
        String tokenHash = sha256(req.getToken());
        PasswordResetToken token = resetTokenRepository
                .findByTokenHashAndUsedAtIsNullAndExpiresAtAfter(tokenHash, Instant.now())
                .orElseThrow(() -> new InvalidCredentialsException("Invalid or expired reset token."));

        User user = userRepository.findById(token.getUserId())
                .orElseThrow(() -> new InvalidCredentialsException("User not found."));

        user.setPasswordHash(passwordEncoder.encode(req.getNewPassword()));
        userRepository.save(user);
        resetTokenRepository.markUsed(token.getTokenId(), Instant.now());

        // Invalidate all existing sessions
        redis.delete("refresh:" + user.getUserId());
    }

    // ---- Workspace activation (first-time setup) ----

    @Transactional
    public LoginResponse activateWorkspace(ActivateKeyRequest req) {
        // Validate key via PlatformKeyService (fixes the workspace_id→enterprise_id join)
        if (!platformKeyService.isActiveKey(req.getWorkspaceKey())) {
            throw new InvalidCredentialsException("Invalid or revoked workspace key.");
        }

        UUID enterpriseId = platformKeyService.findEnterpriseIdByKey(req.getWorkspaceKey());

        User admin = new User();
        admin.setUserId(UUID.randomUUID());
        admin.setEnterpriseId(enterpriseId);
        admin.setEmail(req.getAdminEmail());
        admin.setFullName(req.getAdminName() != null ? req.getAdminName() : "Admin");
        admin.setPasswordHash(passwordEncoder.encode(req.getAdminPassword()));
        admin.setRole("MANAGER");
        admin.setStatus("active");
        userRepository.save(admin);

        // One-time use: revoke the key after successful activation
        platformKeyService.consumeKey(req.getWorkspaceKey());

        String accessToken = jwtUtil.generateAccessToken(admin.getUserId(), admin.getEnterpriseId(), admin.getRole());
        String refreshToken = jwtUtil.generateRefreshToken(admin.getUserId(), admin.getEnterpriseId());
        redis.opsForValue().set("refresh:" + admin.getUserId(), refreshToken,
                jwtUtil.getRefreshTokenTtlMs(), java.util.concurrent.TimeUnit.MILLISECONDS);

        LoginResponse resp = new LoginResponse();
        resp.setAccessToken(accessToken);
        resp.setRefreshToken(refreshToken);
        resp.setRole(admin.getRole());
        resp.setEnterpriseId(admin.getEnterpriseId().toString());
        resp.setUserId(admin.getUserId().toString());
        return resp;
    }

    // ---- Helpers ----

    private void sendResetEmail(String email, String rawToken, String name) {
        try {
            String resetUrl = frontendUrl + "/reset-password?token=" + rawToken;
            String displayName = (name != null && !name.isBlank()) ? name : "bạn";

            String html = """
                <!DOCTYPE html>
                <html lang="vi">
                <head><meta charset="UTF-8"></head>
                <body style="margin:0;padding:0;background:#f5f5f5;font-family:sans-serif">
                  <table width="100%%" cellpadding="0" cellspacing="0">
                    <tr><td align="center" style="padding:40px 0">
                      <table width="560" cellpadding="0" cellspacing="0"
                             style="background:#fff;border-radius:12px;overflow:hidden;
                                    box-shadow:0 2px 8px rgba(0,0,0,.08)">
                        <!-- Header -->
                        <tr>
                          <td style="background:#1d4ed8;padding:28px 40px">
                            <h1 style="margin:0;color:#fff;font-size:20px;font-weight:700">
                              Kaori System
                            </h1>
                          </td>
                        </tr>
                        <!-- Body -->
                        <tr>
                          <td style="padding:36px 40px">
                            <p style="margin:0 0 16px;color:#374151;font-size:16px">
                              Xin chào <strong>%s</strong>,
                            </p>
                            <p style="margin:0 0 24px;color:#6b7280;font-size:14px;line-height:1.6">
                              Chúng tôi nhận được yêu cầu đặt lại mật khẩu cho tài khoản của bạn.
                              Nhấn nút bên dưới để tiếp tục. Link có hiệu lực trong <strong>1 giờ</strong>.
                            </p>
                            <table cellpadding="0" cellspacing="0">
                              <tr>
                                <td style="border-radius:8px;background:#1d4ed8">
                                  <a href="%s"
                                     style="display:inline-block;padding:14px 28px;color:#fff;
                                            font-size:15px;font-weight:600;text-decoration:none">
                                    Đặt lại mật khẩu →
                                  </a>
                                </td>
                              </tr>
                            </table>
                            <p style="margin:24px 0 0;color:#9ca3af;font-size:12px">
                              Nếu bạn không yêu cầu đặt lại mật khẩu, hãy bỏ qua email này.
                              Tài khoản của bạn vẫn an toàn.<br><br>
                              Link không hoạt động? Sao chép URL sau vào trình duyệt:<br>
                              <span style="color:#1d4ed8;word-break:break-all">%s</span>
                            </p>
                          </td>
                        </tr>
                        <!-- Footer -->
                        <tr>
                          <td style="background:#f9fafb;padding:20px 40px;
                                     border-top:1px solid #e5e7eb">
                            <p style="margin:0;color:#9ca3af;font-size:12px">
                              © 2026 Kaori System · AI Data Analytics Platform
                            </p>
                          </td>
                        </tr>
                      </table>
                    </td></tr>
                  </table>
                </body>
                </html>
                """.formatted(displayName, resetUrl, resetUrl);

            jakarta.mail.internet.MimeMessage msg = mailSender.createMimeMessage();
            MimeMessageHelper helper = new MimeMessageHelper(msg, false, "UTF-8");
            helper.setTo(email);
            helper.setSubject("Kaori — Đặt lại mật khẩu / Reset your password");
            helper.setText(html, true);
            mailSender.send(msg);
        } catch (Exception e) {
            log.error("Failed to send reset email to {}: {}", email, e.getMessage());
        }
    }

    private String sha256(String input) {
        try {
            MessageDigest digest = MessageDigest.getInstance("SHA-256");
            byte[] hash = digest.digest(input.getBytes(StandardCharsets.UTF_8));
            return HexFormat.of().formatHex(hash);
        } catch (Exception e) {
            throw new RuntimeException("SHA-256 failed", e);
        }
    }

    // ---- Exceptions ----

    public static class InvalidCredentialsException extends RuntimeException {
        public InvalidCredentialsException(String msg) { super(msg); }
    }

    public static class LockoutException extends RuntimeException {
        private final Long remainingSeconds;
        public LockoutException(String msg, Long remainingSeconds) {
            super(msg);
            this.remainingSeconds = remainingSeconds;
        }
        public Long getRemainingSeconds() { return remainingSeconds; }
    }
}
