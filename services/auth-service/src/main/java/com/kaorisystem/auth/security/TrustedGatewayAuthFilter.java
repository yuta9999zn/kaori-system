package com.kaorisystem.auth.security;

import jakarta.servlet.FilterChain;
import jakarta.servlet.ServletException;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;
import lombok.extern.slf4j.Slf4j;
import org.springframework.security.authentication.UsernamePasswordAuthenticationToken;
import org.springframework.security.core.authority.SimpleGrantedAuthority;
import org.springframework.security.core.context.SecurityContextHolder;
import org.springframework.stereotype.Component;
import org.springframework.web.filter.OncePerRequestFilter;

import java.io.IOException;
import java.util.List;

/**
 * Translates trusted gateway-injected headers into a Spring Security
 * {@link org.springframework.security.core.Authentication}.
 *
 * The api-gateway validates JWTs and forwards three headers on every
 * authenticated request:
 *
 * <pre>
 *   X-User-ID         the user UUID
 *   X-Enterprise-ID   the tenant UUID
 *   X-User-Role       one of SUPER_ADMIN / ADMIN / SUPPORT / MANAGER /
 *                     OPERATOR / ANALYST / VIEWER
 * </pre>
 *
 * This filter populates {@link SecurityContextHolder} so that
 * {@code requestMatchers(...).hasAnyRole(...)} rules in
 * {@link SecurityConfig} can fire correctly.
 *
 * <p><b>Trust model:</b> auth-service trusts the gateway implicitly.
 * The gateway is responsible for stripping any X-User-* headers that
 * arrive from outside before re-injecting its own. In production,
 * auth-service must NOT be reachable directly from the public network
 * (network policy / service mesh enforcement).
 *
 * <p>Public paths (configured as {@code permitAll} in SecurityConfig)
 * still work because no Authentication is required there. This filter
 * leaves SecurityContextHolder empty when headers are absent.
 */
@Component
@Slf4j
public class TrustedGatewayAuthFilter extends OncePerRequestFilter {

    public static final String HDR_USER_ID       = "X-User-ID";
    public static final String HDR_ENTERPRISE_ID = "X-Enterprise-ID";
    public static final String HDR_USER_ROLE     = "X-User-Role";

    @Override
    protected void doFilterInternal(HttpServletRequest request,
                                    HttpServletResponse response,
                                    FilterChain chain) throws ServletException, IOException {
        String userId = request.getHeader(HDR_USER_ID);
        String role   = request.getHeader(HDR_USER_ROLE);

        // Both headers required to attempt authentication. If either is
        // missing this is either a public endpoint (e.g. /auth/login) or
        // a request that bypassed the gateway — let SecurityConfig's
        // matchers decide what to do (permitAll vs denyAll).
        if (userId != null && !userId.isBlank()
                && role != null && !role.isBlank()) {

            // Spring Security expects role authorities to be prefixed with
            // "ROLE_" so that hasRole("X") / hasAnyRole("X", "Y") matchers
            // work without the prefix in configuration.
            var authority = new SimpleGrantedAuthority("ROLE_" + role.trim());

            UsernamePasswordAuthenticationToken auth =
                    new UsernamePasswordAuthenticationToken(
                            userId,                 // principal
                            null,                   // credentials (already validated upstream)
                            List.of(authority));
            auth.setDetails(request.getHeader(HDR_ENTERPRISE_ID));

            SecurityContextHolder.getContext().setAuthentication(auth);
            log.debug("trusted-gateway.auth principal={} role={}", userId, role);
        }

        chain.doFilter(request, response);
    }
}
