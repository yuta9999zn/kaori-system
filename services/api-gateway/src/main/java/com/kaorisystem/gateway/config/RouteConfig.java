package com.kaorisystem.gateway.config;

import org.springframework.beans.factory.annotation.Value;
import org.springframework.cloud.gateway.route.RouteLocator;
import org.springframework.cloud.gateway.route.builder.RouteLocatorBuilder;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;

@Configuration
public class RouteConfig {

    @Value("${kaori.services.auth-url}")
    private String authUrl;

    @Value("${kaori.services.pipeline-url}")
    private String pipelineUrl;

    @Value("${kaori.services.orchestrator-url}")
    private String orchestratorUrl;

    @Bean
    public RouteLocator routes(RouteLocatorBuilder builder) {
        return builder.routes()

            // ---- Public auth routes (no JWT required) ----
            .route("auth-public", r -> r
                .path("/auth/**")
                .uri(authUrl))

            // ---- Health check ----
            .route("health", r -> r
                .path("/health")
                .uri(authUrl))

            // ---- Data Pipeline (JWT required — handled by JwtAuthFilter) ----
            .route("pipeline", r -> r
                .path("/api/v1/pipeline/**", "/api/v1/upload/**",
                      "/api/v1/schema/**", "/api/v1/clean/**")
                .filters(f -> f
                    .stripPrefix(0)
                    .rewritePath("/api/v1/(?<segment>.*)", "/${segment}"))
                .uri(pipelineUrl))

            // ---- Analytics + Analysis ----
            .route("analytics", r -> r
                .path("/api/v1/analytics/**", "/api/v1/analyze/**",
                      "/api/v1/results/**")
                .filters(f -> f
                    .rewritePath("/api/v1/(?<segment>.*)", "/${segment}"))
                .uri(orchestratorUrl))

            // ---- Insights + Strategy ----
            .route("insights", r -> r
                .path("/api/v1/insights/**", "/api/v1/strategy/**",
                      "/api/v1/chat/**")
                .filters(f -> f
                    .rewritePath("/api/v1/(?<segment>.*)", "/${segment}"))
                .uri(orchestratorUrl))

            // ---- User management (JWT required, forwarded to auth-service) ----
            .route("users", r -> r
                .path("/api/v1/users/**", "/api/v1/enterprises/**",
                      "/api/v1/workspaces/**", "/api/v1/settings/**")
                .uri(authUrl))

            // ---- Platform admin: workspace keys (SUPER_ADMIN / ADMIN only) ----
            .route("platform-keys", r -> r
                .path("/api/v1/platform/keys", "/api/v1/platform/keys/**")
                .uri(authUrl))

            .build();
    }
}
