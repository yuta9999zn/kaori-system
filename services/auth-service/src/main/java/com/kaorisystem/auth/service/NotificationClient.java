package com.kaorisystem.auth.service;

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
            // Best-effort: swallow so the calling transaction succeeds even
            // when SMTP is wedged. Email is recoverable; user state is not.
            log.error("notification.failed template={} to={} error={}",
                    template, email, e.getMessage());
        }
    }
}
