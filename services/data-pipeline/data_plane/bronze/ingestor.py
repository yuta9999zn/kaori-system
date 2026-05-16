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
    department_id: Optional[str] = None,
    branch_id: Optional[str] = None,
    source_id: Optional[str] = None,
    workflow_step_id: Optional[str] = None,
) -> dict:
    """Stage 1: Raw file → Bronze landing.

    1. Validate file type + size
    2. Compute SHA-256 (K-8: idempotency)
    3. Resolve branch/dept/source via org_resolver (defaults filled in)
    4. Check for existing run with same hash (skip if already processed)
    5. Stream parse with existing utils/excel_parser.py logic
    6. Write raw JSONB rows to bronze_rows (append-only) with attribution
    7. Auto-match a mapping_template by filename glob → returned to FE
    8. Emit Kafka event: pipeline.upload.received

    The returned dict carries `matched_template` when an active template
    matched on (enterprise, source, filename glob). FE uses it to pre-fill
    Stage 2C column mapping confirmation.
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
    from ...shared.org_resolver import resolve_org_attribution, match_mapping_template
    workflow_step_row = None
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

        # P15-S11 Tuần 8 — workflow card attachment. When caller routes
        # the upload through a workflow step, the card overrides dept +
        # mapping_template auto-match. Validate the step belongs to the
        # enterprise before trusting any of its values.
        if workflow_step_id is not None:
            # branch_id lives on workflows (mig 053), not workflow_nodes
            # (mig 053 + 058 — workflow_nodes carries dept-level scope only
            # because cards inherit branch from the parent workflow). Join
            # so the upload picks up the workflow's branch context when the
            # card itself doesn't have one.
            workflow_step_row = await conn.fetchrow(
                """SELECT n.node_id, n.workflow_id, n.department_id,
                          w.branch_id, w.workspace_id,
                          n.expected_mapping_template_id, n.title
                   FROM workflow_nodes n
                   JOIN workflows w ON w.workflow_id = n.workflow_id
                   WHERE n.node_id = $1 AND n.enterprise_id = $2""",
                uuid.UUID(workflow_step_id), uuid.UUID(enterprise_id),
            )
            if workflow_step_row is None:
                raise ValueError(
                    f"X-Workflow-Step-ID {workflow_step_id} does not belong to enterprise"
                )
            # Card's dept overrides explicit X-Department-ID if mismatch —
            # the card is the source of truth for attribution when caller
            # has chosen a workflow context.
            department_id = str(workflow_step_row["department_id"])
            if workflow_step_row["branch_id"] is not None and branch_id is None:
                branch_id = str(workflow_step_row["branch_id"])

        # P15-S11 Tuần 8 — resolve dept/branch/source. Defaults filled when
        # caller didn't supply (legacy clients + Pipeline Wizard pre-step-1).
        # Raises ValueError if any caller-supplied ID escapes the enterprise.
        org = await resolve_org_attribution(
            conn,
            enterprise_id,
            branch_id=branch_id,
            department_id=department_id,
            source_id=source_id,
        )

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

        # Auto-match mapping template — card's expected_mapping_template_id
        # wins if supplied (skips Stage 2C guessing); otherwise filename glob
        # under the resolved source.
        matched = None
        if workflow_step_row and workflow_step_row["expected_mapping_template_id"]:
            tpl_id = workflow_step_row["expected_mapping_template_id"]
            matched_row = await conn.fetchrow(
                """SELECT template_id, name, file_pattern, file_kind,
                          column_mapping, domain, confirmed_count, last_used_at
                   FROM mapping_templates
                   WHERE template_id = $1 AND enterprise_id = $2 AND is_active = TRUE""",
                tpl_id, uuid.UUID(enterprise_id),
            )
            if matched_row:
                matched = dict(matched_row)
        if matched is None:
            matched = await match_mapping_template(
                conn,
                enterprise_id,
                org["source_id"],
                file.filename or "",
            )

    # Parse in background (don't block upload response). Attribution IDs
    # propagate so bronze_files + bronze_rows inserts carry them.
    asyncio.create_task(
        _parse_and_land(
            content, ext, run_id, enterprise_id, file.filename,
            db_pool, kafka_producer,
            branch_id=str(org["branch_id"]),
            department_id=str(org["department_id"]),
            source_id=str(org["source_id"]),
            workflow_step_id=workflow_step_id,
            workflow_id=str(workflow_step_row["workflow_id"]) if workflow_step_row else None,
            workspace_id=str(workflow_step_row["workspace_id"]) if workflow_step_row else None,
            uploaded_by=uploaded_by,
        )
    )

    # Emit upload received event
    from ...shared import kafka_topics
    await kafka_producer.send_event(kafka_topics.PIPELINE_UPLOAD_RECEIVED, {
        "run_id": run_id,
        "enterprise_id": enterprise_id,
        "filename": file.filename,
        "sha256": sha256,
        "size_bytes": len(content),
        "department_id": str(org["department_id"]),
        "branch_id": str(org["branch_id"]),
        "source_id": str(org["source_id"]),
        "workflow_step_id": workflow_step_id,
    })

    response = {
        "run_id":        run_id,
        "status":        "uploading",
        "sha256":        sha256,
        "department_id": str(org["department_id"]),
        "branch_id":     str(org["branch_id"]),
        "source_id":     str(org["source_id"]),
    }
    if workflow_step_row is not None:
        response["workflow_step_id"] = str(workflow_step_row["node_id"])
        response["workflow_id"] = str(workflow_step_row["workflow_id"])
        response["workflow_step_title"] = workflow_step_row["title"]
    if matched:
        response["matched_template"] = _serialize_matched_template(matched)
    return response


def _serialize_matched_template(row: dict) -> dict:
    """Convert asyncpg row (or dict) to JSON-safe payload for the FE."""
    last_used = row.get("last_used_at")
    return {
        "template_id":     str(row["template_id"]),
        "name":            row["name"],
        "file_pattern":    row["file_pattern"],
        "file_kind":       row["file_kind"],
        "column_mapping":  row["column_mapping"],
        "domain":          row.get("domain"),
        "confirmed_count": row.get("confirmed_count", 0),
        "last_used_at":    last_used.isoformat() if last_used else None,
    }


async def _parse_and_land(content: bytes, ext: str, run_id: str, enterprise_id: str,
                           filename: str, db_pool, kafka_producer,
                           branch_id: Optional[str] = None,
                           department_id: Optional[str] = None,
                           source_id: Optional[str] = None,
                           workflow_step_id: Optional[str] = None,
                           workflow_id: Optional[str] = None,
                           workspace_id: Optional[str] = None,
                           uploaded_by: Optional[str] = None):
    """Parse file using existing utils/excel_parser.py and land to bronze_rows.

    P15-S11 Tuần 8 — attribution columns (branch_id, department_id,
    source_id) propagate from the upload handler. The columns are
    NULLABLE during Build Week (see mig 047 TODO Tuần 8); when callers
    omit them the rows land without attribution and the FE falls back to
    showing them under "Unattributed" in the Data Explorer.
    """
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
        br_uuid   = uuid.UUID(branch_id)     if branch_id     else None
        dept_uuid = uuid.UUID(department_id) if department_id else None
        src_uuid  = uuid.UUID(source_id)     if source_id     else None
        async with acquire_for_tenant(enterprise_id) as conn:
            for sheet_idx, sheet_data in enumerate(sheets):
                file_id = str(uuid.uuid4())
                await conn.execute(
                    """INSERT INTO bronze_files
                       (file_id, run_id, enterprise_id, sheet_name, sheet_index,
                        detected_purpose, detected_language, header_row,
                        row_count, col_count, file_format, metadata,
                        branch_id, department_id, source_id)
                       VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12::jsonb,
                               $13, $14, $15)""",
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
                    br_uuid,
                    dept_uuid,
                    src_uuid,
                )

                # P15-S11 Tuần 8 — workflow card attachment. When upload
                # routed through X-Workflow-Step-ID, link each bronze_file
                # to that card so the tree viewer can list it (mig 053).
                if workflow_step_id and workflow_id:
                    # workspace_id is NOT NULL on workflow_step_documents
                    # since mig 059 (workspace-scoped workflows). The
                    # value comes from the caller's workflows.workspace_id
                    # joined in ingest_file() above.
                    await conn.execute(
                        """INSERT INTO workflow_step_documents
                              (workflow_id, node_id, file_id, enterprise_id,
                               department_id, workspace_id, document_kind,
                               uploaded_by, uploaded_at)
                           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, NOW())
                           ON CONFLICT (workflow_id, node_id, file_id) DO NOTHING""",
                        uuid.UUID(workflow_id),
                        uuid.UUID(workflow_step_id),
                        uuid.UUID(file_id),
                        uuid.UUID(enterprise_id),
                        dept_uuid,
                        uuid.UUID(workspace_id) if workspace_id else None,
                        ext.lstrip("."),
                        uuid.UUID(uploaded_by) if uploaded_by else None,
                    )

                # Insert raw rows (K-2: append-only)
                rows = sheet_data.get("rows", [])
                for row_idx, row in enumerate(rows):
                    row_hash = hashlib.sha256(str(sorted(row.items())).encode()).hexdigest()
                    await conn.execute(
                        """INSERT INTO bronze_rows
                           (file_id, enterprise_id, row_index, raw_data, row_hash,
                            branch_id, department_id, source_id)
                           VALUES ($1, $2, $3, $4::jsonb, $5, $6, $7, $8)""",
                        uuid.UUID(file_id),
                        uuid.UUID(enterprise_id),
                        row_idx,
                        json.dumps(row),
                        row_hash,
                        br_uuid,
                        dept_uuid,
                        src_uuid,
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
        # Gap 4 — when the upload is attached to a workflow step, include
        # the workflow/step/dept identifiers in the bronze_complete event
        # so the ai-orchestrator KPI handler can fire compute_kpi without
        # an extra round-trip to look them up by run_id.
        bronze_payload = {
            "run_id": run_id,
            "enterprise_id": enterprise_id,
            "row_count": total_rows,
            "detected_lang": detected_lang,
            "sheet_count": len(sheets),
        }
        if workflow_step_id and workflow_id:
            bronze_payload["workflow_id"]      = workflow_id
            bronze_payload["workflow_step_id"] = workflow_step_id
            if department_id:
                bronze_payload["department_id"] = department_id
            if branch_id:
                bronze_payload["branch_id"] = branch_id
            if uploaded_by:
                bronze_payload["uploaded_by"] = uploaded_by
        await kafka_producer.send_event(
            kafka_topics.PIPELINE_BRONZE_COMPLETE, bronze_payload,
        )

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
