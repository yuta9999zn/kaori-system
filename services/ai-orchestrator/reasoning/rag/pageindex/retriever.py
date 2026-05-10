"""
PageIndex retriever — RAG-PAGEINDEX-002 (P15-S10 D8) contract surface.

Phase 1.5 P15-S10. The real implementation traverses the hierarchical
tree via LLM (asks the model "which child best matches the query",
descends to a leaf, returns the leaf's content + page range). This
module ships:

  * Abstract `PageIndexRetriever` base — extracts contract for the
    PageIndex engine wrapper (engines/pageindex_engine.py D6).
  * `StubPageIndexRetriever` — deterministic synthetic retrieval that
    returns the first leaf as a citation. Lets the RAG router (D6)
    test the end-to-end path without an LLM call.

Real upstream traversal lands when the tree builder upstream wrap
lands (D7 follow-up); this module's contract is stable so the swap
is a one-line constructor change in PageIndexEngine.
"""
from __future__ import annotations

from abc import ABC, abstractmethod

from ..engines.base import RAGAnswer, RAGCitation, RAGQuery
from .tree_builder import PageIndexNode, PageIndexTree


class PageIndexRetriever(ABC):
    @abstractmethod
    async def retrieve(self, *, query: RAGQuery, tree: PageIndexTree) -> RAGAnswer:
        """Traverse `tree` to answer `query`. MUST set
        RAGAnswer.engine_name='pageindex' so the router's audit log
        attributes correctly."""
        ...


class StubPageIndexRetriever(PageIndexRetriever):
    """Synthetic retriever — returns the first leaf as a citation.

    The [STUB] marker mirrors the StubPageIndexTreeBuilder pattern (D7)
    so an operator who sees the answer in production knows the upstream
    traversal hasn't been wired yet.
    """

    async def retrieve(self, *, query: RAGQuery, tree: PageIndexTree) -> RAGAnswer:
        leaf = _first_leaf(tree.root)
        path = _path_to_leaf(tree.root, leaf, [])
        return RAGAnswer(
            engine_name="pageindex",
            answer=(
                f"[STUB pageindex] Would have traversed the {_count_nodes(tree.root)}-node "
                f"tree for tenant={tree.tenant_id} and returned the matching leaf. "
                f"Stub returns the first leaf: {leaf.title}."
            ),
            citations=(
                RAGCitation(
                    engine_name="pageindex",
                    source_id=tree.doc_sha256,
                    node_path=tuple(p.title for p in path) if path else (leaf.title,),
                    page_range=leaf.page_range() or None,
                ),
            ),
        )


def _first_leaf(node: PageIndexNode) -> PageIndexNode:
    """Depth-first first-leaf — used by the stub retriever to pick a
    deterministic citation target without traversal heuristics."""
    if not node.children:
        return node
    return _first_leaf(node.children[0])


def _path_to_leaf(
    current: PageIndexNode,
    target: PageIndexNode,
    acc: list[PageIndexNode],
) -> list[PageIndexNode]:
    """Build the breadcrumb from root to target leaf for citation
    rendering. Returns an empty list if target not in tree (defensive;
    shouldn't happen given _first_leaf provenance)."""
    if current is target:
        return acc + [current]
    for child in current.children:
        path = _path_to_leaf(child, target, acc + [current])
        if path:
            return path
    return []


def _count_nodes(node: PageIndexNode) -> int:
    """Helper for stub answer text — total node count for context."""
    return 1 + sum(_count_nodes(c) for c in node.children)
