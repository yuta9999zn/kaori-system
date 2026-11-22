"""
Phát hiện 21/11/2026 — watchdog run làm sạch mồ côi chết ở mọi lượt quét trừ
lượt đầu: ``pipeline_watchdog.sweep_failed: invalid input syntax for type
uuid: ""``.

GUC tự đặt từng bị ``SET LOCAL`` đọc lại là ``''`` khi transaction kết thúc;
trên kết nối pool từng phục vụ ``acquire_for_tenant``, vế
``current_setting('app.enterprise_id', true)::uuid`` của policy tenant ném lỗi
dù ``admin_bypass_*`` đã cho qua. ``acquire_cross_tenant`` nay ghim GUC tenant
về UUID nil trong cùng transaction admin.

Test Postgres thật chỉ chạy khi có ``KAORI_RLS_TEST_DSN`` (role NOBYPASSRLS).
"""
from __future__ import annotations

import os
import uuid
from contextlib import asynccontextmanager

import pytest

import data_pipeline.shared.db as db


class _FakeConn:
    def __init__(self) -> None:
        self.executed: list[tuple[str, tuple]] = []

    async def execute(self, sql, *args):
        self.executed.append((sql, args))
        return "SELECT 1"

    def transaction(self):
        @asynccontextmanager
        async def _tx():
            yield
        return _tx()


class _FakePool:
    def __init__(self, conn) -> None:
        self.conn = conn

    def acquire(self, timeout=None):
        @asynccontextmanager
        async def _cm():
            yield self.conn
        return _cm()


@pytest.mark.asyncio
async def test_cross_tenant_pins_tenant_gucs_to_nil_uuid(monkeypatch):
    conn = _FakeConn()
    monkeypatch.setattr(db, "get_pool", lambda: _FakePool(conn))

    async with db.acquire_cross_tenant() as got:
        assert got is conn
        assert len(conn.executed) == 2

    (admin_sql, _), (pin_sql, pin_args) = conn.executed
    assert "app.is_admin" in admin_sql
    assert "set_config('app.enterprise_id'" in pin_sql
    assert "set_config('app.current_enterprise_id'" in pin_sql
    assert ", true)" in pin_sql
    assert pin_args == (db.NIL_TENANT_UUID,)
    assert uuid.UUID(db.NIL_TENANT_UUID).int == 0


_DSN = os.getenv("KAORI_RLS_TEST_DSN")


@pytest.mark.skipif(not _DSN, reason="cần KAORI_RLS_TEST_DSN (role NOBYPASSRLS)")
@pytest.mark.asyncio
async def test_live_sweep_query_survives_a_reused_tenant_connection(monkeypatch):
    import asyncpg

    pool = await asyncpg.create_pool(_DSN, min_size=1, max_size=1)
    try:
        monkeypatch.setattr(db, "get_pool", lambda: pool)

        async with pool.acquire() as conn:
            async with conn.transaction():
                await conn.execute(
                    "SELECT set_config('app.enterprise_id', $1, true), "
                    "       set_config('app.current_enterprise_id', $1, true)",
                    "11111111-1111-1111-1111-111111111111",
                )
            assert await conn.fetchval(
                "SELECT current_setting('app.enterprise_id', true)") == ""

        async with db.acquire_cross_tenant() as conn:
            await conn.fetchval(
                "SELECT count(*) FROM pipeline_runs WHERE status = 'running'")
    finally:
        await pool.close()
