"""
RAG answer router — P15-S10 D6 (RAG-ROUTER-001 HTTP surface).

Wraps `reasoning.rag.router.RAGRouter` so the 3-engine dispatch
(pgvector / pageindex / docsage) is callable over HTTP for FE consumption.

Endpoint::

    POST /api/v1/rag/answer        natural-language query → answer + citations

Auth + tenant scoping via ``X-Enterprise-Id`` header (K-12 / K-16: never
trust a tenant id from body / query). The gateway extracts this from the
JWT before forwarding to ai-orchestrator.
"""
from __future__ import annotations

from typing import Annotated, Optional
from uuid import UUID

import structlog
from fastapi import APIRouter, Header, HTTPException
from pydantic import BaseModel, Field

from ..reasoning.rag.engines import RAGEngineUnavailable, RAGQuery
from ..reasoning.rag.router import RAGRouter

log = structlog.get_logger()

router = APIRouter()


_ROUTER_SINGLETON: Optional[RAGRouter] = None


def _get_router() -> RAGRouter:
    """Lazily-built singleton — stubs construct quickly but a future
    real PageIndex builder opens a Postgres pool + LLM client, both of
    which we want to share."""
    global _ROUTER_SINGLETON
    if _ROUTER_SINGLETON is None:
        _ROUTER_SINGLETON = RAGRouter()
    return _ROUTER_SINGLETON


# ---------------------------------------------------------------------------
# Wire shapes
# ---------------------------------------------------------------------------


class RAGCitationOut(BaseModel):
    """One citation. Per-engine fields are optional so FE renders only
    the populated ones."""

    engine_name: str
    source_id: str
    snippet: Optional[str] = None
    similarity: Optional[float] = None
    node_path: Optional[list[str]] = None
    page_range: Optional[str] = None
    sql_query: Optional[str] = None
    rows_returned: Optional[int] = None


class RAGAnswerRequest(BaseModel):
    """POST /rag/answer body. tenant_id is NEVER read from here — K-12.
    The router extracts it from the X-Enterprise-Id header."""

    query_text: str = Field(min_length=1, max_length=2000)
    locale: str = Field(default="vi", description="'vi' or 'en'")
    max_citations: int = Field(default=5, ge=1, le=20)
    engines_whitelist: Optional[list[str]] = Field(
        default=None,
        description=(
            "Optional per-call whitelist. Tenant-level whitelist in "
            "tenant_settings.rag_engines takes precedence; this is a "
            "narrowing override (intersection)."
        ),
    )


class RAGAnswerResponse(BaseModel):
    """Engine response envelope. FE renders `answer` as the chat reply
    and `citations` as the source trail."""

    engine_name: str
    answer: str
    citations: list[RAGCitationOut]
    latency_ms: Optional[int] = None
    cost_usd: Optional[float] = None


# ---------------------------------------------------------------------------
# Endpoint
# ---------------------------------------------------------------------------


@router.post("/rag/answer", response_model=RAGAnswerResponse, tags=["RAG"])
async def answer_query(
    body: RAGAnswerRequest,
    x_enterprise_id: Annotated[str, Header()],
):
    """Route + dispatch a RAG query.

    Heuristic dispatch per RAG_ADDENDUM_2026_05.md:
      - doc-citation pattern → pageindex
      - short insight query → pgvector
      - long multi-entity question → docsage
      - default → pgvector

    Tenant whitelist (tenant_settings.rag_engines) restricts which engines
    can answer. If every whitelisted engine raises NotImplementedError
    (DocSage stub today), responds 503 rather than silently bypassing
    the policy (R1 self-review fix).
    """
    enterprise_id = _parse_enterprise_id(x_enterprise_id)
    rag_router = _get_router()

    query = RAGQuery(
        tenant_id=str(enterprise_id),
        query_text=body.query_text,
        locale=body.locale,
        max_citations=body.max_citations,
    )

    try:
        result = await rag_router.answer(query, whitelist=body.engines_whitelist)
    except RAGEngineUnavailable as exc:
        log.warning(
            "rag.answer.no_engine_available",
            tenant_id=str(enterprise_id),
            whitelist=body.engines_whitelist,
            error=str(exc),
        )
        raise HTTPException(
            status_code=503,
            detail={
                "type": "https://kaori.ai/errors/rag-engine-unavailable",
                "title": "No RAG engine available for tenant",
                "detail": str(exc),
                "errcode": "BIZ-ERR1",
            },
        )

    return RAGAnswerResponse(
        engine_name=result.engine_name,
        answer=result.answer,
        citations=[_citation_to_wire(c) for c in result.citations],
        latency_ms=result.latency_ms,
        cost_usd=result.cost_usd,
    )


# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------


def _parse_enterprise_id(header_value: str) -> UUID:
    """K-14 RFC 7807 envelope on bad UUID rather than 422."""
    try:
        return UUID(header_value)
    except (ValueError, TypeError):
        raise HTTPException(
            status_code=400,
            detail={
                "type": "https://kaori.ai/errors/bad-enterprise-id",
                "title": "X-Enterprise-Id must be a UUID",
                "detail": f"got {header_value!r}",
                "errcode": "USR-ERR4",
            },
        )


def _citation_to_wire(c) -> RAGCitationOut:
    return RAGCitationOut(
        engine_name=c.engine_name,
        source_id=c.source_id,
        snippet=c.snippet,
        similarity=c.similarity,
        node_path=list(c.node_path) if c.node_path else None,
        page_range=c.page_range,
        sql_query=c.sql_query,
        rows_returned=c.rows_returned,
    )
