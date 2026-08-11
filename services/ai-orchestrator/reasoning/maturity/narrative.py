"""Nhận định + gợi ý cho bản đồ sức khoẻ.

Phân vai cứng (bài học dossier — LLM trích nguyên văn, Python đọc số):
- ``build_suggestions``: Python thuần, deterministic — trục thiếu dữ
  liệu trước (dùng chính ``how_to_fill``), rồi trục điểm thấp nhất.
- ``write_narrative``: MỘT call LLM qua llm_router (K-3), prompt chỉ
  chứa số đã tính; timeout ``NARRATIVE_TIMEOUT_S``; fail → None (điểm
  số vẫn dùng được — degrade tử tế như GĐ0).
"""
from __future__ import annotations

import asyncio
import os
from typing import Optional

import structlog

from ...engine.llm_router import llm_router

log = structlog.get_logger()

_TIMEOUT_S = float(os.getenv("NARRATIVE_TIMEOUT_S", "35"))

_AXIS_LABELS = {
    "revenue": "Doanh thu & tăng trưởng",
    "customer": "Sức khoẻ khách hàng",
    "data_quality": "Chất lượng dữ liệu",
    "knowledge": "Tri thức tích luỹ",
    "operations": "Mức độ vận hành số",
}

# Gợi ý cho trục ĐỦ dữ liệu nhưng điểm thấp — template Python, không LLM.
_LOW_SCORE_ADVICE = {
    "revenue": "Doanh thu đang đi ngang hoặc giảm — soi phân tích Chuỗi "
               "thời gian theo nhóm hàng/khu vực để tìm chỗ rơi.",
    "customer": "Tỉ lệ khách nguy cơ rời bỏ cao — mở danh sách khách CAO "
                "trong phân tích churn và hành động với nhóm giá trị nhất.",
    "data_quality": "Điểm chất lượng dữ liệu thấp — xem các cảnh báo ở "
                    "bước Scorecard và chuẩn hoá file nguồn trước khi upload.",
    "knowledge": "Kho tri thức còn mỏng — bổ sung tài liệu quy trình, "
                 "chính sách, báo cáo để AI tư vấn sát doanh nghiệp hơn.",
    "operations": "Mức dùng nền tảng còn thấp — đưa thêm quy trình vào "
                  "workflow và chạy phân tích định kỳ để dữ liệu sống.",
}


def _impact_for(score: Optional[float]) -> str:
    """Mức tác động của khuyến nghị (thiết kế 11/08 hiện chip 'Tác động
    cao/trung bình'): trục càng yếu, cải thiện càng đáng làm trước."""
    if score is None:
        return "high"          # thiếu hẳn dữ liệu — bổ sung là việc gấp
    if score < 40:
        return "high"
    if score < 70:
        return "medium"
    return "low"


def build_suggestions(axes: list[dict], limit: int = 3) -> list[dict]:
    """Tối đa ``limit`` gợi ý: trục insufficient trước, rồi điểm thấp nhất.
    Mỗi gợi ý mang ``impact`` để UI xếp thứ tự ưu tiên cho khách."""
    out: list[dict] = []
    for axis in axes:
        if axis.get("insufficient") and axis.get("how_to_fill"):
            out.append({"axis": axis["axis"], "text": axis["how_to_fill"],
                        "impact": _impact_for(None)})
    scored = sorted(
        (a for a in axes if not a.get("insufficient") and a.get("score") is not None),
        key=lambda a: a["score"],
    )
    for axis in scored:
        if len(out) >= limit:
            break
        advice = _LOW_SCORE_ADVICE.get(axis["axis"])
        if advice:
            out.append({"axis": axis["axis"], "text": advice,
                        "impact": _impact_for(axis["score"])})
    return out[:limit]


def _render_prompt(axes: list[dict], stage: Optional[str]) -> str:
    lines = [
        "Bạn là cố vấn kinh doanh cho SME Việt Nam. Dưới đây là điểm sức "
        "khoẻ doanh nghiệp do hệ thống TÍNH SẴN từ dữ liệu thật (0-100).",
        f"Giai đoạn xếp hạng: {stage or 'chưa đủ dữ liệu để xếp'}.",
        "",
    ]
    for a in axes:
        label = _AXIS_LABELS.get(a["axis"], a["axis"])
        if a.get("insufficient"):
            lines.append(f"- {label}: chưa đủ dữ liệu.")
        else:
            lines.append(f"- {label}: {a['score']} điểm — {a.get('evidence')}")
    lines += [
        "",
        "Viết nhận định tổng quan ≤200 từ, tiếng Việt, giọng nói chuyện "
        "với chủ doanh nghiệp. CHỈ dùng số liệu ở trên — tuyệt đối không "
        "bịa thêm số. Không cần liệt kê lại từng trục; nói điều quan "
        "trọng nhất và một rủi ro cần để mắt.",
    ]
    return "\n".join(lines)


async def write_narrative(
    axes: list[dict], stage: Optional[str], enterprise_id: str,
) -> Optional[str]:
    prompt = _render_prompt(axes, stage)
    try:
        text = await asyncio.wait_for(
            llm_router.complete(
                prompt,
                task="maturity_narrative",
                enterprise_id=enterprise_id,
            ),
            timeout=_TIMEOUT_S,
        )
        return (text or "").strip() or None
    except Exception as exc:  # noqa: BLE001 — narrative là best-effort
        log.warning("maturity.narrative.degraded",
                    error=str(exc) or type(exc).__name__)
        return None
