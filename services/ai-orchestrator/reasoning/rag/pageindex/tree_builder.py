"""
PageIndex tree builder — RAG-PAGEINDEX-001 contract surface.

Phase 1.5 P15-S10 D7. The real implementation wraps the upstream
PageIndex package (PyPI `pageindex` 0.2.8, MIT licensed) which calls
an LLM to traverse the source document and emit a hierarchical
Table-of-Contents tree. This module ships:

  * Tree + Node dataclasses — the wire shape that the retriever
    (D8 RAG-PAGEINDEX-002) and the persistence layer
    (migration 045 pageindex_trees) consume.
  * Abstract `PageIndexTreeBuilder` base — extracts the contract so
    StubPageIndexTreeBuilder (this file) and the future
    UpstreamPageIndexTreeBuilder share an interface for the router.
  * `StubPageIndexTreeBuilder` — deterministic synthetic tree so
    end-to-end tests of the RAG router (D6) and downstream consumers
    don't need an LLM call until the upstream wrap lands.

Build is async because the upstream wrap will be I/O-bound (LLM
HTTPS round-trips); the stub matches that signature so swap-in is
zero-friction.

Side-effect class (per K-17 declaration once wired into Temporal
in D7 follow-up): `external` — LLM calls during build. Idempotency
key derived per `sha256(tenant_id || doc_sha256)`; same input
deterministic same tree (per upstream contract).
"""
from __future__ import annotations

import hashlib
from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from typing import Any, Optional


# ---------------------------------------------------------------------------
# Wire shapes — frozen so the tree is hashable + persistable as JSONB
# without surprises (a mutating consumer would silently invalidate the
# cache key).
# ---------------------------------------------------------------------------


@dataclass(frozen=True)
class PageIndexNode:
    """One node in the PageIndex hierarchical tree.

    Fields mirror the upstream PageIndex schema (per
    https://github.com/VectifyAI/PageIndex):

      title         — section/chapter title as discovered by the LLM
      summary       — 1-3 sentence node summary (what's in this branch)
      page_start    — 1-indexed first page of this node's content
      page_end      — 1-indexed last page (inclusive)
      children      — child nodes; empty tuple at leaves
      doc_offset_start  — character offset into source text (markdown only;
                          PDFs report page numbers and leave offsets None)
      doc_offset_end    — same
    """

    title: str
    summary: str
    page_start: Optional[int] = None
    page_end: Optional[int] = None
    children: tuple["PageIndexNode", ...] = field(default_factory=tuple)
    doc_offset_start: Optional[int] = None
    doc_offset_end: Optional[int] = None

    def page_range(self) -> str:
        """Human-friendly page range string for citations."""
        if self.page_start is None and self.page_end is None:
            return ""
        if self.page_start == self.page_end:
            return f"p.{self.page_start}"
        return f"p.{self.page_start}-{self.page_end}"


@dataclass(frozen=True)
class PageIndexTree:
    """Top-level tree wrapper. Carries tenant + doc identity for
    persistence + cache-key derivation."""

    tenant_id: str
    doc_sha256: str          # SHA-256 of the source document bytes
    schema_version: int      # bump when PageIndexNode shape changes
    root: PageIndexNode

    def cache_key(self) -> str:
        """Idempotency key per K-17 + REL-005 spirit. Same source
        document for same tenant deterministically yields the same key
        so a retry of the build workflow lands on the same row."""
        raw = f"{self.tenant_id}|{self.doc_sha256}|{self.schema_version}".encode("utf-8")
        return hashlib.sha256(raw).hexdigest()


# ---------------------------------------------------------------------------
# Builder contract
# ---------------------------------------------------------------------------


class PageIndexTreeBuilder(ABC):
    """Async tree builder. Implementations:

      StubPageIndexTreeBuilder    — deterministic synthetic tree (this file)
      UpstreamPageIndexTreeBuilder — wraps PyPI pageindex==0.2.8 (P15-S10
                                     D7 follow-up; needs LLM creds + sample
                                     corpus + migration 045)
    """

    schema_version: int = 1

    @abstractmethod
    async def build(
        self,
        *,
        tenant_id: str,
        doc_sha256: str,
        doc_text: str,
        doc_kind: str,                     # 'pdf' | 'markdown'
        meta: Optional[dict[str, Any]] = None,
    ) -> PageIndexTree:
        """Build the hierarchical TOC tree for a single document.

        Implementations MUST be deterministic for a given (tenant_id,
        doc_sha256, doc_text, schema_version) tuple so the cache key
        stays valid under retry.
        """
        ...


# ---------------------------------------------------------------------------
# Stub implementation — used by RAG router unit tests until the upstream
# wrap lands. Zero LLM calls; pure function.
# ---------------------------------------------------------------------------


class StubPageIndexTreeBuilder(PageIndexTreeBuilder):
    """Deterministic synthetic 2-level tree.

    Returns a fixed shape (1 root + 2 children) so consumers can verify
    they handle the tree contract without paying for LLM calls. The
    summary fields explicitly say [STUB] so an operator who sees this
    in a real RAG response knows the upstream wrap hasn't been wired
    for the calling tenant yet.

    Doc text is hashed into the cache key path verifies determinism;
    the shape itself is the same across docs.
    """

    schema_version = 1

    async def build(
        self,
        *,
        tenant_id: str,
        doc_sha256: str,
        doc_text: str,
        doc_kind: str,
        meta: Optional[dict[str, Any]] = None,
    ) -> PageIndexTree:
        # Two-child synthetic tree. Page numbers chosen to look plausible
        # but obviously fake: 1-50 + 51-100. An operator checking why a
        # citation says "p.1-50" sees the synthetic shape immediately.
        root = PageIndexNode(
            title=f"[STUB] Document root ({doc_kind})",
            summary=f"[STUB] Synthetic PageIndex root — wraps {len(doc_text)} chars of source.",
            page_start=1,
            page_end=100,
            children=(
                PageIndexNode(
                    title="[STUB] First half",
                    summary="[STUB] First half of the document (synthetic).",
                    page_start=1,
                    page_end=50,
                ),
                PageIndexNode(
                    title="[STUB] Second half",
                    summary="[STUB] Second half of the document (synthetic).",
                    page_start=51,
                    page_end=100,
                ),
            ),
        )
        return PageIndexTree(
            tenant_id=tenant_id,
            doc_sha256=doc_sha256,
            schema_version=self.schema_version,
            root=root,
        )
