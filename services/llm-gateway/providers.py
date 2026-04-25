"""
Provider dispatch — stub for P-1 scaffold.

Returns a deterministic mock completion so the gateway's contract is
exercisable end-to-end without wiring a real Ollama/Anthropic/OpenAI
client. The follow-up Phase-1 cutover replaces ``invoke`` with the
actual HTTP calls (same logic that lives in
ai-orchestrator/engine/llm_router.py today) and adds:

  - real PII redaction before external calls (K-5)
  - decision_audit_log writes (K-6)
  - semantic-cache lookup before dispatch
  - per-tenant token budget check

Kept dead-simple here so Phase 2 work can call POST /v1/infer with a
predictable response while the real wiring lands incrementally.
"""
from __future__ import annotations

import structlog

log = structlog.get_logger()


async def invoke(
    *,
    model_id: str,
    method: str,
    prompt: str,
    max_tokens: int,
) -> str:
    """Return a stub completion. Replaced in the Phase 1 cutover."""
    log.info(
        "llm_gateway.provider.invoke_stub",
        model=model_id,
        method=method,
        prompt_chars=len(prompt),
        max_tokens=max_tokens,
    )
    # Echo first 80 chars of prompt so callers can see their request
    # round-tripped while the real provider is still un-wired.
    snippet = prompt[:80].replace("\n", " ")
    return f"[stub:{model_id}] {snippet}"
