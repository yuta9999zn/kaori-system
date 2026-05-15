"""
Process Mining router — P15-S11 Build Week prep (Tuần 4).

POST /process-mining/mine — runs HeuristicMiner over an inline event log
and returns the MinedWorkflow (direct_follows + event_counts + durations).

Build Week demo path: caller POSTs the events directly. Production path
(post-Build-Week): caller POSTs a session_id and the orchestrator loads
events from Bronze via the data-pipeline service. Inline path stays
useful for sandbox / what-if analysis on a hypothetical event log.

Auth + tenant scoping via X-Enterprise-Id header (K-12 / K-16).

Wire shape mirrors HeuristicMiner.mine() output exactly. Tuple keys are
serialised as "{from}|{to}" delimited strings because JSON keys must be
strings. Callers split on '|' to recover the pair; '|' never appears in
sanitised event_type names (FE pipeline wizard enforces).
"""
from __future__ import annotations

from datetime import datetime
from typing import Annotated, Optional
from uuid import UUID

import structlog
from fastapi import APIRouter, Header, HTTPException
from pydantic import BaseModel, Field

from ..org_intel.process_mining import (
    Event,
    EventLog,
    HeuristicMiner,
    MinedWorkflow,
)

log = structlog.get_logger()

router = APIRouter()


# ---------------------------------------------------------------------------
# Wire shapes
# ---------------------------------------------------------------------------


class EventIn(BaseModel):
    """One event for the inline mine request."""

    event_id: str = Field(..., min_length=1, max_length=128)
    source: str = Field(..., min_length=1, max_length=64)
    event_type: str = Field(..., min_length=1, max_length=128)
    occurred_at: datetime
    actor: Optional[str] = Field(default=None, max_length=255)
    case_id: Optional[str] = Field(default=None, max_length=128)


class MineRequest(BaseModel):
    """Inline mine request — caller passes events directly.

    For session-id-backed mode (load from Bronze) use `session_id` —
    inline `events` MUST be empty in that case. Either mode required.
    """

    events: list[EventIn] = Field(default_factory=list)
    session_id: Optional[str] = Field(default=None, max_length=128)
    min_frequency: int = Field(default=1, ge=1, le=10_000)

    def model_post_init(self, _ctx) -> None:  # type: ignore[override]
        if not self.events and not self.session_id:
            raise ValueError("either `events` or `session_id` must be provided")
        if self.events and self.session_id:
            raise ValueError("provide `events` OR `session_id`, not both")


class MinedWorkflowOut(BaseModel):
    """Serialised MinedWorkflow. Tuple keys flattened to 'from|to' strings."""

    direct_follows: dict[str, int]
    event_counts: dict[str, int]
    avg_durations: dict[str, float]
    case_count: int


# ---------------------------------------------------------------------------
# Endpoints
# ---------------------------------------------------------------------------


@router.post(
    "/process-mining/mine",
    response_model=MinedWorkflowOut,
    tags=["Process Mining"],
)
async def mine_workflow(
    body: MineRequest,
    x_enterprise_id: Annotated[str, Header()],
) -> MinedWorkflowOut:
    """Run Heuristic Miner over inline events; return discovered workflow.

    Build Week demo flow:
        FE uploads CSV → BE normalises to events → POST here →
        rendered as graph on Process Mining canvas screen.

    Session-id mode is reserved for post-Build-Week. Returns 501 if used.
    """
    enterprise_id = _parse_enterprise_id(x_enterprise_id)

    if body.session_id is not None:
        raise HTTPException(
            status_code=501,
            detail={
                "type": "https://kaori.ai/errors/not-implemented",
                "title": "session_id mining not yet wired",
                "detail": (
                    "Phase 1.5 demo uses inline events. session_id-backed "
                    "Bronze load lands when Temporal worker cutover completes."
                ),
                "errcode": "SYS-ERR1",
            },
        )

    events = tuple(
        Event(
            tenant_id=enterprise_id,
            event_id=ev.event_id,
            source=ev.source,
            event_type=ev.event_type,
            occurred_at=ev.occurred_at,
            actor=ev.actor,
            case_id=ev.case_id,
        )
        for ev in body.events
    )
    try:
        event_log = EventLog(tenant_id=enterprise_id, events=events)
    except ValueError as exc:
        # PM-PII-012 — event tenant mismatch (constructor enforces); should not
        # happen here because we just stamped enterprise_id, but defensive.
        raise HTTPException(
            status_code=422,
            detail={
                "type": "https://kaori.ai/errors/tenant-mismatch",
                "title": "event tenant_id mismatch",
                "detail": str(exc),
                "errcode": "SYS-ERR1",
            },
        )

    miner = HeuristicMiner(min_frequency=body.min_frequency)
    mined = miner.mine(event_log)

    log.info(
        "process_mining.mined",
        tenant_id=str(enterprise_id),
        event_count=len(events),
        case_count=mined.case_count,
        edge_count=len(mined.direct_follows),
        min_frequency=body.min_frequency,
    )

    return _serialise(mined)


def _serialise(mined: MinedWorkflow) -> MinedWorkflowOut:
    """Flatten tuple keys → 'from|to' for JSON serialisation."""
    return MinedWorkflowOut(
        direct_follows={f"{f}|{t}": c for (f, t), c in mined.direct_follows.items()},
        event_counts=dict(mined.event_counts),
        avg_durations={f"{f}|{t}": d for (f, t), d in mined.avg_durations.items()},
        case_count=mined.case_count,
    )


def _parse_enterprise_id(header_value: str) -> UUID:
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
