"""GĐ1b — scorer thuần Python, không DB, không LLM (spec 2026-08-11).

5 trục sức khoẻ DN + xếp giai đoạn. Nguyên tắc |OR| per-trục: thiếu
dữ liệu → insufficient + how_to_fill, KHÔNG chấm 0. Ngưỡng qua env
KAORI_MATURITY_* đọc lúc gọi (monkeypatch được).
"""
import pytest

from ai_orchestrator.reasoning.maturity import scorer


def test_revenue_needs_at_least_four_points():
    out = scorer.score_revenue([("2026-01", 100.0), ("2026-02", 110.0)])
    assert out["insufficient"] is True and out["score"] is None
    assert out["how_to_fill"]


def test_revenue_growth_scores_above_50():
    monthly = [("m1", 100), ("m2", 100), ("m3", 100),
               ("m4", 130), ("m5", 130), ("m6", 130)]
    out = scorer.score_revenue(monthly)
    assert out["insufficient"] is False
    assert out["score"] > 50
    assert out["evidence"]["growth_pct"] > 0


def test_customer_high_churn_drags_score():
    bad  = scorer.score_customer(high=50, medium=25, low=25)
    good = scorer.score_customer(high=2,  medium=8,  low=90)
    assert bad["score"] < good["score"]
    assert scorer.score_customer(0, 0, 0)["insufficient"] is True


def test_data_quality_is_mean_of_recent():
    out = scorer.score_data_quality([0.8, 0.9])
    assert out["score"] == pytest.approx(85.0)
    assert scorer.score_data_quality([])["insufficient"] is True


def test_knowledge_combines_docs_and_coverage():
    out = scorer.score_knowledge(doc_count=10, coverage=0.5)
    assert 0 < out["score"] <= 100
    assert scorer.score_knowledge(0, None)["insufficient"] is True


def test_operations_all_zero_is_insufficient():
    zero = {"workflows_active": 0, "analysis_runs_30d": 0,
            "documents": 0, "chat_calls_30d": 0}
    assert scorer.score_operations(zero)["insufficient"] is True
    some = dict(zero, analysis_runs_30d=8)
    assert scorer.score_operations(some)["score"] > 0


def test_stage_thresholds_env(monkeypatch):
    axes = [{"axis": "a", "score": 80.0, "insufficient": False},
            {"axis": "b", "score": 90.0, "insufficient": False}]
    assert scorer.stage_for(axes) == "toi_uu"
    monkeypatch.setenv("KAORI_MATURITY_STAGE_T3", "95")
    assert scorer.stage_for(axes) == "tang_truong"


def test_stage_none_when_under_two_sufficient_axes():
    axes = [{"axis": "a", "score": 80.0, "insufficient": False},
            {"axis": "b", "score": None, "insufficient": True}]
    assert scorer.stage_for(axes) is None
