"""
RAG engines — pluggable abstract base + 3 implementations per ADR-0019.

Each engine answers a query + returns RAGAnswer with engine-specific
citation shape (text snippet for pgvector, page-range for pageindex,
SQL+rows for docsage). The router (rag.router) picks per query
characteristics + tenant_settings.rag_engines whitelist.

Phase 1.5 P15-S10:
  pgvector_stub  — stub until pgvector real impl lands; returns sentinel
                   citation so router tests can assert routing decisions
  pageindex_engine — wraps reasoning.rag.pageindex (D7 ships StubBuilder)
  docsage_stub   — raises NotImplementedError until S11 D6
"""
from __future__ import annotations

from .base import RAGAnswer, RAGCitation, RAGEngine, RAGEngineUnavailable, RAGQuery
from .docsage_stub import DocSageStubEngine
from .pageindex_engine import PageIndexEngine
from .pgvector_stub import PGVectorStubEngine

__all__ = [
    "RAGAnswer",
    "RAGCitation",
    "RAGEngine",
    "RAGEngineUnavailable",
    "RAGQuery",
    "DocSageStubEngine",
    "PageIndexEngine",
    "PGVectorStubEngine",
]
