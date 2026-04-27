"""
F-029 — tests for the AI Decision Log endpoints.

Covers:
  GET /decisions          — empty, paginated, cursor round-trip, type filter,
                            q search, from>to, missing tenant header, invalid
                            cursor, limit cap.
  GET /decisions/export.csv — UTF-8 BOM byte check, header rows, X-Export-
                              Truncated header when row count > cap.

Pattern mirrors data-pipeline/tests/test_pipelines_api.py — patch
acquire_for_tenant on the new router module so the in-memory mock conn
powers the test instead of a real Postgres.
"""
from __future__ import annotations

import asyncio
import uuid
from contextlib import asynccontextmanager
from datetime import datetime, timezone
from unittest.mock import AsyncMock, MagicMock, patch

import pytest
from fastapi import FastAPI
from fastapi.testclient import TestClient


ENTERPRISE = "11111111-1111-1111-1111-111111111111"
DEC_A      = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"
DEC_B      = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"
HEADERS    = {"X-Enterprise-ID": ENTERPRISE}


# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------

def _make_conn() -> AsyncMock:
    """Mock asyncpg connection with sane defaults."""
    conn = AsyncMock()
    conn.fetch.return_value = []
    conn.fetchrow.return_value = None
    return conn


def _make_tenant_ctx(conn):
    """Async-CM that yields the same mock conn regardless of enterprise_id.
    Mirrors the helper in data-pipeline/tests/test_api.py."""
    @asynccontextmanager
    async def _fake(enterprise_id):  # noqa: ARG001
        yield conn
    return _fake


def _decision_row(decision_id: str, *, decision_type: str = "column_map",
                  subject: str = "amount", chosen_value: str = "currency",
                  confidence: float = 0.92, method: str = "llm",
                  reasoning: str | None = "matched dictionary entry",
                  needs_user_confirm: bool = False,
                  uncertainty_flags: list[str] | None = None,
                  alternatives: list | None = None,
                  run_id: str | None = None,
                  created_at: datetime | None = None) -> MagicMock:
    """asyncpg-Record-like dict accessor."""
    base = dict(
        decision_id=uuid.UUID(decision_id),
        run_id=uuid.UUID(run_id) if run_id else None,
        decision_type=decision_type,
        subject=subject,
        chosen_value=chosen_value,
        confidence=confidence,
        method=method,
        alternatives=alternatives or [],
        uncertainty_flags=uncertainty_flags or [],
        reasoning=reasoning,
        needs_user_confirm=needs_user_confirm,
        created_at=created_at or datetime(2026, 4, 27, 10, 0, tzinfo=timezone.utc),
    )
    rec = MagicMock()
    rec.__getitem__ = lambda self, k: base[k]
    rec.get = lambda k, default=None: base.get(k, default)
    return rec


@pytest.fixture
def conn() -> AsyncMock:
    return _make_conn()


@pytest.fixture
def app_client(conn):
    """Standalone TestClient for the F-029 router only."""
    tenant_ctx = _make_tenant_ctx(conn)
    with patch("ai_orchestrator.routers.decisions.acquire_for_tenant", tenant_ctx):
        import ai_orchestrator.routers.decisions as _d  # noqa: PLC0415

        test_app = FastAPI(title="Kaori AI Orchestrator (test — F-029)")
        test_app.include_router(_d.router, prefix="/decisions")

        with TestClient(test_app, raise_server_exceptions=True) as client:
            yield client


# ===========================================================================
# GET /decisions
# ===========================================================================

class TestListDecisions:
    """Black-box contract tests for the cursor-paginated list endpoint."""

    def test_empty_returns_200_with_empty_data_and_no_cursor(self, app_client, conn):
        conn.fetch.return_value = []

        resp = app_client.get("/decisions", headers=HEADERS)

        assert resp.status_code == 200
        body = resp.json()
        assert body["data"] == []
        assert body["meta"]["cursor"] is None
        assert body["meta"]["has_more"] is False
        assert body["meta"]["count"] == 0
        assert "server_time" in body["meta"]

    def test_returns_serialised_rows_and_cursor_when_more_exist(self, app_client, conn):
        rows = [
            _decision_row(DEC_A, created_at=datetime(2026, 4, 27, 12, 0, tzinfo=timezone.utc)),
            _decision_row(DEC_B, created_at=datetime(2026, 4, 27, 11, 0, tzinfo=timezone.utc)),
        ]
        conn.fetch.return_value = rows

        resp = app_client.get("/decisions?limit=1", headers=HEADERS)

        assert resp.status_code == 200
        body = resp.json()
        assert len(body["data"]) == 1
        assert body["data"][0]["id"] == DEC_A
        assert body["data"][0]["entity_ref"] == "amount"
        assert body["data"][0]["confidence"] == 0.92
        assert body["meta"]["has_more"] is True
        assert body["meta"]["cursor"] is not None

    def test_invalid_cursor_returns_400(self, app_client):
        resp = app_client.get("/decisions?cursor=not-base64", headers=HEADERS)
        assert resp.status_code == 400
        body = resp.json()
        assert "Invalid cursor" in body.get("detail", body.get("title", ""))

    def test_type_filter_is_passed_to_db_query(self, app_client, conn):
        conn.fetch.return_value = []
        resp = app_client.get(
            "/decisions?type=column_map,cleaning_rule",
            headers=HEADERS,
        )
        assert resp.status_code == 200
        sql, *args = conn.fetch.call_args.args
        # Expected order: enterprise_id, types[], limit+1
        assert ["column_map", "cleaning_rule"] in args
        assert "decision_type = ANY" in sql

    def test_q_search_adds_ilike_clauses(self, app_client, conn):
        conn.fetch.return_value = []
        resp = app_client.get("/decisions?q=khách+hàng", headers=HEADERS)
        assert resp.status_code == 200
        sql, *args = conn.fetch.call_args.args
        assert "ILIKE" in sql
        assert "%khách hàng%" in args  # FastAPI decoded the URL form

    def test_from_after_to_returns_400(self, app_client):
        resp = app_client.get(
            "/decisions?from=2026-05-01T00:00:00Z&to=2026-04-01T00:00:00Z",
            headers=HEADERS,
        )
        assert resp.status_code == 400

    def test_limit_above_max_returns_422(self, app_client):
        resp = app_client.get("/decisions?limit=1000", headers=HEADERS)
        assert resp.status_code == 422

    def test_missing_tenant_header_returns_422(self, app_client):
        resp = app_client.get("/decisions")
        assert resp.status_code == 422

    def test_round_trip_cursor_pagination(self, app_client, conn):
        rows = [
            _decision_row(DEC_A, created_at=datetime(2026, 4, 27, 12, 0, tzinfo=timezone.utc)),
            _decision_row(DEC_B, created_at=datetime(2026, 4, 27, 11, 0, tzinfo=timezone.utc)),
        ]
        conn.fetch.return_value = rows

        page1 = app_client.get("/decisions?limit=1", headers=HEADERS).json()
        cursor = page1["meta"]["cursor"]
        assert cursor is not None

        from ai_orchestrator.routers.decisions import _decode_cursor, _encode_cursor
        ts, dec_id = _decode_cursor(cursor)
        assert _encode_cursor(ts, dec_id) == cursor

        conn.fetch.return_value = []
        resp = app_client.get(f"/decisions?limit=1&cursor={cursor}", headers=HEADERS)
        assert resp.status_code == 200


# ===========================================================================
# GET /decisions/export.csv
# ===========================================================================

class TestExportDecisionsCsv:
    """Streaming CSV export — BOM + header + truncation flag."""

    def test_starts_with_utf8_bom_and_includes_header(self, app_client, conn):
        conn.fetch.return_value = [
            _decision_row(DEC_A, subject="Khách hàng A",
                          reasoning="VN diacritics: ăâđêôơư"),
        ]
        resp = app_client.get("/decisions/export.csv", headers=HEADERS)

        assert resp.status_code == 200
        assert resp.headers["content-type"].startswith("text/csv")
        assert "X-Export-Truncated" not in resp.headers
        body = resp.content
        # F-029 DoD: BOM byte check (Vietnamese Excel)
        assert body[:3] == b"\xef\xbb\xbf"
        # Header line follows BOM
        first_line = body[3:].split(b"\n", 1)[0]
        assert b"decision_id" in first_line
        assert b"subject" in first_line
        # Diacritics survive UTF-8 round-trip
        assert "Khách hàng A".encode("utf-8") in body
        assert "ăâđêôơư".encode("utf-8") in body

    def test_truncated_header_set_when_row_count_over_cap(self, app_client, conn):
        from ai_orchestrator.routers.decisions import EXPORT_MAX_ROWS

        # Return EXPORT_MAX_ROWS + 1 — the +1 row triggers the truncation flag.
        conn.fetch.return_value = [
            _decision_row(str(uuid.uuid4()), subject=f"row-{i}")
            for i in range(EXPORT_MAX_ROWS + 1)
        ]
        resp = app_client.get("/decisions/export.csv", headers=HEADERS)

        assert resp.status_code == 200
        assert resp.headers.get("X-Export-Truncated") == "true"

    def test_no_truncation_at_exact_cap(self, app_client, conn):
        from ai_orchestrator.routers.decisions import EXPORT_MAX_ROWS
        conn.fetch.return_value = [
            _decision_row(str(uuid.uuid4()), subject=f"row-{i}")
            for i in range(EXPORT_MAX_ROWS)
        ]
        resp = app_client.get("/decisions/export.csv", headers=HEADERS)
        assert resp.status_code == 200
        assert "X-Export-Truncated" not in resp.headers

    def test_filter_params_are_applied_to_export_query(self, app_client, conn):
        conn.fetch.return_value = []
        resp = app_client.get(
            "/decisions/export.csv?type=cleaning_rule&q=phone",
            headers=HEADERS,
        )
        assert resp.status_code == 200
        sql, *args = conn.fetch.call_args.args
        assert "decision_type = ANY" in sql
        assert "ILIKE" in sql
        assert "%phone%" in args
