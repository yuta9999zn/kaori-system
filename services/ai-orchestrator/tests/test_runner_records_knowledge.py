"""GĐ1d — runner phải NỘP kết quả vào kho tri thức sau khi run xong.

Không có bước này thì module from_analysis chỉ nằm im: KB không bao giờ
có số liệu, chat không có gì để trích dẫn. Ghi KB là enrichment —
hỏng thì log, KHÔNG được lật ngược trạng thái run đã 'done' (tenet 13,
bài học GĐ0 với Kafka emit).
"""
from __future__ import annotations

from contextlib import asynccontextmanager
from unittest.mock import AsyncMock, MagicMock

import pandas as pd
import pytest

from ai_orchestrator.reasoning.legacy_analytics import runner

ENT = "11111111-1111-1111-1111-111111111111"
ARUN = "22222222-2222-2222-2222-222222222222"
RUN = "33333333-3333-3333-3333-333333333333"


def _fake_acquire(conn):
    @asynccontextmanager
    async def _cm(_enterprise_id):
        yield conn
    return _cm


def _prepare(monkeypatch, conn, *, template_result=None, raises=None):
    monkeypatch.setattr(runner, "acquire_for_tenant", _fake_acquire(conn))
    monkeypatch.setattr(runner, "get_pool", MagicMock())
    monkeypatch.setattr(runner, "_load_silver",
                        AsyncMock(return_value=pd.DataFrame({"a": [1, 2, 3]})))
    monkeypatch.setattr(runner, "_generate_overview",
                        AsyncMock(return_value={"narrative": "ok"}))
    monkeypatch.setattr(runner, "emit", AsyncMock())
    monkeypatch.setattr(runner, "log_decision", AsyncMock())
    monkeypatch.setattr(
        runner, "_execute_template",
        AsyncMock(return_value=template_result or {"blocks": [
            {"id": "churn_summary", "data": {"total_customers": 100,
                                             "high_risk": 20,
                                             "trustworthy": True}}]}))
    recorder = AsyncMock(side_effect=raises, return_value=1)
    monkeypatch.setattr(runner.from_analysis, "record_analysis_findings", recorder)
    return recorder


@pytest.mark.asyncio
async def test_done_run_feeds_knowledge_base(monkeypatch):
    conn = AsyncMock()
    recorder = _prepare(monkeypatch, conn)

    await runner.run_analysis_for_run(
        analysis_run_id=ARUN, run_id=RUN, enterprise_id=ENT,
        templates=["churn"], config={})

    recorder.assert_awaited_once()
    kwargs = recorder.await_args.kwargs
    assert kwargs["enterprise_id"] == ENT
    assert kwargs["analysis_run_id"] == ARUN
    assert "churn" in kwargs["results"]
    assert kwargs["results"]["churn"][0]["id"] == "churn_summary"


@pytest.mark.asyncio
async def test_knowledge_write_failure_does_not_break_run(monkeypatch):
    conn = AsyncMock()
    _prepare(monkeypatch, conn, raises=RuntimeError("kb sập"))

    # Không được ném ra ngoài — run vẫn kết thúc bình thường.
    await runner.run_analysis_for_run(
        analysis_run_id=ARUN, run_id=RUN, enterprise_id=ENT,
        templates=["churn"], config={})

    sql_calls = " | ".join(str(c.args) for c in conn.execute.await_args_list)
    assert "done" in sql_calls


@pytest.mark.asyncio
async def test_failed_run_does_not_write_knowledge(monkeypatch):
    """Run lỗi toàn bộ → không có số liệu đáng tin để nạp vào KB."""
    conn = AsyncMock()
    recorder = _prepare(monkeypatch, conn)
    monkeypatch.setattr(runner, "_execute_template",
                        AsyncMock(side_effect=RuntimeError("template nổ")))

    await runner.run_analysis_for_run(
        analysis_run_id=ARUN, run_id=RUN, enterprise_id=ENT,
        templates=["churn"], config={})

    recorder.assert_not_awaited()
