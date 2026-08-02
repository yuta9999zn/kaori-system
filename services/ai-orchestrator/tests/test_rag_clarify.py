"""
RAG clarify pre-check — "nhiều hướng thì hỏi lại, đừng đoán".

An under-specified time reference ("Q1", "quý 1", "tháng 3" with no
year and no relative anchor) must NOT be answered by guessing: the
endpoint returns needs_clarification with a concrete question + options
BEFORE any engine/LLM cost is paid.

Deterministic heuristics only (tenet: dumb baseline first) — no LLM in
the detector.
"""
from __future__ import annotations

from datetime import date

import pytest
from fastapi import FastAPI
from fastapi.testclient import TestClient

from ai_orchestrator.reasoning.rag.clarify import detect_time_ambiguity

TODAY = date(2026, 8, 2)


# ─── detector unit tests ────────────────────────────────────────────


class TestQuarterWithoutYear:

    def test_q1_notation_without_year_is_ambiguous(self):
        r = detect_time_ambiguity("Vì sao doanh thu Q1 tăng?", today=TODAY)
        assert r is not None
        assert "year" in r.missing
        assert any("2026" in o for o in r.options)
        assert any("2025" in o for o in r.options)
        assert "Q1" in r.question or "quý 1" in r.question.lower()

    def test_quy_vietnamese_without_year_is_ambiguous(self):
        r = detect_time_ambiguity("doanh thu quý 3 thế nào?", today=TODAY)
        assert r is not None
        assert "year" in r.missing

    def test_quarter_with_year_passes(self):
        assert detect_time_ambiguity(
            "Vì sao doanh thu Q1 2026 tăng?", today=TODAY) is None

    def test_quy_nam_format_passes(self):
        assert detect_time_ambiguity(
            "doanh thu quý 1 năm 2025 ra sao?", today=TODAY) is None

    def test_quy_slash_year_passes(self):
        assert detect_time_ambiguity(
            "báo cáo quý 2/2026 có gì nổi bật?", today=TODAY) is None


class TestRelativeAnchorsPass:
    """Self-anchored references resolve against today — no need to ask."""

    @pytest.mark.parametrize("q", [
        "doanh thu quý này ra sao?",
        "so với quý trước thế nào?",
        "doanh thu quý vừa rồi?",
        "tháng trước bán được bao nhiêu?",
        "doanh thu năm nay tăng không?",
    ])
    def test_relative_reference_not_ambiguous(self, q):
        assert detect_time_ambiguity(q, today=TODAY) is None


class TestMonthWithoutYear:

    def test_month_without_year_is_ambiguous(self):
        r = detect_time_ambiguity("doanh thu tháng 3 giảm vì sao?", today=TODAY)
        assert r is not None
        assert "year" in r.missing

    def test_month_slash_year_passes(self):
        assert detect_time_ambiguity(
            "doanh thu tháng 3/2026 giảm vì sao?", today=TODAY) is None


class TestNoTimeMention:

    def test_question_without_period_passes(self):
        assert detect_time_ambiguity(
            "khách hàng nào có nguy cơ rời bỏ?", today=TODAY) is None

    def test_period_word_alone_without_number_passes(self):
        # "quý" as part of e.g. "quý khách" must not trigger
        assert detect_time_ambiguity(
            "gửi email cảm ơn quý khách hàng", today=TODAY) is None


# ─── endpoint integration ───────────────────────────────────────────

ENTERPRISE = "11111111-1111-1111-1111-111111111111"
HEADERS = {"X-Enterprise-Id": ENTERPRISE}


@pytest.fixture
def client():
    import ai_orchestrator.routers.rag as rag_module
    rag_module._ROUTER_SINGLETON = None  # type: ignore[attr-defined]
    test_app = FastAPI()
    test_app.include_router(rag_module.router)
    with TestClient(test_app, raise_server_exceptions=True) as c:
        yield c


def test_ambiguous_period_returns_clarification_not_answer(client):
    resp = client.post(
        "/rag/answer",
        headers=HEADERS,
        json={"query_text": "Vì sao doanh thu Q1 tăng?"},
    )
    assert resp.status_code == 200, resp.text
    body = resp.json()
    assert body["needs_clarification"] is True
    assert body["engine_name"] == "clarify"
    assert body["clarification"]["missing"] == ["year"]
    assert len(body["clarification"]["options"]) >= 2
    # the visible answer IS the clarifying question
    assert body["answer"] == body["clarification"]["question"]
    assert body["citations"] == []


def test_specific_period_skips_clarification(client):
    resp = client.post(
        "/rag/answer",
        headers=HEADERS,
        json={"query_text": "tóm tắt doanh thu quý 1 năm 2026"},
    )
    assert resp.status_code == 200, resp.text
    body = resp.json()
    assert body["needs_clarification"] is False
    assert body["engine_name"] != "clarify"


def test_skip_clarify_flag_bypasses_precheck(client):
    resp = client.post(
        "/rag/answer",
        headers=HEADERS,
        json={"query_text": "Vì sao doanh thu Q1 tăng?", "skip_clarify": True},
    )
    assert resp.status_code == 200, resp.text
    body = resp.json()
    assert body["needs_clarification"] is False
    assert body["engine_name"] != "clarify"
