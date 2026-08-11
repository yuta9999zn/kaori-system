"""Đọc bằng chứng cho 5 trục từ các bảng ĐÃ CÓ của tenant.

Chạy trong scope ``acquire_for_tenant`` (K-1 — RLS lo isolation).
Mỗi nguồn bọc ``_safe`` riêng: bảng thiếu / payload lệch → giá trị rỗng
+ log warning, KHÔNG sập cả bundle (tenet 13) — trục tương ứng sẽ ra
``insufficient`` ở scorer, đúng tinh thần |OR|.
"""
from __future__ import annotations

import json
from typing import Any, Optional

import structlog

log = structlog.get_logger()

# risk_level tiếng Việt trong churn payload → key chuẩn
_RISK_MAP = {"Cao": "high", "Trung bình": "medium", "Thấp": "low",
             "high": "high", "medium": "medium", "low": "low"}


async def _safe(coro, default, source: str):
    try:
        return await coro
    except Exception as exc:  # noqa: BLE001 — nguồn hỏng chỉ degrade
        log.warning("maturity.evidence.source_failed",
                    source=source, error=str(exc) or type(exc).__name__)
        return default


def _payload_blocks(row: Optional[dict], block_id: str) -> list[dict]:
    if not row:
        return []
    payload = row["results_payload"]
    if isinstance(payload, str):
        payload = json.loads(payload)
    for block in (payload or {}).get("blocks", []):
        if block.get("id") == block_id:
            return block.get("data") or []
    return []


async def _latest_template_row(conn, template_id: str,
                               enterprise_id: str) -> Optional[dict]:
    return await conn.fetchrow(
        """SELECT ar.results_payload
             FROM analysis_results ar
             JOIN analysis_runs r ON r.id = ar.analysis_run_id
                                 AND r.enterprise_id = $2::uuid
            WHERE ar.template_id = $1 AND ar.status = 'done'
              AND ar.enterprise_id = $2::uuid
            ORDER BY r.created_at DESC LIMIT 1""",
        template_id, enterprise_id,
    )


async def _revenue_monthly(conn, enterprise_id: str) -> list[tuple[str, float]]:
    row = await _latest_template_row(conn, "time_series", enterprise_id)
    out: list[tuple[str, float]] = []
    for point in _payload_blocks(row, "trend_line"):
        if point.get("date") is not None and point.get("value") is not None:
            out.append((str(point["date"]), float(point["value"])))
    return out


async def _churn_counts(conn, enterprise_id: str) -> dict[str, int]:
    row = await _latest_template_row(conn, "churn", enterprise_id)
    counts = {"high": 0, "medium": 0, "low": 0}
    for entry in _payload_blocks(row, "risk_distribution"):
        key = _RISK_MAP.get(str(entry.get("risk_level")))
        if key:
            counts[key] += int(entry.get("count") or 0)
    return counts


async def _quality_scores(conn, enterprise_id: str) -> list[float]:
    rows = await conn.fetch(
        """SELECT quality_score FROM pipeline_runs
            WHERE quality_score IS NOT NULL AND enterprise_id = $1::uuid
            ORDER BY updated_at DESC LIMIT 10""", enterprise_id)
    return [float(r["quality_score"]) for r in rows]


async def _kb_coverage(conn, enterprise_id: str) -> Optional[float]:
    row = await conn.fetchrow(
        """SELECT (overview::jsonb ->> 'knowledge_coverage')::float AS coverage
             FROM analysis_runs
            WHERE status = 'done' AND overview IS NOT NULL
              AND enterprise_id = $1::uuid
              AND overview::jsonb ? 'knowledge_coverage'
            ORDER BY created_at DESC LIMIT 1""", enterprise_id)
    return None if row is None else row["coverage"]


async def build_evidence(conn, enterprise_id: str) -> dict[str, Any]:
    """Gom bằng chứng 5 trục. Thứ tự fetchval cố định (test khớp):
    kb_docs → workflows → analysis_runs 30d → documents → chat 30d."""
    revenue = await _safe(_revenue_monthly(conn, enterprise_id), [],
                          "revenue_monthly")
    churn = await _safe(_churn_counts(conn, enterprise_id),
                        {"high": 0, "medium": 0, "low": 0}, "churn_counts")
    quality = await _safe(_quality_scores(conn, enterprise_id), [],
                          "quality_scores")

    kb_docs = await _safe(conn.fetchval(
        "SELECT COUNT(*) FROM knowledge_documents WHERE status = 'active' "
        "AND (tenant_id = $1::uuid OR tenant_id IS NULL)", enterprise_id),
        0, "kb_docs")
    kb_coverage = await _safe(_kb_coverage(conn, enterprise_id), None,
                              "kb_coverage")

    ops = {
        "workflows_active": await _safe(conn.fetchval(
            "SELECT COUNT(*) FROM workflows WHERE state LIKE 'ACTIVE%' "
            "AND enterprise_id = $1::uuid", enterprise_id),
            0, "ops.workflows"),
        "analysis_runs_30d": await _safe(conn.fetchval(
            "SELECT COUNT(*) FROM analysis_runs "
            "WHERE created_at > NOW() - INTERVAL '30 days' "
            "AND enterprise_id = $1::uuid", enterprise_id),
            0, "ops.analysis_runs"),
        "documents": await _safe(conn.fetchval(
            "SELECT COUNT(*) FROM document_repository_file "
            "WHERE enterprise_id = $1::uuid", enterprise_id),
            0, "ops.documents"),
        "chat_calls_30d": await _safe(conn.fetchval(
            "SELECT COUNT(*) FROM decision_audit_log "
            "WHERE decision_type = 'chat.tool_call' "
            "AND created_at > NOW() - INTERVAL '30 days' "
            "AND enterprise_id = $1::uuid", enterprise_id),
            0, "ops.chat"),
    }

    return {
        "revenue_monthly": revenue,
        "churn_counts": churn,
        "quality_scores": quality,
        "kb_docs": int(kb_docs or 0),
        "kb_coverage": kb_coverage,
        "ops": {k: int(v or 0) for k, v in ops.items()},
    }
