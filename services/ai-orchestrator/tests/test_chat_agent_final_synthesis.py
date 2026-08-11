"""
Finding 2026-08-11 — chat agent đụng trần MAX_HOPS khi model cứ đòi gọi
tool: user nhận message cứng "Đã chạy đến giới hạn vòng lặp tool..." dù
tool results đã có đủ số liệu. Khi hết hops, agent phải chạy MỘT lượt
LLM cuối KHÔNG cho tool (tools=None) để tổng hợp từ kết quả đã thu —
fallback về message cứng chỉ khi lượt tổng hợp cũng fail.
"""
from __future__ import annotations

from unittest.mock import AsyncMock, patch

import pytest

from ai_orchestrator.chat.agent import MAX_HOPS, run_tool_loop
from ai_orchestrator.chat.tools.base import ToolContext

ENTERPRISE = "11111111-1111-1111-1111-111111111111"
USER = "22222222-2222-2222-2222-222222222222"

SYNTHESIS_TEXT = "Tổng hợp: doanh thu ổn, 219 khách nguy cơ cao."


class _FakeRegistry:
    """Duck-type của ToolRegistry: 1 tool, dispatch luôn ok."""

    def openai_tools_for_scope(self, scope):
        return [{
            "type": "function",
            "function": {"name": "get_kpi", "parameters": {"type": "object", "properties": {}}},
        }]

    async def dispatch(self, *, name, args, ctx):
        return True, {"kpi": 42}


def _ctx() -> ToolContext:
    return ToolContext(enterprise_id=ENTERPRISE, user_id=USER,
                       role="ANALYST", scope="enterprise")


async def _drive(fake_chat):
    events = []
    with patch("ai_orchestrator.chat.agent.llm_router.chat", fake_chat):
        async for e in run_tool_loop(
            user_message="Tình hình kinh doanh thế nào?",
            history=[],
            ctx=_ctx(),
            registry=_FakeRegistry(),
        ):
            events.append(e)
    return events


@pytest.mark.asyncio
async def test_exhausted_hops_get_llm_synthesis_not_canned_text():
    calls = {"n": 0}

    async def fake_chat(*, messages, task, tools=None, tool_choice=None, **kw):
        calls["n"] += 1
        if tools:  # các hop thường — model cứ đòi tool tiếp
            return {
                "completion": "",
                "tool_calls": [{"id": f"c{calls['n']}", "name": "get_kpi",
                                "arguments": {"q": calls["n"]}}],
                "finish_reason": "tool_calls",
            }
        # Lượt tổng hợp cuối: không được đưa tools.
        return {"completion": SYNTHESIS_TEXT, "tool_calls": [],
                "finish_reason": "stop"}

    events = await _drive(fake_chat)

    messages = [e for e in events if getattr(e, "type", None) == "message"]
    assert messages, "phải có message cuối"
    final = messages[-1].text
    assert final == SYNTHESIS_TEXT
    assert "giới hạn vòng lặp" not in final
    # Lượt tổng hợp = call thứ MAX_HOPS + 1.
    assert calls["n"] == MAX_HOPS + 1


@pytest.mark.asyncio
async def test_synthesis_failure_falls_back_to_canned_text():
    async def fake_chat(*, messages, task, tools=None, tool_choice=None, **kw):
        if tools:
            return {
                "completion": "",
                "tool_calls": [{"id": "c", "name": "get_kpi", "arguments": {}}],
                "finish_reason": "tool_calls",
            }
        raise RuntimeError("gateway down")

    events = await _drive(fake_chat)

    messages = [e for e in events if getattr(e, "type", None) == "message"]
    assert messages
    assert "giới hạn vòng lặp" in messages[-1].text
