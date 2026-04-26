package com.kaorisystem.auth.service;

import com.kaorisystem.auth.dto.AuthDtos.LoginRequest;
import com.kaorisystem.auth.dto.AuthDtos.RefreshRequest;
import com.kaorisystem.auth.model.AdminSession;
import com.kaorisystem.auth.model.PlatformAdmin;
import com.kaorisystem.auth.repository.AdminSessionRepository;
import com.kaorisystem.auth.repository.PlatformAdminRepository;
import com.kaorisystem.auth.security.JwtUtil;
import com.kaorisystem.auth.service.AuthService.InvalidCredentialsException;
import com.kaorisystem.auth.service.AuthService.LockoutException;
import io.jsonwebtoken.Claims;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.data.redis.core.StringRedisTemplate;
import org.springframework.security.crypto.password.PasswordEncoder;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.time.Instant;
import java.util.Optional;
import java.util.UUID;
import java.util.concurrent.TimeUnit;

/**
 * Batch 3.1.a — Platform admin login + refresh.
 *
 * <p>Distinct from {@link AuthService} (which serves enterprise users):
 *
 * <ul>
 *   <li>Backed by {@code platform_admins} (not {@code enterprise_users}).</li>
 *   <li>Lockout key namespace prefixed with {@code platform_} so an
 *       enumeration attack against an admin email cannot lock out an
 *       enterprise user that shares the same address.</li>
 *   <li>Issues JWTs via {@link JwtUtil#generatePlatformAccessToken} which
 *       carry {@code session_id} + {@code token_kind=platform} claims.</li>
 *   <li>Inserts an {@code admin_sessions} row on success — the surface
 *       {@link com.kaorisystem.auth.controller.PlatformSecurityController}
 *       lists.</li>
 * </ul>
 *
 * <p>MFA enforcement at login is intentionally NOT implemented in 3.1.a —
 * the {@code mfa_enabled} flag flows through to the response so the FE knows
 * "next time you should challenge", but no challenge token is issued. The
 * 2-step gate lands in 3.1.b alongside rate-limit + audit-log work.
 */
@Service
@RequiredArgsConstructor
@Slf4j
public class PlatformAuthService {

    private static final String LOCKOUT_PREFIX = "platform_lockout:";
    private static final String COUNT_PREFIX   = "platform_login_attempts:";
    private static final String REFRESH_PREFIX = "platform_refresh:";

    private final PlatformAdminRepository adminRepo;
    private final AdminSessionRepository  sessionRepo;
    private final PasswordEncoder         passwordEncoder;
    private final JwtUtil                 jwtUtil;
    private final StringRedisTemplate     redis;
    private final SessionValidator        sessionValidator;

    @Value("${kaori.login-lockout-attempts:5}")
    private int lockoutAttempts;

    @Value("${kaori.login-lockout-duration-seconds:900}")
    private long lockoutDurationSeconds;

    // =========================================================================
    // login
    // =========================================================================

    @Transactional
    public PlatformLoginResult login(LoginRequest req, String ipAddress, String userAgent) {
        String emailKey  = req.getEmail().toLowerCase();
        String lockoutKey = LOCKOUT_PREFIX + emailKey;
        String countKey   = COUNT_PREFIX   + emailKey;

        // Lockout check — same Redis pattern as AuthService.login
        String locked = redis.opsForValue().get(lockoutKey);
        if (locked != null) {
            Long ttl = redis.getExpire(lockoutKey, TimeUnit.SECONDS);
            throw new LockoutException(
                    "Account locked. Try again in " + ttl + " seconds.", ttl);
        }

        Optional<PlatformAdmin> opt = adminRepo.findByEmailIgnoreCase(req.getEmail());
        if (opt.isEmpty()
                || opt.get().getPasswordHash() == null
                || !passwordEncoder.matches(req.getPassword(), opt.get().getPasswordHash())) {
            registerFailedAttempt(lockoutKey, countKey);
            throw new InvalidCredentialsException("Invalid email or password.");
        }

        PlatformAdmin admin = opt.get();
        if (!admin.isActive()) {
            // Deactivated admin — same generic message to avoid distinguishing
            // "wrong password" from "deactivated" (anti-enumeration).
            throw new InvalidCredentialsException("Invalid email or password.");
        }

        // Success — clear lockout counters
        redis.delete(lockoutKey);
        redis.delete(countKey);
        admin.setLastLoginAt(Instant.now());
        adminRepo.save(admin);

        // Create session row before signing the JWT so the JWT carries the real id
        AdminSession session = new AdminSession();
        session.setAdminId(admin.getAdminId());
        session.setIpAddress(truncate(ipAddress, 64));
        session.setUserAgent(truncate(userAgent, 500));
        session.setDeviceLabel(parseDeviceLabel(userAgent));
        AdminSession saved = sessionRepo.save(session);

        String accessToken  = jwtUtil.generatePlatformAccessToken(
                admin.getAdminId(), admin.getRole(), saved.getSessionId());
        String refreshToken = jwtUtil.generatePlatformRefreshToken(
                admin.getAdminId(), saved.getSessionId());
        redis.opsForValue().set(REFRESH_PREFIX + saved.getSessionId(), refreshToken,
                jwtUtil.getRefreshTokenTtlMs(), TimeUnit.MILLISECONDS);

        log.info("platform.auth.login admin_id={} session_id={}",
                admin.getAdminId(), saved.getSessionId());

        return new PlatformLoginResult(
                accessToken, refreshToken,
                saved.getSessionId(), admin.getAdminId(),
                admin.getRole(), admin.isMfaEnabled(),
                jwtUtil.getAccessTokenTtlMs() / 1000L);
    }

    // =========================================================================
    // refresh
    // =========================================================================

    @Transactional
    public PlatformLoginResult refresh(RefreshRequest req) {
        if (!jwtUtil.isValid(req.getRefreshToken())) {
            throw new InvalidCredentialsException("Invalid or expired refresh token.");
        }
        Claims claims = jwtUtil.validateAndParse(req.getRefreshToken());
        if (!"refresh".equals(claims.get("type"))
                || !"platform".equals(claims.get("token_kind"))) {
            throw new InvalidCredentialsException("Not a platform refresh token.");
        }

        UUID adminId   = UUID.fromString(claims.getSubject());
        UUID sessionId = UUID.fromString(String.valueOf(claims.get("session_id")));

        // Session must still be alive — this also touches last_active_at and
        // enforces idle/absolute timeouts. A revoked session cannot refresh.
        SessionValidator.Result vr = sessionValidator.validateAndTouch(sessionId);
        if (vr.status() != SessionValidator.Status.VALID) {
            throw new InvalidCredentialsException("Session is no longer active.");
        }

        // Refresh-token rotation: the stored token must match the one presented
        String stored = redis.opsForValue().get(REFRESH_PREFIX + sessionId);
        if (!req.getRefreshToken().equals(stored)) {
            throw new InvalidCredentialsException("Refresh token has been revoked.");
        }

        PlatformAdmin admin = adminRepo.findById(adminId)
                .orElseThrow(() -> new InvalidCredentialsException("Admin not found."));
        if (!admin.isActive()) {
            throw new InvalidCredentialsException("Admin is inactive.");
        }

        String newAccess  = jwtUtil.generatePlatformAccessToken(
                adminId, admin.getRole(), sessionId);
        String newRefresh = jwtUtil.generatePlatformRefreshToken(adminId, sessionId);
        redis.opsForValue().set(REFRESH_PREFIX + sessionId, newRefresh,
                jwtUtil.getRefreshTokenTtlMs(), TimeUnit.MILLISECONDS);

        return new PlatformLoginResult(
                newAccess, newRefresh,
                sessionId, adminId,
                admin.getRole(), admin.isMfaEnabled(),
                jwtUtil.getAccessTokenTtlMs() / 1000L);
    }

    // =========================================================================
    // helpers
    // =========================================================================

    private void registerFailedAttempt(String lockoutKey, String countKey) {
        Long attempts = redis.opsForValue().increment(countKey);
        long count = attempts == null ? 1L : attempts;
        if (count == 1L) {
            redis.expire(countKey, lockoutDurationSeconds, TimeUnit.SECONDS);
        }
        if (count >= lockoutAttempts) {
            redis.opsForValue().set(lockoutKey, "1",
                    lockoutDurationSeconds, TimeUnit.SECONDS);
            redis.delete(countKey);
        }
    }

    private static String truncate(String s, int max) {
        if (s == null) return null;
        return s.length() <= max ? s : s.substring(0, max);
    }

    /**
     * Best-effort UA parse — produces a short label like "Chrome on macOS"
     * for the /platform/security/sessions list. Real UA parsing belongs
     * elsewhere; keeping it inline avoids pulling in a 1MB library.
     */
    static String parseDeviceLabel(String ua) {
        if (ua == null || ua.isBlank()) return null;
        String browser = ua.contains("Edg/")     ? "Edge"
                       : ua.contains("Chrome/")  ? "Chrome"
                       : ua.contains("Firefox/") ? "Firefox"
                       : ua.contains("Safari/")  && !ua.contains("Chrome/") ? "Safari"
                       : "Trình duyệt";
        String os = ua.contains("Windows")     ? "Windows"
                  : ua.contains("Mac OS X")    ? "macOS"
                  : ua.contains("Android")     ? "Android"
                  : ua.contains("iPhone")
                    || ua.contains("iPad")
                    || ua.contains("iOS")      ? "iOS"
                  : ua.contains("Linux")       ? "Linux"
                  : "thiết bị khác";
        return browser + " trên " + os;
    }

    // =========================================================================
    // result
    // =========================================================================

    public record PlatformLoginResult(
            String accessToken,
            String refreshToken,
            UUID   sessionId,
            UUID   adminId,
            String role,
            boolean mfaEnabled,
            long   expiresInSec
    ) {}
}
