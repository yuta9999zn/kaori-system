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

from typing import Annotated, Literal, Optional
from uuid import UUID

import structlog
from fastapi import APIRouter, BackgroundTasks, Header, HTTPException, Query
from pydantic import BaseModel, Field

from ..reasoning.rag.cdfl_reranker import CDFLRagReranker, rerank_to_answer
from ..reasoning.rag.clarify import detect_time_ambiguity
from ..reasoning.rag.engines import RAGEngineUnavailable, RAGQuery
from ..reasoning.rag.pageindex import StubPageIndexTreeBuilder
from ..reasoning.rag.router import RAGRouter
from ..reasoning.rag.timegrounding import annotate_time_mismatch, parse_period

log = structlog.get_logger()

router = APIRouter()


_ROUTER_SINGLETON: Optional[RAGRouter] = None
_RERANKER_SINGLETON: Optional[CDFLRagReranker] = None
_TREE_BUILDER_SINGLETON: Optional[StubPageIndexTreeBuilder] = None


def _make_docsage_sql_executor(get_pool_fn):
    """Temp-table executor for DocSage SQL reasoning.

    Contract (sql_reasoning.py): async (ddls, inserts, query) → list[dict].
    Everything runs on ONE connection — temp tables are session-scoped —
    and the tables are dropped in a finally so the pooled connection is
    clean for its next borrower. Rows carry extracted (already
    tenant-scoped) values only; no persistent tables are touched.
    """

    async def _executor(ddls, inserts, query):
        pool = get_pool_fn()
        async with pool.acquire() as conn:
            created: list[str] = []
            try:
                for ddl in ddls:
                    await conn.execute(ddl)
                    created.append(ddl.split("CREATE TEMPORARY TABLE", 1)[1]
                                   .strip().split(" ", 1)[0].split("(", 1)[0])
                for sql, values in inserts:
                    await conn.execute(sql, *values)
                rows = await conn.fetch(query)
                return [dict(r) for r in rows]
            finally:
                for tbl in created:
                    try:
                        await conn.execute(f"DROP TABLE IF EXISTS {tbl}")
                    except Exception:  # noqa: BLE001 — cleanup is best-effort
                        log.warning("rag.docsage.temp_table_drop_failed", table=tbl)

    return _executor


def _get_router() -> RAGRouter:
    """Lazily-built singleton — stubs construct quickly but a future
    real PageIndex builder opens a Postgres pool + LLM client, both of
    which we want to share.

    P2-S21 follow-up: when env `RAG_TRACE_RECALL_ENABLED=true`, register
    the TraceRecallEngine (P2-S21 D2 / ADR-0021) so reasoning-task
    queries route to it per RAGRouter Rule 4. Otherwise the default
    3-engine bundle (pgvector + pageindex + docsage) is kept.
    """
    global _ROUTER_SINGLETON
    if _ROUTER_SINGLETON is None:
        import os
        trace_recall_engine = None
        if os.getenv("RAG_TRACE_RECALL_ENABLED", "false").strip().lower() in {
            "1", "true", "yes", "on"
        }:
            try:
                from ..reasoning.memory.service import MemoryService
                from ..reasoning.rag.engines.trace_recall import TraceRecallEngine
                trace_recall_engine = TraceRecallEngine(MemoryService())
                log.info("rag.trace_recall.registered")
            except Exception:
                log.exception("rag.trace_recall.register_failed")
        # Wire the REAL pgvector engine (bronze docsage corpus + curated KB via
        # stored bge-m3 embeddings). The router defaulted to the stub before, so
        # /rag/answer had been shipping placeholder answers on the default route.
        try:
            from ..reasoning.rag.engines.pgvector_real import PgVectorRealEngine
            from ..shared.db import get_pool
            pgvector_engine = PgVectorRealEngine(db_pool=get_pool())
        except Exception:
            log.exception("rag.pgvector_real.register_failed")
            pgvector_engine = None
        # Wire the REAL DocSage engine (Schema Discovery → Extraction → SQL
        # reasoning). The pool may not exist yet when the singleton is built
        # under tests — the engine tolerates db_pool=None (empty corpus) and
        # the executor resolves the pool lazily per call.
        docsage_engine = None
        try:
            from ..engine.llm_router import llm_router as _llm_router
            from ..reasoning.rag.engines.docsage import DocSageEngine
            from ..shared import db as _shared_db
            try:
                _pool = _shared_db.get_pool()
            except Exception:
                log.warning("rag.docsage.pool_unavailable_at_build")
                _pool = None
            docsage_engine = DocSageEngine(
                llm_router=_llm_router,
                db_pool=_pool,
                sql_executor=_make_docsage_sql_executor(
                    lambda: _shared_db.get_pool()),
            )
            log.info("rag.docsage_real.registered")
        except Exception:
            log.exception("rag.docsage_real.register_failed")
        _ROUTER_SINGLETON = RAGRouter(
            pgvector=pgvector_engine,
            docsage=docsage_engine,
            trace_recall=trace_recall_engine,
        )
    return _ROUTER_SINGLETON


def _get_reranker() -> CDFLRagReranker:
    """Singleton CDFL reranker — preserves per-tenant model state across
    calls so IG signal accumulates over a session. Phase 1.5 in-memory."""
    global _RERANKER_SINGLETON
    if _RERANKER_SINGLETON is None:
        _RERANKER_SINGLETON = CDFLRagReranker()
    return _RERANKER_SINGLETON


def _get_tree_builder() -> StubPageIndexTreeBuilder:
    """Singleton PageIndex tree builder for the cdfl_ig path. Phase 1.5
    uses the stub; FixturePageIndexTreeBuilder swap-in is a one-line
    constructor change when a tenant has a pre-built fixture."""
    global _TREE_BUILDER_SINGLETON
    if _TREE_BUILDER_SINGLETON is None:
        _TREE_BUILDER_SINGLETON = StubPageIndexTreeBuilder()
    return _TREE_BUILDER_SINGLETON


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
    # Additive: True when the query asked an explicit period but every
    # date in this citation's snippet falls outside it (time-grounding).
    time_mismatch: Optional[bool] = None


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
    skip_clarify: bool = Field(
        default=False,
        description=(
            "Bypass the ambiguity pre-check. Set by the FE when re-asking "
            "after the user already answered a clarifying question."
        ),
    )


class ClarificationOut(BaseModel):
    """What the assistant asks back when the query is under-specified.
    `options` render as quick-pick chips; `missing` is machine-readable."""

    question: str
    options: list[str]
    missing: list[str]


class RAGAnswerResponse(BaseModel):
    """Engine response envelope. FE renders `answer` as the chat reply
    and `citations` as the source trail."""

    engine_name: str
    answer: str
    citations: list[RAGCitationOut]
    latency_ms: Optional[int] = None
    cost_usd: Optional[float] = None
    # Additive (event-contract tenet): when True the query was NOT
    # answered — `answer` holds the clarifying question to show the user.
    needs_clarification: bool = False
    clarification: Optional[ClarificationOut] = None


# ---------------------------------------------------------------------------
# Endpoint
# ---------------------------------------------------------------------------


@router.post("/rag/answer", response_model=RAGAnswerResponse, tags=["RAG"])
async def answer_query(
    body: RAGAnswerRequest,
    x_enterprise_id: Annotated[str, Header()],
    ranking: Annotated[
        Literal["default", "cdfl_ig"],
        Query(description="default = heuristic engine dispatch; cdfl_ig = "
              "PageIndex tree leaves re-ranked by CDFL information gain "
              "(novelty + uncertainty per NNL-NTHT, in-memory per-tenant "
              "session model)."),
    ] = "default",
):
    """Route + dispatch a RAG query.

    Default heuristic dispatch per RAG_ADDENDUM_2026_05.md:
      - doc-citation pattern → pageindex
      - short insight query → pgvector
      - long multi-entity question → docsage
      - default → pgvector

    Tenant whitelist (tenant_settings.rag_engines) restricts which engines
    can answer. If every whitelisted engine raises NotImplementedError
    (DocSage stub today), responds 503 rather than silently bypassing
    the policy (R1 self-review fix).

    ranking=cdfl_ig: bypass heuristic dispatch + force PageIndex path,
    then re-rank leaves via CDFLRagReranker. Subsequent calls for the
    same tenant accumulate session state — leaves visited many times
    lose IG; unexplored leaves get an uncertainty bonus. Phase 1.5
    in-memory only.
    """
    enterprise_id = _parse_enterprise_id(x_enterprise_id)

    # Clarify pre-check — an under-specified period (e.g. "Q1" with no
    # year) is asked back, not guessed. Runs before any engine/LLM cost.
    if not body.skip_clarify:
        ambiguity = detect_time_ambiguity(body.query_text, locale=body.locale)
        if ambiguity is not None:
            log.info(
                "rag.answer.needs_clarification",
                tenant_id=str(enterprise_id),
                missing=ambiguity.missing,
            )
            return RAGAnswerResponse(
                engine_name="clarify",
                answer=ambiguity.question,
                citations=[],
                needs_clarification=True,
                clarification=ClarificationOut(
                    question=ambiguity.question,
                    options=ambiguity.options,
                    missing=ambiguity.missing,
                ),
            )

    query = RAGQuery(
        tenant_id=str(enterprise_id),
        query_text=body.query_text,
        locale=body.locale,
        max_citations=body.max_citations,
    )

    if ranking == "cdfl_ig":
        return await _answer_via_cdfl_ig(query, body, enterprise_id)

    rag_router = _get_router()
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

    # Time-grounding post-check: dated evidence entirely outside the
    # asked period gets flagged + a visible note, so a Q1 question is
    # never silently "explained" by a Q3 document.
    period = parse_period(body.query_text)
    mismatch_flags = annotate_time_mismatch(period, result.citations)
    citations_out = [
        _citation_to_wire(c, time_mismatch=flag or None)
        for c, flag in zip(result.citations, mismatch_flags)
    ]
    answer_text = result.answer
    n_mismatch = sum(mismatch_flags)
    if n_mismatch:
        log.info(
            "rag.answer.time_mismatch",
            tenant_id=str(enterprise_id),
            period=period.label,
            flagged=n_mismatch,
            total=len(mismatch_flags),
        )
        answer_text += (
            f"\n\n⚠️ Lưu ý: {n_mismatch}/{len(mismatch_flags)} tài liệu trích dẫn "
            f"có mốc thời gian nằm ngoài kỳ được hỏi ({period.label}) — "
            "kết quả có thể không phản ánh đúng kỳ."
        )

    return RAGAnswerResponse(
        engine_name=result.engine_name,
        answer=answer_text,
        citations=citations_out,
        latency_ms=result.latency_ms,
        cost_usd=result.cost_usd,
    )


async def _answer_via_cdfl_ig(
    query: RAGQuery,
    body: RAGAnswerRequest,
    enterprise_id: UUID,
) -> RAGAnswerResponse:
    """ranking=cdfl_ig branch — force PageIndex + CDFL rerank path.

    Whitelist still honoured: if the tenant has a non-empty whitelist
    that excludes pageindex, we 503 rather than silently bypassing.
    """
    if body.engines_whitelist and "pageindex" not in body.engines_whitelist:
        log.warning(
            "rag.answer.cdfl_ig_not_in_whitelist",
            tenant_id=str(enterprise_id),
            whitelist=body.engines_whitelist,
        )
        raise HTTPException(
            status_code=503,
            detail={
                "type": "https://kaori.ai/errors/rag-engine-unavailable",
                "title": "cdfl_ig requires pageindex engine; not in whitelist",
                "detail": (
                    "tenant whitelist excludes pageindex — CDFL re-ranking "
                    "cannot run on a non-PageIndex engine."
                ),
                "errcode": "BIZ-ERR1",
            },
        )

    builder = _get_tree_builder()
    reranker = _get_reranker()

    tree = await builder.build(
        tenant_id=query.tenant_id,
        doc_sha256="[STUB]doc-pageindex-1",
        doc_text="",
        doc_kind="pdf",
    )
    result = rerank_to_answer(reranker, tree, query)

    log.info(
        "rag.answer.cdfl_ig",
        tenant_id=str(enterprise_id),
        candidates=len(_collect_leaves_count(tree)),
        tenants_with_state=len(reranker.tenants_with_state()),
    )

    return RAGAnswerResponse(
        engine_name=result.engine_name,
        answer=result.answer,
        citations=[_citation_to_wire(c) for c in result.citations],
        latency_ms=result.latency_ms,
        cost_usd=result.cost_usd,
    )


def _collect_leaves_count(tree) -> list:
    """Cheap shim for logging — collect_leaves is private to reranker."""
    from ..reasoning.rag.cdfl_reranker import _collect_leaves

    return _collect_leaves(tree.root)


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


@router.post("/rag/warm", status_code=202, tags=["RAG"])
async def warm_corpus(
    background: BackgroundTasks,
    x_enterprise_id: Annotated[str, Header()],
):
    """Lớp 1 — trích xuất sẵn cho các cặp (schema đã biết × tài liệu chưa trích).

    Gọi sau khi upload xong: người hỏi đầu tiên không phải trả giá trích xuất
    nữa, câu hỏi chỉ còn 2 lần gọi LLM (sinh SQL + diễn giải). Trả 202 ngay,
    chạy nền, có trần ``KAORI_DOCSAGE_WARM_MAX`` mỗi nhịp.
    """
    enterprise_id = _parse_enterprise_id(x_enterprise_id)
    background.add_task(_warm_tenant_bg, enterprise_id)
    return {"status": "warming", "enterprise_id": str(enterprise_id)}


async def _warm_tenant_bg(enterprise_id: UUID) -> None:
    """Chạy nền — nuốt lỗi, làm ấm hỏng không được ảnh hưởng đường hỏi đáp."""
    try:
        from ..engine.llm_router import llm_router
        from ..reasoning.rag.engines.docsage.extraction import StructuredExtraction
        from ..reasoning.rag.engines.docsage.warm import warm_tenant
        from ..shared.db import acquire_for_tenant, get_pool

        extraction = StructuredExtraction(llm_router=llm_router, db_pool=get_pool())
        await warm_tenant(tenant_uuid=enterprise_id, extraction=extraction,
                          db_acquire=acquire_for_tenant)
    except Exception as e:  # pragma: no cover - background guard
        log.warning("rag.warm.failed", tenant_id=str(enterprise_id), error=str(e))


def _citation_to_wire(c, *, time_mismatch: Optional[bool] = None) -> RAGCitationOut:
    return RAGCitationOut(
        engine_name=c.engine_name,
        source_id=c.source_id,
        snippet=c.snippet,
        similarity=c.similarity,
        node_path=list(c.node_path) if c.node_path else None,
        page_range=c.page_range,
        sql_query=c.sql_query,
        rows_returned=c.rows_returned,
        time_mismatch=time_mismatch,
    )
