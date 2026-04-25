package com.kaorisystem.auth.security;

import jakarta.servlet.FilterChain;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;
import org.springframework.mock.web.MockHttpServletRequest;
import org.springframework.mock.web.MockHttpServletResponse;
import org.springframework.security.core.Authentication;
import org.springframework.security.core.context.SecurityContextHolder;

import java.util.UUID;

import static org.assertj.core.api.Assertions.assertThat;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.verify;

@DisplayName("TrustedGatewayAuthFilter — gateway-trust authentication mapping")
class TrustedGatewayAuthFilterTest {

    private TrustedGatewayAuthFilter filter;
    private MockHttpServletRequest request;
    private MockHttpServletResponse response;
    private FilterChain chain;

    @BeforeEach
    void setUp() {
        filter = new TrustedGatewayAuthFilter();
        request = new MockHttpServletRequest();
        response = new MockHttpServletResponse();
        chain = mock(FilterChain.class);
        SecurityContextHolder.clearContext();
    }

    @AfterEach
    void tearDown() {
        SecurityContextHolder.clearContext();
    }

    // ─── Happy path ──────────────────────────────────────────────────────

    @Test
    @DisplayName("populates SecurityContext when X-User-ID + X-User-Role are present")
    void buildsAuthenticationFromHeaders() throws Exception {
        String userId = UUID.randomUUID().toString();
        String enterpriseId = UUID.randomUUID().toString();
        request.addHeader("X-User-ID", userId);
        request.addHeader("X-Enterprise-ID", enterpriseId);
        request.addHeader("X-User-Role", "MANAGER");

        filter.doFilter(request, response, chain);

        Authentication auth = SecurityContextHolder.getContext().getAuthentication();
        assertThat(auth).isNotNull();
        assertThat(auth.getPrincipal()).isEqualTo(userId);
        assertThat(auth.getDetails()).isEqualTo(enterpriseId);
        assertThat(auth.getAuthorities())
                .extracting(Object::toString)
                .containsExactly("ROLE_MANAGER");
        verify(chain).doFilter(request, response);
    }

    @Test
    @DisplayName("ROLE_ prefix is added so Spring Security hasRole(\"X\") matches")
    void rolePrefixIsAddedToAuthority() throws Exception {
        request.addHeader("X-User-ID", "u1");
        request.addHeader("X-User-Role", "SUPER_ADMIN");

        filter.doFilter(request, response, chain);

        // hasAnyRole("SUPER_ADMIN") resolves to authority "ROLE_SUPER_ADMIN"
        assertThat(SecurityContextHolder.getContext().getAuthentication().getAuthorities())
                .extracting(Object::toString)
                .containsExactly("ROLE_SUPER_ADMIN");
    }

    @Test
    @DisplayName("trims whitespace around the role header value")
    void trimsRoleHeader() throws Exception {
        request.addHeader("X-User-ID", "u1");
        request.addHeader("X-User-Role", "  ADMIN  ");

        filter.doFilter(request, response, chain);

        assertThat(SecurityContextHolder.getContext().getAuthentication().getAuthorities())
                .extracting(Object::toString)
                .containsExactly("ROLE_ADMIN");
    }

    // ─── Skip cases — no Authentication populated ────────────────────────

    @Test
    @DisplayName("no headers present — context stays empty, chain still continues")
    void noHeadersLeavesContextEmpty() throws Exception {
        filter.doFilter(request, response, chain);

        assertThat(SecurityContextHolder.getContext().getAuthentication()).isNull();
        verify(chain).doFilter(request, response);
    }

    @Test
    @DisplayName("X-User-ID without X-User-Role — context stays empty (incomplete)")
    void userIdWithoutRoleSkips() throws Exception {
        request.addHeader("X-User-ID", "u1");
        // intentionally no X-User-Role

        filter.doFilter(request, response, chain);

        assertThat(SecurityContextHolder.getContext().getAuthentication()).isNull();
        verify(chain).doFilter(request, response);
    }

    @Test
    @DisplayName("X-User-Role without X-User-ID — context stays empty (incomplete)")
    void roleWithoutUserIdSkips() throws Exception {
        request.addHeader("X-User-Role", "ADMIN");

        filter.doFilter(request, response, chain);

        assertThat(SecurityContextHolder.getContext().getAuthentication()).isNull();
        verify(chain).doFilter(request, response);
    }

    @Test
    @DisplayName("blank header values are treated as missing")
    void blankHeadersSkip() throws Exception {
        request.addHeader("X-User-ID", "");
        request.addHeader("X-User-Role", "   ");

        filter.doFilter(request, response, chain);

        assertThat(SecurityContextHolder.getContext().getAuthentication()).isNull();
        verify(chain).doFilter(request, response);
    }

    // ─── Filter never blocks the chain ───────────────────────────────────

    @Test
    @DisplayName("chain.doFilter is always invoked (filter never short-circuits)")
    void chainAlwaysContinues() throws Exception {
        // No headers
        filter.doFilter(request, response, chain);
        // With headers
        request.addHeader("X-User-ID", "u1");
        request.addHeader("X-User-Role", "MANAGER");
        filter.doFilter(request, response, chain);

        verify(chain, org.mockito.Mockito.times(2)).doFilter(request, response);
    }
}
