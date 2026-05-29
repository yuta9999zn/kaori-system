"""Regression guard for the schema↔runtime column mismatch (mig 117).

The runner / state_store historically SELECTed columns that no migration ever
created — node_type_catalog_key, config_json, condition_expr — so the run path
could only ever pass against a mocked DB. mig 117 makes node_type_catalog_key a
real column and the runner aliases the real `config` / `condition` columns.

This test pins the SELECT to the REAL column names so a refactor can't silently
reintroduce the phantom columns.
"""
from __future__ import annotations

import asyncio
from contextlib import asynccontextmanager
from unittest.mock import AsyncMock, patch
from uuid import uuid4

from ai_orchestrator.workflow_runtime import state_store


def test_load_definition_selects_real_columns():
    conn = AsyncMock()
    conn.fetchrow.return_value = {
        "workflow_id": uuid4(), "enterprise_id": uuid4(), "workspace_id": uuid4(),
    }
    conn.fetch.return_value = []

    @asynccontextmanager
    async def _fake(_enterprise_id):
        yield conn

    with patch("ai_orchestrator.shared.db.acquire_for_tenant", _fake):
        asyncio.run(state_store.load_workflow_definition(uuid4(), uuid4()))

    sqls = " ".join(str(c.args[0]) for c in conn.fetch.await_args_list)
    # Executor key is now a real column (mig 117).
    assert "node_type_catalog_key" in sqls
    # config / condition are the real columns — aliased to the runner's names,
    # never selected as standalone phantom columns.
    assert "config AS config_json" in sqls
    assert "condition AS condition_expr" in sqls
    assert "config_json," not in sqls.replace("config AS config_json", "")
