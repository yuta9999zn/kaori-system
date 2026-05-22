"""Shapes for the Memory System: MemoryRecord + MemoryTier + MemoryType
+ importance scoring (PIPELINE_UNIFIED.md §7.5).

importance scoring rule:
  score  = 0.2 * recency_decay
         + 0.3 * min(1, session_appearance_count / 5)
         + 0.3 * (user_flagged_important ? 1 : 0)
         + 0.2 * (linked_outcome_value > 10M VND ? 1 : 0)
  capped at 1.0.

Promotion rule: score > 0.7 → L3 → L4; score < 0.3 after 90 days → forget.
"""
from __future__ import annotations

from dataclasses import dataclass, field
from datetime import datetime, timezone
from enum import Enum
from typing import Any, Optional
from uuid import UUID, uuid4


class MemoryTier(str, Enum):
    """4-tier hierarchy per §7.1."""
    L1_WORKING  = "L1_WORKING"
    L2_SHORT    = "L2_SHORT"
    L3_EPISODIC = "L3_EPISODIC"
    L4_LONG     = "L4_LONG"


class MemoryType(str, Enum):
    """5 memory types per §7.2."""
    EPISODIC    = "EPISODIC"
    SEMANTIC    = "SEMANTIC"
    PROCEDURAL  = "PROCEDURAL"
    OPERATIONAL = "OPERATIONAL"
    DECISION    = "DECISION"


@dataclass
class MemoryRecord:
    """One memory entry. Mutable so importance / appearance count can
    be bumped on retrieve."""
    tenant_id:                  UUID
    memory_type:                MemoryType
    content:                    str
    record_id:                  UUID            = field(default_factory=uuid4)
    tier:                       MemoryTier      = MemoryTier.L1_WORKING
    occurred_at:                datetime        = field(default_factory=lambda: datetime.now(timezone.utc))
    session_id:                 Optional[str]   = None
    entity_id:                  Optional[UUID]  = None
    session_appearance_count:   int             = 0
    user_flagged_important:     bool            = False
    linked_outcome_value:       float           = 0.0
    metadata:                   dict[str, Any]  = field(default_factory=dict)


def compute_importance(record: MemoryRecord, *, now: Optional[datetime] = None) -> float:
    """Importance score 0-1 per §7.5 formula."""
    if now is None:
        now = datetime.now(timezone.utc)
    days_old = max(0, (now - record.occurred_at).days)
    recency = max(0.0, 1 - days_old / 90.0)

    repeat = min(1.0, record.session_appearance_count / 5.0)

    flag   = 1.0 if record.user_flagged_important else 0.0
    outcome = 1.0 if record.linked_outcome_value > 10_000_000 else 0.0

    score = 0.2 * recency + 0.3 * repeat + 0.3 * flag + 0.2 * outcome
    return min(1.0, score)
