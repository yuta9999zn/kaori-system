"""
Tests that LLMRouter.complete invokes audit.log_decision (K-6 / G7).

Doesn't actually hit Ollama / Anthropic / OpenAI — mocks the per-provider
HTTP calls and asserts the audit hook is called with the right shape.
"""
from unittest.mock import AsyncMock, patch

import pytest

from ai_orchestrator.engine.llm_router import LLMRouter


@pytest.mark.asyncio
async def test_qwen_path_writes_audit():
    router = LLMRouter()
    with patch.object(router, "_call_qwen", new=AsyncMock(return_value="qwen-response")), \
         patch("ai_orchestrator.engine.llm_router.audit.log_decision",
               new=AsyncMock()) as audit_call:
        result = await router.complete(
            prompt="hello",
            task="insight",
            consent_external=False,
            enterprise_id="aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa",
        )

    assert result == "qwen-response"
    audit_call.assert_awaited_once()
    kwargs = audit_call.await_args.kwargs
    assert kwargs["decision_type"] == "llm_call"
    assert kwargs["subject"] == "insight"
    assert kwargs["chosen_value"] == "qwen-response"
    assert kwargs["method"] == "internal"
    assert kwargs["llm_provider"]  # whatever OLLAMA_MODEL was at import
    assert kwargs["enterprise_id"] == "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"


@pytest.mark.asyncio
async def test_external_claude_path_writes_audit(monkeypatch):
    """When EXTERNAL_AI_ENABLED + ANTHROPIC_API_KEY + consent_external,
    the call routes to Claude and the audit row reflects that."""
    monkeypatch.setattr("ai_orchestrator.engine.llm_router.EXTERNAL_AI_ENABLED", True)
    monkeypatch.setattr("ai_orchestrator.engine.llm_router.ANTHROPIC_API_KEY", "test-key")

    router = LLMRouter()
    with patch.object(router, "_call_claude",
                      new=AsyncMock(return_value="claude-response")), \
         patch("ai_orchestrator.engine.llm_router.audit.log_decision",
               new=AsyncMock()) as audit_call:
        result = await router.complete(
            prompt="hello",
            task="reason",
            consent_external=True,
            enterprise_id="aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa",
        )

    assert result == "claude-response"
    kwargs = audit_call.await_args.kwargs
    assert kwargs["method"] == "external"
    assert kwargs["llm_provider"] == "claude-sonnet-4-6"


@pytest.mark.asyncio
async def test_external_openai_fallback_path_writes_audit(monkeypatch):
    """If Anthropic key is absent but OpenAI key is set, route to OpenAI."""
    monkeypatch.setattr("ai_orchestrator.engine.llm_router.EXTERNAL_AI_ENABLED", True)
    monkeypatch.setattr("ai_orchestrator.engine.llm_router.ANTHROPIC_API_KEY", "")
    monkeypatch.setattr("ai_orchestrator.engine.llm_router.OPENAI_API_KEY", "test-key")

    router = LLMRouter()
    with patch.object(router, "_call_openai",
                      new=AsyncMock(return_value="gpt-response")), \
         patch("ai_orchestrator.engine.llm_router.audit.log_decision",
               new=AsyncMock()) as audit_call:
        result = await router.complete(
            prompt="hello",
            task="code",
            consent_external=True,
            enterprise_id="aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa",
        )

    assert result == "gpt-response"
    kwargs = audit_call.await_args.kwargs
    assert kwargs["method"] == "external"
    assert kwargs["llm_provider"] == "gpt-4o"


@pytest.mark.asyncio
async def test_no_enterprise_id_still_calls_audit():
    """The audit helper itself decides whether to skip when enterprise_id
    is empty — the router shouldn't pre-filter (that would prevent us
    from later seeing 'audit attempted with no tenant context' in metrics).
    """
    router = LLMRouter()
    with patch.object(router, "_call_qwen", new=AsyncMock(return_value="ok")), \
         patch("ai_orchestrator.engine.llm_router.audit.log_decision",
               new=AsyncMock()) as audit_call:
        await router.complete(prompt="hello", task="insight")

    audit_call.assert_awaited_once()
    assert audit_call.await_args.kwargs["enterprise_id"] == ""
