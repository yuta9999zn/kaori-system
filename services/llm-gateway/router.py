"""
POST /v1/infer — the public contract for the LLM gateway.

The implementation is a thin compose of:
  routing.resolve_model  — task → (model_id, method)
  providers.invoke       — actually dispatch (stub today)

All other concerns (semantic cache, token budget, audit, PII) are
explicit TODOs in the response so it's clear what the cutover phase
fills in.
"""
from __future__ import annotations

import time

import structlog
from fastapi import APIRouter, HTTPException

from .db import get_pool
from .models import InferRequest, InferResponse, TokenUsage
from . import providers, routing

log = structlog.get_logger()

router = APIRouter()


@router.post("/v1/infer", response_model=InferResponse)
async def infer(req: InferRequest) -> InferResponse:
    pool = get_pool()
    started = time.monotonic()

    try:
        model_id, method = await routing.resolve_model(
            pool,
            task=req.task,
            consent_external=req.consent_external,
            model_hint=req.model_hint,
        )
    except Exception as exc:
        log.error("llm_gateway.routing_failed", task=req.task, error=str(exc))
        raise HTTPException(status_code=500, detail="routing failed") from exc

    # TODO(P-1 cutover): semantic cache lookup keyed by (task, prompt)
    # before dispatch. Sets cache_hit=True and skips provider call.
    cache_hit = False

    # TODO(P-1 cutover): per-tenant token budget check against
    # enterprise_id. 429 Too Many Requests if exceeded.

    completion = await providers.invoke(
        model_id=model_id,
        method=method,
        prompt=req.prompt,
        max_tokens=req.max_tokens,
    )

    # TODO(P-1 cutover): write decision_audit_log row (K-6) for every
    # call. The audit helper already exists in
    # ai-orchestrator/shared/audit.py — mirror or move it here.

    latency_ms = int((time.monotonic() - started) * 1000)
    return InferResponse(
        completion=completion,
        model_used=model_id,
        method=method,
        cache_hit=cache_hit,
        tokens=TokenUsage(
            prompt_chars=len(req.prompt),
            completion_chars=len(completion),
        ),
        latency_ms=latency_ms,
    )
