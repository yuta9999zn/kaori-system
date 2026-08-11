"""
Finding 2026-08-11 — analysis run mồ côi (run c9c00395 treo 'running'
vĩnh viễn). Hai lớp phòng thủ, mirror pattern của workflow runner
(incident 2026-07-10, run d3d2e493):

1. ``run_analysis_for_run`` phải release run về terminal state khi bị
   CancelledError (BaseException — lọt qua ``except Exception`` cũ).
2. Watchdog sweep: run kẹt 'queued'/'running' quá ngưỡng phút bị đánh
   dấu error kèm lý do — cứu cả orphan sinh ra bởi crash/kill -9.
"""
from __future__ import annotations

import asyncio
from contextlib import asynccontextmanager
from unittest.mock import AsyncMock, MagicMock

import pytest

from ai_orchestrator.reasoning.legacy_analytics import runner, watchdog


ENT = "11111111-1111-1111-1111-111111111111"
ARUN = "22222222-2222-2222-2222-222222222222"
RUN = "33333333-3333-3333-3333-333333333333"


def _fake_acquire(conn):
    @asynccontextmanager
    async def _cm(_enterprise_id):
        yield conn
    return _cm


@pytest.mark.asyncio
async def test_cancelled_run_released_to_terminal_state(monkeypatch):
    conn = AsyncMock()
    monkeypatch.setattr(runner, "acquire_for_tenant", _fake_acquire(conn))
    monkeypatch.setattr(runner, "get_pool", MagicMock())

    async def _cancelled(*a, **k):
        raise asyncio.CancelledError()

    monkeypatch.setattr(runner, "_load_silver", _cancelled)
    fail_run = AsyncMock()
    monkeypatch.setattr(runner, "_fail_run", fail_run)

    with pytest.raises(asyncio.CancelledError):
        await runner.run_analysis_for_run(
            analysis_run_id=ARUN, run_id=RUN, enterprise_id=ENT,
            templates=["summary_stats"], config={},
        )

    fail_run.assert_awaited_once()


@pytest.mark.asyncio
async def test_watchdog_sweep_marks_stale_runs_error(monkeypatch):
    conn = AsyncMock()
    conn.execute = AsyncMock(return_value="UPDATE 2")

    @asynccontextmanager
    async def _cross_tenant():
        yield conn

    monkeypatch.setattr(watchdog, "acquire_cross_tenant", _cross_tenant)

    n = await watchdog.sweep_stale_analysis_runs()

    assert n == 2
    sql = conn.execute.await_args.args[0]
    assert "analysis_runs" in sql
    assert "'error'" in sql
    assert "running" in sql and "queued" in sql
