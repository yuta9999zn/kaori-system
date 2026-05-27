"""MemoryService — the public API surface for Stage 7.

Composes 4 TierStores (one per tier) into a single facade. Methods
match the spec at PIPELINE_UNIFIED.md §7.6:
  write / retrieve / consolidate / promote / forget / introspect

Tier-assignment rules (where new records land on write):
  EPISODIC    → L2  (gets consolidated to L3 every 24h)
  SEMANTIC    → L4
  PROCEDURAL  → L4
  OPERATIONAL → L3
  DECISION    → L3  (promoted to L4 once linked to outcome)
  (no automatic L1 — L1 is "current request scope" and lives in the
  caller's Python context, not in any persistent store)

retrieve() walks tiers in this order per §7.4:
  L2 last 10 conversation turns (when session_id set)
  L3 top-K semantic-similar
  L4 top-3 domain knowledge
Stops when top_k results reached.
"""
from __future__ import annotations

from datetime import datetime, timedelta, timezone
from typing import Any, Optional
from uuid import UUID

import structlog

from .stores import InMemoryTierStore, TierStore, cheap_text_match
from .types import MemoryRecord, MemoryTier, MemoryType, compute_importance

log = structlog.get_logger()


# Type → default tier on write.
_DEFAULT_TIER: dict[MemoryType, MemoryTier] = {
    MemoryType.EPISODIC:    MemoryTier.L2_SHORT,
    MemoryType.SEMANTIC:    MemoryTier.L4_LONG,
    MemoryType.PROCEDURAL:  MemoryTier.L4_LONG,
    MemoryType.OPERATIONAL: MemoryTier.L3_EPISODIC,
    MemoryType.DECISION:    MemoryTier.L3_EPISODIC,
}


# Importance promotion threshold per §7.5 + 7.6.
PROMOTION_THRESHOLD = 0.7
# Forget threshold (90d-old records below this score get wiped).
FORGET_THRESHOLD = 0.3
FORGET_AGE_DAYS = 90


class MemoryService:
    """Facade over 4 TierStores."""

    def __init__(
        self, *,
        l1: Optional[TierStore] = None,
        l2: Optional[TierStore] = None,
        l3: Optional[TierStore] = None,
        l4: Optional[TierStore] = None,
    ):
        self.l1 = l1 or InMemoryTierStore(MemoryTier.L1_WORKING)
        self.l2 = l2 or InMemoryTierStore(MemoryTier.L2_SHORT)
        self.l3 = l3 or InMemoryTierStore(MemoryTier.L3_EPISODIC)
        self.l4 = l4 or InMemoryTierStore(MemoryTier.L4_LONG)

    def _tier_store(self, tier: MemoryTier) -> TierStore:
        return {
            MemoryTier.L1_WORKING:  self.l1,
            MemoryTier.L2_SHORT:    self.l2,
            MemoryTier.L3_EPISODIC: self.l3,
            MemoryTier.L4_LONG:     self.l4,
        }[tier]

    # ─── write ─────────────────────────────────────────────────

    async def write(
        self, tenant_id: UUID, memory_type: MemoryType,
        content: str, *,
        session_id: Optional[str] = None,
        entity_id: Optional[UUID] = None,
        metadata: Optional[dict[str, Any]] = None,
        user_flagged_important: bool = False,
        linked_outcome_value: float = 0.0,
        best_effort: bool = True,
    ) -> Optional[MemoryRecord]:
        """Land a new memory at the default tier for its type.

        Gap 2 (chaos-matrix.md 2026-05-20): `best_effort=True` (default)
        means a downed L3 pgvector tier OR exhausted retry returns
        None instead of raising. The workflow that wrote the memory
        continues; the memory is lost (future RAG retrievals just
        won't find it).

        Pass `best_effort=False` for user-driven explicit writes (e.g.
        a "remember this" button) where the caller WANTS to surface
        the failure as a 500 + can retry on user request.
        """
        target_tier = _DEFAULT_TIER[memory_type]
        record = MemoryRecord(
            tenant_id=tenant_id, memory_type=memory_type, content=content,
            tier=target_tier, session_id=session_id, entity_id=entity_id,
            metadata=metadata or {},
            user_flagged_important=user_flagged_important,
            linked_outcome_value=linked_outcome_value,
        )
        try:
            return await self._tier_store(target_tier).put(record)
        except Exception as exc:  # noqa: BLE001
            if not best_effort:
                raise
            # In-memory backends (Phase 1) never fail, so the only path
            # here is Postgres / Redis / Neo4j adapters raising on
            # connection-class errors. Log + skip; the memory is gone
            # but the caller (workflow node, chat agent) keeps going.
            log.warning(
                "memory.write.fail_open",
                tenant_id=str(tenant_id),
                memory_type=memory_type.value,
                target_tier=target_tier.value,
                error_type=type(exc).__name__,
                detail=str(exc)[:200],
            )
            return None

    # ─── retrieve ──────────────────────────────────────────────

    async def retrieve(
        self, tenant_id: UUID, query: str, *,
        top_k: int = 5, tier: str = "auto",
        session_id: Optional[str] = None,
        entity_id: Optional[UUID] = None,
        entity_boost: float = 2.0,
    ) -> list[MemoryRecord]:
        """RAG-style retrieval across tiers per §7.4.

        tier='auto' walks L2 → L3 → L4 in spec order; an explicit tier
        name (e.g. 'L3_EPISODIC') restricts the scan.

        Mem0-inspired (ship 2026-05-17):
        - `entity_id`: when set, records whose ``entity_id`` matches get
          their text-match score multiplied by ``entity_boost`` (default
          2.0). Records WITHOUT entity_id still surface but ranked lower.
          This is "entity-aware retrieval" — caller resolves entity from
          the query via Stage 5 Ontology (Neo4j) and passes the UUID in.
        """
        # 1. Resolve tier list
        if tier == "auto":
            tiers_to_walk = [MemoryTier.L2_SHORT, MemoryTier.L3_EPISODIC, MemoryTier.L4_LONG]
        else:
            try:
                tiers_to_walk = [MemoryTier(tier)]
            except ValueError as e:
                raise ValueError(
                    f"tier must be 'auto' or one of {[t.value for t in MemoryTier]}; "
                    f"got {tier!r}"
                ) from e

        # 2. Score every candidate across the walked tiers
        scored: list[tuple[float, MemoryRecord]] = []
        for t in tiers_to_walk:
            for r in await self._tier_store(t).list_all(tenant_id):
                # Session filter: L2 conversation turns are session-scoped
                if t == MemoryTier.L2_SHORT and session_id and r.session_id != session_id:
                    continue
                score = cheap_text_match(query, r.content)
                if score > 0:
                    # Entity-aware boost — records matching the entity get
                    # bumped so they rank above generic matches.
                    if entity_id is not None and r.entity_id == entity_id:
                        score *= entity_boost
                    # Bump appearance count on retrieve — feeds importance.
                    r.session_appearance_count += 1
                    scored.append((score, r))

        # 3. Top-K
        scored.sort(key=lambda x: x[0], reverse=True)
        return [r for _s, r in scored[:top_k]]

    # ─── consolidate (L2 → L3) ─────────────────────────────────

    async def consolidate(self, tenant_id: UUID) -> int:
        """Daily cron entrypoint — drain L2 episodic records into L3.

        Per §7.3 the spec calls for a "summarization step (Qwen 14B →
        200-token summary)" before L3 land. Phase 1.5 ships the move
        without summarisation; summarisation lands as a follow-up
        wrapper once we want to compress L2 noise.
        """
        moved = 0
        records = await self.l2.list_all(tenant_id)
        for r in records:
            await self.l2.delete(tenant_id, r.record_id)
            r.tier = MemoryTier.L3_EPISODIC
            await self.l3.put(r)
            moved += 1
        return moved

    # ─── promote (L3 → L4) ─────────────────────────────────────

    async def promote(
        self, tenant_id: UUID, *,
        importance_threshold: Optional[float] = None,
        now: Optional[datetime] = None,
    ) -> int:
        """Score L3 records; move score > threshold to L4. Per §7.5.

        CR-0019 — when the caller doesn't pin a threshold it falls back to the
        platform `memory_promotion_threshold` knob (then the const default)."""
        if importance_threshold is None:
            from ai_orchestrator.shared import ai_config  # noqa: E402
            importance_threshold = await ai_config.get_float(
                "memory_promotion_threshold", PROMOTION_THRESHOLD)
        if now is None:
            now = datetime.now(timezone.utc)
        moved = 0
        for r in await self.l3.list_all(tenant_id):
            if compute_importance(r, now=now) > importance_threshold:
                await self.l3.delete(tenant_id, r.record_id)
                r.tier = MemoryTier.L4_LONG
                await self.l4.put(r)
                moved += 1
        return moved

    # ─── forget (TTL + GDPR) ───────────────────────────────────

    async def forget(
        self, tenant_id: UUID, *,
        full_tenant_wipe: bool = False,
        below_score: Optional[float] = None,
        age_days: Optional[int] = None,
        now: Optional[datetime] = None,
    ) -> int:
        """Two modes:

        full_tenant_wipe=True — GDPR right-to-erasure; remove every
        memory across all 4 tiers for this tenant.

        full_tenant_wipe=False (default) — TTL sweep; remove L3 records
        older than `age_days` AND below `below_score`.
        """
        if full_tenant_wipe:
            total = 0
            for t in (self.l1, self.l2, self.l3, self.l4):
                total += await t.forget(tenant_id)
            return total

        # CR-0019 — TTL-sweep knobs default to the platform config (then const).
        if below_score is None or age_days is None:
            from ai_orchestrator.shared import ai_config  # noqa: E402
            if below_score is None:
                below_score = await ai_config.get_float("memory_forget_threshold", FORGET_THRESHOLD)
            if age_days is None:
                age_days = await ai_config.get_int("memory_forget_age_days", FORGET_AGE_DAYS)

        if now is None:
            now = datetime.now(timezone.utc)
        cutoff = now - timedelta(days=age_days)
        wiped = 0
        for r in await self.l3.list_all(tenant_id):
            if r.occurred_at < cutoff and compute_importance(r, now=now) < below_score:
                await self.l3.delete(tenant_id, r.record_id)
                wiped += 1
        return wiped

    # ─── introspect (audit) ────────────────────────────────────

    async def introspect(self, tenant_id: UUID, entity_id: UUID) -> list[MemoryRecord]:
        """Return every memory linked to `entity_id` across all tiers.
        Used by the admin audit UI per §7.6."""
        out: list[MemoryRecord] = []
        for t in (self.l1, self.l2, self.l3, self.l4):
            for r in await t.list_all(tenant_id):
                if r.entity_id == entity_id:
                    out.append(r)
        return out
