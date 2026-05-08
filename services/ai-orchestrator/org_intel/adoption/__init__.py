"""Adoption Intelligence — 9 resistance signals + composite health score.

Phase 1 v4 P1-S7 ships:
  * SignalExtractor base class
  * 5/9 signal stubs (AI-SIG-001/002/003/005/006)
  * Composite health score aggregator (AI-HSC-010..015)
  * Health classification + trend analysis

Full 9 signals + intervention playbook ship Phase 1.5 P15-S9.
Phase 2 extract: services/adoption-intel/ (skeleton P1-S3).
"""

from .signals import (
    AI_SIG_001_workflow_abandonment,
    AI_SIG_002_ai_decision_override_rate,
    AI_SIG_003_side_channel_detection,
    AI_SIG_005_manager_intervention_frequency,
    AI_SIG_006_workflow_completion_rate,
    SignalExtractor,
    SignalSample,
)
from .health_score import (
    HealthClassification,
    HealthScore,
    classify_health,
    compute_composite_score,
    detect_trend,
)

__all__ = [
    "SignalExtractor",
    "SignalSample",
    "AI_SIG_001_workflow_abandonment",
    "AI_SIG_002_ai_decision_override_rate",
    "AI_SIG_003_side_channel_detection",
    "AI_SIG_005_manager_intervention_frequency",
    "AI_SIG_006_workflow_completion_rate",
    "HealthClassification",
    "HealthScore",
    "compute_composite_score",
    "classify_health",
    "detect_trend",
]
