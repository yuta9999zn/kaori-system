"""Upload router — POST /upload, GET /upload/{run_id}/status"""
import uuid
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
):
    """
    Upload a data file (Excel, CSV, ODS, ZIP, SQL).
    Returns run_id for status polling.
    Idempotent: same file hash from same enterprise → returns existing run_id.

    Validation: tenant + user headers must be valid UUIDs (FastAPI returns
    422 automatically on malformed values — no manual try/except needed).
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
        )
        return result
    except ValueError as e:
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
                      sheet_count, row_count_bronze, quality_score, error_message
               FROM pipeline_runs
               WHERE run_id = $1 AND enterprise_id = $2""",
            run_id, x_enterprise_id,
        )
    if not row:
        raise HTTPException(status_code=404, detail="Run not found")
    return dict(row)
