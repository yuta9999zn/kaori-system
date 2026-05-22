"""Upload router — POST /upload, GET /upload/{run_id}/status"""
import uuid
from typing import Optional
from uuid import UUID

from fastapi import APIRouter, File, Header, HTTPException, Path, UploadFile

from ..data_plane.bronze.ingestor import ingest_file
from ..shared import kafka_producer as kafka
from ..shared.db import acquire_for_tenant, get_pool

router = APIRouter()


@router.post("")
async def upload_file(
    file: UploadFile = File(...),
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
    x_user_id: UUID = Header(..., alias="X-User-ID"),
    x_department_id: Optional[UUID] = Header(None, alias="X-Department-ID"),
    x_branch_id: Optional[UUID] = Header(None, alias="X-Branch-ID"),
    x_source_id: Optional[UUID] = Header(None, alias="X-Source-ID"),
    x_workflow_step_id: Optional[UUID] = Header(None, alias="X-Workflow-Step-ID"),
):
    """Upload a data file (Excel, CSV, ODS, ZIP, SQL).

    Returns run_id for status polling.
    Idempotent: same file hash from same enterprise → returns existing run_id.

    P15-S11 Tuần 8 — dept/branch/source attribution per mig 046-047
    plus optional workflow-card attachment per mig 053.

    Headers:
      - X-Department-ID     optional. Default = enterprise's Marketing default.
      - X-Branch-ID         optional. Default = enterprise's is_default branch.
      - X-Source-ID         optional. Default = the dept's Manual upload source.
      - X-Workflow-Step-ID  optional. When supplied, the upload attaches to that
                            workflow card — Bronze ingestor uses the card's
                            `expected_mapping_template_id` (skips filename-glob
                            guessing) and writes a workflow_step_documents row
                            so the tree viewer shows the file under that card.

    Cross-tenant guard: any supplied ID that doesn't belong to the enterprise
    returns 400.

    Validation: tenant + user headers must be valid UUIDs (FastAPI returns
    422 automatically on malformed values).
    """
    run_id = str(uuid.uuid4())
    try:
        result = await ingest_file(
            file=file,
            run_id=run_id,
            enterprise_id=str(x_enterprise_id),
            uploaded_by=str(x_user_id),
            db_pool=get_pool(),
            kafka_producer=kafka,
            department_id=str(x_department_id) if x_department_id else None,
            branch_id=str(x_branch_id) if x_branch_id else None,
            source_id=str(x_source_id) if x_source_id else None,
            workflow_step_id=str(x_workflow_step_id) if x_workflow_step_id else None,
        )
        return result
    except ValueError as e:
        # MinerU wire-in 2026-05-18 — surface workflow whitelist
        # rejections with the specific error code so the FE can render
        # the friendly Vietnamese copy from MESSAGE_DEFINITIONS.md.
        msg = str(e)
        if "chỉ chấp nhận các loại tài liệu" in msg or "required_document_types" in msg:
            raise HTTPException(
                status_code=400,
                detail={
                    "code":    "USR-ERR-DOC-TYPE-MISMATCH",
                    "message": msg,
                    "hint":    "Kiểm tra danh sách loại tài liệu cho bước này trên trình duyệt workflow.",
                },
            )
        raise HTTPException(status_code=400, detail=str(e))
    except Exception as e:
        import structlog as _sl
        _sl.get_logger().exception("upload.failed", run_id=run_id, error=str(e))
        raise HTTPException(status_code=500, detail="Upload failed")


@router.get("/{run_id}/status")
async def get_upload_status(
    run_id: UUID = Path(..., description="Pipeline run UUID"),
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
):
    """
    Poll pipeline run status. Frontend polls every 2s until status =
    'bronze_complete' or 'failed'.

    Validation: malformed run_id or X-Enterprise-ID returns 422 from
    FastAPI's path/header parser before hitting the handler.
    """
    async with acquire_for_tenant(x_enterprise_id) as conn:
        row = await conn.fetchrow(
            """SELECT run_id, status, filename, detected_language,
                      sheet_count, row_count_bronze, row_count_silver,
                      quality_score, quality_dimensions, error_message
               FROM pipeline_runs
               WHERE run_id = $1 AND enterprise_id = $2""",
            run_id, x_enterprise_id,
        )
    if not row:
        raise HTTPException(status_code=404, detail="Run not found")
    result = dict(row)
    # asyncpg returns JSONB as str — parse so the FE doesn't have to.
    import json as _j
    if isinstance(result.get("quality_dimensions"), str):
        try:
            result["quality_dimensions"] = _j.loads(result["quality_dimensions"])
        except Exception:
            result["quality_dimensions"] = {}
    return result
