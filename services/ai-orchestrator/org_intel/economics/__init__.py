"""Operational Economics (NOV) — Net Operational Value computation in VND.

Phase 1 v4 P1-S7 ships:
  * Revenue estimators: pre/post comparison + industry benchmark fallback
  * Cost calculators: people time + AI tokens + infrastructure + integrations
  * Monthly NOV = revenue - cost (NOV-CORE-013)
  * Time-to-payback projection (NOV-CORE-014)
  * Per-tenant + per-department rollup (NOV-CORE-017/018)

Phase 1.5 P15-S10 ships NOV-REV-002 (A/B attribution method).

Phase 2 extract: services/economics/ (skeleton P15-S9 follow-up).
"""

from .revenue import (
    estimate_revenue_ab_attribution,
    estimate_revenue_industry_benchmark,
    estimate_revenue_pre_post,
    INDUSTRY_BENCHMARKS,
)
from .cost import (
    estimate_ai_token_cost,
    estimate_infrastructure_cost,
    estimate_integration_cost,
    estimate_people_cost,
)
from .nov import NOVResult, compute_monthly_nov, time_to_payback_months
from .persistence import (
    MonthlyDigestRow,
    fetch_current_digest,
    fetch_trend,
    upsert_monthly_digest,
)

__all__ = [
    "estimate_revenue_pre_post",
    "estimate_revenue_ab_attribution",
    "estimate_revenue_industry_benchmark",
    "INDUSTRY_BENCHMARKS",
    "estimate_people_cost",
    "estimate_ai_token_cost",
    "estimate_infrastructure_cost",
    "estimate_integration_cost",
    "NOVResult",
    "compute_monthly_nov",
    "time_to_payback_months",
    "MonthlyDigestRow",
    "upsert_monthly_digest",
    "fetch_current_digest",
    "fetch_trend",
]
