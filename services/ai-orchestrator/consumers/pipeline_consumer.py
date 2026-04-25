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
from aiokafka import AIOKafkaConsumer

from ..analytics.runner import run_analysis_for_run
from ..shared import kafka_topics
from ..shared.db import get_pool

log = structlog.get_logger()

KAFKA_BOOTSTRAP = os.getenv("KAFKA_BOOTSTRAP_SERVERS", "localhost:9092")
CONSUMER_GROUP = "kaori-orchestrator"

_running = True


async def start_pipeline_consumer() -> None:
    consumer = AIOKafkaConsumer(
        kafka_topics.PIPELINE_SILVER_COMPLETE,
        kafka_topics.PIPELINE_ANALYSIS_COMPLETE,
        bootstrap_servers=KAFKA_BOOTSTRAP,
        group_id=CONSUMER_GROUP,
        value_deserializer=lambda b: json.loads(b.decode()),
        auto_offset_reset="latest",
        enable_auto_commit=True,
    )
    await consumer.start()
    log.info("orchestrator.consumer.started")

    try:
        async for msg in consumer:
            if not _running:
                break
            try:
                await _dispatch(msg.topic, msg.value)
            except Exception as exc:
                log.error(
                    "orchestrator.consumer.dispatch_error",
                    topic=msg.topic,
                    offset=msg.offset,
                    error=str(exc),
                )
    finally:
        await consumer.stop()
        log.info("orchestrator.consumer.stopped")


async def stop_pipeline_consumer() -> None:
    global _running
    _running = False


async def _dispatch(topic: str, payload: dict) -> None:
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

    pool = get_pool()
    rows = await pool.fetch("""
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

    for row in rows:
        log.info("orchestrator.consumer.dispatching",
                 analysis_run_id=str(row["id"]), run_id=run_id)
        asyncio.create_task(
            run_analysis_for_run(
                analysis_run_id=str(row["id"]),
                run_id=run_id,
                enterprise_id=enterprise_id,
                templates=row["templates"],
                config=row["config"] or {},
            )
        )
