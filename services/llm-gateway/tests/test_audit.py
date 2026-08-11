"""
Tests for K-6 audit log helper (services/llm-gateway/audit.py).

Invariant K-6: every automated decision (LLM dispatch in this service)
writes a row to ``decision_audit_log``. The contract is **best-effort**
on the write itself — a downed audit table or pool exhaustion must
never break the primary LLM path. The reverse — silent audit gap — is
recoverable; a 500 on the LLM path is not.

2026-08-11 — write path đổi từ ``pool.execute`` thô sang conn +
transaction + ``set_config('app.enterprise_id', …, true)`` vì
``decision_audit_log`` FORCE RLS (xem test_audit_rls_guc.py). Mock ở
đây theo shape mới: pool.acquire() → conn; INSERT là call THỨ HAI trên
conn (call đầu là set_config).
"""
from unittest.mock import AsyncMock, MagicMock
from uuid import UUID

import pytest

from llm_gateway import audit  # noqa: E402  registered in conftest.py

ENT = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"


def _mock_pool():
    conn = AsyncMock()
    conn.execute = AsyncMock(return_value=None)

    txn = MagicMock()
    txn.__aenter__ = AsyncMock(return_value=txn)
    txn.__aexit__ = AsyncMock(return_value=False)
    conn.transaction = MagicMock(return_value=txn)

    acquire_cm = MagicMock()
    acquire_cm.__aenter__ = AsyncMock(return_value=conn)
    acquire_cm.__aexit__ = AsyncMock(return_value=False)

    pool = MagicMock()
    pool.acquire = MagicMock(return_value=acquire_cm)
    return pool, conn


def _insert_args(conn):
    """INSERT là call thứ 2 (sau set_config)."""
    return conn.execute.await_args_list[1].args


async def _call(pool, **overrides):
    kwargs = dict(
        enterprise_id=ENT,
        run_id=None,
        decision_type="llm_call",
        subject="x",
        chosen_value="y",
        method="internal",
        llm_provider="qwen2.5:14b",
    )
    kwargs.update(overrides)
    await audit.log_decision(pool, **kwargs)


# ─── Happy path ──────────────────────────────────────────────────────

@pytest.mark.asyncio
async def test_inserts_row_with_normalised_uuids():
    pool, conn = _mock_pool()

    await _call(
        pool,
        run_id="bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb",
        subject="schema_mapping",
        chosen_value="some completion",
        reasoning="prompt_chars=42 response_chars=137 latency_ms=210",
    )

    args = _insert_args(conn)
    sql = args[0]
    assert "INSERT INTO decision_audit_log" in sql
    assert isinstance(args[1], UUID)        # enterprise_id
    assert isinstance(args[2], UUID)        # run_id
    assert args[3] == "llm_call"            # decision_type
    assert args[4] == "schema_mapping"      # subject
    assert args[5] == "some completion"     # chosen_value
    assert args[7] == "internal"            # method (slot 6 là confidence=None)
    assert args[10] == "qwen2.5:14b"        # llm_provider
    assert "latency_ms=210" in args[11]     # reasoning


@pytest.mark.asyncio
async def test_run_id_is_optional_and_nulled():
    pool, conn = _mock_pool()
    await _call(pool, run_id=None)
    assert _insert_args(conn)[2] is None  # run_id slot


# ─── Skip cases ──────────────────────────────────────────────────────

@pytest.mark.asyncio
async def test_skips_when_enterprise_id_is_empty_string():
    """FK to enterprises is NOT NULL — drop the row instead of insert
    garbage. A debug log is emitted; no exception."""
    pool, _conn = _mock_pool()
    await _call(pool, enterprise_id="")
    pool.acquire.assert_not_called()


@pytest.mark.asyncio
async def test_skips_when_enterprise_id_is_none():
    pool, _conn = _mock_pool()
    await _call(pool, enterprise_id=None)
    pool.acquire.assert_not_called()


# ─── Best-effort guarantee ───────────────────────────────────────────

@pytest.mark.asyncio
async def test_db_error_is_swallowed_so_primary_path_lives():
    """K-6 best-effort: a DB failure during audit MUST NOT raise — the
    LLM response should still reach the caller."""
    pool, conn = _mock_pool()
    conn.execute = AsyncMock(side_effect=Exception("connection refused"))

    # Reaching the line after the call without an exception = pass.
    await _call(pool)


@pytest.mark.asyncio
async def test_invalid_enterprise_uuid_raises_only_at_uuid_parse():
    """Non-UUID strings are caller bugs, not transient infra errors —
    we let UUID() raise so the violation surfaces during dev rather
    than getting silently dropped along with audit-table outages."""
    pool, _conn = _mock_pool()

    with pytest.raises(ValueError):
        await _call(pool, enterprise_id="not-a-uuid")

    pool.acquire.assert_not_called()


# ─── Truncation ──────────────────────────────────────────────────────

@pytest.mark.asyncio
async def test_long_chosen_value_is_truncated_to_8000_plus_marker():
    pool, conn = _mock_pool()
    await _call(pool, subject="big", chosen_value="x" * 12_000)

    chosen_value = _insert_args(conn)[5]
    assert chosen_value.endswith("...[truncated]")
    assert len(chosen_value) == 8000 + len("...[truncated]")


@pytest.mark.asyncio
async def test_short_chosen_value_passes_through_untruncated():
    pool, conn = _mock_pool()
    await _call(pool, subject="small", chosen_value="hello")
    assert _insert_args(conn)[5] == "hello"


@pytest.mark.asyncio
async def test_none_chosen_value_passes_through_as_none():
    pool, conn = _mock_pool()
    await _call(pool, subject="empty", chosen_value=None)
    assert _insert_args(conn)[5] is None
