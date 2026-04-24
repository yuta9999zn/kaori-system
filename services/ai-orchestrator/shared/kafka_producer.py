"""Kafka producer for ai-orchestrator events."""
import json
import os

import structlog
from aiokafka import AIOKafkaProducer

log = structlog.get_logger()

KAFKA_BOOTSTRAP = os.getenv("KAFKA_BOOTSTRAP_SERVERS", "localhost:9092")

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
    await _producer.send_and_wait(topic, payload)
    log.debug("orchestrator.kafka.emitted", topic=topic)
