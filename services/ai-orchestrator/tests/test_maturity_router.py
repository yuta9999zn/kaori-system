"""GĐ1b — router /maturity: 202 spawn nền, latest 404 RFC7807 khi trống,
history trả list. K-12: tenant từ header X-Enterprise-ID."""
import json
from contextlib import asynccontextmanager
from unittest.mock import AsyncMock, MagicMock
from uuid import uuid4

import pytest
from fastapi import FastAPI
from fastapi.testclient import TestClient

from ai_orchestrator.routers import maturity as maturity_router
from ai_orchestrator.shared.errors import register_problem_handlers

ENT = "11111111-1111-1111-1111-111111111111"


@pytest.fixture
def app():
    app = FastAPI()
    register_problem_handlers(app)
    app.include_router(maturity_router.router, prefix="/maturity")
    return app


@pytest.fixture
def client(app):
    return TestClient(app)


def _acquire(conn):
    @asynccontextmanager
    async def _cm(_enterprise_id):
        yield conn
    return _cm


def test_assess_returns_202_and_spawns(client, monkeypatch):
    new_id = uuid4()
    conn = AsyncMock()
    conn.fetchval = AsyncMock(return_value=new_id)
    monkeypatch.setattr(maturity_router, "acquire_for_tenant", _acquire(conn))
    spawned = MagicMock()
    monkeypatch.setattr(maturity_router, "spawn", spawned)

    resp = client.post("/maturity/assess", headers={"X-Enterprise-ID": ENT})

    assert resp.status_code == 202
    body = resp.json()
    assert body["assessment_id"] == str(new_id)
    assert body["status"] == "queued"
    spawned.assert_called_once()


def test_latest_404_when_empty(client, monkeypatch):
    conn = AsyncMock()
    conn.fetch = AsyncMock(return_value=[])
    conn.fetchval = AsyncMock(return_value=None)
    monkeypatch.setattr(maturity_router, "acquire_for_tenant", _acquire(conn))

    resp = client.get("/maturity/latest", headers={"X-Enterprise-ID": ENT})

    assert resp.status_code == 404


class _Row(dict):
    """asyncpg Record giả — router gọi row.keys() để dò cột mới."""


def _latest_row(**over):
    row = _Row({
        "id": uuid4(), "status": "done", "stage": "van_hanh",
        "overall_score": 61.0,
        "scores": json.dumps([{"axis": "revenue", "score": 61.0,
                               "insufficient": False, "evidence": {},
                               "how_to_fill": None}]),
        "narrative": "OK",
        "suggestions": json.dumps([{"axis": "customer", "text": "x",
                                    "impact": "medium"}]),
        "error_message": None, "created_at": None, "completed_at": None,
    })
    row.update(over)
    return row


def _patch_latest(monkeypatch, rows):
    conn = AsyncMock()
    conn.fetch = AsyncMock(return_value=rows)
    conn.fetchval = AsyncMock(return_value=None)   # industry + charts rỗng
    conn.fetchrow = AsyncMock(return_value=None)
    monkeypatch.setattr(maturity_router, "acquire_for_tenant", _acquire(conn))
    return conn


def test_latest_parses_jsonb_strings(client, monkeypatch):
    _patch_latest(monkeypatch, [_latest_row()])

    resp = client.get("/maturity/latest", headers={"X-Enterprise-ID": ENT})

    assert resp.status_code == 200
    body = resp.json()
    assert body["stage"] == "van_hanh"
    assert body["scores"][0]["axis"] == "revenue"
    assert body["suggestions"][0]["axis"] == "customer"


def test_latest_carries_screen_blocks(client, monkeypatch):
    """GĐ1f — màn theo thiết kế cần điểm tổng, nhãn, delta, highlights,
    cảnh báo, biểu đồ và khối so sánh ngành trong CÙNG một response."""
    older = _latest_row(overall_score=55.0)
    _patch_latest(monkeypatch, [_latest_row(), older])

    body = client.get("/maturity/latest",
                      headers={"X-Enterprise-ID": ENT}).json()

    assert body["overall_score"] == 61.0
    assert body["health_label"] == "Khá"
    assert body["overall_delta"] == 6.0
    assert body["scores"][0]["sparkline"]
    assert body["highlights"]["strength"]["axis"] == "revenue"
    assert "alerts" in body and "charts" in body
    # Chưa có mốc ngành → phải nói thật, không hiện số 0.
    assert body["benchmark"]["available"] is False
    assert body["benchmark"]["note"]


def test_history_returns_items(client, monkeypatch):
    conn = AsyncMock()
    conn.fetch = AsyncMock(return_value=[
        {"id": uuid4(), "status": "done", "stage": "van_hanh",
         "scores": json.dumps([]), "created_at": None}])
    monkeypatch.setattr(maturity_router, "acquire_for_tenant", _acquire(conn))

    resp = client.get("/maturity/history", headers={"X-Enterprise-ID": ENT})

    assert resp.status_code == 200
    assert len(resp.json()["items"]) == 1
