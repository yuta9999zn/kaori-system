"""Results router — GET /results/{run_id}"""
import uuid
from fastapi import APIRouter, Header, HTTPException
from ..shared.db import get_pool

router = APIRouter()


@router.get("/{run_id}")
async def get_results(
    run_id: str,
    x_enterprise_id: str = Header(..., alias="X-Enterprise-ID"),
):
    """Get all analysis results for a pipeline run."""
    pool = get_pool()
    async with pool.acquire() as conn:
        analyses = await conn.fetch(
            """SELECT ar.analysis_id, ar.template, ar.status,
                      ar.model_used, ar.llm_provider, ar.completed_at
               FROM analysis_runs ar
               WHERE ar.run_id = $1 AND ar.enterprise_id = $2
               ORDER BY ar.created_at""",
            uuid.UUID(run_id), uuid.UUID(x_enterprise_id)
        )
        results = []
        for analysis in analyses:
            result_rows = await conn.fetch(
                """SELECT result_type, chart_kind, data_shape, payload, display_order
                   FROM analysis_results
                   WHERE analysis_id = $1
                   ORDER BY display_order""",
                analysis["analysis_id"]
            )
            import json
            results.append({
                "analysis_id": str(analysis["analysis_id"]),
                "template": analysis["template"],
                "status": analysis["status"],
                "model_used": analysis["model_used"],
                "completed_at": analysis["completed_at"].isoformat() if analysis["completed_at"] else None,
                "results": [
                    {**dict(r), "payload": json.loads(r["payload"])
                     if isinstance(r["payload"], str) else r["payload"]}
                    for r in result_rows
                ],
            })

    return {"run_id": run_id, "analyses": results}
