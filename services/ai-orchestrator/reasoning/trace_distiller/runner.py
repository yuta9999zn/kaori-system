"""
P2-S21 D4 — startup hook for TraceDistillerWorker.

Long-running asyncio task that wraps `TraceDistillerWorker.run_once()`
in a poll loop. Env-gated so Phase 1.5 stays off-by-default; flip on
per deployment when MemoryService backend is wired to the production
Postgres adapter.

Env vars
--------
TRACE_DISTILLER_ENABLED      "true" / "1" → start the runner (default off)
TRACE_DISTILLER_POLL_SECONDS  poll interval (default 300 = 5 min)
TRACE_DISTILLER_BATCH_SIZE    rows per batch (default 20)
TRACE_DISTILLER_CONFIDENCE    confidence threshold (default 0.6)

Side-effect class (K-17): the loop body is `write_idempotent` per
worker docstring. The runner itself is plumbing — no decisions, no
state ownership.
"""
from __future__ import annotations

import asyncio
import os
from typing import Optional

import structlog

log = structlog.get_logger()


def _env_truthy(name: str, default: str = "false") -> bool:
    return os.getenv(name, default).strip().lower() in {"1", "true", "yes", "on"}


def _env_int(name: str, default: int) -> int:
    raw = os.getenv(name)
    if raw is None:
        return default
    try:
        return int(raw)
    except ValueError:
        log.warning("trace_distiller.env.invalid_int",
                    name=name, raw=raw, default=default)
        return default


def _env_float(name: str, default: float) -> float:
    raw = os.getenv(name)
    if raw is None:
        return default
    try:
        return float(raw)
    except ValueError:
        log.warning("trace_distiller.env.invalid_float",
                    name=name, raw=raw, default=default)
        return default


def is_enabled() -> bool:
    """Public predicate so callers can fast-skip construction when off."""
    return _env_truthy("TRACE_DISTILLER_ENABLED")


async def run_distiller_loop(stop_event: asyncio.Event) -> None:
    """Poll loop. Builds worker once at startup, then calls run_once()
    every poll_interval seconds until stop_event is set.

    Designed for the standard FastAPI lifespan pattern::

        stop_event = asyncio.Event()
        task = asyncio.create_task(run_distiller_loop(stop_event))
        ...
        stop_event.set()
        await asyncio.wait_for(task, timeout=10.0)

    If the env gate is off, the function returns immediately — caller
    can always schedule the task; it's cheap when disabled.
    """
    if not is_enabled():
        log.info("trace_distiller.disabled")
        return

    poll_seconds = _env_int("TRACE_DISTILLER_POLL_SECONDS", 300)
    batch_size = _env_int("TRACE_DISTILLER_BATCH_SIZE", 20)
    confidence = _env_float("TRACE_DISTILLER_CONFIDENCE", 0.6)

    # Late imports keep this module cheap when disabled.
    from ...shared import db as db_module
    from ..memory.service import MemoryService
    from .transformer import TCubeTransformer
    from .worker import TraceDistillerWorker

    pool = db_module.get_pool()
    if pool is None:
        log.error("trace_distiller.no_pool")
        return

    # Phase 1.5: LLM client is a stub for now — wiring to the real
    # llm-gateway adapter is the follow-up. The worker still runs the
    # full DB → distill (stub) → mark cycle so we can verify end-to-end
    # plumbing under load testing.
    llm_client = _build_llm_client()
    transformer = TCubeTransformer(llm_client)
    memsvc = MemoryService()  # InMemory default — production swap is env-var
    worker = TraceDistillerWorker(
        db=pool,
        transformer=transformer,
        memory_service=memsvc,
        confidence_threshold=confidence,
    )

    log.info("trace_distiller.started",
             poll_seconds=poll_seconds,
             batch_size=batch_size,
             confidence=confidence)

    while not stop_event.is_set():
        try:
            stats = await worker.run_once(batch_size=batch_size)
            if stats.candidates_scanned:
                log.info("trace_distiller.cycle",
                         scanned=stats.candidates_scanned,
                         ok=stats.distilled_ok,
                         failed=stats.distilled_failed,
                         skipped_conf=stats.skipped_low_conf,
                         skipped_retry=stats.skipped_max_retry)
        except Exception:
            log.exception("trace_distiller.cycle_error")
        try:
            await asyncio.wait_for(stop_event.wait(), timeout=poll_seconds)
        except asyncio.TimeoutError:
            continue

    log.info("trace_distiller.stopped")


def _build_llm_client():
    """Returns a thin async stub for the llm-gateway adapter.

    Production path: import from `services/llm-gateway/...` once that
    adapter exposes an async Python client (P2-S21 follow-up). For now,
    the stub returns short canned strings so the loop runs without
    blocking on a live LLM call.
    """
    class _StubLLM:
        async def complete(self, *, tenant_id, prompt, max_tokens, model=None):
            if "5 BƯỚC" in prompt or "5 BUOC" in prompt:
                return "1. Đọc data\n2. Xử lý\n3. Quyết định\n4. Hành động\n5. Đo lường"
            if "INSIGHT" in prompt:
                return "Khi tình huống X, làm Y để đạt Z."
            return "- BẪY: chưa có pattern nổi bật | TRÁNH: theo dõi step đầu."
    return _StubLLM()
