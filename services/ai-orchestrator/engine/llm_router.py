"""
LLM Router — K-3: All LLM calls route through here, never direct SDK imports.
K-4: External AI only with explicit consent flag.
K-5: PII redaction before any external API call.
K-6: Every routed call writes a row to decision_audit_log via shared.audit.
"""
import os
import re
from typing import Literal, Optional

import httpx
import structlog

from ..shared import audit

log = structlog.get_logger()

EXTERNAL_AI_ENABLED = os.getenv("EXTERNAL_AI_ENABLED", "false").lower() == "true"
OLLAMA_HOST = os.getenv("OLLAMA_HOST", "http://localhost:11434")
OLLAMA_MODEL = os.getenv("OLLAMA_MODEL", "qwen2.5:14b")
ANTHROPIC_API_KEY = os.getenv("ANTHROPIC_API_KEY", "")
OPENAI_API_KEY = os.getenv("OPENAI_API_KEY", "")

# PII patterns to redact before external API calls (K-5)
_PII_PATTERNS = [
    (re.compile(r"\b[\w.+-]+@[\w.-]+\.[a-zA-Z]{2,}\b"), "[email]"),
    (re.compile(r"\b(\+84|84|0)[3-9]\d{8}\b"), "[phone]"),
    (re.compile(r"\b\d{9,12}\b"), "[id_number]"),    # CCCD / CMND
]


class LLMRouter:
    """
    Routes AI tasks to appropriate LLM provider:
    - Default: Qwen via Ollama (local, no data leaves server)
    - External AI: Claude/GPT-4o (requires explicit user consent + PII redaction)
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
        # Route — capture which model handled the call so we can audit it.
        if consent_external and EXTERNAL_AI_ENABLED and ANTHROPIC_API_KEY:
            redacted = _redact_pii(prompt)
            log.info("llm.route.external", task=task,
                     enterprise_id=enterprise_id[:8])
            method = "external"
            model_id = "claude-sonnet-4-6"
            response = await self._call_claude(redacted, max_tokens)
        elif consent_external and EXTERNAL_AI_ENABLED and OPENAI_API_KEY:
            redacted = _redact_pii(prompt)
            log.info("llm.route.openai", task=task,
                     enterprise_id=enterprise_id[:8])
            method = "external"
            model_id = "gpt-4o"
            response = await self._call_openai(redacted, max_tokens)
        else:
            log.info("llm.route.qwen", task=task)
            method = "internal"
            model_id = OLLAMA_MODEL
            response = await self._call_qwen(prompt, max_tokens)

        # K-6: audit the decision. Best-effort — audit.log_decision swallows
        # its own errors so a downed audit DB never breaks an LLM response.
        await audit.log_decision(
            enterprise_id=enterprise_id,
            run_id=run_id,
            decision_type="llm_call",
            subject=task,
            chosen_value=response,
            method=method,
            llm_provider=model_id,
            reasoning=f"prompt_chars={len(prompt)} response_chars={len(response)}",
        )

        return response

    async def _call_qwen(self, prompt: str, max_tokens: int) -> str:
        """Call Qwen2.5 via Ollama API."""
        async with httpx.AsyncClient(timeout=120.0) as client:
            resp = await client.post(
                f"{OLLAMA_HOST}/api/generate",
                json={
                    "model": OLLAMA_MODEL,
                    "prompt": prompt,
                    "stream": False,
                    "options": {"num_predict": max_tokens, "temperature": 0.1},
                },
            )
            resp.raise_for_status()
            return resp.json().get("response", "")

    async def _call_claude(self, prompt: str, max_tokens: int) -> str:
        """Call Anthropic Claude API (requires consent + PII redaction already done)."""
        async with httpx.AsyncClient(timeout=60.0) as client:
            resp = await client.post(
                "https://api.anthropic.com/v1/messages",
                headers={
                    "x-api-key": ANTHROPIC_API_KEY,
                    "anthropic-version": "2023-06-01",
                    "content-type": "application/json",
                },
                json={
                    "model": "claude-sonnet-4-6",
                    "max_tokens": max_tokens,
                    "messages": [{"role": "user", "content": prompt}],
                },
            )
            resp.raise_for_status()
            return resp.json()["content"][0]["text"]

    async def _call_openai(self, prompt: str, max_tokens: int) -> str:
        """Call OpenAI GPT-4o (requires consent + PII redaction already done)."""
        async with httpx.AsyncClient(timeout=60.0) as client:
            resp = await client.post(
                "https://api.openai.com/v1/chat/completions",
                headers={"Authorization": f"Bearer {OPENAI_API_KEY}"},
                json={
                    "model": "gpt-4o",
                    "messages": [{"role": "user", "content": prompt}],
                    "max_tokens": max_tokens,
                    "temperature": 0.1,
                },
            )
            resp.raise_for_status()
            return resp.json()["choices"][0]["message"]["content"]


def _redact_pii(text: str) -> str:
    """Redact PII before sending to external AI. K-5."""
    for pattern, replacement in _PII_PATTERNS:
        text = pattern.sub(replacement, text)
    return text


# Singleton
llm_router = LLMRouter()
