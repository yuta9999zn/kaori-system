"""Kafka producer for ai-orchestrator events."""
import asyncio
import json
import os

import structlog
from aiokafka import AIOKafkaProducer

log = structlog.get_logger()

KAFKA_BOOTSTRAP = os.getenv("KAFKA_BOOTSTRAP_SERVERS", "localhost:9092")

# Finding 2026-08-11: sau khi broker restart, aiokafka retry
# NotLeaderForPartitionError vô hạn → send_and_wait không bao giờ resolve
# và task nghiệp vụ đang await bị treo theo (analysis run kẹt 'running').
# emit là enrichment (DB row mới là source of truth) nên bị trần: quá
# hạn thì bỏ event + log to, không giữ con tin đường nghiệp vụ.
_EMIT_TIMEOUT_S = float(os.getenv("KAFKA_EMIT_TIMEOUT_S", "10"))

_producer: AIOKafkaProducer | None = None


async def init_kafka() -> None:
    global _producer
    _producer = AIOKafkaProducer(
        bootstrap_servers=KAFKA_BOOTSTRAP,
        value_serializer=lambda v: json.dumps(v).encode(),
        enable_idempotence=True,
    )
    await _producer.start()
    log.info("orchestrator.kafka.producer_ready")


async def close_kafka() -> None:
    global _producer
    if _producer:
        await _producer.stop()
        _producer = None


async def emit(topic: str, payload: dict) -> None:
    if _producer is None:
        log.warning("orchestrator.kafka.not_ready", topic=topic)
        return

    # Issue #4 — validate against the topic schema. A bad payload
    # raises InvalidEventError / UnknownTopicError; the calling
    # handler returns 5xx so the developer sees the bug during dev,
    # not three hops later in a consumer log. Same contract as the
    # data-pipeline producer + outbox enqueue path.
    from .event_schema import validate_event  # local import keeps circular-safe
    validate_event(topic, payload)

    # headers=[] explicit — opentelemetry-instrumentation-aiokafka 0.49b2
    # otherwise raises "got multiple values for argument 'headers'".
    try:
        await asyncio.wait_for(
            _producer.send_and_wait(topic, value=payload, headers=[]),
            timeout=_EMIT_TIMEOUT_S,
        )
    except asyncio.TimeoutError:
        log.warning("orchestrator.kafka.emit_timeout",
                    topic=topic, timeout_s=_EMIT_TIMEOUT_S)
        return
    log.debug("orchestrator.kafka.emitted", topic=topic)
