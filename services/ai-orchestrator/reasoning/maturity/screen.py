"""Các khối phụ trợ của màn Sức khoẻ DN (GĐ1f — theo thiết kế 11/08).

Thuần Python, không DB không LLM: nhận lịch sử đánh giá + issue chất
lượng, trả về delta/sparkline, điểm mạnh–rủi ro, cảnh báo. Thiếu dữ
liệu thì trả None/[] chứ không dựng số (K-3).
"""
from __future__ import annotations

import os
from typing import Any, Optional

_AXIS_LABELS = {
    "revenue": "Doanh thu & tăng trưởng",
    "customer": "Sức khoẻ khách hàng",
    "data_quality": "Chất lượng dữ liệu",
    "knowledge": "Tri thức tích luỹ",
    "operations": "Mức độ vận hành số",
}


def _envf(name: str, default: float) -> float:
    try:
        return float(os.getenv(name, "") or default)
    except ValueError:
        return default


def _axis_map(scores: Any) -> dict[str, dict]:
    if not isinstance(scores, list):
        return {}
    return {a["axis"]: a for a in scores if isinstance(a, dict) and a.get("axis")}


def build_deltas(history: list[dict]) -> dict:
    """``history`` mới-nhất-trước (đúng thứ tự API history trả về).

    Trả về ``{"overall_delta", "axes": {axis: {delta, sparkline}}}``.
    Kỳ đầu tiên → delta None (KHÔNG phải 0: 0 nghĩa là "không đổi")."""
    if not history:
        return {"overall_delta": None, "axes": {}}

    latest = history[0]
    prev = history[1] if len(history) > 1 else None

    overall_delta = None
    if prev is not None:
        a, b = latest.get("overall_score"), prev.get("overall_score")
        if a is not None and b is not None:
            overall_delta = round(float(a) - float(b), 1)

    latest_axes = _axis_map(latest.get("scores"))
    prev_axes = _axis_map(prev.get("scores")) if prev else {}

    axes: dict[str, dict] = {}
    for name, cur in latest_axes.items():
        delta = None
        if prev_axes.get(name):
            c, p = cur.get("score"), prev_axes[name].get("score")
            if c is not None and p is not None:
                delta = round(float(c) - float(p), 1)
        # Sparkline theo thời gian TĂNG dần (cũ → mới) để vẽ trái sang phải.
        spark: list[float] = []
        for entry in reversed(history):
            v = _axis_map(entry.get("scores")).get(name, {}).get("score")
            if v is not None:
                spark.append(float(v))
        axes[name] = {"delta": delta, "sparkline": spark}
    return {"overall_delta": overall_delta, "axes": axes}


def build_highlights(axes: list[dict]) -> dict:
    """Điểm mạnh lớn nhất + rủi ro cần ưu tiên — chỉ xét trục CÓ dữ liệu."""
    scored = [a for a in axes
              if not a.get("insufficient") and a.get("score") is not None]
    if not scored:
        return {"strength": None, "risk": None}
    best = max(scored, key=lambda a: a["score"])
    worst = min(scored, key=lambda a: a["score"])
    return {
        "strength": {"axis": best["axis"],
                     "label": _AXIS_LABELS.get(best["axis"], best["axis"]),
                     "score": best["score"]},
        "risk": {"axis": worst["axis"],
                 "label": _AXIS_LABELS.get(worst["axis"], worst["axis"]),
                 "score": worst["score"]},
    }


def build_alerts(history: list[dict],
                 quality_issues: Optional[list[dict]] = None) -> list[dict]:
    """Cảnh báo từ SỐ THẬT: trục tụt điểm so kỳ trước + lỗi chất lượng
    dữ liệu đã ghi nhận. Không có gì bất thường → danh sách rỗng (không
    bịa cảnh báo cho đẹp màn hình)."""
    alerts: list[dict] = []
    drop_high = _envf("KAORI_MATURITY_ALERT_DROP_HIGH", 10)
    drop_med = _envf("KAORI_MATURITY_ALERT_DROP_MED", 4)

    if len(history) > 1:
        latest = _axis_map(history[0].get("scores"))
        prev = _axis_map(history[1].get("scores"))
        for name, cur in latest.items():
            p = prev.get(name, {})
            if cur.get("score") is None or p.get("score") is None:
                continue
            drop = float(p["score"]) - float(cur["score"])
            if drop < drop_med:
                continue
            label = _AXIS_LABELS.get(name, name)
            alerts.append({
                "code": f"AXIS_DROP_{name.upper()}",
                "severity": "high" if drop >= drop_high else "medium",
                "message": (f"{label} giảm {drop:.1f} điểm so với kỳ trước "
                            f"({p['score']:.0f} → {cur['score']:.0f})."),
            })

    for issue in (quality_issues or []):
        msg = issue.get("message")
        if not msg:
            continue
        alerts.append({
            "code": issue.get("code") or "DATA_QUALITY",
            "severity": issue.get("severity") or "low",
            "message": str(msg),
        })

    order = {"high": 0, "medium": 1, "low": 2}
    alerts.sort(key=lambda a: order.get(a["severity"], 3))
    return alerts[:8]
