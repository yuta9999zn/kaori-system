"""HTTP-surface tests cho /ai-preferences — L4 của spec 2026-09-03.

Mock `acquire_for_tenant` + `audit.log_decision`; không cần Postgres.
Pattern theo test_compliance_model_card_router.py.

Trọng tâm:
  1. GET dựng đủ trạng thái màn hình khi tenant CHƯA cấu hình gì
     (không có row ⇒ engine 'local', đúng mặc định ADR-0015).
  2. `effective_local` nói thật: chọn vendor mà thiếu consent hoặc thiếu
     khoá ⇒ vẫn local, kèm lý do bằng tiếng người. Đây là chỗ dễ đẻ ra
     bug "API xanh mà tính năng không chạy" nhất.
  3. K-20 — model phải có trong registry, đang active, và thuộc đúng
     provider của engine.
  4. RBAC — chỉ MANAGER đổi được (K-6 audit mỗi lần đổi).
  5. Khoá thô không bao giờ ra khỏi API: chỉ `last4`.
  6. Probe trả model THẬT đã chạy, không đoán từ cấu hình.
"""
from __future__ import annotations

import datetime
from contextlib import asynccontextmanager
from decimal import Decimal
from unittest.mock import AsyncMock, MagicMock, patch

import pytest
from fastapi import FastAPI
from fastapi.testclient import TestClient


ENTERPRISE_ID = "11111111-1111-1111-1111-111111111111"
USER_ID = "55555555-5555-5555-5555-555555555555"

HEADERS_MANAGER = {
    "X-Enterprise-ID": ENTERPRISE_ID,
    "X-User-ID": USER_ID,
    "X-User-Role": "MANAGER",
}
HEADERS_VIEWER = {**HEADERS_MANAGER, "X-User-Role": "VIEWER"}
HEADERS_READ = {"X-Enterprise-ID": ENTERPRISE_ID}


def _row(**kwargs) -> MagicMock:
    r = MagicMock()
    r.__getitem__ = lambda _s, k: kwargs[k]
    r.get = lambda k, default=None: kwargs.get(k, default)
    r.keys = lambda: list(kwargs.keys())
    return r


PROVIDER_ROWS = [
    _row(provider_key="anthropic", display_name="Anthropic Claude",
         base_url="https://api.anthropic.com", api_key_enc=None, label=None,
         base_url_override=None, created_at=None, rotated_at=None),
    _row(provider_key="openai", display_name="OpenAI GPT",
         base_url="https://api.openai.com", api_key_enc=None, label=None,
         base_url_override=None, created_at=None, rotated_at=None),
]

MODEL_ROWS = [
    _row(model_id="claude-haiku-4-5", provider="anthropic",
         display_name="Claude Haiku 4.5",
         cost_per_1k_prompt=Decimal("0.001"), cost_per_1k_completion=Decimal("0.005")),
    _row(model_id="claude-opus-5", provider="anthropic",
         display_name="Claude Opus 5",
         cost_per_1k_prompt=Decimal("0.005"), cost_per_1k_completion=Decimal("0.025")),
    _row(model_id="gpt-5", provider="openai", display_name="GPT-5",
         cost_per_1k_prompt=Decimal("0.00125"), cost_per_1k_completion=Decimal("0.010")),
]


class _Conn:
    """Connection giả có định tuyến theo nội dung SQL — router chạy nhiều
    truy vấn khác nhau trong cùng một `acquire_for_tenant`."""

    def __init__(self):
        self.pref_row = None
        self.consent = False
        self.provider_rows = list(PROVIDER_ROWS)
        self.model_rows = list(MODEL_ROWS)
        self.spend_rows = []
        self.field_key_row = _row(key_ref="inline:" + _TEST_KEY_B64, version=1)
        self.provider_lookup = _row(
            provider_id="22222222-2222-2222-2222-222222222222",
            display_name="Anthropic Claude",
            base_url="https://api.anthropic.com",
            requires_api_key=True,
        )
        self.model_lookup = _row(provider="anthropic", status="active")
        self.upsert_pref_row = None
        self.upsert_key_row = _row(
            created_at=datetime.datetime(2026, 9, 20),
            rotated_at=datetime.datetime(2026, 9, 20),
        )
        self.executed: list[str] = []

    async def fetchrow(self, sql, *args):
        s = " ".join(sql.split())
        if "FROM tenant_ai_preferences" in s:
            return self.pref_row
        if "consent_external_ai" in s:
            return _row(consent_external_ai=self.consent)
        if "FROM tenant_field_keys" in s:
            return self.field_key_row
        if "FROM llm_providers" in s and "provider_key = $1" in s:
            return self.provider_lookup
        if "FROM llm_models WHERE model_id" in s:
            return self.model_lookup
        if "INSERT INTO tenant_ai_preferences" in s:
            return self.upsert_pref_row
        if "INSERT INTO tenant_llm_api_keys" in s:
            return self.upsert_key_row
        return None

    async def fetch(self, sql, *args):
        s = " ".join(sql.split())
        if "LEFT JOIN tenant_llm_api_keys" in s:
            return self.provider_rows
        if "FROM llm_models" in s:
            return self.model_rows
        if "llm_token_usage_daily" in s:
            return self.spend_rows
        return []

    async def execute(self, sql, *args):
        self.executed.append(" ".join(sql.split()))
        return "OK"


def _ctx(conn):
    @asynccontextmanager
    async def _fake(*_a, **_k):
        yield conn
    return _fake


# Khoá field dev (inline:) để encrypt/decrypt chạy thật trong test —
# như vậy test kiểm luôn đường mã hoá, không chỉ đường HTTP.
import base64  # noqa: E402
import os  # noqa: E402

_TEST_KEY_B64 = base64.b64encode(os.urandom(32)).decode()


@pytest.fixture
def conn():
    c = _Conn()
    c.field_key_row = _row(key_ref="inline:" + _TEST_KEY_B64, version=1)
    return c


@pytest.fixture
def audit_mock():
    return AsyncMock(return_value=None)


@pytest.fixture
def app_client(conn, audit_mock, monkeypatch):
    monkeypatch.setenv("KAORI_PROFILE", "dev")
    with patch("ai_orchestrator.routers.ai_preferences.acquire_for_tenant", _ctx(conn)), \
         patch("ai_orchestrator.routers.ai_preferences.audit.log_decision", audit_mock), \
         patch("ai_orchestrator.routers.ai_preferences.idempotency_short_circuit",
               AsyncMock(return_value=None)), \
         patch("ai_orchestrator.routers.ai_preferences.record_idempotency_outcome",
               AsyncMock(return_value=None)):
        import ai_orchestrator.routers.ai_preferences as ap
        from ai_orchestrator.shared.errors import register_problem_handlers
        test_app = FastAPI()
        test_app.include_router(ap.router)
        register_problem_handlers(test_app)
        with TestClient(test_app, raise_server_exceptions=True) as c:
            yield c


# ─── GET ─────────────────────────────────────────────────────────────


def test_get_with_no_row_returns_local_default(app_client, conn):
    """Tenant chưa cấu hình ⇒ local. Không có row KHÔNG phải lỗi."""
    resp = app_client.get("/ai-preferences", headers=HEADERS_READ)

    assert resp.status_code == 200, resp.text
    body = resp.json()
    assert body["preference"]["engine"] == "local"
    assert body["preference"]["effective_local"] is True
    assert body["preference"]["effective_local_reason"] is None
    # Cả hai provider hiện ra để màn hình vẽ đủ thẻ, dù chưa có khoá nào.
    assert [k["provider_key"] for k in body["keys"]] == ["anthropic", "openai"]
    assert all(k["has_key"] is False for k in body["keys"])
    # Model local không vào danh sách chọn — khách chọn model vendor thôi.
    assert {m["provider"] for m in body["models"]} == {"anthropic", "openai"}


def test_get_reports_effective_local_when_consent_missing(app_client, conn):
    """K-4 — chọn Claude, có khoá, nhưng chưa bật consent ⇒ vẫn local,
    và API phải NÓI RA lý do thay vì để khách tưởng đang chạy Claude."""
    conn.pref_row = _row(engine="anthropic", model_analysis="claude-opus-5",
                         model_chat=None, model_documents=None,
                         allow_chat_external=False, monthly_budget_cents=None,
                         updated_at=datetime.datetime(2026, 9, 20))
    conn.consent = False
    conn.provider_rows = [
        _row(provider_key="anthropic", display_name="Anthropic Claude",
             base_url="https://api.anthropic.com", api_key_enc="x", label="chinh",
             base_url_override=None, created_at=None, rotated_at=None),
    ]

    body = app_client.get("/ai-preferences", headers=HEADERS_READ).json()

    assert body["preference"]["engine"] == "anthropic"
    assert body["preference"]["effective_local"] is True
    assert "chưa bật" in body["preference"]["effective_local_reason"].lower()


def test_get_reports_effective_local_when_key_missing(app_client, conn):
    conn.pref_row = _row(engine="openai", model_analysis=None, model_chat=None,
                         model_documents=None, allow_chat_external=False,
                         monthly_budget_cents=None, updated_at=None)
    conn.consent = True   # consent có, khoá thì không

    body = app_client.get("/ai-preferences", headers=HEADERS_READ).json()

    assert body["preference"]["effective_local"] is True
    assert "khoá api" in body["preference"]["effective_local_reason"].lower()


def test_get_returns_last4_never_the_key(app_client, conn):
    from ai_orchestrator.shared.crypto import WrappedKey, encrypt_field

    # Giá trị giả, entropy thấp, không giống khoá thật — luật
    # generic-api-key của gitleaks quét cả file test.
    plaintext = "khoa-gia-lap-1234"
    key = WrappedKey(key_bytes=base64.b64decode(_TEST_KEY_B64), version=1)
    conn.provider_rows = [
        _row(provider_key="anthropic", display_name="Anthropic Claude",
             base_url="https://api.anthropic.com",
             api_key_enc=encrypt_field(plaintext, key), label="chinh",
             base_url_override="https://gw.example.com",
             created_at=datetime.datetime(2026, 9, 1), rotated_at=None),
    ]

    resp = app_client.get("/ai-preferences", headers=HEADERS_READ)

    assert plaintext not in resp.text
    k = resp.json()["keys"][0]
    assert k["has_key"] is True
    assert k["last4"] == "1234"
    assert k["base_url_override"] == "https://gw.example.com"


def test_get_survives_undecryptable_key(app_client, conn):
    """Khoá field đã rotate, ciphertext cũ không giải mã được ⇒ màn hình
    vẫn mở, chỉ mất last4."""
    conn.provider_rows = [
        _row(provider_key="anthropic", display_name="Anthropic Claude",
             base_url="https://api.anthropic.com", api_key_enc="rác-không-giải-được",
             label=None, base_url_override=None, created_at=None, rotated_at=None),
    ]

    resp = app_client.get("/ai-preferences", headers=HEADERS_READ)

    assert resp.status_code == 200
    assert resp.json()["keys"][0]["last4"] is None


def test_get_without_enterprise_header_is_422(app_client):
    assert app_client.get("/ai-preferences").status_code == 422


# ─── PUT ─────────────────────────────────────────────────────────────


def _pref_upsert_row(**over):
    base = dict(engine="anthropic", model_analysis="claude-opus-5",
                model_chat=None, model_documents=None,
                allow_chat_external=False, monthly_budget_cents=None,
                updated_at=datetime.datetime(2026, 9, 20))
    base.update(over)
    return _row(**base)


def test_put_requires_manager(app_client, conn):
    resp = app_client.put("/ai-preferences", headers=HEADERS_VIEWER,
                          json={"engine": "local"})
    assert resp.status_code == 403


def test_put_saves_and_audits(app_client, conn, audit_mock):
    conn.consent = True
    conn.upsert_pref_row = _pref_upsert_row()
    conn.provider_rows = [
        _row(provider_key="anthropic", display_name="Anthropic Claude",
             base_url="https://api.anthropic.com", api_key_enc="x", label=None,
             base_url_override=None, created_at=None, rotated_at=None),
    ]

    resp = app_client.put("/ai-preferences", headers=HEADERS_MANAGER, json={
        "engine": "anthropic",
        "model_analysis": "claude-opus-5",
        "allow_chat_external": False,
    })

    assert resp.status_code == 200, resp.text
    body = resp.json()
    assert body["engine"] == "anthropic"
    assert body["effective_local"] is False   # consent + khoá đủ cả
    audit_mock.assert_awaited_once()
    assert audit_mock.await_args.kwargs["decision_type"] == "ai_preference_update"


def test_put_rejects_unknown_engine(app_client):
    resp = app_client.put("/ai-preferences", headers=HEADERS_MANAGER,
                          json={"engine": "gemini"})
    assert resp.status_code == 422


def test_put_rejects_model_from_other_provider(app_client, conn):
    """K-20 — model của OpenAI không gán được cho engine Anthropic."""
    conn.model_lookup = _row(provider="openai", status="active")
    resp = app_client.put("/ai-preferences", headers=HEADERS_MANAGER, json={
        "engine": "anthropic", "model_analysis": "gpt-5",
    })
    assert resp.status_code == 422
    assert "không khớp" in resp.text


def test_put_rejects_unknown_model(app_client, conn):
    conn.model_lookup = None
    resp = app_client.put("/ai-preferences", headers=HEADERS_MANAGER, json={
        "engine": "anthropic", "model_analysis": "claude-khong-ton-tai",
    })
    assert resp.status_code == 422
    assert "registry" in resp.text


def test_put_rejects_deprecated_model(app_client, conn):
    conn.model_lookup = _row(provider="anthropic", status="deprecated")
    resp = app_client.put("/ai-preferences", headers=HEADERS_MANAGER, json={
        "engine": "anthropic", "model_analysis": "claude-cu",
    })
    assert resp.status_code == 422


def test_put_rejects_vendor_model_on_local_engine(app_client, conn):
    """Lưu được cấu hình không bao giờ chạy = cấu hình ma. Chặn thẳng."""
    resp = app_client.put("/ai-preferences", headers=HEADERS_MANAGER, json={
        "engine": "local", "model_analysis": "claude-opus-5",
    })
    assert resp.status_code == 422


def test_put_rejects_negative_budget(app_client):
    resp = app_client.put("/ai-preferences", headers=HEADERS_MANAGER, json={
        "engine": "local", "monthly_budget_cents": -1,
    })
    assert resp.status_code == 422


# ─── keys ────────────────────────────────────────────────────────────


def test_post_key_requires_manager(app_client):
    resp = app_client.post("/ai-preferences/keys/anthropic",
                           headers=HEADERS_VIEWER, json={"api_key": "khoa-1234"})
    assert resp.status_code == 403


def test_post_key_stores_encrypted_and_returns_last4(app_client, conn, audit_mock):
    resp = app_client.post("/ai-preferences/keys/anthropic",
                           headers=HEADERS_MANAGER,
                           json={"api_key": "khoa-gia-lap-wxyz", "label": "chính"})

    assert resp.status_code == 201, resp.text
    body = resp.json()
    assert body["has_key"] is True
    assert body["last4"] == "wxyz"
    assert "khoa-gia-lap-wxyz" not in resp.text
    audit_mock.assert_awaited_once()
    assert audit_mock.await_args.kwargs["decision_type"] == "ai_api_key_stored"


def test_post_key_normalises_base_url_override(app_client, conn):
    resp = app_client.post("/ai-preferences/keys/anthropic",
                           headers=HEADERS_MANAGER,
                           json={"api_key": "khoa-gia-lap-wxyz",
                                 "base_url_override": "https://gw.example.com/"})

    assert resp.status_code == 201
    assert resp.json()["base_url_override"] == "https://gw.example.com"


def test_post_key_rejects_bare_host_base_url(app_client):
    resp = app_client.post("/ai-preferences/keys/anthropic",
                           headers=HEADERS_MANAGER,
                           json={"api_key": "khoa-gia-lap-wxyz",
                                 "base_url_override": "gw.example.com"})
    assert resp.status_code == 422


def test_post_key_unknown_provider_404(app_client, conn):
    conn.provider_lookup = None
    resp = app_client.post("/ai-preferences/keys/khong-co",
                           headers=HEADERS_MANAGER, json={"api_key": "khoa-1234"})
    assert resp.status_code == 404


def test_post_key_refuses_provider_that_needs_no_key(app_client, conn):
    conn.provider_lookup = _row(
        provider_id="33333333-3333-3333-3333-333333333333",
        display_name="Qwen local", base_url="http://ollama:11434",
        requires_api_key=False)
    resp = app_client.post("/ai-preferences/keys/qwen_local",
                           headers=HEADERS_MANAGER, json={"api_key": "khoa-1234"})
    assert resp.status_code == 400


def test_delete_key_requires_manager_and_audits(app_client, conn, audit_mock):
    assert app_client.delete("/ai-preferences/keys/anthropic",
                             headers=HEADERS_VIEWER).status_code == 403

    resp = app_client.delete("/ai-preferences/keys/anthropic", headers=HEADERS_MANAGER)
    assert resp.status_code == 204
    assert any("DELETE FROM tenant_llm_api_keys" in s for s in conn.executed)
    assert audit_mock.await_args.kwargs["decision_type"] == "ai_api_key_deleted"


# ─── probe ───────────────────────────────────────────────────────────


def test_probe_reports_the_model_that_actually_ran(app_client, conn):
    """Không đoán từ cấu hình — đọc model_used của chính lần gọi đó."""
    conn.consent = True
    fake = MagicMock()
    fake.raise_for_status = MagicMock()
    fake.json = MagicMock(return_value={
        "completion": "OK",
        "model_used": "qwen2.5:7b",     # cấu hình nói Claude, thực tế Qwen
        "method": "internal",
        "disclosure": {"generated_by_ai": True, "model": "qwen2.5:7b"},
    })
    client_mock = MagicMock()
    client_mock.__aenter__ = AsyncMock(return_value=client_mock)
    client_mock.__aexit__ = AsyncMock(return_value=False)
    client_mock.post = AsyncMock(return_value=fake)

    with patch("ai_orchestrator.routers.ai_preferences.httpx.AsyncClient",
               return_value=client_mock):
        resp = app_client.post("/ai-preferences/test", headers=HEADERS_READ)

    assert resp.status_code == 200, resp.text
    body = resp.json()
    assert body["model_used"] == "qwen2.5:7b"
    assert body["method"] == "internal"
    assert body["disclosure"]["generated_by_ai"] is True
    assert body["latency_ms"] >= 0


def test_probe_maps_gateway_failure_to_502(app_client, conn):
    import httpx as _httpx

    client_mock = MagicMock()
    client_mock.__aenter__ = AsyncMock(return_value=client_mock)
    client_mock.__aexit__ = AsyncMock(return_value=False)
    client_mock.post = AsyncMock(side_effect=_httpx.ConnectError("refused"))

    with patch("ai_orchestrator.routers.ai_preferences.httpx.AsyncClient",
               return_value=client_mock):
        resp = app_client.post("/ai-preferences/test", headers=HEADERS_READ)

    assert resp.status_code == 502
