"""
Finding 2026-08-11 — ``asyncio.create_task`` giữ WEAK reference: router
bắn worker nền (analytics.py, frameworks.py, reports.py, multi_tier.py)
mà không giữ ref thì GC có thể thu hồi task giữa chừng — run biến mất
không log, DB treo 'running' (run mồ côi c9c00395). ``shared.tasks.spawn``
phải giữ strong ref tới khi task xong và tiêu thụ exception để không
rơi vào "Task exception was never retrieved".
"""
from __future__ import annotations

import asyncio
import gc

import pytest

from ai_orchestrator.shared.tasks import _BACKGROUND_TASKS, spawn


@pytest.mark.asyncio
async def test_spawn_holds_strong_reference_until_done():
    done = asyncio.Event()

    async def work():
        await asyncio.sleep(0.05)
        done.set()

    spawn(work())  # cố tình KHÔNG giữ ref phía caller
    gc.collect()

    await asyncio.wait_for(done.wait(), timeout=2.0)


@pytest.mark.asyncio
async def test_spawn_registry_releases_after_completion():
    async def work():
        return 42

    task = spawn(work())
    await task
    await asyncio.sleep(0)  # cho done-callback chạy

    assert task not in _BACKGROUND_TASKS


@pytest.mark.asyncio
async def test_spawn_consumes_exception_from_registry():
    async def boom():
        raise RuntimeError("nổ có chủ đích")

    task = spawn(boom())
    # Đợi task kết thúc mà không await trực tiếp (caller thật không await).
    while not task.done():
        await asyncio.sleep(0.01)
    await asyncio.sleep(0)  # done-callback

    assert task not in _BACKGROUND_TASKS
    # Exception đã được done-callback tiêu thụ → retrieve lại không còn
    # cảnh báo "never retrieved"; task.exception() vẫn trả về nó.
    assert isinstance(task.exception(), RuntimeError)
