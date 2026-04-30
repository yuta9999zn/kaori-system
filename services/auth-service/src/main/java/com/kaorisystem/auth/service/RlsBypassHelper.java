package com.kaorisystem.auth.service;

import lombok.RequiredArgsConstructor;
import org.springframework.jdbc.core.JdbcTemplate;
import org.springframework.stereotype.Component;

/**
 * Migration 024 prep helper — flip {@code row_security = off} for the
 * current transaction so cross-tenant aggregation queries (platform admin
 * dashboards, billing rollups, workspace billing summary) can read every
 * tenant's rows after {@code kaori_app} loses {@code BYPASSRLS} in a future
 * migration.
 *
 * <p>Why a session-level toggle instead of dropping RLS on the affected
 * tables: most of the tables we cross-tenant-read on
 * ({@code enterprise_monthly_billing}, {@code silver_rows}) ARE legitimately
 * tenant-scoped — F-016 settings page, the export router, etc. all need RLS
 * to keep MANAGER role queries honest. Disabling RLS per-statement on the
 * known cross-tenant code paths keeps the protection in place everywhere
 * else.
 *
 * <h3>Caller contract</h3>
 *
 * Must be called from inside a {@code @Transactional} method. The
 * {@code SET LOCAL row_security = off} expires automatically at commit /
 * rollback time, so the connection returns to the pool with the default
 * (on) restored. Calling outside a transaction is a programmer error
 * — Spring will throw a runtime exception about no-active-transaction.
 *
 * <h3>Today vs. after the cutover</h3>
 *
 * While {@code kaori_app} still has {@code BYPASSRLS=true} (set in
 * 008_kaori_app_grants.sql, the current state), this method is a no-op:
 * row_security has no effect because BYPASSRLS short-circuits the policy
 * evaluation entirely. The call is safe to land in this PR and becomes
 * load-bearing the moment a follow-up migration runs
 * {@code ALTER ROLE kaori_app NOBYPASSRLS}.
 */
@Component
@RequiredArgsConstructor
public class RlsBypassHelper {

    private final JdbcTemplate jdbc;

    /**
     * Disable Row-Level Security enforcement for the current transaction.
     * Use sparingly — only on documented cross-tenant aggregation paths.
     * The PR #7 ``scripts/check-tenant-filter.py`` lint allow-list pins
     * which files are permitted to skip ``WHERE enterprise_id`` filters;
     * the same files are the ones that should call this method.
     */
    public void disableForTx() {
        jdbc.execute("SET LOCAL row_security = off");
    }
}
