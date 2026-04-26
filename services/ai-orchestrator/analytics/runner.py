"""
Analysis runner — orchestrates multi-template execution on Silver data.
K-8: Silver read once, shared (read-only) across all templates.
"""
import asyncio
import json
import time

import pandas as pd
import structlog

from ..analytics.template_registry import get_eligible_templates
from ..analytics.engines.statistical import StatisticalEngine
from ..analytics.engines.ml import MLEngine
from ..engine.llm_router import llm_router
from ..shared.audit import log_decision
from ..shared.db import get_pool
from ..shared.kafka_producer import emit

log = structlog.get_logger()

_ENGINES = {
    "statistical":     StatisticalEngine(),
    "ml_clustering":   MLEngine(mode="clustering"),
    "ml_classification": MLEngine(mode="classification"),
    "ml_regression":   MLEngine(mode="regression"),
}


async def run_analysis_for_run(
    analysis_run_id: str,
    run_id: str,
    enterprise_id: str,
    templates: list[str],
    config: dict,
) -> None:
    pool = get_pool()

    await pool.execute(
        "UPDATE analysis_runs SET status = 'running' WHERE id = $1",
        analysis_run_id,
    )

    # Load Silver data once — shared across all templates (K-8)
    silver_df = await _load_silver(run_id, enterprise_id, pool)
    if silver_df is None or silver_df.empty:
        await _fail_run(analysis_run_id, "Silver data empty or unavailable", pool)
        return

    # Run each template concurrently
    tasks = [
        _run_single_template(
            analysis_run_id=analysis_run_id,
            run_id=run_id,
            enterprise_id=enterprise_id,
            template_id=t,
            silver_df=silver_df,
            config=config.get(t, {}),
            pool=pool,
        )
        for t in templates
    ]
    results = await asyncio.gather(*tasks, return_exceptions=True)

    errors = [str(r) for r in results if isinstance(r, Exception)]
    final_status = "error" if len(errors) == len(templates) else "done"

    # Generate cross-template overview narrative
    overview = None
    if final_status == "done":
        overview = await _generate_overview(templates, silver_df, enterprise_id)

    await pool.execute("""
        UPDATE analysis_runs
        SET status = $1, overview = $2::jsonb, completed_at = NOW()
        WHERE id = $3
    """, final_status, json.dumps(overview) if overview else None, analysis_run_id)

    from ..shared import kafka_topics
    await emit(kafka_topics.PIPELINE_ANALYSIS_COMPLETE, {
        "run_id": run_id,
        "analysis_run_id": analysis_run_id,
        "enterprise_id": enterprise_id,
        "status": final_status,
        "templates": templates,
    })
    log.info("orchestrator.run.finished",
             analysis_run_id=analysis_run_id, status=final_status)


async def _run_single_template(
    analysis_run_id: str,
    run_id: str,
    enterprise_id: str,
    template_id: str,
    silver_df: pd.DataFrame,
    config: dict,
    pool,
) -> None:
    start = time.monotonic()
    try:
        result = await _execute_template(template_id, silver_df, config, enterprise_id)
        elapsed = round(time.monotonic() - start, 2)
        await pool.execute("""
            INSERT INTO analysis_results
                (analysis_run_id, enterprise_id, template_id, status, results_payload)
            VALUES ($1, $2, $3, 'done', $4::jsonb)
        """, analysis_run_id, enterprise_id, template_id, json.dumps(result))
        log.info("orchestrator.template.done",
                 template=template_id, elapsed_s=elapsed)
        # K-6 audit: one row per template execution. Best-effort.
        await log_decision(
            enterprise_id=enterprise_id,
            run_id=run_id,
            decision_type="template_analysis",
            subject=template_id,
            chosen_value="done",
            confidence=1.0,
            method="orchestrator",
            reasoning=f"elapsed_s={elapsed}",
        )
    except Exception as exc:
        log.error("orchestrator.template.error", template=template_id, error=str(exc))
        await pool.execute("""
            INSERT INTO analysis_results
                (analysis_run_id, enterprise_id, template_id, status, error_message)
            VALUES ($1, $2, $3, 'error', $4)
        """, analysis_run_id, enterprise_id, template_id, str(exc))
        # K-6 audit: also log error path so the decision log shows what
        # was attempted, not just successes.
        await log_decision(
            enterprise_id=enterprise_id,
            run_id=run_id,
            decision_type="template_analysis",
            subject=template_id,
            chosen_value="error",
            confidence=0.0,
            method="orchestrator",
            reasoning=str(exc),
        )
        raise


async def _execute_template(
    template_id: str,
    df: pd.DataFrame,
    config: dict,
    enterprise_id: str,
) -> dict:
    """Route template_id to correct engine and return blocks payload."""
    from ..analytics.template_registry import TEMPLATE_REGISTRY

    template = next((t for t in TEMPLATE_REGISTRY if t.template_id == template_id), None)
    if template is None:
        raise ValueError(f"Unknown template: {template_id}")

    engine = _ENGINES.get(template.model_hint)
    if engine is None:
        raise ValueError(f"No engine for model_hint: {template.model_hint}")

    blocks = await engine.run(template_id, df, config)

    # Always append AI narrative block
    narrative = await _generate_template_narrative(template_id, blocks, enterprise_id)
    blocks.append({
        "id": "ai_narrative",
        "type": "narrative",
        "text": narrative,
        "provider": "qwen",
    })
    return {"template_id": template_id, "blocks": blocks}


async def _generate_overview(
    templates: list[str],
    df: pd.DataFrame,
    enterprise_id: str,
) -> dict:
    row_count = len(df)
    col_count = len(df.columns)
    prompt = (
        f"Tóm tắt kết quả phân tích dữ liệu gồm {row_count} hàng, {col_count} cột.\n"
        f"Các phân tích đã chạy: {', '.join(templates)}.\n"
        "Viết 2-3 câu tổng quan ngắn gọn bằng tiếng Việt, "
        "nêu điểm nổi bật nhất từ dữ liệu."
    )
    text = await llm_router.complete(prompt, task="overview_narrative",
                                     enterprise_id=enterprise_id)
    return {
        "templates_run": templates,
        "narrative": text,
        "row_count": row_count,
        "col_count": col_count,
    }


async def _generate_template_narrative(
    template_id: str,
    blocks: list[dict],
    enterprise_id: str,
) -> str:
    summary = " | ".join(
        f"{b.get('title', b['id'])}: {_block_summary(b)}"
        for b in blocks
        if b.get("type") == "stats_card"
    )
    prompt = (
        f"Phân tích '{template_id}' đã hoàn thành. Tóm tắt: {summary or 'Không có dữ liệu tóm tắt.'}.\n"
        "Viết 1-2 câu nhận xét ngắn gọn bằng tiếng Việt."
    )
    return await llm_router.complete(prompt, task="template_narrative",
                                     enterprise_id=enterprise_id)


def _block_summary(block: dict) -> str:
    data = block.get("data", {})
    if isinstance(data, dict):
        return ", ".join(f"{k}={v}" for k, v in list(data.items())[:3])
    return str(data)[:60]


async def _load_silver(
    run_id: str,
    enterprise_id: str,
    pool,
) -> pd.DataFrame | None:
    """Load Silver rows for this run into a DataFrame."""
    rows = await pool.fetch("""
        SELECT row_data
        FROM silver_rows
        WHERE run_id = $1 AND enterprise_id = $2
        ORDER BY row_index ASC
    """, run_id, enterprise_id)

    if not rows:
        return None
    records = [r["row_data"] for r in rows]
    return pd.DataFrame(records)


async def _fail_run(analysis_run_id: str, reason: str, pool) -> None:
    await pool.execute("""
        UPDATE analysis_runs
        SET status = 'error', completed_at = NOW(),
            overview = jsonb_build_object('error', $2)
        WHERE id = $1
    """, analysis_run_id, reason)
    log.error("orchestrator.run.failed", analysis_run_id=analysis_run_id, reason=reason)
