package com.kaorisystem.gateway.filter;

import io.jsonwebtoken.Claims;
import io.jsonwebtoken.JwtException;
import io.jsonwebtoken.Jwts;
import lombok.extern.slf4j.Slf4j;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.cloud.gateway.filter.GatewayFilterChain;
import org.springframework.cloud.gateway.filter.GlobalFilter;
import org.springframework.core.Ordered;
import org.springframework.data.redis.core.ReactiveStringRedisTemplate;
import org.springframework.http.HttpStatus;
import org.springframework.stereotype.Component;
import org.springframework.web.server.ServerWebExchange;
import reactor.core.publisher.Mono;

import java.security.KeyFactory;
import java.security.PublicKey;
import java.security.spec.X509EncodedKeySpec;
import java.util.Base64;
import java.util.List;
import java.util.UUID;

@Component
@Slf4j
public class JwtAuthFilter implements GlobalFilter, Ordered {

    private static final List<String> PUBLIC_PATHS = List.of(
            "/auth/login", "/auth/forgot-password", "/auth/reset-password",
            "/health", "/actuator/health"
    );

    private final PublicKey publicKey;
    private final ReactiveStringRedisTemplate redis;

    public JwtAuthFilter(
            @Value("${jwt.public-key}") String publicKeyBase64,
            ReactiveStringRedisTemplate redis) {
        try {
            KeyFactory kf = KeyFactory.getInstance("RSA");
            byte[] pubBytes = Base64.getDecoder().decode(publicKeyBase64.replaceAll("\\s", ""));
            this.publicKey = kf.generatePublic(new X509EncodedKeySpec(pubBytes));
        } catch (Exception e) {
            throw new IllegalStateException("Failed to load JWT public key", e);
        }
        this.redis = redis;
    }

    @Override
    public Mono<Void> filter(ServerWebExchange exchange, GatewayFilterChain chain) {
        String path = exchange.getRequest().getPath().value();

        // Pass public endpoints through
        if (PUBLIC_PATHS.stream().anyMatch(path::startsWith)) {
            return chain.filter(exchange);
        }

        String bearer = exchange.getRequest().getHeaders().getFirst("Authorization");
        if (bearer == null || !bearer.startsWith("Bearer ")) {
            exchange.getResponse().setStatusCode(HttpStatus.UNAUTHORIZED);
            return exchange.getResponse().setComplete();
        }

        String token = bearer.substring(7);

        // Check blacklist (logout invalidation)
        return redis.hasKey("blacklist:" + token)
                .flatMap(blacklisted -> {
                    if (Boolean.TRUE.equals(blacklisted)) {
                        exchange.getResponse().setStatusCode(HttpStatus.UNAUTHORIZED);
                        return exchange.getResponse().setComplete();
                    }

                    try {
                        Claims claims = Jwts.parser()
                                .verifyWith(publicKey)
                                .build()
                                .parseSignedClaims(token)
                                .getPayload();

                        if (!"access".equals(claims.get("type"))) {
                            exchange.getResponse().setStatusCode(HttpStatus.UNAUTHORIZED);
                            return exchange.getResponse().setComplete();
                        }

                        // Inject tenant headers for downstream services (K-7)
                        ServerWebExchange mutated = exchange.mutate()
                                .request(r -> r.headers(headers -> {
                                    headers.set("X-User-ID", claims.getSubject());
                                    headers.set("X-Enterprise-ID",
                                            claims.get("enterprise_id", String.class));
                                    headers.set("X-User-Role",
                                            claims.get("role", String.class));
                                    headers.set("X-Trace-ID",
                                            getOrCreateTraceId(exchange));
                                }))
                                .build();

                        return chain.filter(mutated);

                    } catch (JwtException | IllegalArgumentException e) {
                        log.debug("JWT validation failed: {}", e.getMessage());
                        exchange.getResponse().setStatusCode(HttpStatus.UNAUTHORIZED);
                        return exchange.getResponse().setComplete();
                    }
                });
    }

    private String getOrCreateTraceId(ServerWebExchange exchange) {
        String existing = exchange.getRequest().getHeaders().getFirst("X-Trace-ID");
        return (existing != null && !existing.isBlank()) ? existing : UUID.randomUUID().toString();
    }

    @Override
    public int getOrder() {
        return -200;  // Run before other filters
    }
}
