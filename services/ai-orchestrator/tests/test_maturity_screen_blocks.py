"""GĐ1f — các khối mới của màn Sức khoẻ DN theo thiết kế 11/08.

Thiết kế: điểm tổng + delta kỳ trước · 5 thẻ trục có delta + sparkline ·
biểu đồ doanh thu + dự báo · phân nhóm khách hàng · điểm mạnh/rủi ro ·
khuyến nghị có mức tác động · cảnh báo · so sánh ngành.

Nguyên tắc giữ nguyên: Python tính số, thiếu dữ liệu thì NÓI THẬT chứ
không bịa (K-3, |OR|).
"""
from __future__ import annotations

import pytest

from ai_orchestrator.reasoning.maturity import scorer, screen


AXES_OK = [
    {"axis": "revenue", "score": 91.0, "insufficient": False, "evidence": {}},
    {"axis": "customer", "score": 45.0, "insufficient": False, "evidence": {}},
    {"axis": "data_quality", "score": 89.0, "insufficient": False, "evidence": {}},
    {"axis": "knowledge", "score": 20.0, "insufficient": False, "evidence": {}},
    {"axis": "operations", "score": 31.0, "insufficient": False, "evidence": {}},
]


# ─── Điểm tổng + nhãn ────────────────────────────────────────────


def test_overall_score_is_mean_of_sufficient_axes():
    assert scorer.overall_score(AXES_OK) == pytest.approx(55.2)


def test_overall_none_when_under_two_axes():
    axes = [{"axis": "a", "score": 80.0, "insufficient": False},
            {"axis": "b", "score": None, "insufficient": True}]
    assert scorer.overall_score(axes) is None


def test_health_label_matches_stage_thresholds():
    assert scorer.health_label(88) == "Tốt"
    assert scorer.health_label(60) == "Khá"
    assert scorer.health_label(35) == "Trung bình"
    assert scorer.health_label(10) == "Yếu"
    assert scorer.health_label(None) is None


# ─── Delta + sparkline từ lịch sử ────────────────────────────────


def _history():
    """Mới nhất trước — đúng thứ tự API history trả về."""
    return [
        {"overall_score": 86.0, "scores": AXES_OK},
        {"overall_score": 80.0, "scores": [
            dict(a, score=(a["score"] - 12 if a["axis"] == "revenue" else a["score"]))
            for a in AXES_OK]},
        {"overall_score": 74.0, "scores": AXES_OK},
    ]


def test_overall_delta_compares_with_previous_cycle():
    out = screen.build_deltas(_history())
    assert out["overall_delta"] == pytest.approx(6.0)


def test_axis_delta_and_sparkline_per_axis():
    out = screen.build_deltas(_history())
    rev = out["axes"]["revenue"]
    assert rev["delta"] == pytest.approx(12.0)
    # sparkline theo thứ tự thời gian TĂNG dần (cũ → mới) để vẽ trái→phải
    assert rev["sparkline"][-1] == 91.0
    assert len(rev["sparkline"]) == 3


def test_first_ever_cycle_has_no_delta_not_zero():
    """Kỳ đầu tiên chưa có gì để so — phải là None, không phải 0
    (0 nghĩa là 'không đổi', sai sự thật)."""
    out = screen.build_deltas([{"overall_score": 70.0, "scores": AXES_OK}])
    assert out["overall_delta"] is None
    assert out["axes"]["revenue"]["delta"] is None


# ─── Điểm mạnh / rủi ro ưu tiên ──────────────────────────────────


def test_strength_and_risk_pick_extremes():
    out = screen.build_highlights(AXES_OK)
    assert out["strength"]["axis"] == "revenue"
    assert out["risk"]["axis"] == "knowledge"


def test_highlights_ignore_insufficient_axes():
    axes = [dict(a) for a in AXES_OK]
    axes[3] = {"axis": "knowledge", "score": None, "insufficient": True,
               "evidence": {}}
    out = screen.build_highlights(axes)
    assert out["risk"]["axis"] == "operations"   # trục thấp nhất CÓ dữ liệu


# ─── Cảnh báo (từ số thật, không bịa) ────────────────────────────


def test_alert_when_axis_drops_versus_previous_cycle():
    history = [
        {"overall_score": 70.0, "scores": [
            {"axis": "customer", "score": 40.0, "insufficient": False}]},
        {"overall_score": 78.0, "scores": [
            {"axis": "customer", "score": 55.0, "insufficient": False}]},
    ]
    alerts = screen.build_alerts(history, quality_issues=[])
    assert any(a["severity"] == "high" and "khách" in a["message"].lower()
               for a in alerts)


def test_quality_issues_become_alerts_with_severity():
    alerts = screen.build_alerts([], quality_issues=[
        {"code": "COMPLETENESS_NULLS", "severity": "high",
         "message": "Cột bắt buộc 'phone' có 120 dòng null (12,0%)."},
    ])
    assert alerts and alerts[0]["severity"] == "high"
    assert "phone" in alerts[0]["message"]


def test_no_fabricated_alerts_when_everything_is_fine():
    history = [{"overall_score": 80.0, "scores": AXES_OK},
               {"overall_score": 78.0, "scores": AXES_OK}]
    assert screen.build_alerts(history, quality_issues=[]) == []


# ─── Khuyến nghị có mức tác động ─────────────────────────────────


def test_suggestions_carry_impact_level():
    from ai_orchestrator.reasoning.maturity import narrative
    axes = [dict(a) for a in AXES_OK]
    sugg = narrative.build_suggestions(axes)
    assert sugg and all("impact" in s for s in sugg)
    # Trục yếu nhất (knowledge 20) phải là tác động cao.
    assert sugg[0]["axis"] == "knowledge" and sugg[0]["impact"] == "high"
