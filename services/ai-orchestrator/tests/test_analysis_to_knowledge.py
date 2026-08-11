"""GĐ1d — kết quả phân tích SỐ chảy vào kho tri thức để chat trích dẫn.

Tiêu chuẩn PHASE_JOURNAL: sau mỗi analysis run 'done', số liệu chốt
(xu hướng doanh thu, số khách nguy cơ, bất thường) ghi vào KB có nguồn
+ ngày; chat trả lời CÓ dẫn nguồn tới lần phân tích; re-run KHÔNG nhân
bản KB.

Python đọc số từ blocks — LLM không tham gia ở tầng này (bài học
dossier: LLM trích nguyên văn, Python đọc số).
"""
from __future__ import annotations

from unittest.mock import AsyncMock
from uuid import UUID, uuid4

import pytest

from ai_orchestrator.reasoning.knowledge import from_analysis

ENT = "11111111-1111-1111-1111-111111111111"
ARUN = "22222222-2222-2222-2222-222222222222"
RUN = "33333333-3333-3333-3333-333333333333"


def _time_series_blocks():
    return [{"id": "trend_line", "data": [
        {"date": "2026-04-30", "value": 1000.0, "delta_pct": None},
        {"date": "2026-05-31", "value": 1200.0, "delta_pct": 0.2},
        {"date": "2026-06-30", "value": 900.0, "delta_pct": -0.25},
    ]}]


def _churn_blocks(trustworthy=True):
    return [
        {"id": "risk_distribution", "data": [
            {"risk_level": "Cao", "count": 219},
            {"risk_level": "Trung bình", "count": 223},
            {"risk_level": "Thấp", "count": 351}]},
        {"id": "churn_summary", "data": {
            "total_customers": 793, "high_risk": 219,
            "method": "Chấm điểm RFM",
            "trustworthy": trustworthy,
            "trust_note": "Kiểm chứng trên 790 khách..."}},
    ]


# ─── Trích số (thuần Python) ─────────────────────────────────────


def test_extracts_revenue_trend_with_direction_and_pct():
    facts = from_analysis.extract_facts("time_series", _time_series_blocks())
    assert facts, "không rút được sự thật nào từ chuỗi thời gian"
    text = " ".join(f["content"] for f in facts)
    assert "25" in text and ("giảm" in text.lower())
    assert "2026-06-30" in text


def test_extracts_churn_counts():
    facts = from_analysis.extract_facts("churn", _churn_blocks())
    text = " ".join(f["content"] for f in facts)
    assert "219" in text and "793" in text


def test_untrustworthy_churn_fact_carries_caveat():
    """Không được ghi vào KB một con số dự báo mà chính hệ thống biết là
    không đáng tin, mà không kèm cảnh báo (|OR|, K-3)."""
    facts = from_analysis.extract_facts("churn", _churn_blocks(trustworthy=False))
    text = " ".join(f["content"] for f in facts)
    assert "tham khảo" in text.lower() or "chưa đủ tin" in text.lower()


def test_unknown_template_yields_no_facts():
    assert from_analysis.extract_facts("bank_classify", [{"id": "x", "data": []}]) == []


# ─── Ghi vào KB ──────────────────────────────────────────────────


def test_document_id_is_stable_per_tenant_and_template():
    """Re-run không nhân bản KB: cùng tenant + template → cùng id."""
    a = from_analysis.document_id_for(ENT, "churn")
    b = from_analysis.document_id_for(ENT, "churn")
    c = from_analysis.document_id_for(ENT, "time_series")
    assert a == b and a != c
    assert isinstance(a, UUID)


@pytest.mark.asyncio
async def test_record_writes_tier4_doc_with_citation(monkeypatch):
    puts = []

    class _Store:
        async def put(self, doc, *, embedding=None, model_name=None,
                      scope_tenant_id=None):
            puts.append((doc, embedding))
            return doc.document_id

    monkeypatch.setattr(from_analysis, "KnowledgeStore", lambda **kw: _Store())
    monkeypatch.setattr(from_analysis, "embed_text",
                        AsyncMock(return_value=[0.1] * 8))

    n = await from_analysis.record_analysis_findings(
        enterprise_id=ENT, analysis_run_id=ARUN, run_id=RUN,
        results={"churn": _churn_blocks()},
        completed_at="2026-08-11",
    )

    assert n == len(puts) >= 1
    doc, emb = puts[0]
    assert doc.tier == 4, "kết quả của riêng doanh nghiệp phải là tier 4"
    assert doc.tenant_id == UUID(ENT)
    assert ARUN in (doc.source_url or ""), "thiếu dẫn nguồn tới lần phân tích"
    assert "2026-08-11" in (doc.source or "")
    assert emb == [0.1] * 8


@pytest.mark.asyncio
async def test_record_survives_embedding_outage(monkeypatch):
    """Gateway embed chết không được chặn việc lưu tri thức (tenet 13)."""
    puts = []

    class _Store:
        async def put(self, doc, *, embedding=None, model_name=None,
                      scope_tenant_id=None):
            puts.append((doc, embedding))
            return doc.document_id

    monkeypatch.setattr(from_analysis, "KnowledgeStore", lambda **kw: _Store())
    monkeypatch.setattr(from_analysis, "embed_text",
                        AsyncMock(side_effect=RuntimeError("gateway down")))

    n = await from_analysis.record_analysis_findings(
        enterprise_id=ENT, analysis_run_id=ARUN, run_id=RUN,
        results={"time_series": _time_series_blocks()},
        completed_at="2026-08-11",
    )
    assert n >= 1
    assert puts[0][1] is None  # ghi không kèm vector, embed sau


@pytest.mark.asyncio
async def test_no_facts_writes_nothing(monkeypatch):
    monkeypatch.setattr(from_analysis, "KnowledgeStore",
                        lambda **kw: pytest.fail("không được ghi khi không có số"))
    n = await from_analysis.record_analysis_findings(
        enterprise_id=ENT, analysis_run_id=ARUN, run_id=RUN,
        results={"bank_classify": [{"id": "x", "data": []}]},
        completed_at="2026-08-11",
    )
    assert n == 0
