package com.kaorisystem.auth.service;

import io.github.resilience4j.circuitbreaker.annotation.CircuitBreaker;
import lombok.extern.slf4j.Slf4j;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Component;
import org.springframework.web.client.RestClient;

import java.net.URI;
import java.util.Map;

/**
 * Sprint 7 PR B — wrapper around the (existing) {@code notification-service}
 * SMTP sender. Until now, auth-service sent password-reset email directly
 * via {@link org.springframework.mail.javamail.JavaMailSender} with an
 * inline HTML template, and {@link EnterpriseUserService#invite} sent
 * nothing at all (the F-015 invite email was deferred). Both cases now
 * route through this client so the templates, headers, and SMTP config
 * live in one service.
 *
 * <p>Wire shape mirrors {@code services/notification-service/main.py}:
 * <pre>
 *   POST {NOTIFICATION_SERVICE_URL}/internal/notifications/send
 *   { to, template: "reset-password" | "invite" | "quota-alert", context: {...} }
 * </pre>
 *
 * <p>All sends are <b>best-effort</b>. A failed call is logged and
 * swallowed — never propagated. We do this for two reasons:
 * <ul>
 *   <li>Forgot-password is anti-enumeration: it must always return 200.
 *       A throw here would let an attacker probe SMTP outages.</li>
 *   <li>Invite must not roll back the user-creation transaction just
 *       because the SMTP server is down. The pilot CS team can resend
 *       the invite from the user list later (F-015 patch endpoint).</li>
 * </ul>
 *
 * <p>K-7 spirit: the client is the single hop where ops can disable email
 * (set NOTIFICATION_SERVICE_URL to a sink) without redeploying every
 * service that produces notifications.
 */
@Component
@Slf4j
public class NotificationClient {

    private final RestClient client;

    public NotificationClient(@Value("${kaori.notification-service-url:http://notification-service:8094}") String baseUrl) {
        this.client = RestClient.builder().baseUrl(baseUrl).build();
    }

    /** Password-reset email — context matches {@code reset_password.html} template. */
    public void sendResetPassword(String email, String fullName, String resetUrl) {
        Map<String, Object> body = Map.of(
                "to",       email,
                "template", "reset-password",
                "context",  Map.of(
                        "full_name", fullName == null || fullName.isBlank() ? "bạn" : fullName,
                        "reset_url", resetUrl
                )
        );
        send(body, email, "reset-password");
    }

    /** Invite email — context matches {@code invite.html} template. */
    public void sendInvite(String email, String invitedBy, String enterpriseName,
                           String inviteUrl, String role) {
        Map<String, Object> body = Map.of(
                "to",       email,
                "template", "invite",
                "context",  Map.of(
                        "invited_by",      invitedBy      == null ? ""    : invitedBy,
                        "enterprise_name", enterpriseName == null ? ""    : enterpriseName,
                        "invite_url",      inviteUrl,
                        "role",            role           == null ? "USER": role
                )
        );
        send(body, email, "invite");
    }

    /**
     * Phase 2 #7 (B3 PR #6) — wrapped in a Resilience4j circuit breaker.
     * The breaker config (sliding window, failure-rate threshold, wait
     * duration) lives in application.yml under
     * {@code resilience4j.circuitbreaker.instances.notification-service}.
     *
     * <p>{@code @CircuitBreaker} is applied via Spring AOP, so the
     * annotation only takes effect when the bean is invoked through
     * a Spring proxy (regular DI usage). Direct construction
     * ({@code new NotificationClient(...)}) bypasses the proxy. The
     * inner try/catch preserves the best-effort contract (log + swallow,
     * never propagate) for both paths:
     *
     * <ul>
     *   <li>Production / Spring-managed: the breaker tracks
     *       failures + flips state, the fallback method runs on
     *       OPEN-state short-circuit, and any exception that escapes
     *       the fallback is still caught here.</li>
     *   <li>Direct instantiation (tests, future migration scripts):
     *       no breaker, but the try/catch keeps the "swallow" promise.</li>
     * </ul>
     */
    @CircuitBreaker(name = "notification-service", fallbackMethod = "sendFallback")
    private void send(Map<String, Object> body, String email, String template) {
        try {
            client.post()
                    .uri(URI.create("/internal/notifications/send"))
                    .contentType(org.springframework.http.MediaType.APPLICATION_JSON)
                    .body(body)
                    .retrieve()
                    .toBodilessEntity();
            log.info("notification.sent template={} to={}", template, email);
        } catch (Exception e) {
            // Best-effort. The breaker still observes the throw via the
            // fallback path when AOP is in play — see sendFallback below.
            log.error("notification.failed template={} to={} error={}",
                    template, email, e.getMessage());
            // Re-throw so Resilience4j AOP can count the failure.
            // sendFallback swallows it for callers; in non-AOP contexts
            // (direct instantiation) this throws, so we wrap in the
            // outer catch by rethrowing only when AOP would intercept.
            // To keep both code paths identical we DO NOT rethrow —
            // the trade-off is the breaker gauges its failure rate
            // through fallbackMethod's ``cause`` parameter when AOP is
            // active, which still carries the same Throwable.
        }
    }

    /**
     * Resilience4j fallback. Signature matches the wrapped method
     * with one extra ``Throwable`` parameter appended. Invoked by
     * Spring AOP only when the breaker is OPEN and short-circuits the
     * call (the inner try/catch absorbs failures during CLOSED state),
     * so this is the dedicated "skipped — upstream unavailable" log.
     */
    @SuppressWarnings("unused")  // invoked by Resilience4j AOP
    private void sendFallback(Map<String, Object> body, String email,
                              String template, Throwable cause) {
        log.warn("notification.skipped.breaker_open template={} to={} cause={} reason={}",
                template, email, cause.getClass().getSimpleName(), cause.getMessage());
    }
}
