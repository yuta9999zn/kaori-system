"""
Analysis runner — orchestrates multi-template execution on Silver data.
K-8: Silver read once, shared (read-only) across all templates.
"""
import asyncio
import json
import time

import pandas as pd
import structlog

from .template_registry import get_eligible_templates
from .engines.statistical import StatisticalEngine
from .engines.ml import MLEngine
from ...engine.llm_router import llm_router
from ...shared.audit import log_decision
from ...shared.db import acquire_for_tenant, get_pool
from ...shared.kafka_producer import emit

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

    if not analysis_run_id:
        log.error("orchestrator.run.empty_id", run_id=run_id)
        return

    async with acquire_for_tenant(enterprise_id) as conn:
        await conn.execute(
            "UPDATE analysis_runs SET status = 'running', started_at = NOW() "
            "WHERE id = $1::uuid AND enterprise_id = $2::uuid",
            analysis_run_id, enterprise_id,
        )

    # Load Silver data once — shared across all templates (K-8)
    silver_df = await _load_silver(run_id, enterprise_id, pool)
    if silver_df is None or silver_df.empty:
        await _fail_run(analysis_run_id, enterprise_id, "Silver data empty or unavailable", pool)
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

    async with acquire_for_tenant(enterprise_id) as conn:
        await conn.execute("""
            UPDATE analysis_runs
            SET status = $1::text, overview = $2::jsonb, completed_at = NOW()
            WHERE id = $3::uuid AND enterprise_id = $4::uuid
        """, final_status, json.dumps(overview) if overview else None,
            analysis_run_id, enterprise_id)

    # Kafka schema for kaori.pipeline.analysis.complete restricts /status to
    # success|partial|failed; the DB enum uses done|error|running. Map here
    # so the wire contract stays additive-only (Engineering Tenet 8).
    kafka_status = {
        "done": "success",
        "error": "failed",
    }.get(final_status, "partial")
    from ...shared import kafka_topics
    await emit(kafka_topics.PIPELINE_ANALYSIS_COMPLETE, {
        "run_id": run_id,
        "analysis_run_id": analysis_run_id,
        "enterprise_id": enterprise_id,
        "status": kafka_status,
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
        async with acquire_for_tenant(enterprise_id) as conn:
            await conn.execute("""
                INSERT INTO analysis_results
                    (analysis_run_id, enterprise_id, template_id, status, results_payload)
                VALUES ($1::uuid, $2::uuid, $3::text, 'done', $4::jsonb)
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
        async with acquire_for_tenant(enterprise_id) as conn:
            await conn.execute("""
                INSERT INTO analysis_results
                    (analysis_run_id, enterprise_id, template_id, status, error_message)
                VALUES ($1::uuid, $2::uuid, $3::text, 'error', $4::text)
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
    from .template_registry import TEMPLATE_REGISTRY

    template = next((t for t in TEMPLATE_REGISTRY if t.template_id == template_id), None)
    if template is None:
        raise ValueError(f"Unknown template: {template_id}")

    engine = _ENGINES.get(template.model_hint)
    if engine is None:
        raise ValueError(f"No engine for model_hint: {template.model_hint}")

    blocks = await engine.run(template_id, df, config)

    # Append AI narrative — best-effort enrichment (tenet 13: a per-item
    # LLM failure must not discard the computed analytical blocks). When
    # the gateway/model is unavailable the numbers still ship; the
    # narrative block degrades to a notice instead of erroring the run.
    try:
        narrative = await _generate_template_narrative(template_id, blocks, enterprise_id)
        provider, degraded = "qwen", False
    except Exception as exc:  # noqa: BLE001 — narrative is non-critical
        log.warning("orchestrator.template.narrative_degraded",
                    template=template_id, error=str(exc))
        narrative = "Nhận xét AI tạm thời chưa khả dụng — kết quả phân tích bên dưới vẫn đầy đủ."
        provider, degraded = "none", True
    blocks.append({
        "id": "ai_narrative",
        "type": "narrative",
        "text": narrative,
        "provider": provider,
        "degraded": degraded,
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
    """Load Silver rows for this run into a DataFrame.

    Uses acquire_for_tenant so the NOBYPASSRLS policy on silver_rows
    (migration 024) sees app.enterprise_id; otherwise rows fetch returns
    empty even though data is there.
    """
    async with acquire_for_tenant(enterprise_id) as conn:
        rows = await conn.fetch("""
            SELECT row_data
            FROM silver_rows
            WHERE run_id = $1::uuid AND enterprise_id = $2::uuid
            ORDER BY row_index ASC
        """, run_id, enterprise_id)

    if not rows:
        return None
    records = []
    for r in rows:
        rd = r["row_data"]
        if isinstance(rd, str):
            rd = json.loads(rd)
        records.append(rd)
    return _coerce_numeric(pd.DataFrame(records))


def _coerce_numeric(df: pd.DataFrame) -> pd.DataFrame:
    """Type-infer numeric columns on read.

    Silver ``row_data`` is JSONB; the schema dictionary currently types
    every column as ``text`` (no per-field ``data_type`` yet), so numeric
    values land as JSON strings (``"8395"``) and arrive here as object
    dtype. The statistical engines select numeric columns via
    ``select_dtypes(include="number")`` and would otherwise see none.

    This is read-side input hygiene (the same inference ``read_csv`` does),
    NOT a Medallion fallback: we only re-type the Silver we were handed.
    A column is upgraded only when EVERY non-null value parses as a number
    AND no value is a leading-zero string (``"0901234567"`` phone,
    ``"007"`` id) — those stay text so identifiers aren't mangled.
    """
    for col in df.columns:
        if df[col].dtype != object:
            continue
        s = df[col]
        non_null = s[s.notna()].astype(str).str.strip()
        if non_null.empty:
            continue
        # Identifier guard: a multi-char value with a leading zero is an
        # id/phone/zip, never a quantity — keep the whole column as text.
        if non_null.str.match(r"^0\d").any():
            continue
        if pd.to_numeric(non_null, errors="coerce").isna().any():
            continue  # at least one value isn't numeric → leave as text
        df[col] = pd.to_numeric(s, errors="coerce")
    return df


async def _fail_run(analysis_run_id: str, enterprise_id: str, reason: str, pool) -> None:
    async with acquire_for_tenant(enterprise_id) as conn:
        await conn.execute("""
            UPDATE analysis_runs
            SET status = 'error', completed_at = NOW(),
                overview = jsonb_build_object('error', $2::text)
            WHERE id = $1::uuid AND enterprise_id = $3::uuid
        """, analysis_run_id, reason, enterprise_id)
    log.error("orchestrator.run.failed", analysis_run_id=analysis_run_id, reason=reason)
