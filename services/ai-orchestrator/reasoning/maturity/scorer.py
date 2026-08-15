"""Chấm 5 trục sức khoẻ DN — thuần Python, không DB, không LLM.

Ngưỡng qua env ``KAORI_MATURITY_*`` đọc LÚC GỌI (không lúc import) để
per-tenant tuning sau này + test monkeypatch được. |OR| per-trục: thiếu
dữ liệu → ``insufficient`` + ``how_to_fill`` — không chấm 0, không bịa.
"""
from __future__ import annotations

import os
from statistics import mean, pstdev
from typing import Optional

AXES = ("revenue", "customer", "data_quality", "knowledge", "operations")

STAGES = ("so_khai", "van_hanh", "tang_truong", "toi_uu")


def _envf(name: str, default: float) -> float:
    try:
        return float(os.getenv(name, "") or default)
    except ValueError:
        return default


def _clamp(v: float, lo: float = 0.0, hi: float = 100.0) -> float:
    return max(lo, min(hi, v))


def _axis(axis: str, score: Optional[float] = None, *,
          insufficient: bool = False, evidence: Optional[dict] = None,
          how_to_fill: Optional[str] = None) -> dict:
    return {
        "axis": axis,
        "score": None if score is None else round(float(score), 1),
        "insufficient": insufficient,
        "evidence": evidence or {},
        "how_to_fill": how_to_fill,
    }


def score_revenue(monthly: list[tuple[str, float]]) -> dict:
    """Xu hướng doanh thu: tăng trưởng nửa sau vs nửa trước + độ ổn định."""
    vals = [v for _, v in monthly if v is not None]
    if len(vals) < int(_envf("KAORI_MATURITY_REVENUE_MIN_POINTS", 4)):
        return _axis("revenue", insufficient=True,
                     how_to_fill="Chạy phân tích Chuỗi thời gian trên dữ "
                                 "liệu bán hàng có ít nhất 4 kỳ (tháng).")
    half = max(1, min(3, len(vals) // 2))
    prev, last = mean(vals[-2 * half:-half]), mean(vals[-half:])
    growth_pct = 0.0 if prev == 0 else (last - prev) / prev * 100
    window = vals[-6:]
    cv = 0.0 if mean(window) == 0 else pstdev(window) / mean(window)
    growth_score = _clamp(50 + growth_pct * 2.5)
    stability = _clamp(100 - cv * 100)
    return _axis("revenue", 0.7 * growth_score + 0.3 * stability,
                 evidence={"growth_pct": round(growth_pct, 2),
                           "cv": round(cv, 3), "n_points": len(vals)})


def score_customer(high: int, medium: int, low: int) -> dict:
    """Sức khoẻ khách hàng: tỉ lệ khách nguy cơ churn CAO kéo điểm xuống."""
    total = high + medium + low
    if total == 0:
        return _axis("customer", insufficient=True,
                     how_to_fill="Chạy phân tích Nguy cơ rời bỏ (churn) — "
                                 "cần cột mã khách hàng + ngày + giá trị đơn.")
    pct_high = high / total
    return _axis("customer", _clamp(100 - pct_high * 200),
                 evidence={"high": high, "medium": medium, "low": low,
                           "pct_high": round(pct_high, 3)})


def score_data_quality(scores: list[float]) -> dict:
    """Chất lượng dữ liệu: trung bình các run gần nhất (scorecard 0..1)."""
    if not scores:
        return _axis("data_quality", insufficient=True,
                     how_to_fill="Upload dữ liệu và chạy qua 5 bước làm "
                                 "sạch để có điểm chất lượng.")
    recent = scores[: int(_envf("KAORI_MATURITY_QUALITY_WINDOW", 5))]
    return _axis("data_quality", _clamp(mean(recent) * 100),
                 evidence={"n_runs": len(scores),
                           "mean_recent": round(mean(recent), 4)})


def score_knowledge(doc_count: int, coverage: Optional[float]) -> dict:
    """Tri thức tích luỹ: số tài liệu KB + độ phủ nền kiến thức."""
    if doc_count == 0 and coverage is None:
        return _axis("knowledge", insufficient=True,
                     how_to_fill="Đưa tài liệu quy trình/báo cáo vào Kho "
                                 "tri thức để hệ thống hiểu nền doanh nghiệp.")
    target = _envf("KAORI_MATURITY_KB_DOC_TARGET", 20)
    doc_part = min(doc_count, target) / target * 50
    cov_part = (coverage or 0.0) * 50
    return _axis("knowledge", _clamp(doc_part + cov_part),
                 evidence={"doc_count": doc_count, "coverage": coverage})


_OPS_TARGETS = {
    "workflows_active":  ("KAORI_MATURITY_OPS_WF_TARGET", 3),
    "analysis_runs_30d": ("KAORI_MATURITY_OPS_RUNS_TARGET", 8),
    "documents":         ("KAORI_MATURITY_OPS_DOCS_TARGET", 20),
    "chat_calls_30d":    ("KAORI_MATURITY_OPS_CHAT_TARGET", 30),
}


def score_operations(counts: dict[str, int]) -> dict:
    """Mức độ vận hành số: workflow + phân tích + tài liệu + hỏi đáp AI."""
    if all(counts.get(k, 0) == 0 for k in _OPS_TARGETS):
        return _axis("operations", insufficient=True,
                     how_to_fill="Bắt đầu vận hành trên Kaori: tạo workflow, "
                                 "chạy phân tích, đưa tài liệu lên kho.")
    total = 0.0
    for key, (env, default) in _OPS_TARGETS.items():
        target = _envf(env, default)
        total += min(counts.get(key, 0), target) / target * 25
    return _axis("operations", _clamp(total), evidence=dict(counts))


def overall_score(axes: list[dict]) -> Optional[float]:
    """Điểm sức khoẻ tổng = trung bình các trục ĐỦ dữ liệu (làm tròn 1
    chữ số). Dưới 2 trục → None: một trục không nói được gì về cả DN."""
    scored = [a["score"] for a in axes
              if not a.get("insufficient") and a.get("score") is not None]
    if len(scored) < 2:
        return None
    return round(mean(scored), 1)


def health_label(score: Optional[float]) -> Optional[str]:
    """Nhãn tiếng Việt cho vòng điểm tổng — cùng ngưỡng với stage để
    hai chỗ không nói ngược nhau."""
    if score is None:
        return None
    if score < _envf("KAORI_MATURITY_STAGE_T1", 25):
        return "Yếu"
    if score < _envf("KAORI_MATURITY_STAGE_T2", 50):
        return "Trung bình"
    if score < _envf("KAORI_MATURITY_STAGE_T3", 75):
        return "Khá"
    return "Tốt"


def stage_for(axes: list[dict]) -> Optional[str]:
    """Xếp giai đoạn từ trung bình các trục ĐỦ dữ liệu; <2 trục → None."""
    scored = [a["score"] for a in axes
              if not a.get("insufficient") and a.get("score") is not None]
    if len(scored) < 2:
        return None
    avg = mean(scored)
    if avg < _envf("KAORI_MATURITY_STAGE_T1", 25):
        return "so_khai"
    if avg < _envf("KAORI_MATURITY_STAGE_T2", 50):
        return "van_hanh"
    if avg < _envf("KAORI_MATURITY_STAGE_T3", 75):
        return "tang_truong"
    return "toi_uu"
