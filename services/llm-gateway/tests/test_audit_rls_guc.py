"""
Finding 2026-08-11 — ``audit.log_decision`` chết trên FORCED RLS:
``decision_audit_log`` có policy ``enterprise_id =
current_setting('app.enterprise_id')::uuid``; ghi qua pool.execute thô
(không set GUC) → policy cast chuỗi rỗng → ``invalid input syntax for
type uuid: ""`` → MẤT dòng audit K-6 (log thật 2026-08-10 18:21, subject
template_narrative). ``record_ai_call`` bên cạnh sống vì nó set
``set_config('app.enterprise_id', …, true)`` trong transaction —
log_decision phải cùng pattern.
"""
from __future__ import annotations

from unittest.mock import AsyncMock, MagicMock
from uuid import UUID

import pytest

from llm_gateway import audit

ENT = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"
RUN = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"


def _mock_pool():
    """Pool → acquire() → conn (transaction ctx + execute recorder)."""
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
    pool.execute = AsyncMock(return_value=None)  # đường CŨ — không được dùng nữa
    return pool, conn


@pytest.mark.asyncio
async def test_log_decision_sets_rls_guc_before_insert():
    pool, conn = _mock_pool()

    await audit.log_decision(
        pool,
        enterprise_id=ENT,
        run_id=RUN,
        decision_type="llm_call",
        subject="template_narrative",
        chosen_value="ok",
        method="local",
        llm_provider="qwen2.5:7b",
    )

    calls = conn.execute.await_args_list
    assert len(calls) >= 2, "phải đi qua conn (set_config + INSERT), không phải pool.execute thô"
    first_sql = calls[0].args[0]
    assert "set_config" in first_sql and "app.enterprise_id" in first_sql
    assert calls[0].args[1] == str(UUID(ENT))
    insert_sql = calls[1].args[0]
    assert "INSERT INTO decision_audit_log" in insert_sql
    conn.transaction.assert_called_once()
    pool.execute.assert_not_awaited()


@pytest.mark.asyncio
async def test_log_decision_still_swallows_db_errors():
    pool, conn = _mock_pool()
    conn.execute = AsyncMock(side_effect=RuntimeError("db down"))

    # Best-effort contract giữ nguyên: không raise.
    await audit.log_decision(
        pool,
        enterprise_id=ENT,
        run_id=None,
        decision_type="llm_call",
        subject="s",
        chosen_value=None,
        method="local",
        llm_provider=None,
    )
