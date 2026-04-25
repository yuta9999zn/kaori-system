"""
Transactional outbox helpers (G5) — ai-orchestrator mirror.

Identical contract to services/data-pipeline/shared/outbox.py — see
that module's docstring for the full rationale. Mirrored the same way
kafka_topics.py and audit.py are mirrored across the two services so
each can run independently.
"""
from __future__ import annotations

import asyncio
import json
from typing import Optional, Union
from uuid import UUID

import asyncpg
import structlog

log = structlog.get_logger()


# ============================================================
# PRODUCE SIDE
# ============================================================

async def enqueue_event(
    conn: asyncpg.Connection,
    enterprise_id: Union[str, UUID],
    topic: str,
    event_type: str,
    payload: dict,
) -> UUID:
    """Insert one outbox row in the caller's transaction; return its id."""
    eid = enterprise_id if isinstance(enterprise_id, UUID) else UUID(str(enterprise_id))
    row = await conn.fetchrow(
        """
        INSERT INTO event_outbox (enterprise_id, topic, event_type, payload)
        VALUES ($1, $2, $3, $4::jsonb)
        RETURNING outbox_id
        """,
        eid,
        topic,
        event_type,
        json.dumps(payload, default=str),
    )
    return row["outbox_id"]


# ============================================================
# RELAY
# ============================================================

class OutboxPublisher:
    """Background loop shipping pending outbox rows to Kafka.

    See data-pipeline copy for the full contract; identical here.
    """

    def __init__(
        self,
        pool: asyncpg.Pool,
        producer,
        *,
        poll_interval: float = 1.0,
        batch_size: int = 100,
    ):
        self._pool = pool
        self._producer = producer
        self._poll_interval = poll_interval
        self._batch_size = batch_size
        self._task: Optional[asyncio.Task] = None
        self._running = False

    async def start(self) -> None:
        if self._task is not None:
            return
        self._running = True
        self._task = asyncio.create_task(self._loop(), name="outbox-publisher")
        log.info("outbox.publisher.started", batch_size=self._batch_size)

    async def stop(self) -> None:
        self._running = False
        if self._task is not None:
            self._task.cancel()
            try:
                await self._task
            except asyncio.CancelledError:
                pass
            self._task = None
        log.info("outbox.publisher.stopped")

    async def _loop(self) -> None:
        while self._running:
            try:
                published = await self._publish_batch()
            except Exception as exc:
                log.error("outbox.publisher.batch_error", error=str(exc))
                published = 0
            if published == 0:
                try:
                    await asyncio.sleep(self._poll_interval)
                except asyncio.CancelledError:
                    break

    async def _publish_batch(self) -> int:
        async with self._pool.acquire() as conn:
            async with conn.transaction():
                rows = await conn.fetch(
                    """
                    SELECT outbox_id, topic, payload
                    FROM event_outbox
                    WHERE published_at IS NULL
                    ORDER BY created_at
                    LIMIT $1
                    FOR UPDATE SKIP LOCKED
                    """,
                    self._batch_size,
                )
                if not rows:
                    return 0
                published = 0
                for row in rows:
                    outbox_id = row["outbox_id"]
                    topic = row["topic"]
                    payload = json.loads(row["payload"])
                    try:
                        await self._producer.send_and_wait(
                            topic,
                            value=payload,
                            key=str(outbox_id).encode(),
                        )
                    except Exception as exc:
                        log.error(
                            "outbox.publisher.send_failed",
                            outbox_id=str(outbox_id),
                            topic=topic,
                            error=str(exc),
                        )
                        await conn.execute(
                            """
                            UPDATE event_outbox
                               SET attempts = attempts + 1, last_error = $2
                             WHERE outbox_id = $1
                            """,
                            outbox_id,
                            str(exc),
                        )
                        continue
                    await conn.execute(
                        "UPDATE event_outbox SET published_at = NOW() WHERE outbox_id = $1",
                        outbox_id,
                    )
                    published += 1
                if published:
                    log.info("outbox.publisher.batch", published=published)
                return published


# ============================================================
# CONSUME SIDE
# ============================================================

class DuplicateEvent(Exception):
    """Raised when (event_id, consumer_group) was already recorded."""


async def mark_processed(
    conn: asyncpg.Connection,
    event_id: Union[str, UUID],
    consumer_group: str,
) -> None:
    """Idempotence primitive — see data-pipeline copy for the contract."""
    eid = event_id if isinstance(event_id, UUID) else UUID(str(event_id))
    try:
        await conn.execute(
            "INSERT INTO processed_events (event_id, consumer_group) VALUES ($1, $2)",
            eid,
            consumer_group,
        )
    except asyncpg.UniqueViolationError as e:
        raise DuplicateEvent(f"event {eid} already processed by {consumer_group}") from e
