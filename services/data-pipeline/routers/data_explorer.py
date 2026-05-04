"""
F-NEW3 — Data Explorer overview (Phase 2 hub).

Hub endpoint that powers /p2/data on the FE: a single round-trip
returning per-tenant snapshots of the three Medallion layers (Bronze
/ Silver / Gold) plus a recent-activity strip across all layers.

Why one endpoint, not three
---------------------------
Drill-down browsing of raw rows + lineage is intentionally deferred
to Phase 2 v1 (BACKLOG.md F-NEW3 row: "Pilot UAT does not require
raw Bronze/Silver/Gold browsing"). What pilot users *do* need is a
landing page that shows "I have N bronze files, M silver rows, K
gold features, last activity X minutes ago" — that's a single SQL
batch over already-indexed columns.

Endpoint shape::

    GET /api/v1/data/explorer  →  {
        bronze: { file_count, row_count_total, size_gb,
                  last_ingested_at, failed_24h },
        silver: { dataset_count, row_count_total,
                  quality_avg_pct, last_processed_at },
        gold:   { feature_count, row_count_total,
                  last_aggregated_at, stale_count },
        recent: [ { id, layer, name, action, at, status } ]   // last 5
    }

K-1 / K-12: tenant from gateway-trusted ``X-Enterprise-ID`` header.
RLS via ``acquire_for_tenant`` — kaori_app dropped BYPASSRLS so the
filter is also enforced at the row level (Sprint 0.5 cutover).
"""
from __future__ import annotations

import base64
from datetime import datetime, timedelta, timezone
from typing import Optional
from uuid import UUID

import structlog
from fastapi import APIRouter, Header, HTTPException, Path, Query, Request

from ..shared.db import acquire_for_tenant

log = structlog.get_logger()

router = APIRouter()

# Stale = gold_features.computed_at older than 90 days. Matches the
# F-032 cutoff for the gold aggregator (docs/specs/MEDALLION_CONTRACT.md).
STALE_DAYS = 90

# Recent activity strip — small enough to render inline, large enough
# to show the day's pipeline drumbeat.
RECENT_LIMIT = 5

# Map pipeline_runs.status → (layer, vietnamese action label, ui status).
# `failed` / `cancelled` keep the bronze layer as default since those
# occur most commonly during ingest; a failure mid-silver still lands
# here because we don't track per-stage failure granularity yet.
STATUS_MAP: dict[str, tuple[str, str, str]] = {
    "uploading":         ("bronze", "Đang tải lên",         "running"),
    "bronze_complete":   ("bronze", "Đã ingest",            "ok"),
    "schema_review":     ("silver", "Đang xác nhận schema", "running"),
    "silver_complete":   ("silver", "Đã làm sạch",          "ok"),
    "analyzing":         ("gold",   "Đang tổng hợp",        "running"),
    "analysis_complete": ("gold",   "Đã tổng hợp",          "ok"),
    "failed":            ("bronze", "Thất bại",             "fail"),
    "cancelled":         ("bronze", "Đã huỷ",               "fail"),
}


# =========================================================================
# GET /explorer
# =========================================================================

@router.get("/explorer")
async def get_explorer_snapshot(
    request: Request,
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
) -> dict:
    """One-shot snapshot for the /p2/data hub.

    Each layer block is a single small SQL — bronze + silver + gold all
    use indexed enterprise_id columns. The recent-activity strip shares
    the pipeline_runs index. Total cost is well under the 50ms p95
    budget for a hub page.
    """
    async with acquire_for_tenant(x_enterprise_id) as conn:
        # ---- Bronze -----------------------------------------------------
        bronze_row = await conn.fetchrow(
            """
            SELECT
                COUNT(*) AS file_count,
                COALESCE(SUM(row_count), 0) AS row_count_total,
                MAX(created_at) AS last_ingested_at
              FROM bronze_files
             WHERE enterprise_id = $1
            """,
            x_enterprise_id,
        )

        size_row = await conn.fetchrow(
            """
            SELECT COALESCE(SUM(original_size_bytes), 0)::BIGINT AS bytes_total
              FROM pipeline_runs
             WHERE enterprise_id = $1
            """,
            x_enterprise_id,
        )

        failed_24h_row = await conn.fetchrow(
            """
            SELECT COUNT(*) AS failed_24h
              FROM pipeline_runs
             WHERE enterprise_id = $1
               AND status = 'failed'
               AND updated_at > NOW() - INTERVAL '24 hours'
            """,
            x_enterprise_id,
        )

        # ---- Silver -----------------------------------------------------
        silver_row = await conn.fetchrow(
            """
            SELECT
                COUNT(DISTINCT file_id) AS dataset_count,
                COUNT(*)                AS row_count_total,
                AVG(quality_score)      AS quality_avg,
                MAX(created_at)         AS last_processed_at
              FROM silver_rows
             WHERE enterprise_id = $1
            """,
            x_enterprise_id,
        )

        # ---- Gold -------------------------------------------------------
        gold_row = await conn.fetchrow(
            """
            SELECT
                COUNT(*)            AS feature_count,
                MAX(computed_at)    AS last_aggregated_at,
                COUNT(*) FILTER (
                    WHERE computed_at < NOW() - ($2::int * INTERVAL '1 day')
                ) AS stale_count
              FROM gold_features
             WHERE enterprise_id = $1
            """,
            x_enterprise_id,
            STALE_DAYS,
        )

        # ---- Recent activity --------------------------------------------
        recent_rows = await conn.fetch(
            """
            SELECT run_id, filename, status, updated_at
              FROM pipeline_runs
             WHERE enterprise_id = $1
             ORDER BY updated_at DESC
             LIMIT $2
            """,
            x_enterprise_id,
            RECENT_LIMIT,
        )

    bytes_total = int(size_row["bytes_total"] or 0)
    size_gb = round(bytes_total / 1_000_000_000, 4) if bytes_total else 0.0

    quality_avg = silver_row["quality_avg"]
    # quality_score is NUMERIC(5,4) → 0..1 ratio. FE expects %, and 0.0
    # when no silver rows exist (instead of None) so the dashboard tile
    # renders "0.0%" rather than "—".
    quality_pct = round(float(quality_avg) * 100, 1) if quality_avg is not None else 0.0

    return {
        "bronze": {
            "file_count":       int(bronze_row["file_count"] or 0),
            "row_count_total":  int(bronze_row["row_count_total"] or 0),
            "size_gb":          size_gb,
            "last_ingested_at": _iso(bronze_row["last_ingested_at"]),
            "failed_24h":       int(failed_24h_row["failed_24h"] or 0),
        },
        "silver": {
            "dataset_count":     int(silver_row["dataset_count"] or 0),
            "row_count_total":   int(silver_row["row_count_total"] or 0),
            "quality_avg_pct":   quality_pct,
            "last_processed_at": _iso(silver_row["last_processed_at"]),
        },
        "gold": {
            "feature_count":      int(gold_row["feature_count"] or 0),
            "row_count_total":    int(gold_row["feature_count"] or 0),  # 1 row per customer
            "last_aggregated_at": _iso(gold_row["last_aggregated_at"]),
            "stale_count":        int(gold_row["stale_count"] or 0),
        },
        "recent": [_serialise_recent(r) for r in recent_rows],
    }


# =========================================================================
# Helpers
# =========================================================================

def _iso(dt: Optional[datetime]) -> Optional[str]:
    """ISO-8601 in UTC, or None when the column is NULL."""
    if dt is None:
        return None
    return dt.astimezone(timezone.utc).isoformat()


def _serialise_recent(row) -> dict:
    """One pipeline_runs row → recent-activity entry shape (template 14)."""
    layer, action, status = STATUS_MAP.get(
        row["status"],
        ("bronze", row["status"], "ok"),    # safe fallback for unknown statuses
    )
    return {
        "id":     str(row["run_id"]),
        "layer":  layer,
        "name":   row["filename"],
        "action": action,
        "at":     _iso(row["updated_at"]),
        "status": status,
    }


# =========================================================================
# F-NEW3 v1 — Bronze drill-down
# =========================================================================

# Cursor for /data/bronze/files keyset on (created_at DESC, file_id DESC).
# Same pattern as enterprise_pipelines.py.
def _encode_cursor(created_at: datetime, file_id: UUID) -> str:
    raw = f"{created_at.astimezone(timezone.utc).isoformat()}|{file_id}"
    return base64.urlsafe_b64encode(raw.encode("utf-8")).decode("ascii").rstrip("=")


def _decode_cursor(cursor: str) -> tuple[datetime, UUID]:
    pad = "=" * (-len(cursor) % 4)
    try:
        decoded = base64.urlsafe_b64decode((cursor + pad).encode("ascii")).decode("utf-8")
        ts_str, id_str = decoded.split("|", 1)
        return datetime.fromisoformat(ts_str), UUID(id_str)
    except Exception as exc:
        raise HTTPException(status_code=400, detail=f"Invalid cursor: {exc}")


# Pagination defaults — small for the drill-down table (analysts scroll
# rather than scan thousands of files at once). MAX_LIMIT keeps the FE
# from accidentally pulling the whole tenant in one shot.
BRONZE_FILES_DEFAULT_LIMIT = 50
BRONZE_FILES_MAX_LIMIT     = 500

# Sample data (raw_data JSONB) is heavier than file metadata — clamp the
# preview to a sane window so the response stays under 1 MB even for
# wide CSVs.
BRONZE_SAMPLE_DEFAULT_LIMIT = 50
BRONZE_SAMPLE_MAX_LIMIT     = 200


@router.get("/bronze/files")
async def list_bronze_files(
    request: Request,
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
    cursor: Optional[str] = Query(None,
        description="Opaque cursor from prior meta.cursor"),
    limit:  int = Query(BRONZE_FILES_DEFAULT_LIMIT,
                        ge=1, le=BRONZE_FILES_MAX_LIMIT),
):
    """List bronze files for the calling tenant, newest first.

    Each row joins ``bronze_files`` (per-sheet metadata) with the parent
    ``pipeline_runs`` (the upload that produced it) so the FE can show
    "X.csv → Sheet1 (1,200 rows)" without a second round-trip.
    """
    where_parts = ["bf.enterprise_id = $1"]
    params: list = [x_enterprise_id]

    if cursor:
        cursor_ts, cursor_id = _decode_cursor(cursor)
        # Tuple keyset: rows strictly older than the cursor row, breaking
        # ties on file_id. Same pattern as enterprise_pipelines.list.
        where_parts.append(
            f"(bf.created_at, bf.file_id) < (${len(params) + 1}, ${len(params) + 2})"
        )
        params.extend([cursor_ts, cursor_id])

    sql = f"""
        SELECT bf.file_id, bf.run_id, bf.sheet_name, bf.sheet_index,
               bf.detected_purpose, bf.detected_language,
               bf.row_count, bf.col_count, bf.file_format,
               bf.created_at,
               pr.filename AS source_filename,
               pr.status   AS run_status
          FROM bronze_files bf
          JOIN pipeline_runs pr ON pr.run_id = bf.run_id
         WHERE {' AND '.join(where_parts)}
         ORDER BY bf.created_at DESC, bf.file_id DESC
         LIMIT ${len(params) + 1}
    """
    # Fetch limit+1 so we know whether a next page exists without COUNT.
    params.append(limit + 1)
    async with acquire_for_tenant(x_enterprise_id) as conn:
        rows = await conn.fetch(sql, *params)

    has_more  = len(rows) > limit
    page_rows = rows[:limit]

    next_cursor: Optional[str] = None
    if has_more and page_rows:
        last = page_rows[-1]
        next_cursor = _encode_cursor(last["created_at"], last["file_id"])

    return {
        "data": [_serialise_bronze_file(r) for r in page_rows],
        "meta": {
            "cursor":   next_cursor,
            "limit":    limit,
            "count":    len(page_rows),
            "has_more": has_more,
        },
    }


@router.get("/bronze/files/{file_id}/sample")
async def sample_bronze_file(
    request: Request,
    file_id: UUID = Path(..., description="bronze_files.file_id"),
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
    limit: int = Query(BRONZE_SAMPLE_DEFAULT_LIMIT,
                       ge=1, le=BRONZE_SAMPLE_MAX_LIMIT),
):
    """Sample N rows from a bronze file (default 50, max 200).

    K-2 — bronze_rows is append-only and contains the raw upload as
    JSONB. We return the first ``limit`` rows ordered by ``row_index``;
    the FE renders them as a table where columns are inferred from the
    JSON keys of the first row.
    """
    # Tenant guard first — 404 the request before we look up rows so
    # we don't leak existence of files in other tenants.
    async with acquire_for_tenant(x_enterprise_id) as conn:
        meta = await conn.fetchrow(
            """
            SELECT bf.file_id, bf.sheet_name, bf.row_count, bf.col_count,
                   bf.file_format, bf.created_at,
                   pr.filename AS source_filename
              FROM bronze_files bf
              JOIN pipeline_runs pr ON pr.run_id = bf.run_id
             WHERE bf.file_id = $1
               AND bf.enterprise_id = $2
            """,
            file_id, x_enterprise_id,
        )
        if meta is None:
            raise HTTPException(status_code=404, detail=f"Bronze file not found: {file_id}")

        rows = await conn.fetch(
            """
            SELECT row_index, raw_data, row_hash, created_at
              FROM bronze_rows
             WHERE file_id = $1
               AND enterprise_id = $2
             ORDER BY row_index
             LIMIT $3
            """,
            file_id, x_enterprise_id, limit,
        )

    return {
        "data": {
            "file": {
                "file_id":         str(meta["file_id"]),
                "sheet_name":      meta["sheet_name"],
                "row_count":       int(meta["row_count"] or 0),
                "col_count":       int(meta["col_count"] or 0),
                "file_format":     meta["file_format"],
                "source_filename": meta["source_filename"],
                "created_at":      _iso(meta["created_at"]),
            },
            "rows": [_serialise_bronze_row(r) for r in rows],
            "limit": limit,
        }
    }


def _serialise_bronze_file(row) -> dict:
    return {
        "file_id":           str(row["file_id"]),
        "run_id":            str(row["run_id"]),
        "source_filename":   row["source_filename"],
        "run_status":        row["run_status"],
        "sheet_name":        row["sheet_name"],
        "sheet_index":       int(row["sheet_index"] or 0),
        "detected_purpose":  row["detected_purpose"],
        "detected_language": row["detected_language"],
        "row_count":         int(row["row_count"] or 0),
        "col_count":         int(row["col_count"] or 0),
        "file_format":       row["file_format"],
        "created_at":        _iso(row["created_at"]),
    }


def _serialise_bronze_row(row) -> dict:
    """asyncpg returns JSONB columns as Python dicts already."""
    return {
        "row_index":  int(row["row_index"]),
        "raw_data":   row["raw_data"],
        "row_hash":   row["row_hash"],
        "created_at": _iso(row["created_at"]),
    }
