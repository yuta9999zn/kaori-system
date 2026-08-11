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

from ..reasoning.maturity import service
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
    return {
        "id": str(row["id"]),
        "status": row["status"],
        "stage": row["stage"],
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
    async with acquire_for_tenant(x_enterprise_id) as conn:
        row = await conn.fetchrow(
            """SELECT id, status, stage, scores, narrative, suggestions,
                      error_message, created_at, completed_at
                 FROM maturity_assessments
                ORDER BY created_at DESC LIMIT 1""")
    if row is None:
        raise HTTPException(
            404, "Chưa có kỳ đánh giá nào — bấm 'Đánh giá sức khoẻ' để chạy lần đầu.")
    return _row_out(row)


@router.get("/history")
async def history(x_enterprise_id: Annotated[str, Header()], limit: int = 12):
    limit = max(1, min(limit, 50))
    async with acquire_for_tenant(x_enterprise_id) as conn:
        rows = await conn.fetch(
            """SELECT id, status, stage, scores, created_at
                 FROM maturity_assessments
                ORDER BY created_at DESC LIMIT $1""", limit)
    return {"items": [
        {"id": str(r["id"]), "status": r["status"], "stage": r["stage"],
         "scores": _parse_jsonb(r["scores"]) or [],
         "created_at": r["created_at"]}
        for r in rows
    ]}
