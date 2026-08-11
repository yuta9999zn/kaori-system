"""
DocSage real-engine wiring — the router singleton must register the REAL
DocSageEngine (Schema Discovery → Extraction → SQL Reasoning), not the
stub, so long "so sánh"-class questions stop falling back to pgvector
and `engines_whitelist=["docsage"]` stops 503-ing.

Also covers the temp-table sql_executor the wiring provides: it must run
DDL → inserts → SELECT on the SAME connection (temp tables are
session-scoped) and clean up after itself.
"""
from __future__ import annotations

import pytest

from ai_orchestrator.reasoning.rag.engines.docsage import DocSageEngine
from ai_orchestrator.routers import rag as rag_router_mod


@pytest.fixture(autouse=True)
def _reset_singleton():
    rag_router_mod._ROUTER_SINGLETON = None
    yield
    rag_router_mod._ROUTER_SINGLETON = None


class TestDocSageRegistration:

    def test_real_docsage_engine_registered(self):
        router = rag_router_mod._get_router()
        assert isinstance(router.engines["docsage"], DocSageEngine)

    def test_docsage_engine_has_sql_executor(self):
        """No executor wired → every SQL answer degrades to 'no executor'.
        The wiring must hand DocSage a working temp-table executor."""
        router = rag_router_mod._get_router()
        engine = router.engines["docsage"]
        assert engine.sql_reasoning.sql_executor is not None

    def test_wiring_failure_keeps_router_usable(self, monkeypatch):
        """If pool acquisition explodes at build time the router must
        still come up (stub fallback) — same graceful path as pgvector."""
        import ai_orchestrator.shared.db as shared_db

        def _boom():
            raise RuntimeError("pool down")

        monkeypatch.setattr(shared_db, "get_pool", _boom)
        router = rag_router_mod._get_router()
        assert "docsage" in router.engines  # stub or real — never missing


# ─── temp-table executor ────────────────────────────────────────────


class FakeConn:
    def __init__(self, fetch_rows):
        self.calls: list[tuple[str, tuple]] = []
        self._fetch_rows = fetch_rows

    async def execute(self, sql, *args):
        self.calls.append((sql, args))

    async def fetch(self, sql, *args):
        self.calls.append((sql, args))
        return self._fetch_rows


class _AcquireCtx:
    def __init__(self, conn):
        self._conn = conn

    async def __aenter__(self):
        return self._conn

    async def __aexit__(self, *exc):
        return False


class FakePool:
    def __init__(self, conn):
        self._conn = conn

    def acquire(self):
        return _AcquireCtx(self._conn)


class FakeRecord(dict):
    """asyncpg.Record quacks like a mapping; dict(r) must work."""


@pytest.mark.asyncio
async def test_executor_runs_ddl_inserts_query_on_one_connection():
    conn = FakeConn(fetch_rows=[FakeRecord({"branch": "B01", "revenue": 100})])
    pool = FakePool(conn)
    executor = rag_router_mod._make_docsage_sql_executor(lambda: pool)

    rows = await executor(
        ["CREATE TEMPORARY TABLE branches (branch TEXT, revenue NUMERIC)"],
        [("INSERT INTO branches (branch, revenue) VALUES ($1, $2)", ["B01", 100])],
        "SELECT branch, revenue FROM branches",
    )

    assert rows == [{"branch": "B01", "revenue": 100}]
    executed = [c[0] for c in conn.calls]
    ddl_idx = executed.index(
        "CREATE TEMPORARY TABLE branches (branch TEXT, revenue NUMERIC)")
    ins_idx = executed.index(
        "INSERT INTO branches (branch, revenue) VALUES ($1, $2)")
    sel_idx = executed.index("SELECT branch, revenue FROM branches")
    assert ddl_idx < ins_idx < sel_idx
    # insert params flow through asyncpg binding, not interpolation
    assert conn.calls[ins_idx][1] == ("B01", 100)


@pytest.mark.asyncio
async def test_executor_drops_temp_tables_after_query():
    """Pooled connections are reused — leftover temp tables would make
    the next query's CREATE TEMPORARY TABLE collide."""
    conn = FakeConn(fetch_rows=[])
    executor = rag_router_mod._make_docsage_sql_executor(lambda: FakePool(conn))

    await executor(
        ["CREATE TEMPORARY TABLE t1 (a TEXT)",
         "CREATE TEMPORARY TABLE t2 (b TEXT)"],
        [],
        "SELECT a FROM t1",
    )

    executed = [c[0] for c in conn.calls]
    assert any("DROP TABLE IF EXISTS t1" in s for s in executed)
    assert any("DROP TABLE IF EXISTS t2" in s for s in executed)


@pytest.mark.asyncio
async def test_executor_drops_temp_tables_even_on_query_failure():
    class ExplodingConn(FakeConn):
        async def fetch(self, sql, *args):
            self.calls.append((sql, args))
            raise RuntimeError("bad select")

    conn = ExplodingConn(fetch_rows=[])
    executor = rag_router_mod._make_docsage_sql_executor(lambda: FakePool(conn))

    with pytest.raises(RuntimeError):
        await executor(["CREATE TEMPORARY TABLE t1 (a TEXT)"], [], "SELECT x")

    executed = [c[0] for c in conn.calls]
    assert any("DROP TABLE IF EXISTS t1" in s for s in executed)
