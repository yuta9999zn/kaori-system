"""GĐ1e — endpoint tải PDF: chỉ báo cáo 'ready' mới xuất, K-1 qua RLS."""
from __future__ import annotations

from contextlib import asynccontextmanager
from unittest.mock import AsyncMock
from uuid import uuid4

import pytest
from fastapi import FastAPI
from fastapi.testclient import TestClient

from ai_orchestrator.routers import reports as reports_router
from ai_orchestrator.shared.errors import register_problem_handlers

ENT = "11111111-1111-1111-1111-111111111111"
RID = uuid4()


@pytest.fixture
def client():
    app = FastAPI()
    register_problem_handlers(app)
    app.include_router(reports_router.router)
    return TestClient(app)


def _patch(monkeypatch, row):
    conn = AsyncMock()

    @asynccontextmanager
    async def _cm(_eid):
        yield conn

    monkeypatch.setattr(reports_router, "acquire_for_tenant", _cm)
    monkeypatch.setattr(reports_router.repository, "fetch_report",
                        AsyncMock(return_value=row))


def _ready_row():
    return {
        "report_id": RID, "title": "Báo cáo tháng 8", "status": "ready",
        "narrative": "Doanh thu tăng 12%.",
        "content_json": {"chi_so": {"Doanh thu": 1200000, "Đơn hàng": 340}},
        "created_at": "2026-08-11T10:00:00+00:00",
    }


def test_ready_report_streams_pdf(client, monkeypatch):
    _patch(monkeypatch, _ready_row())
    r = client.get(f"/reports/{RID}/export.pdf", headers={"X-Enterprise-ID": ENT})
    assert r.status_code == 200
    assert r.headers["content-type"] == "application/pdf"
    assert "attachment" in r.headers["content-disposition"]
    assert r.content[:4] == b"%PDF"


def test_missing_report_404(client, monkeypatch):
    _patch(monkeypatch, None)
    r = client.get(f"/reports/{RID}/export.pdf", headers={"X-Enterprise-ID": ENT})
    assert r.status_code == 404


def test_unfinished_report_409_with_reason(client, monkeypatch):
    _patch(monkeypatch, dict(_ready_row(), status="running"))
    r = client.get(f"/reports/{RID}/export.pdf", headers={"X-Enterprise-ID": ENT})
    assert r.status_code == 409
    assert "hoàn tất" in r.text
