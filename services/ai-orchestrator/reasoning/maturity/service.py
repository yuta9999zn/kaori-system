"""Orchestrate một kỳ đánh giá sức khoẻ: evidence → 5 trục → stage →
narrative (best-effort) → persist.

Chạy nền qua ``shared/tasks.spawn`` từ router; mọi lối thoát phải đưa
row về terminal state ('done'/'error') — bài học run mồ côi GĐ0
(c9c00395): except Exception + CancelledError đều release.
"""
from __future__ import annotations

import asyncio
import json

import structlog

from ...shared.db import acquire_for_tenant
from . import evidence, narrative, scorer

log = structlog.get_logger()


def _score_axes(bundle: dict) -> list[dict]:
    churn = bundle["churn_counts"]
    return [
        scorer.score_revenue(bundle["revenue_monthly"]),
        scorer.score_customer(churn["high"], churn["medium"], churn["low"]),
        scorer.score_data_quality(bundle["quality_scores"]),
        scorer.score_knowledge(bundle["kb_docs"], bundle["kb_coverage"]),
        scorer.score_operations(bundle["ops"]),
    ]


async def _persist_done(enterprise_id: str, assessment_id: str, *,
                        stage, axes, text, suggestions, overall) -> None:
    async with acquire_for_tenant(enterprise_id) as conn:
        await conn.execute(
            """UPDATE maturity_assessments
                  SET status = $2, scores = $3::jsonb, stage = $4,
                      narrative = $5, suggestions = $6::jsonb,
                      overall_score = $7, completed_at = NOW()
                WHERE id = $1::uuid""",
            assessment_id, "done",
            json.dumps(axes, ensure_ascii=False), stage, text,
            json.dumps(suggestions, ensure_ascii=False), overall,
        )


async def _persist_error(enterprise_id: str, assessment_id: str, reason: str) -> None:
    try:
        async with acquire_for_tenant(enterprise_id) as conn:
            await conn.execute(
                """UPDATE maturity_assessments
                      SET status = 'error', error_message = $2,
                          completed_at = NOW()
                    WHERE id = $1::uuid""",
                assessment_id, reason[:500],
            )
    except Exception:  # noqa: BLE001 — release là best-effort (pool đang đóng?)
        log.warning("maturity.error_release_failed",
                    assessment_id=assessment_id)


async def run_assessment(assessment_id: str, enterprise_id: str) -> None:
    try:
        async with acquire_for_tenant(enterprise_id) as conn:
            bundle = await evidence.build_evidence(conn, enterprise_id)

        axes = _score_axes(bundle)
        stage = scorer.stage_for(axes)
        overall = scorer.overall_score(axes)
        suggestions = narrative.build_suggestions(axes)
        text = await narrative.write_narrative(axes, stage, enterprise_id)

        await _persist_done(enterprise_id, assessment_id,
                            stage=stage, axes=axes, text=text,
                            suggestions=suggestions, overall=overall)
        log.info("maturity.assessment.done",
                 assessment_id=assessment_id, stage=stage, overall=overall,
                 sufficient_axes=sum(1 for a in axes if not a["insufficient"]))
    except asyncio.CancelledError:
        log.warning("maturity.assessment.cancelled",
                    assessment_id=assessment_id)
        await _persist_error(enterprise_id, assessment_id,
                             "Đánh giá bị gián đoạn do worker dừng — chạy lại.")
        raise
    except Exception as exc:  # noqa: BLE001 — không được treo 'running'
        reason = str(exc) or type(exc).__name__
        log.exception("maturity.assessment.crashed",
                      assessment_id=assessment_id, error=reason)
        await _persist_error(enterprise_id, assessment_id,
                             f"Lỗi khi đánh giá: {reason}")
