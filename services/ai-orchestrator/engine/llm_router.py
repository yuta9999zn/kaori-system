"""
LLM Router — HTTP shim against services/llm-gateway (P-1 cutover).

Before this cutover, this module owned PII redaction (K-5), provider
dispatch (Ollama / Anthropic / OpenAI), and decision_audit_log writes
(K-6). All of that has moved into ``services/llm-gateway`` so there's
exactly one place where LLM calls happen.

This file remains for backward-compatibility with the existing
callers in this service (analytics/runner.py, routers/dashboard.py,
routers/strategy.py). They keep their import and call shape:

    from ..engine.llm_router import llm_router
    text = await llm_router.complete(prompt, task=..., enterprise_id=...)

Internally, ``complete`` makes an HTTP POST to ``${LLM_GATEWAY_URL}/v1/infer``
and returns the ``completion`` string. PII redaction and audit logging
happen inside the gateway — this shim is intentionally dumb.

K-3 invariant preserved: every LLM call still routes through this
module; nobody in ai-orchestrator imports an LLM SDK directly.
"""
from __future__ import annotations

import os
from typing import Optional

import httpx
import structlog

log = structlog.get_logger()

LLM_GATEWAY_URL = os.getenv("LLM_GATEWAY_URL", "http://llm-gateway:8095")

# Kept exported because routers/health.py reads it for the readiness
# check. After the cutover the orchestrator no longer talks to Ollama
# directly, so the readiness probe pings the gateway instead — but
# the constant stays here so the import path remains stable.
OLLAMA_HOST = os.getenv("OLLAMA_HOST", "http://localhost:11434")


class LLMRouter:
    """HTTP client for ``llm-gateway``. Same surface the rest of the
    service has been calling — drop-in replacement for the old
    in-process implementation.
    """

    async def complete(
        self,
        prompt: str,
        task: str,
        consent_external: bool = False,
        enterprise_id: str = "",
        max_tokens: int = 2000,
        run_id: Optional[str] = None,
    ) -> str:
        body: dict = {
            "task": task,
            "prompt": prompt,
            # The gateway requires a UUID. Existing callers always
            # have one; the empty-string default is preserved for the
            # rare background path so the shim doesn't 422 on it —
            # we substitute the well-known dev enterprise id, which
            # makes the audit row surface as a system call.
            "enterprise_id": enterprise_id or "00000000-0000-0000-0000-000000000001",
            "consent_external": consent_external,
            "max_tokens": max_tokens,
        }
        if run_id:
            body["run_id"] = run_id

        try:
            async with httpx.AsyncClient(timeout=180.0) as client:
                resp = await client.post(f"{LLM_GATEWAY_URL}/v1/infer", json=body)
                resp.raise_for_status()
                payload = resp.json()
        except httpx.HTTPError as exc:
            log.error("llm_router.gateway_call_failed",
                      task=task, error=str(exc))
            raise

        # The gateway already wrote the K-6 audit row; the shim returns
        # only the completion text so existing call sites are unchanged.
        return payload.get("completion", "")


# Singleton — preserved so existing callers keep working untouched:
#   from ..engine.llm_router import llm_router
#   await llm_router.complete(...)
llm_router = LLMRouter()
