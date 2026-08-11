"""GĐ1b — service orchestrate: evidence → 5 trục → stage → narrative →
persist. Crash phải release row về 'error' (bài học run mồ côi GĐ0)."""
import json
from contextlib import asynccontextmanager
from unittest.mock import AsyncMock

import pytest

from ai_orchestrator.reasoning.maturity import service


def _acquire(conn):
    @asynccontextmanager
    async def _cm(_enterprise_id):
        yield conn
    return _cm


def _evidence_ok():
    return {
        "revenue_monthly": [(f"m{i}", 100.0 + i) for i in range(6)],
        "churn_counts": {"high": 1, "medium": 1, "low": 8},
        "quality_scores": [0.8],
        "kb_docs": 3, "kb_coverage": 0.2,
        "ops": {"workflows_active": 1, "analysis_runs_30d": 2,
                "documents": 3, "chat_calls_30d": 4},
    }


@pytest.mark.asyncio
async def test_happy_path_persists_done_with_five_axes(monkeypatch):
    conn = AsyncMock()
    monkeypatch.setattr(service, "acquire_for_tenant", _acquire(conn))
    monkeypatch.setattr(service.evidence, "build_evidence",
                        AsyncMock(return_value=_evidence_ok()))
    monkeypatch.setattr(service.narrative, "write_narrative",
                        AsyncMock(return_value="Nhận định OK."))

    await service.run_assessment("a-1", "e-1")

    args = conn.execute.await_args.args
    assert "UPDATE maturity_assessments" in args[0]
    assert "done" in args  # status param
    scores = json.loads(args[args.index("done") + 1]) if False else None
    # scores là param $2 theo thứ tự SQL — parse từ kwargs-free args:
    payloads = [a for a in args if isinstance(a, str) and a.startswith("[")]
    scores = json.loads(payloads[0])
    assert {s["axis"] for s in scores} == {
        "revenue", "customer", "data_quality", "knowledge", "operations"}
    assert any(not s["insufficient"] for s in scores)


@pytest.mark.asyncio
async def test_crash_persists_error_not_stuck_running(monkeypatch):
    conn = AsyncMock()
    monkeypatch.setattr(service, "acquire_for_tenant", _acquire(conn))
    monkeypatch.setattr(service.evidence, "build_evidence",
                        AsyncMock(side_effect=RuntimeError("nổ có chủ đích")))

    await service.run_assessment("a-1", "e-1")  # không raise ra ngoài

    joined = " | ".join(str(c.args) for c in conn.execute.await_args_list)
    assert "error" in joined and "nổ có chủ đích" in joined


@pytest.mark.asyncio
async def test_narrative_failure_still_done(monkeypatch):
    conn = AsyncMock()
    monkeypatch.setattr(service, "acquire_for_tenant", _acquire(conn))
    monkeypatch.setattr(service.evidence, "build_evidence",
                        AsyncMock(return_value=_evidence_ok()))
    monkeypatch.setattr(service.narrative, "write_narrative",
                        AsyncMock(return_value=None))  # LLM degrade

    await service.run_assessment("a-1", "e-1")

    args = conn.execute.await_args.args
    assert "done" in args
