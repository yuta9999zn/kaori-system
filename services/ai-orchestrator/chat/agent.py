"""
Tool-calling loop. One ``run_tool_loop`` invocation handles a single
user turn end-to-end and yields SSE events the router serialises into
``data:`` lines.

Loop:
    1. Build messages = [system, ...history, user]
    2. POST gateway with tools=registry.openai_tools_for_scope(scope)
    3. If finish_reason='tool_calls' → dispatch each call via the
       registry, append tool result messages, recurse (max 3 hops).
       Else → emit ``message`` event with the assistant text and stop.

Hard caps:
    * MAX_HOPS = 3 — the agent may invoke at most three rounds of
      tools per turn. After that we stop and surface whatever text
      the model produced (or a generic fallback if it produced none).
    * MAX_TOOL_CALLS_PER_HOP = 4 — guards against a model that asks
      for the same tool 20× in a single hop. After truncation we feed
      the dropped calls back as a tool error so the model knows.

The agent is the ONLY place that constructs the OpenAI-style message
list. Tools never see the raw conversation; the registry strips
forbidden args before dispatch.
"""
from __future__ import annotations

import json
from typing import AsyncIterator

import structlog

from ..engine.llm_router import llm_router
from .registry import ToolRegistry, ToolDispatchError, get_default_registry
from .schemas import SSEEvent
from .tool_necessity import (
    HIGH_CONFIDENCE,
    log_necessity_decision,
    needs_tool_heuristic,
)
from .tools.base import ToolContext

log = structlog.get_logger()

MAX_HOPS = 3
MAX_TOOL_CALLS_PER_HOP = 4

# System prompts: scope-specific so the model knows which mental model
# to use. Kept short — long system prompts blow Qwen's context budget.
_ENTERPRISE_SYSTEM = (
    "Bạn là Kaori — trợ lý AI cho doanh nghiệp đang dùng nền tảng Kaori. "
    "Trả lời ngắn gọn bằng tiếng Việt. Khi cần dữ liệu cụ thể (quyết "
    "định gần đây, khách hàng rủi ro, hạn mức), gọi tool tương ứng "
    "thay vì đoán. Tool nào không có thì nói rõ là chưa hỗ trợ. "
    "Tuyệt đối không tự bịa số liệu."
)

_PLATFORM_SYSTEM = (
    "Bạn là Kaori Ops — trợ lý nội bộ cho admin platform Kaori. "
    "Người dùng là nhân viên Kaori (SUPER_ADMIN/ADMIN/SUPPORT) đang "
    "vận hành đa-tenant. Trả lời ngắn gọn bằng tiếng Việt. Gọi tool "
    "khi cần số liệu thật. Mọi tool call sẽ được audit — chỉ gọi khi "
    "thật sự cần."
)


async def run_tool_loop(
    *,
    user_message: str,
    history: list[dict],
    ctx: ToolContext,
    registry: ToolRegistry | None = None,
) -> AsyncIterator[SSEEvent]:
    """Drive one chat turn. Yields SSE events in order.

    The caller (``chat/router.py``) is responsible for serialising the
    yielded events to ``data: <json>\\n\\n`` lines and closing the
    stream after the final ``done`` event.
    """
    reg = registry or get_default_registry()

    yield SSEEvent(type="thinking")

    system_prompt = (
        _PLATFORM_SYSTEM if ctx.scope == "platform" else _ENTERPRISE_SYSTEM
    )
    messages: list[dict] = [{"role": "system", "content": system_prompt}]
    for turn in history:
        role = turn.get("role")
        content = turn.get("content")
        if role in {"user", "assistant"} and content:
            messages.append({"role": role, "content": content})
    messages.append({"role": "user", "content": user_message})

    tools = reg.openai_tools_for_scope(ctx.scope)

    # Knowing-doing gap mitigation (ADR-0023, paper arXiv 2605.14038).
    # Heuristic on hop 0 only: if user message strongly indicates a
    # tool is needed, force tool_choice="required" so the LLM cannot
    # silently drop the tool call. Subsequent hops use 'auto' so the
    # model can choose to stop the loop with a plain-text answer.
    assessment = needs_tool_heuristic(user_message, scope=ctx.scope)
    log_necessity_decision(
        user_message=user_message,
        assessment=assessment,
        tenant_id=ctx.enterprise_id,
    )
    forced_tool_choice = (
        "required" if assessment.confidence >= HIGH_CONFIDENCE else "auto"
    )

    final_text = ""
    for hop in range(MAX_HOPS):
        # Only force on hop 0; subsequent hops should be free to answer.
        tool_choice_for_hop = forced_tool_choice if hop == 0 else "auto"
        try:
            payload = await llm_router.chat(
                messages=messages,
                task=f"chat.{ctx.scope}",
                tools=tools,
                tool_choice=tool_choice_for_hop,
                # K-4: chat default Qwen local. Plan §10 Q4 chốt cứng.
                consent_external=False,
                enterprise_id=ctx.enterprise_id or "",
                max_tokens=1500,
            )
        except Exception as exc:
            log.exception("chat.gateway_failed", error=str(exc))
            yield SSEEvent(
                type="error",
                title="LLM Gateway lỗi",
                detail="Không gọi được model. Vui lòng thử lại.",
            )
            yield SSEEvent(type="done")
            return

        completion = (payload.get("completion") or "").strip()
        tool_calls = payload.get("tool_calls") or []
        finish_reason = payload.get("finish_reason") or "stop"

        if finish_reason != "tool_calls" or not tool_calls:
            final_text = completion
            break

        # Truncate runaway tool-call lists. Models occasionally ask for
        # the same tool 10× in one hop; cap so a runaway turn can't
        # explode the audit log or the gateway round-trip count.
        truncated_extras: list[dict] = []
        if len(tool_calls) > MAX_TOOL_CALLS_PER_HOP:
            truncated_extras = tool_calls[MAX_TOOL_CALLS_PER_HOP:]
            tool_calls = tool_calls[:MAX_TOOL_CALLS_PER_HOP]

        # Append the assistant's tool-call turn back into the message
        # list so the provider can match tool results to their request
        # ids on the next hop.
        messages.append({
            "role": "assistant",
            "content": completion,  # may be empty when finish='tool_calls'
            "tool_calls": tool_calls,
        })

        for call in tool_calls:
            tool_name = call.get("name") or ""
            tool_args = call.get("arguments") or {}
            tool_id = call.get("id") or ""

            yield SSEEvent(type="tool_call", tool=tool_name, args=tool_args)

            try:
                ok, result = await reg.dispatch(
                    name=tool_name,
                    args=tool_args,
                    ctx=ctx,
                )
            except ToolDispatchError as exc:
                ok, result = False, str(exc)

            preview = _make_preview(result)
            yield SSEEvent(
                type="tool_result",
                tool=tool_name,
                ok=ok,
                preview=preview,
            )

            messages.append({
                "role": "tool",
                "name": tool_name,
                "tool_call_id": tool_id,
                "content": json.dumps(
                    {"ok": ok, "result": result},
                    ensure_ascii=False,
                    default=str,
                ),
            })

        # Tell the model about anything we dropped so it doesn't
        # silently miss data it asked for.
        for dropped in truncated_extras:
            messages.append({
                "role": "tool",
                "name": dropped.get("name") or "",
                "tool_call_id": dropped.get("id") or "",
                "content": json.dumps({
                    "ok": False,
                    "error": (
                        f"Đã bỏ qua: vượt quá giới hạn {MAX_TOOL_CALLS_PER_HOP} "
                        "tool calls / lượt."
                    ),
                }, ensure_ascii=False),
            })
    else:
        # Loop fell through MAX_HOPS without a plain-text answer. Emit
        # a friendly note rather than nothing — surprising-but-correct
        # behaviour beats an empty bubble.
        final_text = (
            "Đã chạy đến giới hạn vòng lặp tool. Kết quả tool có ở "
            "trên — bạn có thể hỏi thêm cụ thể hơn để mình tóm tắt."
        )

    if not final_text:
        final_text = "Mình chưa có câu trả lời dứt khoát cho câu hỏi này."

    yield SSEEvent(type="message", text=final_text)
    yield SSEEvent(type="done")


def _make_preview(value, limit: int = 200) -> str:
    try:
        s = json.dumps(value, ensure_ascii=False, default=str)
    except (TypeError, ValueError):
        s = str(value)
    return s if len(s) <= limit else s[:limit] + "…"
