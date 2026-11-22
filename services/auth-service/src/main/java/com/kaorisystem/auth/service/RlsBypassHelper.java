package com.kaorisystem.auth.service;

import lombok.RequiredArgsConstructor;
import org.springframework.jdbc.core.JdbcTemplate;
import org.springframework.stereotype.Component;

/**
 * Migration 025 cutover helper — set {@code app.is_admin = 'true'} for
 * the current transaction so cross-tenant aggregation queries (platform
 * admin dashboards, billing rollups, workspace billing summary) can read
 * every tenant's rows under {@code NOBYPASSRLS}.
 *
 * <h3>Why this mechanism</h3>
 *
 * Postgres' {@code row_security = off} GUC isn't a bypass — it raises an
 * error on any query that would be affected by an RLS policy. The only
 * legitimate ways to read across tenants are (a) a role with
 * {@code BYPASSRLS} (defeats the cutover) or (b) a permissive RLS
 * policy that evaluates to true for the caller. We use (b): every
 * tenant table has an {@code admin_bypass_*} policy that returns true
 * when {@code app.is_admin = 'true'} is set on the session (see
 * 025_rls_nobypassrls_cutover.sql). Postgres applies multiple permissive
 * policies as OR, so a row is visible when EITHER
 * {@code enterprise_id = app.enterprise_id} (per-tenant) OR
 * {@code app.is_admin = 'true'} (cross-tenant aggregation).
 *
 * <h3>Caller contract</h3>
 *
 * Must be called from inside a {@code @Transactional} method. The
 * {@code SET LOCAL} expires automatically at commit / rollback time, so
 * the connection returns to the pool with no lingering session state.
 * Calling outside a transaction is a programmer error — Spring will
 * throw a runtime exception about no-active-transaction.
 *
 * <h3>Use sparingly</h3>
 *
 * Only on documented cross-tenant aggregation paths. The PR #7
 * {@code scripts/check-tenant-filter.py} lint allow-list pins which
 * files are permitted to skip {@code WHERE enterprise_id} filters; the
 * same files are the ones that should call this method.
 */
@Component
@RequiredArgsConstructor
public class RlsBypassHelper {

    /** Matches no enterprise; neutralises tenant GUCs on cross-tenant reads. */
    public static final String NIL_TENANT_UUID = "00000000-0000-0000-0000-000000000000";

    static final String PIN_NIL_TENANT_SQL =
            "SELECT set_config('app.enterprise_id', '" + NIL_TENANT_UUID + "', true), "
          + "       set_config('app.current_enterprise_id', '" + NIL_TENANT_UUID + "', true)";

    private final JdbcTemplate jdbc;

    /**
     * Authorise the current transaction to bypass RLS via the
     * {@code admin_bypass_*} policies installed in migration 025.
     * Tx-LOCAL — expires on commit / rollback.
     *
     * <p>Tenant GUCs are pinned to {@link #NIL_TENANT_UUID} as well. A custom
     * GUC that was ever {@code SET LOCAL} on a session reads back as
     * {@code ''} (not NULL) once that transaction ends, so on a pooled
     * connection previously used for a tenant request the tenant policy's
     * {@code current_setting('app.enterprise_id', true)::uuid} raises
     * "invalid input syntax for type uuid" — Postgres does not short-circuit
     * the OR with {@code admin_bypass_*}. The exception then forwarded to
     * {@code /error}, which {@code anyRequest().denyAll()} answers with an
     * empty 403: the platform dashboard and billing overview failed this way
     * (finding 2026-11-22). The nil UUID casts cleanly and matches no
     * enterprise, so the admin policy alone grants visibility.
     */
    public void disableForTx() {
        jdbc.execute("SET LOCAL app.is_admin = 'true'");
        jdbc.execute(PIN_NIL_TENANT_SQL);
    }
}
