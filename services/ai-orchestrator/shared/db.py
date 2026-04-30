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
import asyncio
import contextlib
import os
from typing import AsyncIterator, Union
from uuid import UUID

import asyncpg
import structlog
from fastapi import Header
from prometheus_client import REGISTRY, Gauge

log = structlog.get_logger()

_pool: asyncpg.Pool | None = None

DATABASE_URL = os.getenv(
    "DATABASE_URL",
    "postgresql://kaori_user:kaori_pass@localhost:5432/kaori",
)


# Phase 2 #6 (B2 PR #5) — asyncpg pool gauges. Sampled by a background
# task on a 5s tick so /metrics always shows fresh numbers without
# instrumenting every acquire/release call site. ``service`` label is
# hard-coded per-mirror because the gauges live in different processes
# scraped separately by Prometheus.
#
# ``_get_or_register`` is a guard for the rare case where both Python
# service mirrors (this module + data-pipeline/shared/db.py) get imported
# into the same Python process — eg. scripts/dump_openapi.py during the
# CI drift check. prometheus_client raises ValueError on duplicate metric
# names; in that case we just hand back the already-registered collector
# instead of crashing.
def _get_or_register(name: str, doc: str, labelnames):
    try:
        return Gauge(name, doc, labelnames=labelnames)
    except ValueError:
        # Documented escape hatch — _names_to_collectors is the dict the
        # registry uses internally for the dedup check we just tripped.
        return REGISTRY._names_to_collectors[name]


_pool_size_gauge = _get_or_register(
    "kaori_db_pool_size",
    "asyncpg pool current size (open connections, idle + busy)",
    ["service"],
)
_pool_idle_gauge = _get_or_register(
    "kaori_db_pool_idle",
    "asyncpg pool idle connections — high steady value = headroom; "
    "low + climbing pending = saturation",
    ["service"],
)
_pool_max_gauge = _get_or_register(
    "kaori_db_pool_max",
    "asyncpg pool configured ceiling (max_size constructor arg)",
    ["service"],
)
_SERVICE_LABEL = "ai-orchestrator"
_sampler_task: asyncio.Task | None = None
_SAMPLE_INTERVAL_S = 5.0


async def _sample_pool_metrics() -> None:
    """Background loop — refresh the gauges every 5 seconds. Cheap
    because asyncpg keeps the counts in memory; no DB round-trip."""
    while True:
        try:
            if _pool is not None:
                _pool_size_gauge.labels(_SERVICE_LABEL).set(_pool.get_size())
                _pool_idle_gauge.labels(_SERVICE_LABEL).set(_pool.get_idle_size())
                _pool_max_gauge.labels(_SERVICE_LABEL).set(_pool.get_max_size())
            await asyncio.sleep(_SAMPLE_INTERVAL_S)
        except asyncio.CancelledError:
            break
        except Exception as exc:
            # Don't kill the sampler on a transient hiccup — log + retry.
            log.warning("orchestrator.db.pool_sampler_error", error=str(exc))
            await asyncio.sleep(_SAMPLE_INTERVAL_S)


async def init_db_pool() -> None:
    global _pool, _sampler_task
    _pool = await asyncpg.create_pool(DATABASE_URL, min_size=2, max_size=10)
    _pool_max_gauge.labels(_SERVICE_LABEL).set(_pool.get_max_size())
    _sampler_task = asyncio.create_task(
        _sample_pool_metrics(), name="db-pool-metrics-sampler"
    )
    log.info("orchestrator.db.pool_ready")


async def close_db_pool() -> None:
    global _pool, _sampler_task
    if _sampler_task is not None:
        _sampler_task.cancel()
        try:
            await _sampler_task
        except (asyncio.CancelledError, Exception):
            pass
        _sampler_task = None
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


# ---------------------------------------------------------------------------
# Migration 024 prep — cross-tenant aggregation helper.
# ---------------------------------------------------------------------------

@contextlib.asynccontextmanager
async def acquire_cross_tenant() -> AsyncIterator[asyncpg.Connection]:
    """Yield a connection with ``row_security`` disabled for the current
    transaction. Use ONLY on documented platform-admin / cross-tenant
    aggregation paths — the same set of files in
    ``scripts/check-tenant-filter.py``'s PATH_ALLOWLIST.

    Why this exists: ``acquire_for_tenant`` requires an enterprise_id —
    fine for a single-tenant query path. The platform admin chat tools
    (``chat/tools/platform.py``), the platform stats dashboard, and the
    workspace billing summary all aggregate ACROSS every tenant by design.
    Once kaori_app loses BYPASSRLS in the cutover migration, those queries
    would silently filter to zero rows under RLS. ``SET LOCAL row_security
    = off`` keeps the cross-tenant view working without dropping RLS at
    the table level (everyone else still gets tenant isolation).

    The toggle expires when the wrapping transaction commits/rolls back,
    so the connection returns to the pool with the default (on) restored.

    Today (kaori_app still BYPASSRLS=true) this is a no-op — RLS is
    already short-circuited at the role level, so ``row_security = off``
    has nothing to do. The call becomes load-bearing the moment the
    cutover migration ships.
    """
    pool = get_pool()
    async with pool.acquire() as conn:
        async with conn.transaction():
            await conn.execute("SET LOCAL row_security = off")
            yield conn
