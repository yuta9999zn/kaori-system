"""
Tests for the G4a additive RLS scaffolding in shared.db (ai-orchestrator).

Mirrors services/data-pipeline/tests/test_tenant_db.py — same wrapper
contract; the duplicate file matches how kafka_topics + audit are
mirrored across the two services. See the data-pipeline copy's
docstring for the full motivation.
"""
from contextlib import asynccontextmanager
from unittest.mock import AsyncMock, MagicMock, patch
from uuid import UUID, uuid4

import pytest

from ai_orchestrator.shared import db


# ---------------------------------------------------------------------------
# Fixtures
# ---------------------------------------------------------------------------

@pytest.fixture
def mock_conn() -> AsyncMock:
    conn = AsyncMock()
    conn.execute = AsyncMock(return_value=None)

    tx = AsyncMock()
    tx.__aenter__.return_value = tx
    tx.__aexit__.return_value = False
    conn.transaction = MagicMock(return_value=tx)
    return conn


@pytest.fixture
def mock_pool(mock_conn) -> MagicMock:
    @asynccontextmanager
    async def _acquire():
        yield mock_conn

    pool = MagicMock()
    pool.acquire = _acquire
    return pool


# ---------------------------------------------------------------------------
# Happy path
# ---------------------------------------------------------------------------

@pytest.mark.asyncio
async def test_acquire_for_tenant_sets_app_enterprise_id_via_set_config(mock_pool, mock_conn):
    eid = uuid4()
    with patch("ai_orchestrator.shared.db.get_pool", return_value=mock_pool):
        async with db.acquire_for_tenant(eid) as conn:
            assert conn is mock_conn

    mock_conn.execute.assert_awaited_once()
    args = mock_conn.execute.await_args.args
    sql = args[0]
    assert "set_config('app.enterprise_id'" in sql, f"unexpected SQL: {sql}"
    assert "true" in sql, f"set_config must use is_local=true: {sql}"
    assert args[1] == str(eid)


@pytest.mark.asyncio
async def test_acquire_for_tenant_runs_inside_a_transaction(mock_pool, mock_conn):
    eid = uuid4()
    with patch("ai_orchestrator.shared.db.get_pool", return_value=mock_pool):
        async with db.acquire_for_tenant(eid) as _:
            pass

    mock_conn.transaction.assert_called_once()
    tx = mock_conn.transaction.return_value
    tx.__aenter__.assert_awaited_once()
    tx.__aexit__.assert_awaited_once()


@pytest.mark.asyncio
async def test_acquire_for_tenant_accepts_string(mock_pool, mock_conn):
    eid_str = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"
    with patch("ai_orchestrator.shared.db.get_pool", return_value=mock_pool):
        async with db.acquire_for_tenant(eid_str) as _:
            pass
    args = mock_conn.execute.await_args.args
    assert args[1] == eid_str


@pytest.mark.asyncio
async def test_acquire_for_tenant_accepts_uuid_object(mock_pool, mock_conn):
    eid = UUID("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb")
    with patch("ai_orchestrator.shared.db.get_pool", return_value=mock_pool):
        async with db.acquire_for_tenant(eid) as _:
            pass
    args = mock_conn.execute.await_args.args
    assert args[1] == "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"


# ---------------------------------------------------------------------------
# Validation
# ---------------------------------------------------------------------------

@pytest.mark.asyncio
async def test_acquire_for_tenant_rejects_malformed_uuid_before_db_call(mock_pool, mock_conn):
    with patch("ai_orchestrator.shared.db.get_pool", return_value=mock_pool):
        with pytest.raises(ValueError):
            async with db.acquire_for_tenant("not-a-uuid") as _:
                pass
    mock_conn.execute.assert_not_called()


# ---------------------------------------------------------------------------
# Pool wiring
# ---------------------------------------------------------------------------

@pytest.mark.asyncio
async def test_acquire_for_tenant_raises_when_pool_uninit():
    with patch("ai_orchestrator.shared.db.get_pool",
               side_effect=RuntimeError("DB pool not initialised")):
        with pytest.raises(RuntimeError, match="not initialised"):
            async with db.acquire_for_tenant(uuid4()) as _:
                pass


# ---------------------------------------------------------------------------
# FastAPI dependency
# ---------------------------------------------------------------------------

@pytest.mark.asyncio
async def test_tenant_conn_forwards_header_to_acquire(mock_pool, mock_conn):
    eid = uuid4()
    with patch("ai_orchestrator.shared.db.get_pool", return_value=mock_pool):
        gen = db.tenant_conn(x_enterprise_id=eid)
        conn = await gen.__anext__()
        assert conn is mock_conn
        try:
            await gen.__anext__()
        except StopAsyncIteration:
            pass

    args = mock_conn.execute.await_args.args
    assert args[1] == str(eid)
