"""
Tests for bot/ — pluggable chatbot adapter (Phase 1 v4 P1-S8 scaffold).

Two layers:
  * Adapter contract — BotAdapter abstract surface, factory dispatch,
    BotSendError shape, WorkflowApprovalMarkup validation.
  * Telegram impl — TelegramBotAdapter is_configured, send_message
    sentinel, format_workflow_approval, MarkdownV2 escaping.

When a second adapter ships (Zalo / Line / Slack), add a test_bot_<provider>.py
mirroring the Telegram-impl section.
"""
from __future__ import annotations

import os

import pytest

from bot import (
    ApprovalButton,
    BotAdapter,
    BotSendError,
    TelegramBotAdapter,
    TelegramBotConfig,
    WorkflowApprovalMarkup,
    available_providers,
    get_bot_adapter,
)


# ─── Factory + adapter contract ─────────────────────────────────────


def test_available_providers_includes_telegram():
    """Telegram is the Phase 1 provider (ADR-0018)."""
    assert "telegram" in available_providers()


def test_get_bot_adapter_default_returns_telegram():
    """No env, no arg → Telegram (current Phase 1 default)."""
    os.environ.pop("KAORI_BOT_PROVIDER", None)
    adapter = get_bot_adapter()
    assert isinstance(adapter, TelegramBotAdapter)
    assert adapter.provider == "telegram"


def test_get_bot_adapter_explicit_arg_overrides_env():
    """Explicit ``provider`` arg wins over env so test fixtures + caller
    code that pin a specific adapter don't depend on test isolation."""
    os.environ["KAORI_BOT_PROVIDER"] = "telegram"
    try:
        adapter = get_bot_adapter(provider="telegram")
        assert adapter.provider == "telegram"
    finally:
        del os.environ["KAORI_BOT_PROVIDER"]


def test_get_bot_adapter_unknown_provider_raises():
    """Typo / future provider not yet shipped → fail loud at startup
    rather than silently default to Telegram."""
    with pytest.raises(ValueError, match="Unknown bot provider"):
        get_bot_adapter(provider="discord")


def test_get_bot_adapter_provider_match_is_case_insensitive():
    """env vars from CI / .env files come in mixed case sometimes;
    factory normalises."""
    os.environ["KAORI_BOT_PROVIDER"] = "TELEGRAM"
    try:
        adapter = get_bot_adapter()
        assert adapter.provider == "telegram"
    finally:
        del os.environ["KAORI_BOT_PROVIDER"]


# ─── BotAdapter base contract ───────────────────────────────────────


def test_bot_adapter_is_abstract():
    """BotAdapter cannot be instantiated directly — caller must pick
    a concrete adapter."""
    with pytest.raises(TypeError):
        BotAdapter()  # type: ignore[abstract]


def test_workflow_approval_markup_rejects_empty_workflow_name():
    """Empty inputs would render a misleading prompt at the manager's
    chat — fail at construction."""
    with pytest.raises(ValueError, match="workflow_name"):
        WorkflowApprovalMarkup(
            workflow_name="", run_id="run-1",
            approve=ApprovalButton(text="OK", url="https://x/a"),
            reject=ApprovalButton(text="No", url="https://x/r"),
        )


def test_workflow_approval_markup_rejects_empty_run_id():
    with pytest.raises(ValueError, match="run_id"):
        WorkflowApprovalMarkup(
            workflow_name="wf", run_id="",
            approve=ApprovalButton(text="OK", url="https://x/a"),
            reject=ApprovalButton(text="No", url="https://x/r"),
        )


def test_bot_send_error_carries_provider_metadata():
    """Provider + provider_code populate so audit logs can identify
    the source of failure."""
    err = BotSendError("rate limited", provider="telegram", provider_code=429)
    assert err.provider == "telegram"
    assert err.provider_code == 429
    assert "rate limited" in str(err)


# ─── TelegramBotConfig + TelegramBotAdapter ─────────────────────────


def test_telegram_config_from_env_reads_token():
    os.environ["KAORI_TELEGRAM_BOT_TOKEN"] = "123:ABC"
    try:
        cfg = TelegramBotConfig.from_env()
        assert cfg.bot_token == "123:ABC"
    finally:
        del os.environ["KAORI_TELEGRAM_BOT_TOKEN"]


def test_telegram_adapter_is_configured_requires_non_whitespace_token():
    assert not TelegramBotAdapter(TelegramBotConfig(bot_token="")).is_configured()
    assert not TelegramBotAdapter(TelegramBotConfig(bot_token="   ")).is_configured()
    assert TelegramBotAdapter(TelegramBotConfig(bot_token="123:ABC")).is_configured()


@pytest.mark.asyncio
async def test_telegram_send_message_unconfigured_raises_bot_send_error():
    """No token = fail loud rather than silently swallow. Caller code
    must guard with is_configured() before calling."""
    adapter = TelegramBotAdapter(TelegramBotConfig(bot_token=""))
    with pytest.raises(BotSendError, match="bot_token not set"):
        await adapter.send_message(chat_id=42, text="hi")


@pytest.mark.asyncio
async def test_telegram_send_message_configured_raises_not_implemented_phase_1():
    """P15-S9 sentinel — when the real impl lands, this test fails and
    becomes the trigger to write proper round-trip tests."""
    adapter = TelegramBotAdapter(TelegramBotConfig(bot_token="123:ABC"))
    with pytest.raises(NotImplementedError, match="P15-S9"):
        await adapter.send_message(chat_id=42, text="hello")


def test_telegram_format_workflow_approval_emits_inline_keyboard():
    """Markup dataclass → Telegram-shaped JSON. Test the wire shape so
    Telegram silently rejecting a malformed payload (which it does)
    surfaces during unit test runs, not at runtime."""
    adapter = TelegramBotAdapter(TelegramBotConfig(bot_token="123:ABC"))
    markup = WorkflowApprovalMarkup(
        workflow_name="churn-detect",
        run_id="run-7",
        approve=ApprovalButton(text="✅ Approve", url="https://kaori.ai/wf/run-7/approve"),
        reject=ApprovalButton(text="❌ Reject", url="https://kaori.ai/wf/run-7/reject"),
    )
    out = adapter.format_workflow_approval(markup)
    assert "inline_keyboard" in out
    assert len(out["inline_keyboard"]) == 1
    buttons = out["inline_keyboard"][0]
    assert buttons[0] == {"text": "✅ Approve", "url": "https://kaori.ai/wf/run-7/approve"}
    assert buttons[1] == {"text": "❌ Reject",  "url": "https://kaori.ai/wf/run-7/reject"}


def test_telegram_escape_markdown_handles_special_chars():
    """MarkdownV2 spec — escape these chars or Telegram silently drops
    the message: _*[]()~`>#+-=|{}.!\\"""
    adapter = TelegramBotAdapter(TelegramBotConfig(bot_token="x"))
    plain = "Hello (world)! It's *amazing*."
    escaped = adapter.escape_markdown(plain)
    assert "\\(" in escaped
    assert "\\)" in escaped
    assert "\\!" in escaped
    assert "\\*" in escaped
    assert "\\." in escaped


def test_telegram_escape_markdown_idempotent_for_safe_chars():
    """Plain alphanumeric + spaces should pass through unchanged."""
    adapter = TelegramBotAdapter(TelegramBotConfig(bot_token="x"))
    assert adapter.escape_markdown("simple text 123") == "simple text 123"
