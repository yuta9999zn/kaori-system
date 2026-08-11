"""
Finding 2026-08-11 (Kaggle customer test, run c9c00395): after a broker
restart aiokafka retries NotLeaderForPartitionError forever, so
``send_and_wait`` never resolves and the awaiting background task hangs
its analysis run in 'running' for good. ``emit`` must be bounded: a
producer that never acks cannot block the business path longer than
``KAFKA_EMIT_TIMEOUT_S`` — the event is dropped with a loud log instead
(tenet 13: per-item failure ≠ abort run; the DB row is the source of
truth, the event is enrichment).
"""
from __future__ import annotations

import asyncio
from uuid import uuid4

import pytest

from ai_orchestrator.shared import kafka_producer, kafka_topics


class _HangingProducer:
    """send_and_wait that never resolves — the NotLeader retry loop."""

    async def send_and_wait(self, topic, value=None, headers=None):
        await asyncio.sleep(3600)


class _AckingProducer:
    def __init__(self):
        self.sent = []

    async def send_and_wait(self, topic, value=None, headers=None):
        self.sent.append((topic, value))


def _valid_payload() -> dict:
    # Mirror của payload runner.py phát sau khi run xong — đã qua
    # validate_event trên đường thật nên chắc chắn hợp schema.
    return {
        "run_id": str(uuid4()),
        "analysis_run_id": str(uuid4()),
        "enterprise_id": str(uuid4()),
        "status": "success",
        "templates": ["summary_stats"],
    }


@pytest.mark.asyncio
async def test_emit_returns_within_bound_when_broker_never_acks(monkeypatch):
    monkeypatch.setattr(kafka_producer, "_producer", _HangingProducer())
    monkeypatch.setattr(kafka_producer, "_EMIT_TIMEOUT_S", 0.2)

    # Hoàn tất trong ~0.2s (nuốt timeout + log) thay vì treo vĩnh viễn.
    await asyncio.wait_for(
        kafka_producer.emit(
            kafka_topics.PIPELINE_ANALYSIS_COMPLETE, _valid_payload()
        ),
        timeout=2.0,
    )


@pytest.mark.asyncio
async def test_emit_still_delivers_when_broker_acks(monkeypatch):
    producer = _AckingProducer()
    monkeypatch.setattr(kafka_producer, "_producer", producer)

    await kafka_producer.emit(
        kafka_topics.PIPELINE_ANALYSIS_COMPLETE, _valid_payload()
    )

    assert len(producer.sent) == 1
    assert producer.sent[0][0] == kafka_topics.PIPELINE_ANALYSIS_COMPLETE
