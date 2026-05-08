"""
NOV revenue estimators — Phase 1 ships 2/3 methods.

Methods:
  NOV-REV-001 ✅ Pre/Post comparison (this sprint)
  NOV-REV-002 ⏸ A/B attribution (Phase 1.5 P15-S10)
  NOV-REV-003 ✅ Industry benchmark fallback (this sprint)
  NOV-REV-004 ✅ KPI-to-revenue mapper (per industry — INDUSTRY_BENCHMARKS)
  NOV-REV-005 ✅ Confidence scoring on revenue estimates

All money returned as Decimal in VND (K-9). Never float.
"""
from __future__ import annotations

from dataclasses import dataclass
from decimal import Decimal


@dataclass(frozen=True)
class RevenueEstimate:
    """NOV-REV-005 — revenue estimate + confidence + method label."""
    revenue_vnd: Decimal
    confidence: Decimal       # NUMERIC(5,4) range [0, 1]
    method: str               # 'pre_post' / 'industry_benchmark' / 'a_b'
    note: str | None = None


# NOV-REV-004 — KPI-to-revenue mapper. Industry-keyed.
# These are conservative defaults from Vietnam SME baseline data
# (Phase 1 hand-tuned; Phase 1.5+ replace with continuous baselining).
INDUSTRY_BENCHMARKS: dict[str, Decimal] = {
    "RETAIL":       Decimal("0.05"),   # 5% revenue uplift from churn intervention
    "F&B":          Decimal("0.04"),
    "FMCG":         Decimal("0.03"),
    "FINANCE":      Decimal("0.06"),
    "LOGISTICS":    Decimal("0.04"),
    "EDUCATION":    Decimal("0.03"),
    "HEALTHCARE":   Decimal("0.05"),
    "MANUFACTURING": Decimal("0.04"),
    "REAL_ESTATE":  Decimal("0.04"),
    "ECOMMERCE":    Decimal("0.06"),
    "BEAUTY":       Decimal("0.05"),
    "FASHION":      Decimal("0.04"),
}


def estimate_revenue_pre_post(
    *,
    revenue_30d_before_vnd: Decimal,
    revenue_30d_after_vnd: Decimal,
) -> RevenueEstimate:
    """NOV-REV-001 — compare 30 days before workflow deploy vs after.

    Confidence is high (0.7) for this method when both windows have
    data. The attribution risk (other factors changed in the window)
    is the main reason this isn't 1.0.
    """
    if revenue_30d_before_vnd <= 0:
        return RevenueEstimate(
            revenue_vnd=Decimal("0"),
            confidence=Decimal("0"),
            method="pre_post",
            note="pre-period revenue is zero or missing — falling back required",
        )
    delta = revenue_30d_after_vnd - revenue_30d_before_vnd
    return RevenueEstimate(
        revenue_vnd=delta if delta > 0 else Decimal("0"),
        confidence=Decimal("0.7"),
        method="pre_post",
        note=f"Δrevenue = {delta} VND ({revenue_30d_after_vnd} - {revenue_30d_before_vnd})",
    )


def estimate_revenue_industry_benchmark(
    *,
    industry: str,
    annual_revenue_vnd: Decimal,
) -> RevenueEstimate:
    """NOV-REV-003 — when no baseline exists, scale annual revenue by
    the industry benchmark uplift rate.

    Confidence is medium (0.4) — we're guessing based on industry
    averages. Better than nothing for new tenants who haven't been on
    Kaori long enough for pre/post.
    """
    industry_key = industry.upper().strip()
    rate = INDUSTRY_BENCHMARKS.get(industry_key)
    if rate is None:
        return RevenueEstimate(
            revenue_vnd=Decimal("0"),
            confidence=Decimal("0"),
            method="industry_benchmark",
            note=f"unknown industry={industry!r}; no benchmark available",
        )
    monthly = (annual_revenue_vnd * rate) / Decimal("12")
    return RevenueEstimate(
        revenue_vnd=monthly.quantize(Decimal("0.0001")),
        confidence=Decimal("0.4"),
        method="industry_benchmark",
        note=f"{industry_key} benchmark = {rate * 100}% annual revenue; "
             f"monthly = {monthly} VND",
    )
