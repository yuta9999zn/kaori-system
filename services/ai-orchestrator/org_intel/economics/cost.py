"""
NOV cost calculators — 4 components shipped Phase 1 P1-S7.

  NOV-CST-007  People cost (time saved × hourly rate)
  NOV-CST-008  Infrastructure cost (per-tenant compute + storage)
  NOV-CST-009  AI call cost (token-based)
  NOV-CST-010  Integration cost (3rd-party API calls)

All money returned as Decimal in VND (K-9). Never float.
"""
from __future__ import annotations

from decimal import Decimal


def estimate_people_cost(
    *,
    hours_required: Decimal,
    hourly_rate_vnd: Decimal,
) -> Decimal:
    """NOV-CST-007 — time × rate.

    Used for both:
      * Cost SAVED by automation (positive = savings = lower cost)
      * Cost ADDED by manual oversight (manager intervention time)

    Caller decides the sign by passing positive or negative hours.
    """
    if hours_required < 0:
        return Decimal("0")
    return (hours_required * hourly_rate_vnd).quantize(Decimal("0.0001"))


def estimate_ai_token_cost(
    *,
    tokens_input: int,
    tokens_output: int,
    cost_per_1k_input_vnd: Decimal,
    cost_per_1k_output_vnd: Decimal,
) -> Decimal:
    """NOV-CST-009 — vendor token cost in VND.

    Vendor APIs price per 1K tokens. Phase 1 char-count-as-token-proxy
    is recorded in OBS-008 metrics; Phase 1.5+ swaps to provider-side
    billing API for accurate token counts.
    """
    in_cost = (Decimal(tokens_input) / Decimal("1000")) * cost_per_1k_input_vnd
    out_cost = (Decimal(tokens_output) / Decimal("1000")) * cost_per_1k_output_vnd
    return (in_cost + out_cost).quantize(Decimal("0.0001"))


def estimate_infrastructure_cost(
    *,
    compute_hours: Decimal,
    storage_gb_month: Decimal,
    cost_per_compute_hour_vnd: Decimal = Decimal("100"),
    cost_per_gb_month_vnd: Decimal = Decimal("1000"),
) -> Decimal:
    """NOV-CST-008 — per-tenant compute + storage allocation.

    Phase 1 defaults are placeholders; Phase 1.5+ pulls real per-tenant
    metering from Kubernetes resource accounting.
    """
    compute = compute_hours * cost_per_compute_hour_vnd
    storage = storage_gb_month * cost_per_gb_month_vnd
    return (compute + storage).quantize(Decimal("0.0001"))


def estimate_integration_cost(
    *,
    api_calls: int,
    cost_per_call_vnd: Decimal,
) -> Decimal:
    """NOV-CST-010 — 3rd-party API charges (SendGrid emails, Twilio SMS,
    Stripe charges, Zalo OA quotas, etc.).

    Caller batches per provider and sums externally. This helper just
    multiplies — keeps the unit conversion explicit at the call site
    so a future audit can grep "estimate_integration_cost" and find
    every cost source.
    """
    if api_calls <= 0:
        return Decimal("0")
    return (Decimal(api_calls) * cost_per_call_vnd).quantize(Decimal("0.0001"))
