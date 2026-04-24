"""Async PostgreSQL connection pool — shared across all orchestrator routes."""
import os

import asyncpg
import structlog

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
