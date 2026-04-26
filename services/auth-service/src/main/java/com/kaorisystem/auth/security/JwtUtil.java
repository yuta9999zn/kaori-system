package com.kaorisystem.auth.security;

import io.jsonwebtoken.*;
import io.jsonwebtoken.security.Keys;
import lombok.extern.slf4j.Slf4j;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Component;

import java.security.KeyFactory;
import java.security.PrivateKey;
import java.security.PublicKey;
import java.security.spec.PKCS8EncodedKeySpec;
import java.security.spec.X509EncodedKeySpec;
import java.util.Base64;
import java.util.Date;
import java.util.Map;
import java.util.UUID;

@Component
@Slf4j
public class JwtUtil {

    private final PrivateKey privateKey;
    private final PublicKey publicKey;
    private final long accessTokenTtlMs;
    private final long refreshTokenTtlMs;

    public JwtUtil(
            @Value("${jwt.private-key}") String privateKeyBase64,
            @Value("${jwt.public-key}") String publicKeyBase64,
            @Value("${jwt.access-token-ttl-minutes:15}") long accessTtlMin,
            @Value("${jwt.refresh-token-ttl-days:7}") long refreshTtlDays) {
        try {
            KeyFactory kf = KeyFactory.getInstance("RSA");
            byte[] privBytes = Base64.getDecoder().decode(privateKeyBase64.replaceAll("\\s", ""));
            byte[] pubBytes = Base64.getDecoder().decode(publicKeyBase64.replaceAll("\\s", ""));
            this.privateKey = kf.generatePrivate(new PKCS8EncodedKeySpec(privBytes));
            this.publicKey = kf.generatePublic(new X509EncodedKeySpec(pubBytes));
        } catch (Exception e) {
            throw new IllegalStateException("Failed to load JWT keys: " + e.getMessage(), e);
        }
        this.accessTokenTtlMs = accessTtlMin * 60 * 1000L;
        this.refreshTokenTtlMs = refreshTtlDays * 24 * 60 * 60 * 1000L;
    }

    public String generateAccessToken(UUID userId, UUID enterpriseId, String role) {
        return Jwts.builder()
                .subject(userId.toString())
                .claim("enterprise_id", enterpriseId.toString())
                .claim("role", role)
                .claim("type", "access")
                .claim("token_kind", "enterprise")
                .issuedAt(new Date())
                .expiration(new Date(System.currentTimeMillis() + accessTokenTtlMs))
                .signWith(privateKey)
                .compact();
    }

    public String generateRefreshToken(UUID userId, UUID enterpriseId) {
        return Jwts.builder()
                .subject(userId.toString())
                .claim("enterprise_id", enterpriseId.toString())
                .claim("type", "refresh")
                .claim("token_kind", "enterprise")
                .claim("jti", UUID.randomUUID().toString())
                .issuedAt(new Date())
                .expiration(new Date(System.currentTimeMillis() + refreshTokenTtlMs))
                .signWith(privateKey)
                .compact();
    }

    /**
     * Platform admin access token. Carries {@code session_id} (so the gateway
     * can forward {@code X-Session-Id}) and {@code token_kind=platform} so
     * downstream filters and the logout flow can distinguish from enterprise
     * tokens. No {@code enterprise_id} claim — platform admins don't belong to
     * one.
     */
    public String generatePlatformAccessToken(UUID adminId, String role, UUID sessionId) {
        return Jwts.builder()
                .subject(adminId.toString())
                .claim("session_id", sessionId.toString())
                .claim("role", role)
                .claim("type", "access")
                .claim("token_kind", "platform")
                .issuedAt(new Date())
                .expiration(new Date(System.currentTimeMillis() + accessTokenTtlMs))
                .signWith(privateKey)
                .compact();
    }

    /** Platform admin refresh token. Same session_id as the access token it pairs with. */
    public String generatePlatformRefreshToken(UUID adminId, UUID sessionId) {
        return Jwts.builder()
                .subject(adminId.toString())
                .claim("session_id", sessionId.toString())
                .claim("type", "refresh")
                .claim("token_kind", "platform")
                .claim("jti", UUID.randomUUID().toString())
                .issuedAt(new Date())
                .expiration(new Date(System.currentTimeMillis() + refreshTokenTtlMs))
                .signWith(privateKey)
                .compact();
    }

    public long getAccessTokenTtlMs()  { return accessTokenTtlMs;  }

    public Claims validateAndParse(String token) {
        return Jwts.parser()
                .verifyWith(publicKey)
                .build()
                .parseSignedClaims(token)
                .getPayload();
    }

    public boolean isValid(String token) {
        try {
            validateAndParse(token);
            return true;
        } catch (JwtException | IllegalArgumentException e) {
            return false;
        }
    }

    public long getRefreshTokenTtlMs() {
        return refreshTokenTtlMs;
    }
}
