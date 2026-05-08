"""
Bronze Ingestor — wraps existing etl/ingest.py with multi-tenant support.

K-8: Idempotency via SHA-256 file fingerprint.
K-2: Bronze rows are append-only (enforced at DB level via RULE).
"""
import asyncio
import hashlib
import io
import json
import os
import uuid
from pathlib import Path
from typing import Optional

import structlog
from datetime import datetime, timezone
from fastapi import UploadFile

# NB: ``from ...shared.db import acquire_for_tenant`` is intentionally
# NOT done at module scope. Some unit tests (test_unit_whitebox.py) import
# names from this file via ``from bronze.ingestor import ...`` — when the
# top-level package is ``bronze`` (not ``data_pipeline``), the relative
# parent ``..shared`` resolves outside the package and ImportError fires.
# Each function that needs the helper imports it lazily inside the body,
# mirroring the existing pattern for ``..shared.kafka_topics``.

log = structlog.get_logger()


def _publish_status(run_id: str, status: str, **extra) -> None:
    """F-NEW2 — fire a status-transition event for any open SSE subscriber.

    Best-effort: lazy-imports the bus so this module stays importable from
    bare ``import bronze.ingestor`` (test_unit_whitebox path) which can't
    resolve ``..shared.*``. No-ops when nobody is watching (constant-time)."""
    try:
        from ...shared.event_bus import event_bus  # package-style import
    except ImportError:
        try:
            from shared.event_bus import event_bus  # bare-import fallback
        except ImportError:
            return  # event bus not available in this context — skip
    payload = {"run_id": run_id, "status": status,
               "updated_at": datetime.now(timezone.utc).isoformat()}
    payload.update(extra)
    event_bus.publish(run_id, payload)

SUPPORTED_EXTENSIONS = {".xlsx", ".xlsm", ".xlsb", ".xls", ".csv", ".tsv",
                        ".ods", ".zip", ".txt", ".sql"}
MAX_FILE_SIZE_BYTES = int(os.getenv("UPLOAD_MAX_SIZE_MB", 100)) * 1024 * 1024


async def ingest_file(
    file: UploadFile,
    run_id: str,
    enterprise_id: str,
    uploaded_by: str,
    db_pool,
    kafka_producer,
) -> dict:
    """
    Stage 1: Raw file → Bronze landing.

    1. Validate file type + size
    2. Compute SHA-256 (K-8: idempotency)
    3. Check for existing run with same hash (skip if already processed)
    4. Stream parse with existing utils/excel_parser.py logic
    5. Write raw JSONB rows to bronze_rows (append-only)
    6. Emit Kafka event: pipeline.upload.received
    """
    ext = Path(file.filename or "").suffix.lower()
    if ext not in SUPPORTED_EXTENSIONS:
        raise ValueError(f"Unsupported file type: {ext}. Supported: {', '.join(SUPPORTED_EXTENSIONS)}")

    # Read file content (chunked to avoid memory issues)
    content = await _read_chunked(file)

    if len(content) > MAX_FILE_SIZE_BYTES:
        raise ValueError(f"File too large: {len(content) / 1024 / 1024:.1f}MB (max {MAX_FILE_SIZE_BYTES // 1024 // 1024}MB)")

    sha256 = hashlib.sha256(content).hexdigest()

    log.info("pipeline.ingest.start",
             run_id=run_id,
             enterprise_id=enterprise_id,
             filename=file.filename,
             size_bytes=len(content),
             sha256=sha256[:16] + "...")

    # K-8: Check idempotency. Migration 024 cutover — acquire_for_tenant
    # sets app.enterprise_id so pipeline_runs RLS resolves under
    # NOBYPASSRLS. The application-level WHERE enterprise_id stays for
    # belt-and-suspenders + lint-friendliness.
    from ...shared.db import acquire_for_tenant
    async with acquire_for_tenant(enterprise_id) as conn:
        existing = await conn.fetchval(
            """SELECT run_id FROM pipeline_runs
               WHERE enterprise_id = $1 AND file_sha256 = $2
               AND status NOT IN ('failed', 'cancelled')
               LIMIT 1""",
            uuid.UUID(enterprise_id), sha256
        )
        if existing:
            log.info("pipeline.ingest.skip_duplicate", existing_run_id=str(existing))
            return {"run_id": str(existing), "status": "duplicate", "sha256": sha256}

        # Create pipeline_run record
        await conn.execute(
            """INSERT INTO pipeline_runs
               (run_id, enterprise_id, uploaded_by, filename, original_size_bytes,
                file_sha256, mime_type, status)
               VALUES ($1, $2, $3, $4, $5, $6, $7, 'uploading')""",
            uuid.UUID(run_id),
            uuid.UUID(enterprise_id),
            uuid.UUID(uploaded_by),
            file.filename,
            len(content),
            sha256,
            _guess_mime(ext),
        )

    # Parse in background (don't block upload response)
    asyncio.create_task(
        _parse_and_land(content, ext, run_id, enterprise_id, file.filename, db_pool, kafka_producer)
    )

    # Emit upload received event
    from ...shared import kafka_topics
    await kafka_producer.send_event(kafka_topics.PIPELINE_UPLOAD_RECEIVED, {
        "run_id": run_id,
        "enterprise_id": enterprise_id,
        "filename": file.filename,
        "sha256": sha256,
        "size_bytes": len(content),
    })

    return {"run_id": run_id, "status": "uploading", "sha256": sha256}


async def _parse_and_land(content: bytes, ext: str, run_id: str, enterprise_id: str,
                           filename: str, db_pool, kafka_producer):
    """Parse file using existing utils/excel_parser.py and land to bronze_rows."""
    try:
        # Import existing Kaori ETL utilities
        from utils.excel_parser import ExcelParser

        parser = ExcelParser()
        sheets = parser.parse(io.BytesIO(content), filename=filename)

        total_rows = 0
        # Migration 024 cutover — INSERTs into bronze_files / bronze_rows
        # have to satisfy RLS WITH-CHECK under NOBYPASSRLS. acquire_for_tenant
        # sets app.enterprise_id so the policy resolves. The explicit
        # enterprise_id column in each INSERT VALUES list also stays —
        # makes the row tenant-correct independent of the GUC.
        from ...shared.db import acquire_for_tenant
        async with acquire_for_tenant(enterprise_id) as conn:
            for sheet_idx, sheet_data in enumerate(sheets):
                file_id = str(uuid.uuid4())
                await conn.execute(
                    """INSERT INTO bronze_files
                       (file_id, run_id, enterprise_id, sheet_name, sheet_index,
                        detected_purpose, detected_language, header_row,
                        row_count, col_count, file_format, metadata)
                       VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12::jsonb)""",
                    uuid.UUID(file_id),
                    uuid.UUID(run_id),
                    uuid.UUID(enterprise_id),
                    sheet_data.get("sheet_name"),
                    sheet_idx,
                    sheet_data.get("purpose"),
                    sheet_data.get("language"),
                    sheet_data.get("header_row", 0),
                    len(sheet_data.get("rows", [])),
                    sheet_data.get("col_count", 0),
                    ext.lstrip("."),
                    '{}',
                )

                # Insert raw rows (K-2: append-only)
                rows = sheet_data.get("rows", [])
                for row_idx, row in enumerate(rows):
                    row_hash = hashlib.sha256(str(sorted(row.items())).encode()).hexdigest()
                    await conn.execute(
                        """INSERT INTO bronze_rows
                           (file_id, enterprise_id, row_index, raw_data, row_hash)
                           VALUES ($1, $2, $3, $4::jsonb, $5)""",
                        uuid.UUID(file_id),
                        uuid.UUID(enterprise_id),
                        row_idx,
                        json.dumps(row),
                        row_hash,
                    )
                total_rows += len(rows)

            # Update run status. Migration 024 cutover — bare db_pool.acquire()
            # in this branch does NOT set app.enterprise_id, so under NOBYPASSRLS
            # the RLS policy on pipeline_runs would silently update 0 rows when
            # filtering by run_id alone. Tightening to AND enterprise_id=$5
            # makes the predicate self-sufficient regardless of whether the
            # connection has a GUC set; mirrors the exception-handler fix
            # already in place at line ~213.
            detected_lang = sheets[0].get("language", "unknown") if sheets else "unknown"
            await conn.execute(
                """UPDATE pipeline_runs
                   SET status = 'bronze_complete', row_count_bronze = $1,
                       detected_language = $2, sheet_count = $3, updated_at = NOW()
                   WHERE run_id = $4 AND enterprise_id = $5""",
                total_rows, detected_lang, len(sheets),
                uuid.UUID(run_id), uuid.UUID(enterprise_id),
            )

        _publish_status(run_id, "bronze_complete",
                        row_count_bronze=total_rows,
                        sheet_count=len(sheets))

        from ...shared import kafka_topics
        await kafka_producer.send_event(kafka_topics.PIPELINE_BRONZE_COMPLETE, {
            "run_id": run_id,
            "enterprise_id": enterprise_id,
            "row_count": total_rows,
            "detected_lang": detected_lang,
            "sheet_count": len(sheets),
        })

        # Log event names use snake_case (pipeline.bronze_complete) so they
        # don't collide with the kaori.pipeline.bronze.complete topic name —
        # arch-guards G2 lints any "pipeline.X.Y" literal as a possible
        # legacy Kafka topic.
        log.info("pipeline.bronze_complete", run_id=run_id, rows=total_rows)

    except Exception as e:
        log.error("pipeline.bronze_failed", run_id=run_id, error=str(e))
        # Migration 024 cutover — UPDATE on pipeline_runs requires either
        # the RLS GUC OR a bypass role. acquire_for_tenant gives us the GUC
        # cleanly. Catch a second failure here so a downstream Postgres
        # outage doesn't mask the original parser exception (the structlog
        # error above is already published).
        try:
            from ...shared.db import acquire_for_tenant
            async with acquire_for_tenant(enterprise_id) as conn:
                await conn.execute(
                    "UPDATE pipeline_runs SET status='failed', error_message=$1 "
                    "WHERE run_id=$2 AND enterprise_id=$3",
                    str(e), uuid.UUID(run_id), uuid.UUID(enterprise_id),
                )
        except Exception as inner:
            log.error("pipeline.bronze_failed.update_skipped",
                      run_id=run_id, error=str(inner))
        _publish_status(run_id, "failed", error_message=str(e))


async def _read_chunked(file: UploadFile, chunk_size: int = 1024 * 1024) -> bytes:
    """Read file in chunks to avoid memory spike on large files."""
    chunks = []
    total = 0
    while True:
        chunk = await file.read(chunk_size)
        if not chunk:
            break
        total += len(chunk)
        if total > MAX_FILE_SIZE_BYTES:
            raise ValueError("File too large")
        chunks.append(chunk)
    return b"".join(chunks)


def _guess_mime(ext: str) -> str:
    return {
        ".xlsx": "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ".xls": "application/vnd.ms-excel",
        ".csv": "text/csv",
        ".tsv": "text/tab-separated-values",
        ".ods": "application/vnd.oasis.opendocument.spreadsheet",
        ".zip": "application/zip",
        ".sql": "application/sql",
    }.get(ext, "application/octet-stream")
