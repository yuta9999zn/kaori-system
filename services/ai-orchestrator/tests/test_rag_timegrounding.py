"""
Time-grounding — a Q1 question must not be silently "explained" by a
Q3 document.

When the query names an EXPLICIT period (quý/tháng/năm + year), any
citation whose snippet carries dates entirely outside that period gets
`time_mismatch=True`, and the answer gains a visible warning note.
Deterministic post-check at the endpoint — engine-agnostic, no LLM.
"""
from __future__ import annotations

from datetime import date

import pytest
from fastapi import FastAPI
from fastapi.testclient import TestClient

from ai_orchestrator.reasoning.rag.timegrounding import (
    annotate_time_mismatch,
    extract_dates,
    parse_period,
)


# ─── parse_period ───────────────────────────────────────────────────


class TestParsePeriod:

    def test_quarter_nam_format(self):
        p = parse_period("vì sao doanh thu quý 1 năm 2026 tăng?")
        assert p is not None
        assert p.start == date(2026, 1, 1)
        assert p.end == date(2026, 3, 31)

    def test_q_notation_with_year(self):
        p = parse_period("Q3 2025 revenue summary")
        assert p is not None
        assert p.start == date(2025, 7, 1)
        assert p.end == date(2025, 9, 30)

    def test_quarter_slash_year(self):
        p = parse_period("báo cáo quý 2/2026")
        assert p is not None
        assert p.start == date(2026, 4, 1)
        assert p.end == date(2026, 6, 30)

    def test_month_slash_year(self):
        p = parse_period("doanh thu tháng 7/2026 ra sao?")
        assert p is not None
        assert p.start == date(2026, 7, 1)
        assert p.end == date(2026, 7, 31)

    def test_year_only(self):
        p = parse_period("tổng doanh thu năm 2025")
        assert p is not None
        assert p.start == date(2025, 1, 1)
        assert p.end == date(2025, 12, 31)

    def test_no_period_returns_none(self):
        assert parse_period("khách nào sắp rời bỏ?") is None

    def test_relative_period_returns_none(self):
        # relative refs are resolved upstream (clarify) — v1 stays explicit-only
        assert parse_period("doanh thu quý này thế nào?") is None


# ─── extract_dates ──────────────────────────────────────────────────


class TestExtractDates:

    def test_vietnamese_dd_mm_yyyy(self):
        assert extract_dates("Ngày: 05/07/2026 — giao tại kho") == [date(2026, 7, 5)]

    def test_iso_format(self):
        assert extract_dates("created 2026-03-15 ok") == [date(2026, 3, 15)]

    def test_multiple_dates(self):
        ds = extract_dates("từ 01/01/2026 đến 31/03/2026")
        assert date(2026, 1, 1) in ds and date(2026, 3, 31) in ds

    def test_invalid_dates_skipped(self):
        assert extract_dates("mã 99/99/2026 không phải ngày") == []

    def test_no_dates(self):
        assert extract_dates("không có mốc thời gian nào") == []


# ─── annotate_time_mismatch ─────────────────────────────────────────


class _Snip:
    def __init__(self, snippet):
        self.snippet = snippet


class TestAnnotate:

    def test_citation_outside_period_flagged(self):
        period = parse_period("quý 1 năm 2026")
        flags = annotate_time_mismatch(period, [_Snip("Ngày: 05/07/2026")])
        assert flags == [True]

    def test_citation_inside_period_not_flagged(self):
        period = parse_period("quý 1 năm 2026")
        flags = annotate_time_mismatch(period, [_Snip("Ngày: 15/02/2026")])
        assert flags == [False]

    def test_citation_without_dates_not_flagged(self):
        """No evidence of a date → benefit of the doubt, no flag."""
        period = parse_period("quý 1 năm 2026")
        flags = annotate_time_mismatch(period, [_Snip("QĐ-01 ngưỡng phê duyệt")])
        assert flags == [False]

    def test_mixed_dates_straddling_period_not_flagged(self):
        """At least one date inside the period → citation is relevant."""
        period = parse_period("quý 1 năm 2026")
        flags = annotate_time_mismatch(
            period, [_Snip("từ 01/03/2026 đến 05/07/2026")])
        assert flags == [False]


# ─── endpoint integration ───────────────────────────────────────────

ENTERPRISE = "11111111-1111-1111-1111-111111111111"
HEADERS = {"X-Enterprise-Id": ENTERPRISE}


@pytest.fixture
def client_with_q3_citation():
    """Router rigged so pgvector returns a citation dated 05/07/2026
    (Q3) — the classic wrong-quarter evidence."""
    import ai_orchestrator.routers.rag as rag_module
    from ai_orchestrator.reasoning.rag.engines.base import (
        RAGAnswer, RAGCitation, RAGEngine, RAGQuery,
    )
    from ai_orchestrator.reasoning.rag.router import RAGRouter

    class Q3Engine(RAGEngine):
        engine_name = "pgvector"

        async def answer(self, query: RAGQuery) -> RAGAnswer:
            return RAGAnswer(
                engine_name="pgvector",
                answer="Doanh thu tăng nhờ đơn chào bán lớn.",
                citations=(
                    RAGCitation(
                        engine_name="pgvector",
                        source_id="doc-q3",
                        snippet="ĐƠN CHÀO BÁN — Ngày: 05/07/2026",
                        similarity=0.38,
                    ),
                ),
            )

    rag_module._ROUTER_SINGLETON = RAGRouter(pgvector=Q3Engine())
    test_app = FastAPI()
    test_app.include_router(rag_module.router)
    with TestClient(test_app, raise_server_exceptions=True) as c:
        yield c
    rag_module._ROUTER_SINGLETON = None


def test_q3_citation_on_q1_question_flagged_and_noted(client_with_q3_citation):
    resp = client_with_q3_citation.post(
        "/rag/answer",
        headers=HEADERS,
        json={"query_text": "vì sao doanh thu quý 1 năm 2026 tăng?"},
    )
    assert resp.status_code == 200, resp.text
    body = resp.json()
    assert body["citations"][0]["time_mismatch"] is True
    assert "ngoài kỳ" in body["answer"]


def test_no_explicit_period_no_flag(client_with_q3_citation):
    resp = client_with_q3_citation.post(
        "/rag/answer",
        headers=HEADERS,
        json={"query_text": "vì sao doanh thu tăng?"},
    )
    assert resp.status_code == 200, resp.text
    body = resp.json()
    assert body["citations"][0].get("time_mismatch") in (None, False)
    assert "ngoài kỳ" not in body["answer"]
