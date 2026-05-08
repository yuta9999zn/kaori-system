"""
Kafka consumer — listens on kaori.pipeline.* topics and triggers analysis.

kaori.pipeline.silver.complete   → run eligible templates automatically
                                   (if user opted in)
kaori.pipeline.analysis.complete → (log only, for cross-service tracing)
"""
import asyncio
import json
import os

import structlog
from aiokafka import AIOKafkaConsumer, AIOKafkaProducer

from ..reasoning.legacy_analytics.runner import run_analysis_for_run
from ..shared import kafka_topics
from ..shared.db import acquire_for_tenant, get_pool
from ..shared.event_schema import raise_or_dlq
from ..shared.outbox import DuplicateEvent, mark_processed

log = structlog.get_logger()

KAFKA_BOOTSTRAP = os.getenv("KAFKA_BOOTSTRAP_SERVERS", "localhost:9092")
CONSUMER_GROUP = "kaori-orchestrator"

_running = True


async def start_pipeline_consumer() -> None:
    # Phase 2 #8 — manual offset commits. The previous setup had
    # enable_auto_commit=True with auto_offset_reset='latest' which means a
    # restart between fetch and dispatch silently skipped events: aiokafka
    # had auto-committed past them, and 'latest' on the next boot started
    # consuming new arrivals only. Outbox dedupe is helpless against this
    # because the dedupe row was never written.
    #
    # New invariant: the consumer commits the offset ONLY after _dispatch
    # has finished successfully (mark_processed succeeded OR DuplicateEvent
    # handled). 'earliest' is now safe to set as default because the dedupe
    # table guarantees no event runs twice across consumer-group lifetimes.
    consumer = AIOKafkaConsumer(
        kafka_topics.PIPELINE_SILVER_COMPLETE,
        kafka_topics.PIPELINE_ANALYSIS_COMPLETE,
        bootstrap_servers=KAFKA_BOOTSTRAP,
        group_id=CONSUMER_GROUP,
        value_deserializer=lambda b: json.loads(b.decode()),
        auto_offset_reset="earliest",
        enable_auto_commit=False,
    )
    # Issue #4 — DLQ producer for payloads that fail schema validation.
    # Schema-bad messages would otherwise loop forever (handler raises →
    # no commit → redelivery → same failure). Routing them to
    # ``kaori.dlq.<topic>`` lets ops replay after the producer is fixed
    # without losing the message and without holding up the partition.
    dlq = AIOKafkaProducer(
        bootstrap_servers=KAFKA_BOOTSTRAP,
        value_serializer=lambda v: json.dumps(v).encode(),
    )
    await consumer.start()
    await dlq.start()
    log.info("orchestrator.consumer.started")

    try:
        async for msg in consumer:
            if not _running:
                break
            try:
                # Validate first. On schema failure raise_or_dlq returns
                # False after writing to the DLQ; we commit the offset and
                # skip the business work for THIS message. On success it
                # returns True and we proceed to _dispatch as before.
                ok = await raise_or_dlq(
                    msg.topic, msg.value, dlq,
                    consumer_group=CONSUMER_GROUP,
                    headers=list(msg.headers or []),
                    key=msg.key,
                )
                if ok:
                    await _dispatch(msg.topic, msg.value, msg.key)
                # Commit either way — schema-bad messages are now in the
                # DLQ, so re-reading them would just re-DLQ them. On the
                # successful path, commit only after dispatch finished
                # cleanly (the existing at-least-once guarantee still
                # applies — mark_processed dedupes on redelivery).
                await consumer.commit()
            except Exception as exc:
                log.error(
                    "orchestrator.consumer.dispatch_error",
                    topic=msg.topic,
                    offset=msg.offset,
                    error=str(exc),
                )
                # No commit → at-least-once redelivery on next poll.
    finally:
        await consumer.stop()
        await dlq.stop()
        log.info("orchestrator.consumer.stopped")


async def stop_pipeline_consumer() -> None:
    global _running
    _running = False


async def _dispatch(topic: str, payload: dict, message_key: bytes | None) -> None:
    # G5: dedupe by message key (set by the outbox publisher to the
    # outbox_id). Legacy events produced without the outbox have no
    # key — fall through and process at-least-once until the producer
    # is migrated.
    #
    # NB: this `mark_processed` write hits the consumer-group dedup table
    # which is system-level (NOT tenant-scoped). Intentionally uses raw
    # `pool.acquire()` — when G4c flips kaori_app to NOBYPASSRLS, the
    # outbox tables have NO RLS policies so this stays valid. Only the
    # downstream tenant-scoped reads in _handle_silver_complete need
    # acquire_for_tenant.
    if message_key is not None:
        event_id = message_key.decode()
        pool = get_pool()
        try:
            async with pool.acquire() as conn:
                async with conn.transaction():
                    await mark_processed(conn, event_id, CONSUMER_GROUP)
        except DuplicateEvent:
            log.info(
                "orchestrator.consumer.duplicate_skipped",
                event_id=event_id,
                topic=topic,
            )
            return

    if topic == kafka_topics.PIPELINE_SILVER_COMPLETE:
        await _handle_silver_complete(payload)
    elif topic == kafka_topics.PIPELINE_ANALYSIS_COMPLETE:
        log.info("orchestrator.analysis.complete_event", run_id=payload.get("run_id"))


async def _handle_silver_complete(payload: dict) -> None:
    """
    When Silver layer is ready, check if there's a pending analysis request.
    analysis_runs rows in status='queued' are picked up here.
    """
    run_id = payload.get("run_id")
    enterprise_id = payload.get("enterprise_id")
    if not run_id or not enterprise_id:
        log.warning("orchestrator.consumer.missing_fields", payload=payload)
        return

    async with acquire_for_tenant(enterprise_id) as conn:
        rows = await conn.fetch("""
            SELECT id, templates, config
            FROM analysis_runs
            WHERE run_id = $1
              AND enterprise_id = $2
              AND status = 'queued'
            ORDER BY created_at ASC
        """, run_id, enterprise_id)

    if not rows:
        log.debug("orchestrator.consumer.no_queued_runs", run_id=run_id)
        return

    import json as _json
    for row in rows:
        log.info("orchestrator.consumer.dispatching",
                 analysis_run_id=str(row["id"]), run_id=run_id)
        cfg = row["config"]
        if isinstance(cfg, str):
            cfg = _json.loads(cfg) if cfg else {}
        cfg = cfg or {}
        asyncio.create_task(
            run_analysis_for_run(
                analysis_run_id=str(row["id"]),
                run_id=run_id,
                enterprise_id=enterprise_id,
                templates=list(row["templates"]) if row["templates"] else [],
                config=cfg,
            )
        )
