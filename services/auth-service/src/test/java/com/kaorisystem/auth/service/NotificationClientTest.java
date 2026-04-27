package com.kaorisystem.auth.service;

import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.test.context.junit.jupiter.SpringExtension;

import static org.assertj.core.api.Assertions.assertThatCode;

/**
 * Sprint 7 PR B — best-effort behaviour spec for {@link NotificationClient}.
 *
 * <p>The client is constructed against a deliberately-unreachable port so
 * every send fails. The contract under test is that the failure is
 * <b>logged + swallowed</b>, never propagated. A throw here would defeat
 * the anti-enumeration guarantee on /forgot-password (always returns 200)
 * and would let a transient SMTP outage roll back user-creation transactions.
 */
@ExtendWith(SpringExtension.class)
@DisplayName("NotificationClient — best-effort send")
class NotificationClientTest {

    /** Port 1 is reserved (TCPMUX); a connect attempt fails immediately. */
    private static final String UNREACHABLE_BASE_URL = "http://127.0.0.1:1";

    private final NotificationClient client = new NotificationClient(UNREACHABLE_BASE_URL);

    @Test
    @DisplayName("sendResetPassword does not throw when notification-service is unreachable")
    void sendResetPassword_swallowsTransportError() {
        assertThatCode(() -> client.sendResetPassword(
                "user@example.com", "Test User",
                "http://localhost:3000/reset-password?token=abc"))
                .doesNotThrowAnyException();
    }

    @Test
    @DisplayName("sendInvite does not throw when notification-service is unreachable")
    void sendInvite_swallowsTransportError() {
        assertThatCode(() -> client.sendInvite(
                "newuser@example.com", "Quản trị viên", "Công ty Demo",
                "http://localhost:3000/reset-password?token=xyz", "ANALYST"))
                .doesNotThrowAnyException();
    }

    @Test
    @DisplayName("sendResetPassword tolerates null full_name (defaults to 'bạn')")
    void sendResetPassword_nullName_doesNotThrow() {
        assertThatCode(() -> client.sendResetPassword(
                "user@example.com", null,
                "http://localhost:3000/reset-password?token=abc"))
                .doesNotThrowAnyException();
    }

    @Test
    @DisplayName("sendInvite tolerates null enterprise_name (defaults to empty string)")
    void sendInvite_nullEnterpriseName_doesNotThrow() {
        assertThatCode(() -> client.sendInvite(
                "newuser@example.com", "Admin", null,
                "http://localhost:3000/reset-password?token=xyz", "VIEWER"))
                .doesNotThrowAnyException();
    }
}
