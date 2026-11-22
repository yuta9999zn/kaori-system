"""
Finding 2026-11-21 — watchdog run mồ côi chết ở mọi lượt quét trừ lượt đầu:
``analysis_watchdog.sweep_failed: invalid input syntax for type uuid: ""``.

Nguyên nhân: GUC tự đặt từng bị ``SET LOCAL`` trên một session đọc lại là
``''`` (không phải NULL) khi transaction kết thúc. Kết nối pool từng phục vụ
``acquire_for_tenant`` mang ``app.enterprise_id = ''``; policy tenant
``current_setting('app.enterprise_id', true)::uuid`` ném lỗi dù policy
``admin_bypass_*`` đã cho qua (Postgres không ngắt mạch OR). Lượt quét đầu
lúc khởi động chạy được chỉ vì pool còn mới — run mồ côi kẹt tới lần
restart kế tiếp.

Sửa: ``acquire_cross_tenant`` ghim GUC tenant về UUID nil (ép kiểu được,
không khớp enterprise nào) trong cùng transaction admin.

Test pool giả chạy trên CI; test Postgres thật chỉ chạy khi có
``KAORI_RLS_TEST_DSN`` (role NOBYPASSRLS, vd ``kaori_app``).
"""
from __future__ import annotations

import os
from contextlib import asynccontextmanager

import pytest

from ai_orchestrator.shared import db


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
        # Ghim xong TRƯỚC khi caller chạy câu nào.
        assert len(conn.executed) == 2

    (admin_sql, _), (pin_sql, pin_args) = conn.executed
    assert "app.is_admin" in admin_sql
    assert "set_config('app.enterprise_id'" in pin_sql
    assert "set_config('app.current_enterprise_id'" in pin_sql
    assert ", true)" in pin_sql  # LOCAL — hết hiệu lực khi transaction xong
    assert pin_args == (db.NIL_TENANT_UUID,)


def test_nil_tenant_uuid_is_a_valid_uuid_that_no_tenant_owns():
    import uuid

    assert uuid.UUID(db.NIL_TENANT_UUID).int == 0


# ── Postgres thật ────────────────────────────────────────────────────────

_DSN = os.getenv("KAORI_RLS_TEST_DSN")
_live = pytest.mark.skipif(not _DSN, reason="cần KAORI_RLS_TEST_DSN (role NOBYPASSRLS)")


@_live
@pytest.mark.asyncio
async def test_live_sweep_query_survives_a_reused_tenant_connection(monkeypatch):
    import asyncpg

    # Một kết nối duy nhất → chắc chắn dùng lại đúng session vừa phục vụ tenant.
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
            # Điều kiện gây lỗi: GUC giờ là '' chứ không phải NULL.
            assert await conn.fetchval(
                "SELECT current_setting('app.enterprise_id', true)") == ""

        async with db.acquire_cross_tenant() as conn:
            # Cùng dạng câu với watchdog; trước khi sửa câu này ném lỗi uuid "".
            await conn.fetchval(
                "SELECT count(*) FROM analysis_runs "
                "WHERE status IN ('queued', 'running')")

        # Ghim là LOCAL: ra khỏi transaction thì không còn nil UUID / admin.
        async with pool.acquire() as conn:
            assert await conn.fetchval(
                "SELECT current_setting('app.enterprise_id', true)") == ""
            assert await conn.fetchval(
                "SELECT current_setting('app.is_admin', true)") in ("", None)
    finally:
        await pool.close()


@_live
@pytest.mark.asyncio
async def test_live_nil_uuid_alone_grants_no_rows():
    import asyncpg

    conn = await asyncpg.connect(_DSN)
    try:
        async with conn.transaction():
            await conn.execute(db._PIN_NIL_TENANT_SQL, db.NIL_TENANT_UUID)
            assert await conn.fetchval("SELECT count(*) FROM analysis_runs") == 0
    finally:
        await conn.close()
