"""Shared DB pool for data-pipeline service."""
import os
from typing import Optional

import asyncpg
import structlog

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
