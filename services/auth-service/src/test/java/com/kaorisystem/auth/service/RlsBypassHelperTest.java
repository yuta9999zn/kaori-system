package com.kaorisystem.auth.service;

import static org.assertj.core.api.Assertions.assertThat;
import static org.mockito.Mockito.inOrder;
import static org.mockito.Mockito.mock;

import java.util.UUID;
import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;
import org.mockito.InOrder;
import org.springframework.jdbc.core.JdbcTemplate;

/**
 * Finding 2026-11-22 — platform dashboard + billing overview returned an
 * empty 403: on a pooled connection previously used for a tenant request the
 * tenant GUC reads back as '' and the tenant policy's {@code ::uuid} cast
 * raised before {@code admin_bypass_*} could grant access. The helper now
 * pins both tenant GUCs to the nil UUID inside the same admin transaction.
 */
class RlsBypassHelperTest {

    @Test
    @DisplayName("disableForTx sets admin flag then pins tenant GUCs to the nil UUID (tx-local)")
    void pinsTenantGucsAfterAdminFlag() {
        JdbcTemplate jdbc = mock(JdbcTemplate.class);

        new RlsBypassHelper(jdbc).disableForTx();

        InOrder order = inOrder(jdbc);
        order.verify(jdbc).execute("SET LOCAL app.is_admin = 'true'");
        order.verify(jdbc).execute(RlsBypassHelper.PIN_NIL_TENANT_SQL);
        order.verifyNoMoreInteractions();

        assertThat(RlsBypassHelper.PIN_NIL_TENANT_SQL)
                .contains("set_config('app.enterprise_id', '" + RlsBypassHelper.NIL_TENANT_UUID + "', true)")
                .contains("set_config('app.current_enterprise_id', '" + RlsBypassHelper.NIL_TENANT_UUID + "', true)");
    }

    @Test
    @DisplayName("nil tenant UUID is a valid UUID that no enterprise owns")
    void nilUuidIsValid() {
        assertThat(UUID.fromString(RlsBypassHelper.NIL_TENANT_UUID))
                .isEqualTo(new UUID(0L, 0L));
    }
}
