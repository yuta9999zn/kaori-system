"""Maturity router — bản đồ sức khoẻ doanh nghiệp (GĐ1b).

POST /assess     → 202, INSERT row 'running' + spawn worker nền
GET  /latest     → bản mới nhất (404 khi chưa có)
GET  /history    → chuỗi kỳ để vẽ tiến bộ

K-12: tenant từ X-Enterprise-ID (JWT-forwarded, gateway gắn) — không
nhận từ body/query. K-1 qua acquire_for_tenant (RLS).
"""
from __future__ import annotations

import json
from typing import Annotated, Any

import structlog
from fastapi import APIRouter, Header, HTTPException

from ..reasoning.maturity import benchmark, screen, scorer, service
from ..shared.db import acquire_for_tenant
from ..shared.tasks import spawn

log = structlog.get_logger()

router = APIRouter()


def _parse_jsonb(value: Any):
    if isinstance(value, str):
        try:
            return json.loads(value)
        except ValueError:
            return None
    return value


def _row_out(row) -> dict:
    overall = row["overall_score"] if "overall_score" in row.keys() else None
    return {
        "id": str(row["id"]),
        "status": row["status"],
        "stage": row["stage"],
        "overall_score": float(overall) if overall is not None else None,
        "health_label": scorer.health_label(
            float(overall) if overall is not None else None),
        "scores": _parse_jsonb(row["scores"]) or [],
        "narrative": row["narrative"],
        "suggestions": _parse_jsonb(row["suggestions"]) or [],
        "error_message": row["error_message"],
        "created_at": row["created_at"],
        "completed_at": row["completed_at"],
    }


@router.post("/assess", status_code=202)
async def create_assessment(x_enterprise_id: Annotated[str, Header()]):
    """Tạo một kỳ đánh giá và chạy nền — FE poll GET /latest."""
    async with acquire_for_tenant(x_enterprise_id) as conn:
        assessment_id = await conn.fetchval(
            """INSERT INTO maturity_assessments (enterprise_id)
               VALUES ($1::uuid) RETURNING id""",
            x_enterprise_id,
        )
    # spawn (không create_task trần) — bài học run mồ côi GĐ0.
    spawn(service.run_assessment(str(assessment_id), x_enterprise_id),
          name=f"maturity-{assessment_id}")
    return {"assessment_id": str(assessment_id), "status": "queued"}


@router.get("/latest")
async def latest(x_enterprise_id: Annotated[str, Header()]):
    """Kỳ mới nhất + mọi khối màn Sức khoẻ DN cần (thiết kế 11/08):
    điểm tổng, delta/sparkline theo trục, điểm mạnh–rủi ro, cảnh báo,
    biểu đồ doanh thu + dự báo, phân nhóm khách, so sánh ngành."""
    async with acquire_for_tenant(x_enterprise_id) as conn:
        rows = await conn.fetch(
            """SELECT id, status, stage, overall_score, scores, narrative,
                      suggestions, error_message, created_at, completed_at
                 FROM maturity_assessments
                WHERE enterprise_id = $1::uuid
                ORDER BY created_at DESC LIMIT 12""", x_enterprise_id)
        industry = await conn.fetchval(
            "SELECT industry FROM enterprises WHERE enterprise_id = $1::uuid",
            x_enterprise_id)
        charts = await _load_charts(conn, x_enterprise_id)

    if not rows:
        raise HTTPException(
            404, "Chưa có kỳ đánh giá nào — bấm 'Đánh giá sức khoẻ' để chạy lần đầu.")

    out = _row_out(rows[0])
    history = [{"overall_score": r["overall_score"],
                "scores": _parse_jsonb(r["scores"]) or []}
               for r in rows if r["status"] == "done"]

    deltas = screen.build_deltas(history)
    out["overall_delta"] = deltas["overall_delta"]
    for axis in out["scores"]:
        d = deltas["axes"].get(axis.get("axis")) or {}
        axis["delta"] = d.get("delta")
        axis["sparkline"] = d.get("sparkline") or []

    out["highlights"] = screen.build_highlights(out["scores"])
    out["alerts"] = screen.build_alerts(history, charts.pop("quality_issues", []))
    out["charts"] = charts
    out["benchmark"] = await benchmark.lookup(
        industry, my_score=out.get("overall_score"))
    return out


async def _load_charts(conn, enterprise_id: str) -> dict:
    """Dữ liệu biểu đồ lấy từ chính kết quả phân tích đã chạy — không
    tính lại, không bịa. Thiếu thì trả rỗng để UI ẩn khối."""
    from ..reasoning.maturity.evidence import _churn_counts, _revenue_monthly, _safe

    revenue = await _safe(_revenue_monthly(conn, enterprise_id), [],
                          "charts.revenue")
    churn = await _safe(_churn_counts(conn, enterprise_id),
                        {"high": 0, "medium": 0, "low": 0}, "charts.churn")
    quality = await _safe(conn.fetchval(
        """SELECT quality_dimensions FROM pipeline_runs
            WHERE quality_dimensions IS NOT NULL
              AND enterprise_id = $1::uuid
            ORDER BY updated_at DESC LIMIT 1""", enterprise_id),
        None, "charts.quality")

    issues: list[dict] = []
    if quality:
        parsed = _parse_jsonb(quality) or {}
        issues = [i for i in (parsed.get("issues") or [])
                  if i.get("severity") in {"high", "medium"}][:3]

    total_customers = sum(churn.values())
    return {
        "revenue_series": [{"period": p, "value": v} for p, v in revenue[-12:]],
        "customer_segments": (
            [] if not total_customers else [
                {"key": "healthy", "label": "Khách hàng lành mạnh",
                 "count": churn["low"]},
                {"key": "at_risk", "label": "Có rủi ro rời bỏ",
                 "count": churn["medium"]},
                {"key": "high_risk", "label": "Rủi ro cao",
                 "count": churn["high"]},
            ]),
        "customer_total": total_customers,
        "quality_issues": issues,
    }


@router.get("/history")
async def history(x_enterprise_id: Annotated[str, Header()], limit: int = 12):
    limit = max(1, min(limit, 50))
    async with acquire_for_tenant(x_enterprise_id) as conn:
        rows = await conn.fetch(
            """SELECT id, status, stage, scores, created_at
                 FROM maturity_assessments
                WHERE enterprise_id = $2::uuid
                ORDER BY created_at DESC LIMIT $1""", limit, x_enterprise_id)
    return {"items": [
        {"id": str(r["id"]), "status": r["status"], "stage": r["stage"],
         "scores": _parse_jsonb(r["scores"]) or [],
         "created_at": r["created_at"]}
        for r in rows
    ]}
