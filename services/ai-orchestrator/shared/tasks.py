"""Fire-and-forget background tasks có giữ strong reference.

``asyncio.create_task`` chỉ được event loop giữ WEAK reference — router
bắn worker nền rồi vứt ref thì GC có thể thu hồi task GIỮA CHỪNG: coroutine
dừng không log, không exception, DB treo 'running' vĩnh viễn (run mồ côi
c9c00395, finding 2026-08-11). Registry này giữ strong ref tới khi task
kết thúc, và done-callback tiêu thụ exception để lỗi hiện trong log thay
vì "Task exception was never retrieved" lúc GC.
"""
from __future__ import annotations

import asyncio
from typing import Any, Coroutine, Optional

import structlog

log = structlog.get_logger()

_BACKGROUND_TASKS: set[asyncio.Task] = set()


def spawn(coro: Coroutine[Any, Any, Any], *, name: Optional[str] = None) -> asyncio.Task:
    """create_task + strong ref + exception logging. Dùng thay cho mọi
    ``asyncio.create_task`` fire-and-forget ở router/worker."""
    task = asyncio.create_task(coro, name=name)
    _BACKGROUND_TASKS.add(task)
    task.add_done_callback(_on_done)
    return task


def _on_done(task: asyncio.Task) -> None:
    _BACKGROUND_TASKS.discard(task)
    if task.cancelled():
        log.warning("background_task.cancelled", task=task.get_name())
        return
    exc = task.exception()  # đánh dấu đã retrieve — hết cảnh báo GC
    if exc is not None:
        log.error("background_task.crashed", task=task.get_name(),
                  error=str(exc) or type(exc).__name__)
