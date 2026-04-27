"""
F-029 — AI Decision Log (Phase 1 close-out, Sprint 2).

Read-only surface over ``decision_audit_log``. The table is append-only at
the rule layer (001/002 ``decision_audit_no_update`` / ``no_delete`` rules)
so K-2 immutability is honoured even if the handler had a bug.

Endpoints::

    GET /decisions?cursor=&limit=&type=&from=&to=&q=     cursor-paginated list
    GET /decisions/export.csv?type=&from=&to=&q=         streaming CSV (UTF-8 BOM)

K-1 / K-12: tenant comes from the gateway-trusted ``X-Enterprise-ID`` header.
``acquire_for_tenant`` (Sprint 0.5) sets ``app.enterprise_id`` so the
underlying SELECT is also row-level filtered when ``BYPASSRLS`` is dropped.

Cursor format mirrors F-022 (``services/data-pipeline/routers/enterprise_pipelines.py``):
``base64url("ISO8601|UUID")`` on the keyset ``(created_at DESC, decision_id DESC)``.
"""
from __future__ import annotations

import base64
import csv
import io
import uuid
from datetime import datetime, timezone
from typing import AsyncIterator, Optional
from uuid import UUID

import structlog
from fastapi import APIRouter, Header, HTTPException, Query, Request
from fastapi.responses import StreamingResponse

from ..shared.db import acquire_for_tenant

log = structlog.get_logger()

router = APIRouter()

DEFAULT_LIMIT  = 50
MAX_LIMIT      = 500
EXPORT_MAX_ROWS = 10_000  # F-029 DoD: cap at 10k + X-Export-Truncated header


# =========================================================================
# Cursor encode / decode (mirrors F-022)
# =========================================================================

def _encode_cursor(created_at: datetime, decision_id: UUID) -> str:
    raw = f"{created_at.astimezone(timezone.utc).isoformat()}|{decision_id}"
    return base64.urlsafe_b64encode(raw.encode("utf-8")).decode("ascii").rstrip("=")


def _decode_cursor(cursor: str) -> tuple[datetime, UUID]:
    pad = "=" * (-len(cursor) % 4)
    try:
        decoded = base64.urlsafe_b64decode((cursor + pad).encode("ascii")).decode("utf-8")
        ts_str, decision_id_str = decoded.split("|", 1)
        return datetime.fromisoformat(ts_str), UUID(decision_id_str)
    except Exception as exc:
        raise HTTPException(status_code=400, detail=f"Invalid cursor: {exc}")


# =========================================================================
# Filter -> SQL fragment helper, shared by list and export.
# =========================================================================

def _build_where(
    enterprise_id: UUID,
    *,
    cursor: Optional[str],
    type_: Optional[str],
    from_:  Optional[datetime],
    to:     Optional[datetime],
    q:      Optional[str],
) -> tuple[str, list]:
    where_parts = ["enterprise_id = $1"]
    params: list = [enterprise_id]

    if cursor:
        cursor_ts, cursor_id = _decode_cursor(cursor)
        where_parts.append(
            f"(created_at, decision_id) < (${len(params) + 1}, ${len(params) + 2})"
        )
        params.extend([cursor_ts, cursor_id])

    if type_:
        types = [t.strip() for t in type_.split(",") if t.strip()]
        if types:
            where_parts.append(f"decision_type = ANY(${len(params) + 1}::text[])")
            params.append(types)

    if from_:
        where_parts.append(f"created_at >= ${len(params) + 1}")
        params.append(from_)

    if to:
        where_parts.append(f"created_at <= ${len(params) + 1}")
        params.append(to)

    if q:
        # Case-insensitive substring search across the three free-text columns
        # the UI surfaces. Indexed scans are still fine because the WHERE is
        # predominantly tenant_id + created_at; q narrows after.
        ilike = f"%{q}%"
        where_parts.append(
            f"(subject ILIKE ${len(params) + 1} "
            f" OR reasoning ILIKE ${len(params) + 1} "
            f" OR chosen_value ILIKE ${len(params) + 1})"
        )
        params.append(ilike)

    return " AND ".join(where_parts), params


# =========================================================================
# GET /decisions
# =========================================================================

@router.get("")
async def list_decisions(
    request: Request,
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
    cursor: Optional[str] = Query(None),
    limit:  int           = Query(DEFAULT_LIMIT, ge=1, le=MAX_LIMIT),
    type:   Optional[str] = Query(None, description="Comma-separated decision_type filter"),
    from_:  Optional[datetime] = Query(None, alias="from"),
    to:     Optional[datetime] = Query(None),
    q:      Optional[str] = Query(None, description="Substring search on subject/reasoning/chosen_value"),
):
    """List decision audit rows for the calling tenant, newest first."""

    if from_ and to and from_ > to:
        raise HTTPException(status_code=400, detail="from must be ≤ to")

    where, params = _build_where(
        x_enterprise_id, cursor=cursor, type_=type,
        from_=from_, to=to, q=q,
    )

    sql = f"""
        SELECT decision_id, run_id, decision_type, subject, chosen_value,
               confidence, method, alternatives, uncertainty_flags,
               reasoning, needs_user_confirm, created_at
          FROM decision_audit_log
         WHERE {where}
         ORDER BY created_at DESC, decision_id DESC
         LIMIT ${len(params) + 1}
    """
    params.append(limit + 1)  # +1 trick to detect has_more

    async with acquire_for_tenant(x_enterprise_id) as conn:
        rows = await conn.fetch(sql, *params)

    has_more = len(rows) > limit
    page_rows = rows[:limit]

    next_cursor: Optional[str] = None
    if has_more and page_rows:
        last = page_rows[-1]
        next_cursor = _encode_cursor(last["created_at"], last["decision_id"])

    return {
        "data": [_row_to_view(r) for r in page_rows],
        "meta": {
            "cursor":      next_cursor,
            "limit":       limit,
            "count":       len(page_rows),
            "has_more":    has_more,
            "request_id":  _request_id(request),
            "trace_id":    request.headers.get("X-Trace-ID"),
            "server_time": datetime.now(timezone.utc).isoformat(),
        },
    }


# =========================================================================
# GET /decisions/export.csv
# =========================================================================

CSV_COLUMNS = [
    "decision_id", "created_at", "decision_type", "subject", "chosen_value",
    "confidence", "method", "needs_user_confirm", "uncertainty_flags",
    "reasoning", "run_id",
]


@router.get("/export.csv")
async def export_decisions_csv(
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
    type:   Optional[str] = Query(None),
    from_:  Optional[datetime] = Query(None, alias="from"),
    to:     Optional[datetime] = Query(None),
    q:      Optional[str] = Query(None),
):
    """Stream a UTF-8-BOM CSV of decision rows. Capped at 10 000 rows; when
    the cap fires we set ``X-Export-Truncated: true`` so the FE can warn.

    BOM (``\\xef\\xbb\\xbf``) is required for Vietnamese Excel — without it
    Excel guesses Windows-1252 and renders mojibake on diacritics."""

    if from_ and to and from_ > to:
        raise HTTPException(status_code=400, detail="from must be ≤ to")

    where, params = _build_where(
        x_enterprise_id, cursor=None, type_=type,
        from_=from_, to=to, q=q,
    )

    # Fetch +1 so we know whether to set the truncation header before we
    # start streaming. Practical for 10 000 rows; if this ever needs to
    # serve millions, switch to server-side cursor + chunked yields.
    sql = f"""
        SELECT decision_id, created_at, decision_type, subject, chosen_value,
               confidence, method, needs_user_confirm, uncertainty_flags,
               reasoning, run_id
          FROM decision_audit_log
         WHERE {where}
         ORDER BY created_at DESC, decision_id DESC
         LIMIT ${len(params) + 1}
    """
    params.append(EXPORT_MAX_ROWS + 1)

    async with acquire_for_tenant(x_enterprise_id) as conn:
        rows = await conn.fetch(sql, *params)

    truncated = len(rows) > EXPORT_MAX_ROWS
    rows_to_emit = rows[:EXPORT_MAX_ROWS]

    headers = {
        "Content-Disposition": (
            f'attachment; filename="kaori-decisions-'
            f'{datetime.now(timezone.utc).strftime("%Y-%m-%d")}.csv"'
        ),
    }
    if truncated:
        headers["X-Export-Truncated"] = "true"

    return StreamingResponse(
        _csv_stream(rows_to_emit),
        media_type="text/csv; charset=utf-8",
        headers=headers,
    )


def _csv_stream(rows) -> AsyncIterator[bytes]:
    """Yield BOM, header, then one line per row.

    Implemented as a regular generator returning bytes — StreamingResponse
    drives it as the response body. Using csv.writer against an in-memory
    StringIO per row keeps the quoting / escaping correct without pulling
    in pandas just for the dump.
    """
    async def _gen() -> AsyncIterator[bytes]:
        # UTF-8 BOM for Vietnamese Excel (same pattern F-011).
        yield b"\xef\xbb\xbf"

        # Header
        buf = io.StringIO()
        writer = csv.writer(buf, quoting=csv.QUOTE_MINIMAL)
        writer.writerow(CSV_COLUMNS)
        yield buf.getvalue().encode("utf-8")

        for r in rows:
            buf = io.StringIO()
            writer = csv.writer(buf, quoting=csv.QUOTE_MINIMAL)
            writer.writerow([
                str(r["decision_id"]),
                r["created_at"].astimezone(timezone.utc).isoformat()
                if r["created_at"] else "",
                r["decision_type"] or "",
                r["subject"] or "",
                r["chosen_value"] or "",
                f"{float(r['confidence']):.4f}" if r["confidence"] is not None else "",
                r["method"] or "",
                "true" if r["needs_user_confirm"] else "false",
                "|".join(r["uncertainty_flags"] or []),
                (r["reasoning"] or "").replace("\r", " ").replace("\n", " "),
                str(r["run_id"]) if r["run_id"] else "",
            ])
            yield buf.getvalue().encode("utf-8")

    return _gen()


# =========================================================================
# Helpers
# =========================================================================

def _row_to_view(r) -> dict:
    """Project the BE row to the FE-expected shape (matches the existing
    ``frontend/app/(app)/decisions/page.tsx`` ``DecisionAudit`` interface,
    plus the long-form fields the detail panel will eventually need).
    """
    return {
        "id":                  str(r["decision_id"]),
        "decision_id":         str(r["decision_id"]),
        "decision_type":       r["decision_type"],
        "entity_ref":          r["subject"],
        "subject":             r["subject"],
        "chosen_value":        r["chosen_value"],
        "confidence":          float(r["confidence"]) if r["confidence"] is not None else None,
        "method":              r["method"],
        "alternatives":        r["alternatives"] or [],
        "uncertainty_flags":   r["uncertainty_flags"] or [],
        "reasoning":           r["reasoning"],
        "needs_user_confirm":  bool(r["needs_user_confirm"]),
        "run_id":              str(r["run_id"]) if r["run_id"] else None,
        "created_at":          r["created_at"].astimezone(timezone.utc).isoformat()
                               if r["created_at"] else None,
    }


def _request_id(request: Request) -> str:
    return request.headers.get("X-Request-ID") or str(uuid.uuid4())
