"""
P2-S21 D4 — runner.py tests.

Verifies the env-gated startup-hook behaviour:
  1. Disabled-by-default returns immediately
  2. Enabled but no DB pool → log error + return
  3. stop_event fires → loop exits cleanly
"""
from __future__ import annotations

import asyncio
from unittest.mock import patch

import pytest

from ai_orchestrator.reasoning.trace_distiller import runner


# ─── env gate ─────────────────────────────────────────────────────────


class TestEnvGate:

    def test_disabled_when_env_unset(self, monkeypatch):
        monkeypatch.delenv("TRACE_DISTILLER_ENABLED", raising=False)
        assert runner.is_enabled() is False

    @pytest.mark.parametrize("val", ["false", "0", "no", "off", "FALSE", "  "])
    def test_disabled_for_falsy(self, monkeypatch, val):
        monkeypatch.setenv("TRACE_DISTILLER_ENABLED", val)
        assert runner.is_enabled() is False

    @pytest.mark.parametrize("val", ["true", "1", "yes", "on", "TRUE", "On"])
    def test_enabled_for_truthy(self, monkeypatch, val):
        monkeypatch.setenv("TRACE_DISTILLER_ENABLED", val)
        assert runner.is_enabled() is True

    def test_env_int_falls_back_on_invalid(self, monkeypatch):
        monkeypatch.setenv("TRACE_DISTILLER_POLL_SECONDS", "not-a-number")
        assert runner._env_int("TRACE_DISTILLER_POLL_SECONDS", 42) == 42

    def test_env_float_falls_back_on_invalid(self, monkeypatch):
        monkeypatch.setenv("TRACE_DISTILLER_CONFIDENCE", "qwerty")
        assert runner._env_float("TRACE_DISTILLER_CONFIDENCE", 0.5) == 0.5


# ─── loop lifecycle ───────────────────────────────────────────────────


class TestLoopLifecycle:

    @pytest.mark.asyncio
    async def test_returns_immediately_when_disabled(self, monkeypatch):
        monkeypatch.setenv("TRACE_DISTILLER_ENABLED", "false")
        stop_event = asyncio.Event()
        # Should NOT hang — disabled path is a fast return
        await asyncio.wait_for(runner.run_distiller_loop(stop_event), timeout=1.0)

    @pytest.mark.asyncio
    async def test_returns_when_no_db_pool(self, monkeypatch):
        monkeypatch.setenv("TRACE_DISTILLER_ENABLED", "true")
        # Patch db_module.get_pool to return None
        with patch("ai_orchestrator.shared.db.get_pool", return_value=None):
            stop_event = asyncio.Event()
            await asyncio.wait_for(runner.run_distiller_loop(stop_event), timeout=1.0)

    @pytest.mark.asyncio
    async def test_stop_event_exits_loop_promptly(self, monkeypatch):
        """When the loop is enabled + has a pool, setting stop_event must
        cause the next `await stop_event.wait()` to return so the loop
        exits without waiting the full poll interval."""
        monkeypatch.setenv("TRACE_DISTILLER_ENABLED", "true")
        monkeypatch.setenv("TRACE_DISTILLER_POLL_SECONDS", "300")

        # Pool stub that returns 0 candidates so run_once is fast
        class _StubPool:
            async def fetch(self, *_a, **_kw):
                return []
            async def fetchrow(self, *_a, **_kw):
                return None
            async def execute(self, *_a, **_kw):
                return None

        with patch("ai_orchestrator.shared.db.get_pool", return_value=_StubPool()):
            stop_event = asyncio.Event()
            task = asyncio.create_task(runner.run_distiller_loop(stop_event))
            # Let the loop run one cycle
            await asyncio.sleep(0.05)
            stop_event.set()
            # Must exit within 2 seconds (not the 300s poll interval)
            await asyncio.wait_for(task, timeout=2.0)


# ─── stub LLM ────────────────────────────────────────────────────────


class TestStubLLM:

    @pytest.mark.asyncio
    async def test_stub_returns_for_each_prompt_type(self):
        llm = runner._build_llm_client()
        struct = await llm.complete(tenant_id="t1", prompt="5 BƯỚC SẠCH",
                                    max_tokens=100)
        semantic = await llm.complete(tenant_id="t1", prompt="INSIGHT CỐT LÕI",
                                      max_tokens=100)
        reflect = await llm.complete(tenant_id="t1", prompt="BẪY",
                                     max_tokens=100)
        assert struct.startswith("1.")
        assert "Khi" in semantic
        assert "BẪY" in reflect
