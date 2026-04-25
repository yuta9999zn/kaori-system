"""
asyncpg pool for the llm-gateway service.

Same shape as services/data-pipeline/shared/db.py (without the G4a
acquire_for_tenant helper — the gateway is system-wide, not tenant-
scoped at the connection level). Kept minimal.
"""
from __future__ import annotations

import os
from typing import Optional

import asyncpg
import structlog

log = structlog.get_logger()

_pool: Optional[asyncpg.Pool] = None


async def init_db_pool() -> None:
    global _pool
    dsn = os.getenv(
        "DATABASE_URL",
        "postgresql://kaori_app:kaori_app_password@localhost:5432/kaori",
    )
    _pool = await asyncpg.create_pool(dsn, min_size=2, max_size=5)
    log.info("llm_gateway.db.pool_ready")


async def close_db_pool() -> None:
    global _pool
    if _pool:
        await _pool.close()
        _pool = None


def get_pool() -> asyncpg.Pool:
    if _pool is None:
        raise RuntimeError("DB pool not initialized — call init_db_pool() first.")
    return _pool
