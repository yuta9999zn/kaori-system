"""Async PostgreSQL connection pool — shared across all orchestrator routes.

Mirrors services/data-pipeline/shared/db.py — see that module's docstring
for the full G4a / G4b reasoning. Briefly:

* ``get_pool().acquire()`` — legacy raw acquisition. Bypasses RLS today
  because the pool connects as the Postgres superuser. All current
  routers use this.
* ``acquire_for_tenant(enterprise_id)`` — G4a addition. Sets
  ``app.enterprise_id`` via ``set_config(..., is_local=true)`` inside
  an explicit transaction so the RLS policies declared in the
  infrastructure migrations actually filter by tenant. Nobody calls
  this yet — G4b's job to migrate handlers.
"""
import contextlib
import os
from typing import AsyncIterator, Union
from uuid import UUID

import asyncpg
import structlog
from fastapi import Header

log = structlog.get_logger()

_pool: asyncpg.Pool | None = None

DATABASE_URL = os.getenv(
    "DATABASE_URL",
    "postgresql://kaori_user:kaori_pass@localhost:5432/kaori",
)


async def init_db_pool() -> None:
    global _pool
    _pool = await asyncpg.create_pool(DATABASE_URL, min_size=2, max_size=10)
    log.info("orchestrator.db.pool_ready")


async def close_db_pool() -> None:
    global _pool
    if _pool:
        await _pool.close()
        _pool = None


def get_pool() -> asyncpg.Pool:
    if _pool is None:
        raise RuntimeError("DB pool not initialised — call init_db_pool() first.")
    return _pool


# ---------------------------------------------------------------------------
# G4a — tenant-scoped connection wrapper.
# ---------------------------------------------------------------------------

@contextlib.asynccontextmanager
async def acquire_for_tenant(
    enterprise_id: Union[str, UUID],
) -> AsyncIterator[asyncpg.Connection]:
    """Yield a Postgres connection scoped to a single tenant via RLS.

    See services/data-pipeline/shared/db.py::acquire_for_tenant for the
    transaction-vs-LOCAL design rationale.
    """
    if isinstance(enterprise_id, UUID):
        eid_str = str(enterprise_id)
    else:
        eid_str = str(UUID(enterprise_id))

    pool = get_pool()
    async with pool.acquire() as conn:
        async with conn.transaction():
            await conn.execute(
                "SELECT set_config('app.enterprise_id', $1, true)",
                eid_str,
            )
            yield conn


async def tenant_conn(
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
) -> AsyncIterator[asyncpg.Connection]:
    """FastAPI dependency: yields a tenant-scoped connection.

    See services/data-pipeline/shared/db.py::tenant_conn for usage.
    """
    async with acquire_for_tenant(x_enterprise_id) as conn:
        yield conn
