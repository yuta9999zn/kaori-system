"""Kết quả phân tích SỐ → kho tri thức (GĐ1d).

Sau mỗi analysis run 'done', các con số chốt được viết lại thành tri
thức tier-4 (riêng doanh nghiệp) kèm NGUỒN + NGÀY, để chat/RAG trả lời
"doanh thu tháng 6 giảm 25%" mà dẫn được nguồn tới đúng lần phân tích.

Hai nguyên tắc:
- Python đọc số từ blocks, KHÔNG nhờ LLM (bài học dossier: LLM chỉ
  trích nguyên văn, số liệu do code đọc).
- Mỗi tenant × template giữ ĐÚNG MỘT dòng tri thức "kết quả mới nhất"
  (document_id suy diễn ổn định) — chạy lại phân tích thì cập nhật,
  không nhân bản kho.
"""
from __future__ import annotations

import uuid
from typing import Any, Optional
from uuid import UUID

import structlog

from .embed import embed_text
from .store import KnowledgeDocument, KnowledgeStore

log = structlog.get_logger()

# Namespace riêng cho tri thức sinh từ phân tích — id ổn định giữa các
# lần chạy nên upsert (ON CONFLICT document_id) không tạo bản trùng.
_NS_ANALYSIS_KB = uuid.UUID("6f1d3a52-9c74-4c1b-9f0e-2a5b7c8d1e40")

_TEMPLATE_LABELS = {
    "time_series": "Xu hướng doanh thu",
    "churn": "Nguy cơ khách rời bỏ",
    "summary_stats": "Tổng quan số liệu",
    "anomaly": "Điểm bất thường",
    "cohort": "Giữ chân khách theo tháng",
    "clustering": "Phân nhóm khách/đơn",
}


def document_id_for(enterprise_id: str, template_id: str) -> UUID:
    """Một dòng tri thức cho mỗi tenant × template (kết quả mới nhất)."""
    return uuid.uuid5(_NS_ANALYSIS_KB, f"{enterprise_id}:{template_id}")


def _block(blocks: list[dict], block_id: str) -> Optional[dict]:
    return next((b for b in blocks if b.get("id") == block_id), None)


def _fact(category: str, title: str, content: str) -> dict:
    return {"category": category, "title": title, "content": content}


def _extract_time_series(blocks: list[dict]) -> list[dict]:
    trend = _block(blocks, "trend_line")
    data = [p for p in (trend or {}).get("data", [])
            if p.get("value") is not None]
    if len(data) < 2:
        return []
    last, prev = data[-1], data[-2]
    delta = last.get("delta_pct")
    if delta is None and prev.get("value"):
        delta = (last["value"] - prev["value"]) / prev["value"]
    direction = "giảm" if (delta or 0) < 0 else "tăng"
    pct = abs(delta or 0) * 100
    total = sum(float(p["value"]) for p in data)
    return [_fact(
        "doanh_thu",
        "Xu hướng doanh thu gần nhất",
        f"Kỳ gần nhất ({last['date']}) doanh thu đạt {last['value']:,.0f}, "
        f"{direction} {pct:.1f}% so với kỳ liền trước ({prev['date']}: "
        f"{prev['value']:,.0f}). Tổng {len(data)} kỳ quan sát: {total:,.0f}.",
    )]


def _extract_churn(blocks: list[dict]) -> list[dict]:
    summary = (_block(blocks, "churn_summary") or {}).get("data") or {}
    dist = (_block(blocks, "risk_distribution") or {}).get("data") or []
    high = summary.get("high_risk")
    if high is None:
        high = next((int(d.get("count") or 0) for d in dist
                     if str(d.get("risk_level")) == "Cao"), None)
    total = summary.get("total_customers") or sum(
        int(d.get("count") or 0) for d in dist)
    if high is None or not total:
        return []
    pct = high / total * 100
    caveat = ""
    if summary.get("trustworthy") is False:
        caveat = (" LƯU Ý: kiểm chứng cho thấy dữ liệu hiện chưa đủ tín "
                  "hiệu để dự báo rời bỏ — con số này chỉ nên xem là "
                  "tham khảo, không dùng làm căn cứ duy nhất.")
    elif summary.get("trustworthy") is None:
        caveat = (" LƯU Ý: chưa kiểm chứng được độ tin cậy vì lịch sử mua "
                  "còn ngắn — con số mang tính tham khảo.")
    method = summary.get("method") or "chấm điểm RFM"
    return [_fact(
        "churn",
        "Nhóm khách có nguy cơ rời bỏ",
        f"Trong {total:,} khách hàng, {high:,} khách ({pct:.1f}%) đang ở "
        f"nhóm nguy cơ rời bỏ CAO theo {method}.{caveat}",
    )]


def _extract_summary_stats(blocks: list[dict]) -> list[dict]:
    card = (_block(blocks, "summary_card") or {}).get("data") or {}
    rows = card.get("total_rows")
    if not rows:
        return []
    cols = card.get("numeric_columns")
    null_rate = card.get("null_rate")
    extra = ""
    if null_rate is not None:
        extra = f" Mức đầy đủ dữ liệu {100 * (1 - float(null_rate)):.1f}%."
    return [_fact(
        "du_lieu",
        "Quy mô dữ liệu đã phân tích",
        f"Bộ dữ liệu gồm {int(rows):,} dòng"
        + (f", {int(cols)} cột số đo lường." if cols else ".") + extra,
    )]


def _extract_anomaly(blocks: list[dict]) -> list[dict]:
    timeline = (_block(blocks, "anomaly_timeline") or {}).get("data") or []
    if not timeline:
        return []
    flagged = [p for p in timeline if p.get("is_anomaly")]
    if not flagged:
        return [_fact(
            "bat_thuong", "Kiểm tra bất thường",
            f"Quét {len(timeline):,} bản ghi theo thời gian, không phát "
            f"hiện điểm bất thường đáng kể.")]
    return [_fact(
        "bat_thuong", "Điểm bất thường phát hiện được",
        f"Phát hiện {len(flagged):,} điểm bất thường trên {len(timeline):,} "
        f"bản ghi; sớm nhất {flagged[0].get('date')}, "
        f"gần nhất {flagged[-1].get('date')}.")]


_EXTRACTORS = {
    "time_series": _extract_time_series,
    "churn": _extract_churn,
    "summary_stats": _extract_summary_stats,
    "anomaly": _extract_anomaly,
}


def extract_facts(template_id: str, blocks: list[dict]) -> list[dict]:
    """Rút các sự thật số học từ blocks của MỘT template. Template chưa
    hỗ trợ → [] (im lặng, không bịa)."""
    fn = _EXTRACTORS.get(template_id)
    if fn is None:
        return []
    try:
        return fn(blocks or [])
    except Exception as exc:  # noqa: BLE001 — payload lệch không được sập run
        log.warning("analysis_kb.extract_failed",
                    template=template_id, error=str(exc) or type(exc).__name__)
        return []


async def record_analysis_findings(
    *, enterprise_id: str, analysis_run_id: str, run_id: str,
    results: dict[str, list[dict]], completed_at: str,
) -> int:
    """Ghi/cập nhật tri thức tier-4 từ kết quả phân tích. Trả về số dòng
    đã ghi. Best-effort ở mọi tầng — không bao giờ ném ra ngoài."""
    written = 0
    store: Any = None
    for template_id, blocks in (results or {}).items():
        facts = extract_facts(template_id, blocks)
        if not facts:
            continue
        content = " ".join(f["content"] for f in facts)
        label = _TEMPLATE_LABELS.get(template_id, template_id)
        if store is None:
            from ...shared.db import acquire_for_tenant
            store = KnowledgeStore(acquire_for_tenant=acquire_for_tenant)

        # Embedding best-effort: gateway chết vẫn phải lưu được tri thức
        # (worker embed bù sau qua list_unembedded).
        vector = None
        try:
            vector = await embed_text(content, enterprise_id=enterprise_id)
        except Exception as exc:  # noqa: BLE001
            log.warning("analysis_kb.embed_failed",
                        template=template_id,
                        error=str(exc) or type(exc).__name__)

        doc = KnowledgeDocument(
            document_id=document_id_for(enterprise_id, template_id),
            tenant_id=UUID(enterprise_id),
            tier=4,
            category=facts[0]["category"],
            title=f"{label} — kết quả phân tích {completed_at}",
            content=content,
            source=f"Phân tích dữ liệu ngày {completed_at}",
            source_url=f"/p2/analysis/runs/{analysis_run_id}",
            lang="vi",
            tags=["analysis", template_id, f"pipeline:{run_id}"],
            confidence=0.80,
            change_reason=f"Cập nhật từ lần phân tích {analysis_run_id}",
        )
        try:
            await store.put(doc, embedding=vector,
                            scope_tenant_id=UUID(enterprise_id))
            written += 1
        except Exception as exc:  # noqa: BLE001
            log.warning("analysis_kb.put_failed",
                        template=template_id,
                        error=str(exc) or type(exc).__name__)
    if written:
        log.info("analysis_kb.recorded",
                 analysis_run_id=analysis_run_id, docs=written)
    return written
