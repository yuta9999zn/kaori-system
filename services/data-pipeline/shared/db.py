"""Shared DB pool for data-pipeline service.

This module exposes two ways to get a connection:

1. ``get_pool().acquire()`` — the legacy, raw pool acquisition. Returns a
   connection without setting any session-level state. Today every router
   uses this. **It bypasses RLS** because the asyncpg pool currently
   connects as the Postgres superuser; the documented K-1 invariant
   (every SELECT filtered by tenant_id) is enforced only at the
   application-layer SQL strings.

2. ``acquire_for_tenant(enterprise_id)`` — the tenant-scoped acquisition
   added in G4a. Wraps the connection in an explicit transaction and
   sets ``app.enterprise_id`` via ``set_config(..., is_local=true)`` so
   that the RLS policies declared in
   ``infrastructure/postgres/migrations/001_init.sql:316-339`` and
   ``005_rls.sql`` evaluate correctly:

       USING (enterprise_id = current_setting('app.enterprise_id', TRUE)::UUID)

   The connection returns to the pool with no lingering session state
   because LOCAL settings expire when the transaction ends.

   Nothing in the codebase calls this yet — that's G4b's cutover. G4a
   adds the scaffolding so when G4b switches the DSN to ``kaori_app``
   (a non-superuser role that no longer bypasses RLS), every handler
   has a one-line migration path:

       async with get_pool().acquire() as conn:        # before
           rows = await conn.fetch(...)

       async with acquire_for_tenant(eid) as conn:     # after
           rows = await conn.fetch(...)

The G4 arch-guards check (in ``.github/workflows/arch-guards.yml``)
flips to hard-fail only after G4b lands and the DSN no longer points
at the superuser.
"""
import contextlib
import os
from typing import AsyncIterator, Optional, Union
from uuid import UUID

import asyncpg
import structlog
from fastapi import Header

log = structlog.get_logger()

_pool: Optional[asyncpg.Pool] = None


async def init_db_pool():
    global _pool
    dsn = os.getenv("DATABASE_URL", "postgresql://kaori:kaori@localhost:5432/kaori")
    _pool = await asyncpg.create_pool(dsn, min_size=2, max_size=10)
    log.info("db.pool.started")


async def close_db_pool():
    if _pool:
        await _pool.close()
        log.info("db.pool.closed")


def get_pool() -> asyncpg.Pool:
    if _pool is None:
        raise RuntimeError("DB pool not initialized")
    return _pool


# ---------------------------------------------------------------------------
# G4a — tenant-scoped connection wrapper.
# ---------------------------------------------------------------------------

@contextlib.asynccontextmanager
async def acquire_for_tenant(
    enterprise_id: Union[str, UUID],
) -> AsyncIterator[asyncpg.Connection]:
    """Yield a Postgres connection scoped to a single tenant via RLS.

    Implementation detail — why a transaction wraps the work:

      Postgres' ``SET LOCAL`` (and equivalently ``set_config(name, value,
      true)``) only persists for the *current* transaction. asyncpg's
      pool has no per-checkout reset hook, so if we set ``app.enterprise_id``
      at the SESSION level the value would leak to the *next* request that
      checks the same connection out of the pool. Wrapping the work in an
      explicit transaction guarantees the value clears on commit / rollback
      and the connection returns to the pool with clean state.

    Caller contract:

      async with acquire_for_tenant(enterprise_id) as conn:
          row = await conn.fetchrow("SELECT ... FROM pipeline_runs WHERE run_id=$1", run_id)
          # NB: NO need to add `AND enterprise_id=$N` — RLS does that.

      A ValueError is raised if ``enterprise_id`` cannot be parsed as a
      UUID, mirroring the validation contract of the rest of the API.
    """
    # Coerce + validate. Reject obviously bad input here so RLS never
    # sees garbage (a malformed enterprise_id would either error in the
    # SET or — worse — silently match nothing because the cast fails at
    # row-level filter time).
    if isinstance(enterprise_id, UUID):
        eid_str = str(enterprise_id)
    else:
        # Throws ValueError on bad input — let the caller decide how to surface.
        eid_str = str(UUID(enterprise_id))

    pool = get_pool()
    async with pool.acquire() as conn:
        async with conn.transaction():
            await conn.execute(
                "SELECT set_config('app.enterprise_id', $1, true)",
                eid_str,
            )
            yield conn
        # Transaction commits here on normal exit; LOCAL setting clears.
        # On exception the transaction rolls back — same effect.


async def tenant_conn(
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
) -> AsyncIterator[asyncpg.Connection]:
    """FastAPI dependency: yields a tenant-scoped connection.

    Reads ``X-Enterprise-ID`` from the gateway-injected request headers
    (validated by FastAPI as a UUID; non-UUID values return 422 before
    the dependency runs) and threads it into ``acquire_for_tenant``.

    Usage in a router::

        @router.get("/runs")
        async def list_runs(conn: asyncpg.Connection = Depends(tenant_conn)):
            return await conn.fetch("SELECT * FROM pipeline_runs")
            # RLS filters by enterprise_id automatically.
    """
    async with acquire_for_tenant(x_enterprise_id) as conn:
        yield conn
