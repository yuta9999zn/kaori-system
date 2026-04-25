"""
Provider dispatch — Ollama (internal) and Anthropic / OpenAI (external).

Ports the HTTP-call logic that previously lived in
``services/ai-orchestrator/engine/llm_router.py``. The gateway is now
the only place that talks to an LLM; ai-orchestrator's llm_router has
been reduced to an HTTP shim against this service.

Dispatch table:
  method='internal'  → Ollama (qwen2.5:14b by default; model_id
                        passed through as the Ollama model name)
  method='external'  → Anthropic if ANTHROPIC_API_KEY is set, else
                        OpenAI if OPENAI_API_KEY is set, else fall
                        back to Ollama with method='internal'.

Caller is responsible for K-5 PII redaction before invoking external
methods — see router.py.
"""
from __future__ import annotations

import os

import httpx
import structlog

log = structlog.get_logger()

EXTERNAL_AI_ENABLED = os.getenv("EXTERNAL_AI_ENABLED", "false").lower() == "true"
OLLAMA_HOST = os.getenv("OLLAMA_HOST", "http://localhost:11434")
ANTHROPIC_API_KEY = os.getenv("ANTHROPIC_API_KEY", "")
OPENAI_API_KEY = os.getenv("OPENAI_API_KEY", "")


async def invoke(
    *,
    model_id: str,
    method: str,
    prompt: str,
    max_tokens: int,
) -> tuple[str, str]:
    """Dispatch to the appropriate backend.

    Returns ``(completion, model_used)`` — model_used can differ from
    the requested model_id when a fallback kicks in (e.g. external
    requested but no API key configured → falls back to Ollama).
    """
    if method == "external" and EXTERNAL_AI_ENABLED:
        if model_id.startswith("claude") and ANTHROPIC_API_KEY:
            return await _call_anthropic(model_id, prompt, max_tokens), model_id
        if model_id.startswith("gpt") and OPENAI_API_KEY:
            return await _call_openai(model_id, prompt, max_tokens), model_id
        # External requested but no usable key — quietly fall back to
        # local. Better to serve a reduced-quality answer than 500.
        log.warning(
            "llm_gateway.provider.external_fallback_to_internal",
            requested=model_id,
            anthropic_key_set=bool(ANTHROPIC_API_KEY),
            openai_key_set=bool(OPENAI_API_KEY),
        )
        ollama_model = os.getenv("OLLAMA_MODEL", "qwen2.5:14b")
        return await _call_ollama(ollama_model, prompt, max_tokens), ollama_model

    # Default path: internal Ollama. model_id passes straight through
    # as the Ollama model name (qwen2.5:14b, etc.). If the requested
    # model isn't actually pulled in Ollama the API will 404; that
    # bubbles up as 500 from the gateway, which is what we want.
    return await _call_ollama(model_id, prompt, max_tokens), model_id


async def _call_ollama(model: str, prompt: str, max_tokens: int) -> str:
    async with httpx.AsyncClient(timeout=120.0) as client:
        resp = await client.post(
            f"{OLLAMA_HOST}/api/generate",
            json={
                "model": model,
                "prompt": prompt,
                "stream": False,
                "options": {"num_predict": max_tokens, "temperature": 0.1},
            },
        )
        resp.raise_for_status()
        return resp.json().get("response", "")


async def _call_anthropic(model: str, prompt: str, max_tokens: int) -> str:
    """Caller must have already redacted PII (K-5)."""
    async with httpx.AsyncClient(timeout=60.0) as client:
        resp = await client.post(
            "https://api.anthropic.com/v1/messages",
            headers={
                "x-api-key": ANTHROPIC_API_KEY,
                "anthropic-version": "2023-06-01",
                "content-type": "application/json",
            },
            json={
                "model": model,
                "max_tokens": max_tokens,
                "messages": [{"role": "user", "content": prompt}],
            },
        )
        resp.raise_for_status()
        return resp.json()["content"][0]["text"]


async def _call_openai(model: str, prompt: str, max_tokens: int) -> str:
    """Caller must have already redacted PII (K-5)."""
    async with httpx.AsyncClient(timeout=60.0) as client:
        resp = await client.post(
            "https://api.openai.com/v1/chat/completions",
            headers={"Authorization": f"Bearer {OPENAI_API_KEY}"},
            json={
                "model": model,
                "messages": [{"role": "user", "content": prompt}],
                "max_tokens": max_tokens,
                "temperature": 0.1,
            },
        )
        resp.raise_for_status()
        return resp.json()["choices"][0]["message"]["content"]
