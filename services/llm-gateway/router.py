"""
POST /v1/infer — public LLM dispatch endpoint.

Two pipelines, picked by the request shape:

  Single-prompt (Phase 1 callers — schema mapping, cleaning, summary):
    1. Resolve model         routing.resolve_model
    2. PII-redact for ext.   pii.redact (K-5; only when method=external)
    3. Dispatch              providers.invoke
    4. Audit                 audit.log_decision (K-6, best-effort)
    5. Return InferResponse  (tool_calls=None)

  Chat (Sprint 8 chat agent — when ``messages`` is non-empty):
    Same five steps, but pii.redact is applied per message, dispatch
    is providers.invoke_chat, and the response surfaces ``tool_calls``
    + ``finish_reason`` so the agent can loop.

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

    # Validate the request actually has text to send. Either prompt or
    # messages must be non-empty — Pydantic can't express "exactly one
    # of" cleanly without a discriminated union, so we check here.
    has_messages = bool(req.messages)
    if not has_messages and not (req.prompt or "").strip():
        raise HTTPException(status_code=422, detail="prompt or messages required")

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
    if has_messages:
        # Redact only the user/assistant content; tool messages may
        # legitimately carry IDs that would otherwise be eaten by the
        # masker (and they came from us anyway, not the internet).
        scrubbed_messages = []
        for m in req.messages or []:
            md = m.model_dump()
            if method == "external" and md.get("role") in {"user", "system"} and md.get("content"):
                md["content"] = pii.redact(md["content"])
            scrubbed_messages.append(md)
        prompt_for_provider = ""  # unused on chat path
    else:
        scrubbed_messages = []
        prompt_for_provider = pii.redact(req.prompt) if method == "external" else req.prompt

    # TODO(follow-up): Redis-backed semantic cache lookup keyed by
    # (task, sha256(prompt_for_provider)). Sets cache_hit=True and
    # skips the provider call.
    cache_hit = False

    try:
        if has_messages:
            completion, model_used, tool_calls, finish_reason = await providers.invoke_chat(
                model_id=model_id,
                method=method,
                messages=scrubbed_messages,
                tools=req.tools,
                tool_choice=req.tool_choice,
                max_tokens=req.max_tokens,
            )
        else:
            completion, model_used = await providers.invoke(
                model_id=model_id,
                method=method,
                prompt=prompt_for_provider,
                max_tokens=req.max_tokens,
            )
            tool_calls = None
            finish_reason = "stop"
    except Exception as exc:
        log.error(
            "llm_gateway.provider_failed",
            model=model_id,
            method=method,
            error=str(exc),
        )
        raise HTTPException(status_code=502, detail="upstream LLM call failed") from exc

    latency_ms = int((time.monotonic() - started) * 1000)

    # Reasoning string captures the salient bits without bloating the
    # audit row; full prompt + tools live in structured logs.
    if has_messages:
        prompt_chars = sum(len(m.content or "") for m in (req.messages or []))
        tool_count = len(req.tools or [])
        reasoning = (
            f"chat msgs={len(req.messages or [])} prompt_chars={prompt_chars} "
            f"tools={tool_count} response_chars={len(completion)} "
            f"tool_calls={len(tool_calls or [])} finish={finish_reason} "
            f"latency_ms={latency_ms}"
        )
    else:
        reasoning = (
            f"prompt_chars={len(req.prompt)} response_chars={len(completion)} "
            f"latency_ms={latency_ms}"
        )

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
        reasoning=reasoning,
    )

    return InferResponse(
        completion=completion,
        model_used=model_used,
        method=method,
        cache_hit=cache_hit,
        tokens=TokenUsage(
            prompt_chars=(
                sum(len(m.content or "") for m in (req.messages or []))
                if has_messages else len(req.prompt)
            ),
            completion_chars=len(completion),
        ),
        latency_ms=latency_ms,
        tool_calls=tool_calls,
        finish_reason=finish_reason,
    )
