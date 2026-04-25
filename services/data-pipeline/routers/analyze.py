"""Analyze router — POST /analyze"""
import json
import uuid
from fastapi import APIRouter, Header, HTTPException
from pydantic import BaseModel

from ..shared.db import get_pool
from ..shared.kafka_producer import emit

router = APIRouter()


class AnalyzeRequest(BaseModel):
    run_id: str
    templates: list[str]
    config: dict = {}
    consent_external_ai: bool = False


@router.post("")
async def trigger_analysis(
    req: AnalyzeRequest,
    x_enterprise_id: str = Header(..., alias="X-Enterprise-ID"),
    x_user_id: str = Header(..., alias="X-User-ID"),
):
    """
    Create an analysis_run (multi-template batch) and emit pipeline.silver.complete
    so the ai-orchestrator picks it up.
    """
    pool = get_pool()
    enterprise_uuid = uuid.UUID(x_enterprise_id)
    run_uuid = uuid.UUID(req.run_id)

    async with pool.acquire() as conn:
        run = await conn.fetchrow(
            "SELECT status FROM pipeline_runs WHERE run_id=$1 AND enterprise_id=$2",
            run_uuid, enterprise_uuid
        )
        if not run or run["status"] not in ("silver_complete", "analysis_complete"):
            raise HTTPException(400, "Run must be in silver_complete status")

        row = await conn.fetchrow(
            """INSERT INTO analysis_runs
               (enterprise_id, run_id, templates, config)
               VALUES ($1, $2, $3, $4::jsonb)
               RETURNING id""",
            enterprise_uuid,
            run_uuid,
            req.templates,
            json.dumps(req.config),
        )
        analysis_run_id = str(row["id"])

        await conn.execute(
            "UPDATE pipeline_runs SET status='analysis_running', updated_at=NOW() WHERE run_id=$1",
            run_uuid
        )

    from ..shared import kafka_topics
    await emit(kafka_topics.PIPELINE_SILVER_COMPLETE, {
        "run_id": req.run_id,
        "enterprise_id": x_enterprise_id,
        "analysis_run_id": analysis_run_id,
        "consent_external_ai": req.consent_external_ai,
    })

    return {"run_id": req.run_id, "analysis_run_id": analysis_run_id}
