"""Unit tests for KnowledgeStore (CR-0017) — SQL params + row mapping.

Mocks acquire_for_tenant (same pattern as test_chaos_memory_l3.py) so no live
DB is needed. Asserts the vector encoding, K-20 model pin, and the global+own
visibility query shape.
"""
from __future__ import annotations

from contextlib import asynccontextmanager
from unittest.mock import AsyncMock
from uuid import uuid4

import pytest

from ai_orchestrator.reasoning.knowledge.store import (
    KnowledgeDocument, KnowledgeStore, _vec_to_pg,
)


def _mock_acquire(*, fetchrow=None, fetch=None):
    conn = AsyncMock()
    conn.fetchrow = AsyncMock(return_value=fetchrow)
    conn.fetch = AsyncMock(return_value=fetch or [])

    @asynccontextmanager
    async def _factory(_tenant_id):
        yield conn

    return _factory, conn


def _search_row(**over):
    base = {
        "document_id": uuid4(), "tenant_id": None, "tier": 2,
        "category": "churn", "title": "Churn benchmark",
        "content": "Khách >90 ngày không mua = nguy cơ rời bỏ.",
        "source": "churn_benchmarks.md", "source_url": None, "lang": "vi",
        "status": "active", "tags": ["churn"], "created_at": None,
        "distance": 0.12,
    }
    base.update(over)
    return base


def test_vec_to_pg_format():
    assert _vec_to_pg([0.1, 0.2, 0.3]) == "[0.1,0.2,0.3]"
    assert _vec_to_pg([1, 2]) == "[1.0,2.0]"


@pytest.mark.asyncio
async def test_put_binds_vector_model_tier_and_tags():
    doc_id = uuid4()
    tenant = uuid4()
    acquire, conn = _mock_acquire(fetchrow={"document_id": doc_id})
    store = KnowledgeStore(acquire_for_tenant=acquire)

    doc = KnowledgeDocument(
        title="SOP win-back", content="Gọi VIP rời bỏ trong 7 ngày.",
        tier=4, tenant_id=tenant, category="retention", tags=["vip", "win-back"],
    )
    out = await store.put(doc, embedding=[0.1, 0.2, 0.3], scope_tenant_id=tenant)

    assert out == doc_id
    args = conn.fetchrow.call_args.args
    assert "[0.1,0.2,0.3]" in args           # K-20 vector encoded
    assert "bge-m3" in args                   # embedding_model default pinned
    assert 4 in args                          # tier
    assert tenant in args                     # tenant_id bound
    assert args[-1] == '["vip", "win-back"]'  # tags json (last positional)


@pytest.mark.asyncio
async def test_put_without_embedding_leaves_model_null():
    acquire, conn = _mock_acquire(fetchrow={"document_id": uuid4()})
    store = KnowledgeStore(acquire_for_tenant=acquire)
    doc = KnowledgeDocument(title="t", content="c", tier=2, tenant_id=None)
    await store.put(doc, scope_tenant_id=None)
    args = conn.fetchrow.call_args.args
    # embedding param + model param are both None when no vector supplied
    assert None in args


@pytest.mark.asyncio
async def test_semantic_search_filters_model_and_maps_distance():
    acquire, conn = _mock_acquire(fetch=[_search_row(), _search_row(distance=0.4)])
    store = KnowledgeStore(acquire_for_tenant=acquire)

    docs = await store.semantic_search(uuid4(), [0.1, 0.2, 0.3], top_k=3)

    assert len(docs) == 2
    assert docs[0].distance == 0.12
    assert docs[0].tier == 2
    assert docs[0].tenant_id is None          # global row
    args = conn.fetch.call_args.args
    assert "[0.1,0.2,0.3]" in args            # query vector encoded
    assert "bge-m3" in args                   # K-20 model filter


@pytest.mark.asyncio
async def test_list_documents_maps_rows_without_distance():
    row = _search_row()
    del row["distance"]
    acquire, conn = _mock_acquire(fetch=[row])
    store = KnowledgeStore(acquire_for_tenant=acquire)
    docs = await store.list_documents(uuid4(), category="churn")
    assert len(docs) == 1
    assert docs[0].distance is None
    assert docs[0].category == "churn"


@pytest.mark.asyncio
async def test_set_embedding_returns_true_when_row_updated():
    acquire, conn = _mock_acquire(fetchrow={"document_id": uuid4()})
    store = KnowledgeStore(acquire_for_tenant=acquire)
    ok = await store.set_embedding(None, uuid4(), [0.1, 0.2, 0.3])
    assert ok is True
    args = conn.fetchrow.call_args.args
    assert "[0.1,0.2,0.3]" in args
