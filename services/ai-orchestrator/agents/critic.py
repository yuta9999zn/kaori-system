"""
Critic agent — single LLM call that reviews the executor transcript
and emits a verdict (accept / replan / escalate).

Same plumbing as the planner (``llm_router.complete_structured`` with
output_schema) but a different prompt + output shape. Critic prompt
is workflow-defined (workflows.py renders plan + transcript into a
review request).

Hard cap on critic loops is enforced by the orchestrator's MAX_REPLAN,
not here — the critic just emits action='replan' when it thinks
another planner round would help. The orchestrator decides whether
to actually obey.
"""
from __future__ import annotations

import structlog

from ..engine.llm_router import llm_router
from .schemas import CriticVerdict, Plan, TranscriptEntry
from .workflows import Workflow

log = structlog.get_logger()


CRITIC_OUTPUT_SCHEMA: dict = {
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "type": "object",
    "additionalProperties": False,
    "required": ["action", "reason"],
    "properties": {
        "action": {
            "type": "string",
            "enum": ["accept", "replan", "escalate"],
        },
        "reason": {
            "type": "string",
            "minLength": 1,
            "maxLength": 1500,
        },
        "issues": {
            "type": "array",
            "maxItems": 10,
            "items": {
                "type": "string",
                "maxLength": 200,
            },
        },
    },
}


async def review_session(
    *,
    workflow: Workflow,
    input: dict,
    plan: Plan,
    transcripts: list[TranscriptEntry],
    enterprise_id: str,
) -> CriticVerdict:
    """Run the critic LLM call. Returns parsed CriticVerdict.

    The transcript passed in includes the planner row (step_index=0)
    + every executor row, so the critic sees the full run. It does
    NOT see its own previous verdicts (Phase 2.7 — pass replan
    history when MAX_REPLAN > 1 once the prompt budget allows).
    """
    user_prompt = workflow.critic_prompt(plan, transcripts, input)

    log.info(
        "agents.critic.started",
        workflow_id=workflow.workflow_id,
        enterprise_id=enterprise_id,
        prompt_chars=len(user_prompt),
        transcript_steps=len(transcripts),
    )

    parsed = await llm_router.complete_structured(
        prompt=user_prompt,
        task=f"agent.critic.{workflow.workflow_id}",
        output_schema=CRITIC_OUTPUT_SCHEMA,
        consent_external=False,   # K-4 — Qwen local
        enterprise_id=enterprise_id,
        max_tokens=1500,
    )

    verdict = CriticVerdict.model_validate(parsed)

    log.info(
        "agents.critic.completed",
        workflow_id=workflow.workflow_id,
        action=verdict.action,
        issue_count=len(verdict.issues),
    )

    return verdict
