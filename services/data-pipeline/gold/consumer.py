"""
F-032 — Kafka consumer that triggers the Gold aggregator on
``kaori.pipeline.silver.complete``.

Mirrors the shape of ai-orchestrator/consumers/pipeline_consumer.py:
  * separate consumer group (``kaori-gold-aggregator``) so it doesn't
    fight the orchestrator's auto-analysis flow for offsets;
  * outbox-based dedup using the Kafka message key (G5 pattern);
  * per-message try/catch so one bad payload doesn't stall the partition.

Failure handling: if the aggregator raises, the consumer logs to
``kaori.dlq.gold-aggregator`` (intentionally a separate DLQ from the
orchestrator's). The DLQ producer is best-effort; we never re-raise to
the consumer loop.
"""
from __future__ import annotations

import asyncio
import json
import os
from typing import Optional

import structlog
from aiokafka import AIOKafkaConsumer, AIOKafkaProducer

from .aggregator import aggregate_for_tenant
from ..shared import kafka_topics
from ..shared.db import get_pool
from ..shared.outbox import DuplicateEvent, mark_processed

log = structlog.get_logger()

KAFKA_BOOTSTRAP = os.getenv("KAFKA_BOOTSTRAP_SERVERS", "localhost:9092")
CONSUMER_GROUP  = "kaori-gold-aggregator"
DLQ_TOPIC       = "kaori.dlq.gold-aggregator"

_running = True


async def start_gold_consumer() -> None:
    """Run the consumer loop until :func:`stop_gold_consumer` flips the
    stop flag. Designed to be launched via ``asyncio.create_task`` from
    the FastAPI lifespan."""
    consumer = AIOKafkaConsumer(
        kafka_topics.PIPELINE_SILVER_COMPLETE,
        bootstrap_servers=KAFKA_BOOTSTRAP,
        group_id=CONSUMER_GROUP,
        value_deserializer=lambda b: json.loads(b.decode()),
        auto_offset_reset="latest",
        enable_auto_commit=True,
    )
    dlq = AIOKafkaProducer(
        bootstrap_servers=KAFKA_BOOTSTRAP,
        value_serializer=lambda v: json.dumps(v).encode(),
    )

    await consumer.start()
    await dlq.start()
    log.info("gold.consumer.started")

    try:
        async for msg in consumer:
            if not _running:
                break
            try:
                await _dispatch(msg.topic, msg.value, msg.key)
            except Exception as exc:
                log.error("gold.consumer.dispatch_error",
                          topic=msg.topic, offset=msg.offset, error=str(exc))
                await _send_dlq(dlq, msg.value, str(exc))
    finally:
        await consumer.stop()
        await dlq.stop()
        log.info("gold.consumer.stopped")


async def stop_gold_consumer() -> None:
    global _running
    _running = False


# =========================================================================
# Dispatch + DLQ
# =========================================================================

async def _dispatch(topic: str, payload: dict, message_key: Optional[bytes]) -> None:
    # G5 dedup — same pattern as orchestrator/consumers/pipeline_consumer.
    # The mark_processed write is system-level; intentional raw pool.acquire().
    if message_key is not None:
        event_id = message_key.decode()
        pool = get_pool()
        try:
            async with pool.acquire() as conn:
                async with conn.transaction():
                    await mark_processed(conn, event_id, CONSUMER_GROUP)
        except DuplicateEvent:
            log.info("gold.consumer.duplicate_skipped",
                     event_id=event_id, topic=topic)
            return

    enterprise_id = payload.get("enterprise_id")
    if not enterprise_id:
        log.warning("gold.consumer.missing_enterprise_id", payload=payload)
        return

    # Fire-and-don't-wait so a slow aggregator doesn't block the next
    # message — the aggregator itself is idempotent so worst case is one
    # extra pass per redelivery.
    asyncio.create_task(_run_aggregate_safely(enterprise_id))


async def _run_aggregate_safely(enterprise_id: str) -> None:
    try:
        await aggregate_for_tenant(enterprise_id)
    except Exception as exc:
        log.error("gold.consumer.aggregate_failed",
                  enterprise_id=enterprise_id, error=str(exc))


async def _send_dlq(producer: AIOKafkaProducer, payload: dict, reason: str) -> None:
    try:
        await producer.send_and_wait(DLQ_TOPIC, {
            "original_payload": payload,
            "error_reason":     reason,
            "consumer_group":   CONSUMER_GROUP,
        })
    except Exception as exc:
        # If even the DLQ write fails, log loudly and move on. The
        # consumer loop must never wedge on infrastructure errors.
        log.error("gold.consumer.dlq_send_failed", error=str(exc))
