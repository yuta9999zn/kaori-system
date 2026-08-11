"""
Regression — DocSage's lazy `shared.db` imports were written as
`from ...shared.db import acquire_for_tenant`, which resolves to the
non-existent `reasoning.rag.shared` package. The path never ran while
the engine sat unwired; the moment the real engine was registered,
every db_pool-backed call 500-ed with ModuleNotFoundError (live repro
2026-08-02). Convention fix: absolute `ai_orchestrator.shared.db`,
same as pgvector_real.

Each test drives one module's db-touching method with a real (fake)
pool so the lazy import actually executes.
"""
from __future__ import annotations

from contextlib import asynccontextmanager
from unittest.mock import MagicMock
from uuid import UUID

import pytest

import ai_orchestrator.shared.db as shared_db
from ai_orchestrator.reasoning.rag.engines.docsage.engine import DocSageEngine
from ai_orchestrator.reasoning.rag.engines.docsage.extraction import (
    StructuredExtraction,
)
from ai_orchestrator.reasoning.rag.engines.docsage.schema_discovery import (
    SchemaDiscovery,
)

ENT = UUID("11111111-1111-1111-1111-111111111111")
SCHEMA_ID = UUID("22222222-2222-2222-2222-222222222222")


class FakeConn:
    async def fetch(self, sql, *args):
        return []

    async def fetchrow(self, sql, *args):
        return None

    async def execute(self, sql, *args):
        return None


@pytest.fixture
def fake_acquire(monkeypatch):
    seen = {}

    @asynccontextmanager
    async def _acquire(tenant_id):
        seen["tenant_id"] = tenant_id
        yield FakeConn()

    monkeypatch.setattr(shared_db, "acquire_for_tenant", _acquire)
    return seen


@pytest.mark.asyncio
async def test_engine_load_corpus_import_resolves(fake_acquire):
    eng = DocSageEngine(llm_router=MagicMock(), db_pool=object())
    excerpts, meta = await eng._load_corpus(ENT)
    assert excerpts == [] and meta == {}
    assert fake_acquire["tenant_id"] == ENT


@pytest.mark.asyncio
async def test_schema_discovery_cache_lookup_import_resolves(fake_acquire):
    sd = SchemaDiscovery(llm_router=MagicMock(), db_pool=object())
    assert await sd._cache_lookup_or_none(ENT, "hash") is None
    assert fake_acquire["tenant_id"] == ENT


@pytest.mark.asyncio
async def test_extraction_cache_lookup_import_resolves(fake_acquire):
    se = StructuredExtraction(llm_router=MagicMock(), db_pool=object())
    assert await se._cache_lookup_or_none(ENT, SCHEMA_ID, "doc-1") is None
    assert fake_acquire["tenant_id"] == ENT
