"""
Wire schemas for POST /v1/infer.

Kept minimal on purpose — Phase 1 P-1 is the scaffolding; the real
routing logic, semantic cache, and per-tenant token budget come in
follow-up work. The shape is forward-compatible: adding ``cache_hit``,
``tokens``, etc. now means callers (ai-orchestrator's llm_router
shim, eventually) don't have to change when those features land.
"""
from __future__ import annotations

from typing import Optional
from uuid import UUID

from pydantic import BaseModel, Field


class InferRequest(BaseModel):
    task: str = Field(
        ...,
        description="Logical task name — used to look up a routing rule "
                    "in llm_task_routing. Examples: 'schema_mapping', "
                    "'analysis_summary', 'cleaning_rule'.",
        min_length=1,
        max_length=100,
    )
    prompt: str = Field(..., min_length=1)
    enterprise_id: UUID = Field(
        ...,
        description="Tenant id. Required for per-tenant token budget "
                    "enforcement (not yet wired) and audit trail.",
    )
    consent_external: bool = Field(
        default=False,
        description="K-4: external providers only run when the caller "
                    "explicitly opts in.",
    )
    max_tokens: int = Field(default=2000, ge=1, le=32000)
    run_id: Optional[UUID] = Field(
        default=None,
        description="Optional pipeline_runs id for cross-service tracing "
                    "and decision_audit_log linking.",
    )
    model_hint: Optional[str] = Field(
        default=None,
        description="Optional override for the model_id selected by "
                    "task routing — pass through to a specific model.",
        max_length=100,
    )


class TokenUsage(BaseModel):
    prompt_chars: int
    completion_chars: int


class InferResponse(BaseModel):
    completion: str
    model_used: str = Field(
        ...,
        description="Concrete model_id the request was dispatched to "
                    "(may differ from request when routing kicks in).",
    )
    method: str = Field(
        ...,
        description="'internal' (Ollama / on-prem) or 'external' "
                    "(third-party API). Mirrors llm_router.",
    )
    cache_hit: bool = Field(
        default=False,
        description="True when the response came from the semantic "
                    "cache. Always False until cache is wired.",
    )
    tokens: TokenUsage
    latency_ms: int
