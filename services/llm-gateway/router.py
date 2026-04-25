"""
POST /v1/infer — public LLM dispatch endpoint.

Pipeline per request:
  1. Resolve model         routing.resolve_model
  2. PII-redact for ext.   pii.redact (K-5; only when method=external)
  3. Dispatch              providers.invoke
  4. Audit                 audit.log_decision (K-6, best-effort)
  5. Return InferResponse

Two non-fatal fallbacks:
  - external method requested but no API key configured → providers
    quietly downgrade to internal Ollama and surface that in
    ``model_used``.
  - audit.log_decision swallows its own DB errors so a downed audit
    table never breaks an LLM response.

Deliberately not in this PR (P-1 follow-ups):
  - Semantic cache lookup (cache_hit currently always False).
  - Per-tenant token budget enforcement.
"""
from __future__ import annotations

import time

import structlog
from fastapi import APIRouter, HTTPException

from . import audit, pii, providers, routing
from .db import get_pool
from .models import InferRequest, InferResponse, TokenUsage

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

    # K-5: PII never crosses the public-internet boundary.
    prompt_for_provider = pii.redact(req.prompt) if method == "external" else req.prompt

    # TODO(follow-up): Redis-backed semantic cache lookup keyed by
    # (task, sha256(prompt_for_provider)). Sets cache_hit=True and
    # skips the provider call.
    cache_hit = False

    try:
        completion, model_used = await providers.invoke(
            model_id=model_id,
            method=method,
            prompt=prompt_for_provider,
            max_tokens=req.max_tokens,
        )
    except Exception as exc:
        log.error(
            "llm_gateway.provider_failed",
            model=model_id,
            method=method,
            error=str(exc),
        )
        raise HTTPException(status_code=502, detail="upstream LLM call failed") from exc

    latency_ms = int((time.monotonic() - started) * 1000)

    # K-6: best-effort audit. log_decision logs DB errors and returns
    # without raising — primary path must not fail on audit miss.
    await audit.log_decision(
        pool,
        enterprise_id=str(req.enterprise_id),
        run_id=str(req.run_id) if req.run_id else None,
        decision_type="llm_call",
        subject=req.task,
        chosen_value=completion,
        method=method,
        llm_provider=model_used,
        reasoning=f"prompt_chars={len(req.prompt)} response_chars={len(completion)} latency_ms={latency_ms}",
    )

    return InferResponse(
        completion=completion,
        model_used=model_used,
        method=method,
        cache_hit=cache_hit,
        tokens=TokenUsage(
            prompt_chars=len(req.prompt),
            completion_chars=len(completion),
        ),
        latency_ms=latency_ms,
    )
