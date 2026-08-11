"""GĐ1b — evidence đọc từ các bảng ĐÃ CÓ; nguồn hỏng không sập bundle
(tenet 13: per-item failure ≠ abort run)."""
import json
from unittest.mock import AsyncMock

import pytest

from ai_orchestrator.reasoning.maturity import evidence

ENT = "11111111-1111-1111-1111-111111111111"


def _payload_time_series() -> str:
    return json.dumps({"blocks": [{"id": "trend_line", "data": [
        {"date": "2026-01-31", "value": 100.0},
        {"date": "2026-02-28", "value": 120.0}]}]})


def _payload_churn() -> str:
    return json.dumps({"blocks": [{"id": "risk_distribution", "data": [
        {"risk_level": "Cao", "count": 3},
        {"risk_level": "Trung bình", "count": 2},
        {"risk_level": "Thấp", "count": 7}]}]})


@pytest.mark.asyncio
async def test_bundle_reads_all_sources():
    conn = AsyncMock()
    conn.fetchrow = AsyncMock(side_effect=[
        {"results_payload": _payload_time_series()},   # time_series mới nhất
        {"results_payload": _payload_churn()},          # churn mới nhất
        {"coverage": 0.4},                              # kb_coverage overview
    ])
    conn.fetch = AsyncMock(return_value=[
        {"quality_score": 0.8}, {"quality_score": 0.6}])
    conn.fetchval = AsyncMock(side_effect=[5, 2, 9, 12, 4])
    out = await evidence.build_evidence(conn, ENT)
    assert out["revenue_monthly"] == [("2026-01-31", 100.0), ("2026-02-28", 120.0)]
    assert out["churn_counts"] == {"high": 3, "medium": 2, "low": 7}
    assert out["quality_scores"] == [0.8, 0.6]
    assert out["kb_docs"] == 5
    assert out["kb_coverage"] == 0.4
    assert out["ops"] == {"workflows_active": 2, "analysis_runs_30d": 9,
                          "documents": 12, "chat_calls_30d": 4}


@pytest.mark.asyncio
async def test_broken_source_degrades_not_raises():
    conn = AsyncMock()
    conn.fetchrow = AsyncMock(side_effect=RuntimeError("bảng chưa có"))
    conn.fetch = AsyncMock(side_effect=RuntimeError("x"))
    conn.fetchval = AsyncMock(side_effect=RuntimeError("x"))
    out = await evidence.build_evidence(conn, ENT)
    assert out["revenue_monthly"] == []
    assert out["churn_counts"] == {"high": 0, "medium": 0, "low": 0}
    assert out["quality_scores"] == []
    assert out["kb_docs"] == 0 and out["kb_coverage"] is None
    assert all(v == 0 for v in out["ops"].values())
