"""
ROI dashboard router — P15-S9 D7.

Reads from ``nov_monthly_digests`` (migration 043). The digest itself
is written by the nov_monthly_digest Temporal workflow — this router
is read-only.

Endpoints::

    GET /api/v1/economics/nov/current   latest digest + classification
    GET /api/v1/economics/nov/trend     last N months for the trend tile
                                        (?months=N, default 6, max 24)

Auth + tenant scoping via ``X-Enterprise-Id`` header (gateway-trusted)
+ ``acquire_for_tenant`` so RLS on the digest table enforces isolation
(K-1 / ADR-0013) at the database layer.
"""
from __future__ import annotations

from decimal import Decimal
from typing import Annotated
from uuid import UUID

import structlog
from fastapi import APIRouter, Header, HTTPException, Query
from pydantic import BaseModel, Field

from ..org_intel.economics.persistence import (
    fetch_current_digest,
    fetch_trend,
)
from ..org_intel.economics.revenue import (
    RevenueEstimate,
    estimate_revenue_ab_attribution,
    estimate_revenue_industry_benchmark,
    estimate_revenue_pre_post,
)
from ..shared.db import acquire_for_tenant

log = structlog.get_logger()

router = APIRouter()


# ---------------------------------------------------------------------------
# Wire shapes — kept Decimal-as-str on the way out so JSON consumers
# don't lose precision (browsers parse numbers as float64 → 4-decimal
# VND becomes lossy at large amounts). Frontend converts back to BigInt
# / Decimal-like for display.
# ---------------------------------------------------------------------------


class NOVMonthEntry(BaseModel):
    """One month's NOV digest, formatted for the dashboard tile."""

    month_start: str  # ISO date 'YYYY-MM-01'
    revenue_vnd: str
    cost_vnd: str
    nov_vnd: str
    revenue_method: str
    revenue_confidence: str
    people_cost_vnd: str
    ai_cost_vnd: str
    infra_cost_vnd: str
    integration_cost_vnd: str
    is_negative: bool
    revision: int


class NOVCurrentResponse(BaseModel):
    """GET /economics/nov/current envelope.

    Returns null `current` (HTTP 200, not 404) when no digest exists
    yet — a brand-new tenant + workflow hasn't run; the dashboard
    renders an empty state rather than an error tile.
    """
    current: NOVMonthEntry | None
    classification: str = Field(
        ...,
        description="positive / negative / no_data — drives tile colour",
    )


class NOVTrendResponse(BaseModel):
    """GET /economics/nov/trend envelope. Months are oldest → newest."""

    months: list[NOVMonthEntry]


# ---------------------------------------------------------------------------
# Endpoints
# ---------------------------------------------------------------------------


@router.get("/economics/nov/current", response_model=NOVCurrentResponse)
async def get_current_nov(
    x_enterprise_id: Annotated[str, Header()],
):
    """Latest digest for the tenant + classification hint.

    Tenant scoping: the gateway-supplied ``X-Enterprise-Id`` header
    populates the RLS GUC via ``acquire_for_tenant``. K-12 — header
    extracted from JWT claims at the gateway, never trusted from the
    body / query string.
    """
    enterprise_id = _parse_enterprise_id(x_enterprise_id)
    async with acquire_for_tenant(enterprise_id) as conn:
        row = await fetch_current_digest(conn, enterprise_id=enterprise_id)
    if row is None:
        return NOVCurrentResponse(current=None, classification="no_data")
    classification = "negative" if row.is_negative() else "positive"
    return NOVCurrentResponse(
        current=_to_month_entry(row),
        classification=classification,
    )


@router.get("/economics/nov/trend", response_model=NOVTrendResponse)
async def get_nov_trend(
    x_enterprise_id: Annotated[str, Header()],
    months: int = Query(default=6, ge=1, le=24,
                        description="How many months of history to return."),
):
    """Last N months of digests, oldest → newest. Front-end plots
    left-to-right; the persistence layer reverses order before return."""
    enterprise_id = _parse_enterprise_id(x_enterprise_id)
    async with acquire_for_tenant(enterprise_id) as conn:
        rows = await fetch_trend(conn, enterprise_id=enterprise_id, months=months)
    return NOVTrendResponse(months=[_to_month_entry(r) for r in rows])


# ---------------------------------------------------------------------------
# P15-S10 D5 — revenue estimate dispatcher
# ---------------------------------------------------------------------------


class _PrePostInputs(BaseModel):
    revenue_30d_before_vnd: str
    revenue_30d_after_vnd: str


class _ABInputs(BaseModel):
    control_revenue_vnd: str
    treatment_revenue_vnd: str
    control_group_size: int = Field(ge=0)
    treatment_group_size: int = Field(ge=0)
    total_population: int | None = Field(default=None, ge=0)


class _BenchmarkInputs(BaseModel):
    industry: str = Field(min_length=1, max_length=64)
    annual_revenue_vnd: str


class RevenueEstimateRequest(BaseModel):
    """POST /economics/revenue/estimate body. Method discriminates which
    inputs are read; the other two are ignored. Decimal-as-str on the
    way in (precision-safe — see _to_month_entry rationale)."""

    method: str = Field(
        ...,
        description="'pre_post' | 'a_b' | 'industry_benchmark'",
    )
    pre_post: _PrePostInputs | None = None
    a_b: _ABInputs | None = None
    industry_benchmark: _BenchmarkInputs | None = None


class RevenueEstimateResponse(BaseModel):
    revenue_vnd: str
    confidence: str
    method: str
    note: str | None = None


@router.post(
    "/economics/revenue/estimate",
    response_model=RevenueEstimateResponse,
    tags=["Operational Economics"],
)
async def estimate_revenue(
    body: RevenueEstimateRequest,
    x_enterprise_id: Annotated[str, Header()],
):
    """Dispatch to one of 3 revenue estimators (NOV-REV-001/002/003).

    Pure function — no DB access. Tenant header is still parsed for
    audit logging + future per-tenant override hooks (vendor cap, etc.).
    """
    enterprise_id = _parse_enterprise_id(x_enterprise_id)
    method = body.method.lower().strip()

    if method == "pre_post":
        if not body.pre_post:
            raise _missing_inputs("pre_post")
        est = estimate_revenue_pre_post(
            revenue_30d_before_vnd=Decimal(body.pre_post.revenue_30d_before_vnd),
            revenue_30d_after_vnd=Decimal(body.pre_post.revenue_30d_after_vnd),
        )
    elif method == "a_b":
        if not body.a_b:
            raise _missing_inputs("a_b")
        est = estimate_revenue_ab_attribution(
            control_revenue_vnd=Decimal(body.a_b.control_revenue_vnd),
            treatment_revenue_vnd=Decimal(body.a_b.treatment_revenue_vnd),
            control_group_size=body.a_b.control_group_size,
            treatment_group_size=body.a_b.treatment_group_size,
            total_population=body.a_b.total_population,
        )
    elif method == "industry_benchmark":
        if not body.industry_benchmark:
            raise _missing_inputs("industry_benchmark")
        est = estimate_revenue_industry_benchmark(
            industry=body.industry_benchmark.industry,
            annual_revenue_vnd=Decimal(body.industry_benchmark.annual_revenue_vnd),
        )
    else:
        raise HTTPException(
            status_code=400,
            detail={
                "type": "https://kaori.ai/errors/bad-revenue-method",
                "title": "Unknown revenue estimation method",
                "detail": f"got method={method!r}; expected one of "
                          "['pre_post', 'a_b', 'industry_benchmark']",
                "errcode": "USR-ERR4",
            },
        )

    log.info(
        "economics.revenue.estimated",
        tenant_id=str(enterprise_id),
        method=est.method,
        confidence=str(est.confidence),
    )
    return RevenueEstimateResponse(
        revenue_vnd=_dec_str(est.revenue_vnd),
        confidence=_dec_str(est.confidence),
        method=est.method,
        note=est.note,
    )


def _missing_inputs(method: str) -> HTTPException:
    return HTTPException(
        status_code=400,
        detail={
            "type": "https://kaori.ai/errors/missing-method-inputs",
            "title": f"method={method!r} requires the matching inputs object",
            "detail": f"please populate body.{method}",
            "errcode": "USR-ERR3",
        },
    )


# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------


def _parse_enterprise_id(header_value: str) -> UUID:
    """Parse + validate the X-Enterprise-Id header. K-14 — return RFC
    7807 problem on bad UUID rather than 422 with pydantic-style detail
    so the front-end's error renderer has one shape to handle."""
    try:
        return UUID(header_value)
    except (ValueError, TypeError):
        raise HTTPException(
            status_code=400,
            detail={
                "type": "https://kaori.ai/errors/bad-enterprise-id",
                "title": "X-Enterprise-Id must be a UUID",
                "detail": f"got {header_value!r}",
            },
        )


def _to_month_entry(row) -> NOVMonthEntry:
    """Persistence row → wire entry. Decimal serialised as str so the
    JSON layer can't lose precision."""
    return NOVMonthEntry(
        month_start=row.month_start.isoformat(),
        revenue_vnd=_dec_str(row.revenue_vnd),
        cost_vnd=_dec_str(row.cost_vnd),
        nov_vnd=_dec_str(row.nov_vnd),
        revenue_method=row.revenue_method,
        revenue_confidence=_dec_str(row.revenue_confidence),
        people_cost_vnd=_dec_str(row.people_cost_vnd),
        ai_cost_vnd=_dec_str(row.ai_cost_vnd),
        infra_cost_vnd=_dec_str(row.infra_cost_vnd),
        integration_cost_vnd=_dec_str(row.integration_cost_vnd),
        is_negative=row.is_negative(),
        revision=row.revision,
    )


def _dec_str(value: Decimal | float | int | str) -> str:
    """Coerce to ``str`` without losing trailing zeros from NUMERIC.

    NUMERIC(14,4) returns Decimal('100.0000') — we keep that shape so
    a comparison test against a fixture is stable instead of
    sensitive to int/Decimal round-trips."""
    if isinstance(value, Decimal):
        return str(value)
    return str(value)
