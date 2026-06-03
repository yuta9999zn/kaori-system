"""Pure EU AI Act risk-tier -> Kaori control derivation (ADR-0041, K-22).

No I/O. Maps a risk_tier to the set of Kaori controls that MUST be active
for that tier. `prohibited` returns [] because the use is blocked entirely
(see workflow_builder prohibited-block); it never reaches runtime controls.
"""
from __future__ import annotations

RISK_TIERS: tuple[str, ...] = ("prohibited", "high", "limited", "minimal")

# Tier -> controls (invariant codes from ADR-0041 section 4).
_TIER_CONTROLS: dict[str, list[str]] = {
    "prohibited": [],
    "high":       ["K-23_HUMAN_OVERSIGHT", "K-25_MODEL_CARD",
                   "K-26_MONITORING", "K-6_AUDIT_LOG"],
    "limited":    ["K-24_TRANSPARENCY", "K-6_AUDIT_LOG"],
    "minimal":    [],
}


def validate_tier(tier: str) -> str:
    """Trim + lowercase; raise ValueError if not a known tier."""
    norm = (tier or "").strip().lower()
    if norm not in RISK_TIERS:
        raise ValueError(f"unknown risk_tier: {tier!r} (expected one of {RISK_TIERS})")
    return norm


def is_prohibited(tier: str) -> bool:
    return validate_tier(tier) == "prohibited"


def controls_for_tier(tier: str) -> list[str]:
    """Return a fresh list of control codes for the tier."""
    return list(_TIER_CONTROLS[validate_tier(tier)])
