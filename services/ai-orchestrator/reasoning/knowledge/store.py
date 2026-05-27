"""KnowledgeStore — Postgres + pgvector backend for the domain knowledge base.

Mirrors reasoning/memory/postgres_l3.py: the constructor takes an
``acquire_for_tenant`` async-context-manager factory so tests inject a mock
without monkey-patching shared.db.

K-1: every method goes through acquire_for_tenant(enterprise_id), which sets
the RLS GUC. The migration-106 policy then exposes GLOBAL rows (tenant_id IS
NULL, tiers 1-3) + the tenant's OWN rows (tier 4), but only lets the tenant
WRITE its own. K-20: embedding_model pinned per row; semantic_search filters by
it so a model upgrade evicts stale vectors.
"""
from __future__ import annotations

import json
import os
from dataclasses import dataclass, field
from datetime import datetime
from typing import Optional
from uuid import UUID, uuid4

import structlog

log = structlog.get_logger()

# Same env knob as memory/postgres_l3 + llm-gateway so one flip evicts stale
# vectors everywhere.
EMBEDDING_MODEL = os.getenv("EMBEDDING_MODEL", "bge-m3")


@dataclass
class KnowledgeDocument:
    """One knowledge entry. ``tenant_id`` NULL = global (tier 1-3); non-NULL =
    tenant-specific (tier 4). The migration CHECK enforces that scope."""
    title: str
    content: str
    tier: int
    document_id: UUID = field(default_factory=uuid4)
    tenant_id: Optional[UUID] = None
    category: Optional[str] = None
    source: Optional[str] = None
    source_url: Optional[str] = None
    lang: str = "vi"
    status: str = "active"
    tags: list = field(default_factory=list)
    distance: Optional[float] = None      # set by semantic_search
    created_at: Optional[datetime] = None


class KnowledgeStore:
    def __init__(self, *, acquire_for_tenant):
        self._acquire = acquire_for_tenant

    # ─── Write ────────────────────────────────────────────────────
    async def put(
        self, doc: KnowledgeDocument, *,
        embedding: Optional[list[float]] = None,
        model_name: Optional[str] = None,
        scope_tenant_id: Optional[UUID] = None,
    ) -> UUID:
        """Insert/upsert a knowledge row. ``scope_tenant_id`` is the enterprise
        whose RLS GUC scopes the write (defaults to ``doc.tenant_id``) — pass it
        explicitly for the tenant path where doc.tenant_id == the caller."""
        model = model_name if embedding else None
        if embedding and model_name is None:
            model = EMBEDDING_MODEL
        scope = scope_tenant_id if scope_tenant_id is not None else doc.tenant_id
        async with self._acquire(scope) as conn:
            row = await conn.fetchrow(
                """INSERT INTO knowledge_documents
                       (document_id, tenant_id, tier, category, title, content,
                        source, source_url, lang, status, embedding,
                        embedding_model, tags)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13::jsonb)
                   ON CONFLICT (document_id) DO UPDATE
                     SET title = EXCLUDED.title,
                         content = EXCLUDED.content,
                         category = EXCLUDED.category,
                         source = EXCLUDED.source,
                         source_url = EXCLUDED.source_url,
                         status = EXCLUDED.status,
                         embedding = EXCLUDED.embedding,
                         embedding_model = EXCLUDED.embedding_model,
                         tags = EXCLUDED.tags,
                         updated_at = NOW()
                   RETURNING document_id""",
                doc.document_id, doc.tenant_id, doc.tier, doc.category,
                doc.title, doc.content, doc.source, doc.source_url,
                doc.lang, doc.status,
                _vec_to_pg(embedding) if embedding else None, model,
                json.dumps(doc.tags, ensure_ascii=False),
            )
        return row["document_id"] if row else doc.document_id

    async def set_embedding(
        self, scope_tenant_id: Optional[UUID], document_id: UUID,
        embedding: list[float], *, model_name: Optional[str] = None,
    ) -> bool:
        """Fill the embedding of a row landed without one (seeded global rows /
        bg re-embed). Returns True when a row was updated."""
        model = model_name or EMBEDDING_MODEL
        async with self._acquire(scope_tenant_id) as conn:
            row = await conn.fetchrow(
                """UPDATE knowledge_documents
                   SET embedding = $1, embedding_model = $2, updated_at = NOW()
                   WHERE document_id = $3
                   RETURNING document_id""",
                _vec_to_pg(embedding), model, document_id,
            )
        return row is not None

    # ─── Read ─────────────────────────────────────────────────────
    async def list_documents(
        self, scope_tenant_id: Optional[UUID], *,
        status: str = "active", category: Optional[str] = None,
        limit: int = 100,
    ) -> list[KnowledgeDocument]:
        """List rows visible to the tenant (RLS = global + own). ``category``
        optional filter."""
        async with self._acquire(scope_tenant_id) as conn:
            rows = await conn.fetch(
                """SELECT document_id, tenant_id, tier, category, title, content,
                          source, source_url, lang, status, tags, created_at
                   FROM knowledge_documents
                   WHERE status = $1
                     AND ($2::text IS NULL OR category = $2)
                   ORDER BY tier ASC, created_at DESC
                   LIMIT $3""",
                status, category, limit,
            )
        return [self._row_to_doc(r) for r in rows]

    async def semantic_search(
        self, scope_tenant_id: Optional[UUID], query_embedding: list[float], *,
        top_k: int = 5, model_name: Optional[str] = None,
        category: Optional[str] = None, status: str = "active",
    ) -> list[KnowledgeDocument]:
        """Top-k knowledge docs by cosine distance to ``query_embedding``.
        RLS exposes global + own; K-20 filters by embedding_model. Each returned
        doc carries ``distance`` (smaller = closer)."""
        model = model_name or EMBEDDING_MODEL
        async with self._acquire(scope_tenant_id) as conn:
            rows = await conn.fetch(
                """SELECT document_id, tenant_id, tier, category, title, content,
                          source, source_url, lang, status, tags, created_at,
                          embedding <=> $1 AS distance
                   FROM knowledge_documents
                   WHERE embedding IS NOT NULL
                     AND embedding_model = $2
                     AND status = $3
                     AND ($4::text IS NULL OR category = $4)
                   ORDER BY embedding <=> $1
                   LIMIT $5""",
                _vec_to_pg(query_embedding), model, status, category, top_k,
            )
        return [self._row_to_doc(r) for r in rows]

    async def list_unembedded(
        self, scope_tenant_id: Optional[UUID], *, limit: int = 100,
    ) -> list[KnowledgeDocument]:
        """Rows without an embedding yet (seeded global rows awaiting re-embed)."""
        async with self._acquire(scope_tenant_id) as conn:
            rows = await conn.fetch(
                """SELECT document_id, tenant_id, tier, category, title, content,
                          source, source_url, lang, status, tags, created_at
                   FROM knowledge_documents
                   WHERE embedding IS NULL AND status = 'active'
                   ORDER BY created_at ASC
                   LIMIT $1""",
                limit,
            )
        return [self._row_to_doc(r) for r in rows]

    # ─── Helpers ──────────────────────────────────────────────────
    def _row_to_doc(self, row) -> KnowledgeDocument:
        tags = row["tags"]
        if isinstance(tags, str):
            tags = json.loads(tags)
        return KnowledgeDocument(
            document_id=row["document_id"],
            tenant_id=row["tenant_id"],
            tier=row["tier"],
            category=row["category"],
            title=row["title"],
            content=row["content"],
            source=row["source"],
            source_url=row["source_url"],
            lang=row["lang"],
            status=row["status"],
            tags=tags or [],
            distance=float(row["distance"]) if "distance" in row.keys() and row["distance"] is not None else None,
            created_at=row["created_at"],
        )


def _vec_to_pg(v: list[float]) -> str:
    """pgvector accepts the literal '[1,2,3]' string on parameter binding —
    same encoding memory/postgres_l3.py uses."""
    return "[" + ",".join(repr(float(x)) for x in v) + "]"
