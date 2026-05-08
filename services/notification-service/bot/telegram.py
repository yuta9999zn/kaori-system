"""
TelegramBotAdapter — Phase 1 v4 P1-S8 implementation of the BotAdapter
contract. Stub send_message until P15-S9 wires the actual httpx call.

ADR-0018 — Telegram chosen over Zalo OA (tax registration burden 2025).
"""
from __future__ import annotations

import os
from dataclasses import dataclass
from typing import Any

from .base import BotAdapter, BotSendError, WorkflowApprovalMarkup


@dataclass(frozen=True)
class TelegramBotConfig:
    """Telegram bot credentials + endpoint config.

    Phase 1.5+ swaps env-var resolution for Vault path
    `secret/platform/telegram/bot_token` (K-18 invariant).
    """
    bot_token: str
    api_base: str = "https://api.telegram.org"
    timeout_seconds: float = 10.0

    @classmethod
    def from_env(cls) -> "TelegramBotConfig":
        return cls(
            bot_token=os.getenv("KAORI_TELEGRAM_BOT_TOKEN", ""),
            api_base=os.getenv("KAORI_TELEGRAM_API_BASE", "https://api.telegram.org"),
            timeout_seconds=float(os.getenv("KAORI_TELEGRAM_TIMEOUT_SECONDS", "10")),
        )


class TelegramBotAdapter(BotAdapter):
    """Telegram Bot API adapter."""

    provider = "telegram"

    def __init__(self, config: TelegramBotConfig | None = None) -> None:
        self.config = config or TelegramBotConfig.from_env()

    def is_configured(self) -> bool:
        """True when bot_token is set + non-whitespace."""
        return bool(self.config.bot_token.strip())

    async def send_message(
        self,
        *,
        chat_id: str | int,
        text: str,
        reply_markup: dict[str, Any] | None = None,
    ) -> dict[str, Any]:
        """Send a Telegram message. Phase 1 raises; P15-S9 ships impl.

        Phase 1 v4 contract: fail-loud on missing credentials (caller
        must guard with ``is_configured()``); raise NotImplementedError
        otherwise so P15-S9 implementer knows exactly where to wire the
        httpx call.
        """
        if not self.is_configured():
            raise BotSendError(
                "TelegramBotConfig.bot_token not set — refusing to send. "
                "Phase 1.5 P15-S9 wires Vault token resolution.",
                provider=self.provider,
            )
        raise NotImplementedError(
            "TelegramBotAdapter.send_message lands Sprint P15-S9 (Phase 1.5) "
            "alongside K8s deploy + Vault credential storage. Phase 1 v4 "
            "P1-S8 ships scaffolding only — see services/notification-service/"
            "bot/README.md."
        )

    def format_workflow_approval(
        self, markup: WorkflowApprovalMarkup,
    ) -> dict[str, Any]:
        """Build Telegram's inline_keyboard JSON from the abstract
        markup dataclass.

        Returned dict shape::

            {
              "inline_keyboard": [[
                {"text": "✅ Approve", "url": "<approve_url>"},
                {"text": "❌ Reject",  "url": "<reject_url>"},
              ]]
            }

        Caller passes this as ``reply_markup`` to ``send_message``. Pure
        function (no HTTP) so tests + builder-side preview work without
        the bot configured.
        """
        return {
            "inline_keyboard": [
                [
                    {"text": markup.approve.text, "url": markup.approve.url},
                    {"text": markup.reject.text, "url": markup.reject.url},
                ]
            ]
        }

    # Telegram MarkdownV2 escape characters per
    # https://core.telegram.org/bots/api#markdownv2-style
    _MARKDOWN_V2_ESCAPE = set("_*[]()~`>#+-=|{}.!\\")

    def escape_markdown(self, text: str) -> str:
        """Escape MarkdownV2 special characters per Telegram spec.

        Caller passes the result through send_message with parse_mode
        'MarkdownV2'. Failing to escape leads to silent message rejection
        by Telegram → use this helper for any user-supplied content.
        """
        out_chars = []
        for ch in text:
            if ch in self._MARKDOWN_V2_ESCAPE:
                out_chars.append("\\")
            out_chars.append(ch)
        return "".join(out_chars)
