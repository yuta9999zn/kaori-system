package com.kaorisystem.auth.controller;

import com.kaorisystem.auth.dto.AuthDtos.LoginRequest;
import com.kaorisystem.auth.dto.AuthDtos.RefreshRequest;
import com.kaorisystem.auth.service.AuthService.InvalidCredentialsException;
import com.kaorisystem.auth.service.AuthService.LockoutException;
import com.kaorisystem.auth.service.PlatformAuthService;
import com.kaorisystem.auth.service.PlatformAuthService.PlatformLoginResult;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.validation.Valid;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

import java.util.LinkedHashMap;
import java.util.Map;

/**
 * Batch 3.1.a — Platform admin authentication endpoints.
 *
 * <pre>
 *   POST /auth/platform/login       { email, password }
 *   POST /auth/platform/refresh     { refresh_token }
 * </pre>
 *
 * Logout reuses the existing {@code POST /auth/logout} which now also
 * revokes the {@code admin_sessions} row when the bearer token's
 * {@code token_kind=platform} (see {@code AuthService.logout}).
 */
@RestController
@RequestMapping("/auth/platform")
@RequiredArgsConstructor
@Slf4j
public class PlatformAuthController {

    private final PlatformAuthService authService;

    @PostMapping("/login")
    public ResponseEntity<?> login(@Valid @RequestBody LoginRequest req,
                                   HttpServletRequest http) {
        try {
            PlatformLoginResult r = authService.login(req, clientIp(http), http.getHeader("User-Agent"));
            return ResponseEntity.ok(toResponse(r));
        } catch (LockoutException e) {
            // RFC 7807 Problem Details — preserves the seconds-remaining hint
            // the FE shows in the lockout banner. Keeps the same 423 status as
            // the existing /auth/login.
            Map<String, Object> body = new LinkedHashMap<>();
            body.put("type",   "/docs/errors/account-locked");
            body.put("title",  "Account locked");
            body.put("status", 423);
            body.put("code",   com.kaorisystem.auth.common.ErrorCodes.AUTH_LOCKED);
            body.put("detail", e.getMessage());
            body.put("lockout_remaining_seconds", e.getRemainingSeconds());
            return ResponseEntity.status(423).body(body);
        } catch (InvalidCredentialsException e) {
            return problem(401, "/docs/errors/invalid-credentials",
                    "Invalid credentials", e.getMessage(),
                    com.kaorisystem.auth.common.ErrorCodes.AUTH_INVALID_CREDENTIALS);
        }
    }

    @PostMapping("/refresh")
    public ResponseEntity<?> refresh(@Valid @RequestBody RefreshRequest req) {
        try {
            return ResponseEntity.ok(toResponse(authService.refresh(req)));
        } catch (InvalidCredentialsException e) {
            return problem(401, "/docs/errors/invalid-token",
                    "Invalid token", e.getMessage(),
                    com.kaorisystem.auth.common.ErrorCodes.AUTH_TOKEN_INVALID);
        }
    }

    // =========================================================================
    // helpers
    // =========================================================================

    private static Map<String, Object> toResponse(PlatformLoginResult r) {
        Map<String, Object> data = new LinkedHashMap<>();
        data.put("access_token",  r.accessToken());
        data.put("refresh_token", r.refreshToken());
        data.put("session_id",    r.sessionId());
        data.put("admin_id",      r.adminId());
        data.put("role",          r.role());
        data.put("mfa_enabled",   r.mfaEnabled());
        data.put("expires_in_sec", r.expiresInSec());
        return Map.of("data", data);
    }

    private static String clientIp(HttpServletRequest req) {
        String forwarded = req.getHeader("X-Forwarded-For");
        if (forwarded != null && !forwarded.isBlank()) {
            int comma = forwarded.indexOf(',');
            return comma > 0 ? forwarded.substring(0, comma).trim() : forwarded.trim();
        }
        return req.getRemoteAddr();
    }

    private static ResponseEntity<Map<String, Object>> problem(
            int status, String type, String title, String detail, String code) {
        // Phase 2 #1 — every RFC 7807 envelope now carries ``code`` so the
        // FE maps it to one i18n bundle. LinkedHashMap to keep field order
        // stable in JSON output (status / code / detail are easier to scan
        // when log-greppers see them in the same place every time).
        Map<String, Object> body = new LinkedHashMap<>();
        body.put("type",   type);
        body.put("title",  title);
        body.put("status", status);
        body.put("code",   code);
        body.put("detail", detail);
        return ResponseEntity.status(status).body(body);
    }
}
