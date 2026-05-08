"""
Adoption Intelligence signal extractors — Phase 1 v4 ships 5/9.

Each signal is a function with a uniform shape:
  signal(workflow_events, *, threshold=...) -> SignalSample

Returns a SignalSample with score 0.0-1.0 (1.0 = healthy, 0.0 =
strongly resistant) + raw evidence count for ops debugging.

The signal computation logic is intentionally light Phase 1 — ship
the contract surface + 1 reference impl per signal. Real production
calculation needs full event volume + per-tenant baselining (Phase 1.5).

Signals shipped this sprint (5/9):
  AI-SIG-001  Workflow execution abandonment
  AI-SIG-002  AI decision override rate tracking
  AI-SIG-003  Side-channel detection (Zalo/Excel use post-deploy)
  AI-SIG-005  Manager intervention frequency
  AI-SIG-006  Workflow completion rate per user/dept

Deferred to P15-S9 (Phase 1.5):
  AI-SIG-004  Login frequency drop
  AI-SIG-007  Time-to-action increase
  AI-SIG-008  Feature usage skew
  AI-SIG-009  Negative feedback rate
"""
from __future__ import annotations

import abc
from dataclasses import dataclass
from typing import Any
from uuid import UUID


@dataclass(frozen=True)
class SignalSample:
    """One adoption signal measurement.

    Attributes:
        signal_id     — 'AI-SIG-001' / 'AI-SIG-002' / ...
        score         — 0.0 = strongly resistant, 1.0 = healthy
        raw_count     — evidence count (e.g. # of abandonments) for debug
        sample_size   — denominator (e.g. # of total starts) for context
        note          — human-readable summary, optional
    """
    signal_id: str
    score: float
    raw_count: int
    sample_size: int
    note: str | None = None

    def __post_init__(self) -> None:
        if not (0.0 <= self.score <= 1.0):
            raise ValueError(
                f"SignalSample.score must be in [0.0, 1.0]; got {self.score}"
            )


class SignalExtractor(abc.ABC):
    """Future-facing base class. Each signal lives as a function in this
    module Phase 1 (simpler test isolation). When a signal grows state
    (e.g. needs a window cache, needs Process Mining input), promote it
    to a class extending this ABC.
    """

    signal_id: str = ""

    @abc.abstractmethod
    def extract(self, *, tenant_id: UUID, workflow_id: str | None,
                events: list[dict[str, Any]]) -> SignalSample:
        ...


# ---------------------------------------------------------------------------
# AI-SIG-001 — Workflow execution abandonment
# ---------------------------------------------------------------------------

def AI_SIG_001_workflow_abandonment(
    *,
    starts: int,
    completions: int,
) -> SignalSample:
    """Detect users starting a workflow but quitting before completion.

    Args:
        starts:      number of workflow_started events in window
        completions: number of workflow_completed events in window
    Score: completions / starts (1.0 = all started workflows finished;
           0.0 = none did). starts==0 → score=1.0 (no signal — workflow
           wasn't used; not a resistance event).
    """
    if starts == 0:
        return SignalSample(
            signal_id="AI-SIG-001",
            score=1.0,
            raw_count=0,
            sample_size=0,
            note="no workflow starts in window — no signal",
        )
    completion_rate = max(0.0, min(1.0, completions / starts))
    abandonments = starts - completions
    return SignalSample(
        signal_id="AI-SIG-001",
        score=completion_rate,
        raw_count=abandonments,
        sample_size=starts,
        note=f"{abandonments}/{starts} workflows abandoned",
    )


# ---------------------------------------------------------------------------
# AI-SIG-002 — AI decision override rate tracking
# ---------------------------------------------------------------------------

def AI_SIG_002_ai_decision_override_rate(
    *,
    decisions: int,
    overrides: int,
) -> SignalSample:
    """Count overrides per workflow per user.

    Score: 1.0 - (overrides / decisions). High override rate (>40% per
    BACKLOG_V4 spec) means user doesn't trust AI suggestions.
    """
    if decisions == 0:
        return SignalSample(
            signal_id="AI-SIG-002",
            score=1.0,
            raw_count=0,
            sample_size=0,
            note="no AI decisions in window — no signal",
        )
    override_rate = overrides / decisions
    score = max(0.0, 1.0 - override_rate)
    return SignalSample(
        signal_id="AI-SIG-002",
        score=score,
        raw_count=overrides,
        sample_size=decisions,
        note=f"{overrides}/{decisions} decisions overridden ({override_rate:.0%})",
    )


# ---------------------------------------------------------------------------
# AI-SIG-003 — Side-channel detection (Vietnam-critical)
# ---------------------------------------------------------------------------

def AI_SIG_003_side_channel_detection(
    *,
    in_workflow_actions: int,
    side_channel_actions: int,
) -> SignalSample:
    """Detect users using Zalo/Excel for tasks the workflow handles.

    Counts events from external sources (zalo_metadata, excel_filesystem)
    that match a workflow node's purpose AFTER the workflow was deployed.
    High count = workflow exists but team still does it the old way.

    Score: in_workflow / (in_workflow + side_channel). 1.0 = fully
    adopted; 0.0 = entire team works around the workflow.
    """
    total = in_workflow_actions + side_channel_actions
    if total == 0:
        return SignalSample(
            signal_id="AI-SIG-003",
            score=1.0,
            raw_count=0,
            sample_size=0,
            note="no actions in window — no signal",
        )
    score = in_workflow_actions / total
    return SignalSample(
        signal_id="AI-SIG-003",
        score=score,
        raw_count=side_channel_actions,
        sample_size=total,
        note=f"{side_channel_actions}/{total} actions via side-channel "
             f"(Zalo/Excel) instead of workflow",
    )


# ---------------------------------------------------------------------------
# AI-SIG-005 — Manager intervention frequency
# ---------------------------------------------------------------------------

def AI_SIG_005_manager_intervention_frequency(
    *,
    completions: int,
    manager_interventions: int,
) -> SignalSample:
    """Measure how often a manager has to step in to complete a workflow
    a regular user couldn't finish.

    High intervention count = the workflow is too hard / too unclear /
    too risky for the assigned role.

    Score: 1.0 - (interventions / completions).
    """
    if completions == 0:
        return SignalSample(
            signal_id="AI-SIG-005",
            score=1.0,
            raw_count=0,
            sample_size=0,
            note="no completions in window — no signal",
        )
    rate = manager_interventions / completions
    score = max(0.0, 1.0 - rate)
    return SignalSample(
        signal_id="AI-SIG-005",
        score=score,
        raw_count=manager_interventions,
        sample_size=completions,
        note=f"{manager_interventions}/{completions} workflows needed manager step",
    )


# ---------------------------------------------------------------------------
# AI-SIG-006 — Workflow completion rate per user/dept
# ---------------------------------------------------------------------------

def AI_SIG_006_workflow_completion_rate(
    *,
    target_completions: int,
    actual_completions: int,
) -> SignalSample:
    """Per-user/per-dept goal completion vs target.

    Args:
        target_completions: expected workflows in window (from quota /
                            historical baseline)
        actual_completions: workflows actually completed
    Score: min(1.0, actual / target).
    """
    if target_completions == 0:
        return SignalSample(
            signal_id="AI-SIG-006",
            score=1.0,
            raw_count=actual_completions,
            sample_size=0,
            note="no target set — no signal",
        )
    score = min(1.0, actual_completions / target_completions)
    delta = actual_completions - target_completions
    return SignalSample(
        signal_id="AI-SIG-006",
        score=score,
        raw_count=actual_completions,
        sample_size=target_completions,
        note=f"completed {actual_completions}/{target_completions} "
             f"({'+' if delta >= 0 else ''}{delta} vs target)",
    )
