"""
L1 + L2 + L3 — BYOK, provider registry, sở thích động cơ theo tenant.

Bốn nhóm, bám tiêu chuẩn nghiệm thu mục 7 của spec
`docs/superpowers/specs/2026-09-03-analyst-workbench-multi-llm-design.md`:

  tenant_keys  — khoá tenant trước khoá nền tảng; production cấm khoá
                 nền tảng (K-18); hỏng gì cũng không 500; khoá không
                 bao giờ lọt ra ngoài.
  preferences  — không có row ⇒ local; DB hỏng ⇒ local (không bao giờ
                 vô tình đẩy dữ liệu ra vendor).
  routing      — engine của tenant quyết provider; K-4 vẫn trùm lên
                 tất cả; Rule 4 (chat) chỉ mở khi bật tường minh.
  providers    — dispatch theo registry chứ không theo tiền tố tên
                 model; khoá + endpoint của tenant thật sự được dùng;
                 circuit breaker mở thì về Qwen.

Ciphertext trong test được dựng bằng AES-GCM thô ngay tại đây thay vì
gọi hàm encrypt của service khác — như vậy test kiểm luôn **hợp đồng
định dạng wire** giữa ai-orchestrator (bên ghi) và llm-gateway (bên
đọc). Đổi định dạng một bên là test này đỏ.
"""
import base64
import os
from unittest.mock import AsyncMock, MagicMock, patch
from uuid import uuid4

import pytest
from cryptography.hazmat.primitives.ciphers.aead import AESGCM

from llm_gateway import crypto, preferences, providers, routing, tenant_keys


TENANT = str(uuid4())
_KEY = os.urandom(32)
_KEY_B64 = base64.b64encode(_KEY).decode()


def _encrypt(plaintext: str) -> str:
    """base64( version(1B) || IV(12B) || GCM ct+tag ) — hợp đồng dùng
    chung với services/ai-orchestrator/shared/crypto.py."""
    iv = os.urandom(12)
    ct = AESGCM(_KEY).encrypt(iv, plaintext.encode(), None)
    return base64.b64encode(bytes([1]) + iv + ct).decode()


class _Conn:
    """Connection giả: trả lần lượt các kết quả đã nạp sẵn."""

    def __init__(self, rows, vals=None):
        self._rows = list(rows)
        self._vals = list(vals or [])
        self.executed = []

    async def execute(self, sql, *args):
        self.executed.append((sql, args))

    async def fetchrow(self, sql, *args):
        return self._rows.pop(0) if self._rows else None

    async def fetchval(self, sql, *args):
        return self._vals.pop(0) if self._vals else None

    def transaction(self):
        return _AsyncCM(self)


class _AsyncCM:
    def __init__(self, value):
        self._value = value

    async def __aenter__(self):
        return self._value

    async def __aexit__(self, *exc):
        return False


def _pool(rows=(), vals=()):
    """asyncpg.Pool giả — chỉ đủ cho `async with pool.acquire() as conn`."""
    conn = _Conn(rows, vals)
    pool = MagicMock()
    pool.acquire = MagicMock(return_value=_AsyncCM(conn))
    pool.conn = conn
    return pool


def _key_row(*, ciphertext, base_url_override=None,
             provider_base_url="https://api.anthropic.com",
             key_ref=None, version=1):
    return {
        "api_key_enc": ciphertext,
        "base_url_override": base_url_override,
        "provider_base_url": provider_base_url,
        "key_ref": key_ref if key_ref is not None else f"inline:{_KEY_B64}",
        "version": version,
    }


# ═══════════════════════════════════════════════════════════════════
# tenant_keys — L1
# ═══════════════════════════════════════════════════════════════════

@pytest.mark.asyncio
async def test_tenant_key_is_decrypted_and_preferred_over_platform(monkeypatch):
    monkeypatch.setenv("ANTHROPIC_API_KEY", "platform-key-should-lose")
    pool = _pool(rows=[_key_row(ciphertext=_encrypt("khoa-tenant-gia-lap"))])

    resolved = await tenant_keys.resolve_api_key(pool, TENANT, "anthropic")

    assert resolved is not None
    assert resolved.api_key == "khoa-tenant-gia-lap"
    assert resolved.source == "tenant"
    assert resolved.base_url == "https://api.anthropic.com"


@pytest.mark.asyncio
async def test_base_url_override_wins_over_provider_catalog():
    """Mục 3.1 nghiên cứu Gauzy — tenant trỏ được sang endpoint riêng
    (Azure OpenAI / OpenRouter / vLLM) mà không cần adapter mới."""
    pool = _pool(rows=[_key_row(
        ciphertext=_encrypt("khoa-x"),
        base_url_override="https://my-gw.example.com/openai",
    )])

    resolved = await tenant_keys.resolve_api_key(pool, TENANT, "openai")

    assert resolved.base_url == "https://my-gw.example.com/openai"


@pytest.mark.asyncio
async def test_no_tenant_key_falls_back_to_platform_env_in_dev(monkeypatch):
    monkeypatch.setenv("KAORI_PROFILE", "dev")
    monkeypatch.setenv("ANTHROPIC_API_KEY", "platform-key")
    # Không có row khoá tenant → truy vấn thứ hai trả base_url catalog.
    pool = _pool(rows=[None], vals=["https://api.anthropic.com"])

    resolved = await tenant_keys.resolve_api_key(pool, TENANT, "anthropic")

    assert resolved.api_key == "platform-key"
    assert resolved.source == "platform"


@pytest.mark.asyncio
async def test_production_profile_refuses_platform_key(monkeypatch):
    """K-18 — production không bao giờ chạy bằng khoá dùng chung của
    Kaori. Không có khoá tenant ⇒ None ⇒ caller hạ về Qwen."""
    monkeypatch.setenv("KAORI_PROFILE", "production")
    monkeypatch.setenv("ANTHROPIC_API_KEY", "platform-key")
    pool = _pool(rows=[None], vals=["https://api.anthropic.com"])

    assert await tenant_keys.resolve_api_key(pool, TENANT, "anthropic") is None


@pytest.mark.asyncio
async def test_undecryptable_key_returns_none_not_exception(monkeypatch, caplog):
    """Ciphertext hỏng (đổi khoá field, dữ liệu sửa tay) không được
    phép làm hỏng cả request — và tuyệt đối không log giá trị khoá."""
    monkeypatch.delenv("ANTHROPIC_API_KEY", raising=False)
    monkeypatch.setenv("KAORI_PROFILE", "dev")
    other_key = base64.b64encode(os.urandom(32)).decode()
    pool = _pool(rows=[_key_row(ciphertext=_encrypt("khoa-bi-mat-2"),
                                key_ref=f"inline:{other_key}")])

    assert await tenant_keys.resolve_api_key(pool, TENANT, "anthropic") is None
    assert "khoa-bi-mat-2" not in caplog.text


@pytest.mark.asyncio
async def test_row_without_field_key_is_reported_not_swallowed(monkeypatch, caplog):
    monkeypatch.delenv("ANTHROPIC_API_KEY", raising=False)
    pool = _pool(rows=[_key_row(ciphertext="whatever", key_ref=None)])

    assert await tenant_keys.resolve_api_key(pool, TENANT, "anthropic") is None


@pytest.mark.asyncio
async def test_second_call_is_served_from_cache():
    pool = _pool(rows=[_key_row(ciphertext=_encrypt("khoa-cached"))])

    first = await tenant_keys.resolve_api_key(pool, TENANT, "anthropic")
    second = await tenant_keys.resolve_api_key(pool, TENANT, "anthropic")

    assert first.api_key == second.api_key == "khoa-cached"
    pool.acquire.assert_called_once()   # lần hai không chạm DB


@pytest.mark.asyncio
async def test_invalidate_forces_reread():
    pool = _pool(rows=[_key_row(ciphertext=_encrypt("khoa-1")),
                       _key_row(ciphertext=_encrypt("khoa-2"))])

    assert (await tenant_keys.resolve_api_key(pool, TENANT, "anthropic")).api_key == "khoa-1"
    tenant_keys.invalidate(TENANT)
    assert (await tenant_keys.resolve_api_key(pool, TENANT, "anthropic")).api_key == "khoa-2"


@pytest.mark.asyncio
async def test_db_failure_returns_none_and_is_not_cached(monkeypatch):
    monkeypatch.delenv("ANTHROPIC_API_KEY", raising=False)
    pool = MagicMock()
    pool.acquire = MagicMock(side_effect=RuntimeError("db down"))

    assert await tenant_keys.resolve_api_key(pool, TENANT, "anthropic") is None
    # Không cache lỗi hạ tầng — lần sau vẫn thử lại.
    assert await tenant_keys.resolve_api_key(pool, TENANT, "anthropic") is None
    assert pool.acquire.call_count == 2


# ═══════════════════════════════════════════════════════════════════
# preferences — L3
# ═══════════════════════════════════════════════════════════════════

@pytest.mark.parametrize("task,expected", [
    ("chat.ask", preferences.TASK_CLASS_CHAT),
    ("chat.tool_round", preferences.TASK_CLASS_CHAT),
    ("document_analysis", preferences.TASK_CLASS_DOCUMENTS),
    ("dossier_extract", preferences.TASK_CLASS_DOCUMENTS),
    ("analysis_summary", preferences.TASK_CLASS_ANALYSIS),
    ("schema_mapping", preferences.TASK_CLASS_ANALYSIS),
    ("", preferences.TASK_CLASS_ANALYSIS),
])
def test_task_class_mapping(task, expected):
    assert preferences.task_class(task) == expected


@pytest.mark.asyncio
async def test_no_preference_row_means_local():
    """Mọi tenant đang chạy hôm nay đều không có row — hành vi phải
    giống hệt trước mig 148 (ADR-0015: Qwen mặc định)."""
    pool = _pool(rows=[None])

    pref = await preferences.load_preference(pool, TENANT)

    assert pref is preferences.DEFAULT_PREFERENCE
    assert pref.is_local


@pytest.mark.asyncio
async def test_preference_row_is_parsed():
    pool = _pool(rows=[{
        "engine": "anthropic",
        "model_analysis": "claude-opus-5",
        "model_chat": None,
        "model_documents": "claude-sonnet-5",
        "allow_chat_external": True,
        "monthly_budget_cents": 5000,
    }])

    pref = await preferences.load_preference(pool, TENANT)

    assert pref.engine == "anthropic"
    assert not pref.is_local
    assert pref.model_for(preferences.TASK_CLASS_ANALYSIS) == "claude-opus-5"
    assert pref.model_for(preferences.TASK_CLASS_DOCUMENTS) == "claude-sonnet-5"
    assert pref.model_for(preferences.TASK_CLASS_CHAT) is None
    assert pref.allow_chat_external is True


@pytest.mark.asyncio
async def test_db_failure_defaults_to_local_never_external():
    """Hướng fail an toàn duy nhất: DB hỏng ⇒ local. Fail sang external
    nghĩa là im lặng gửi dữ liệu khách ra vendor."""
    pool = MagicMock()
    pool.acquire = MagicMock(side_effect=RuntimeError("db down"))

    pref = await preferences.load_preference(pool, TENANT)

    assert pref.is_local


# ═══════════════════════════════════════════════════════════════════
# routing — L3 wiring
# ═══════════════════════════════════════════════════════════════════

def _routing_pool(*, fetchrow_results=(), fetchval_results=()):
    pool = AsyncMock()
    pool.fetchrow = AsyncMock(side_effect=list(fetchrow_results))
    pool.fetchval = AsyncMock(side_effect=list(fetchval_results))
    return pool


@pytest.mark.asyncio
async def test_preference_engine_selects_tenant_model():
    pref = preferences.AiPreference(engine="anthropic", model_analysis="claude-opus-5")
    pool = _routing_pool(fetchval_results=["anthropic"])

    model, method = await routing.resolve_model(
        pool, task="analysis_summary", consent_external=True,
        model_hint=None, preference=pref,
    )

    assert (model, method) == ("claude-opus-5", "external")


@pytest.mark.asyncio
async def test_preference_ignored_without_consent_k4():
    """K-4 — tenant chọn Claude, đã nhập khoá, nhưng chưa bật consent
    ⇒ vẫn Qwen. Consent là cổng cuối cùng, không phải gợi ý."""
    pref = preferences.AiPreference(engine="anthropic", model_analysis="claude-opus-5")
    pool = _routing_pool(fetchrow_results=[None])

    model, method = await routing.resolve_model(
        pool, task="analysis_summary", consent_external=False,
        model_hint=None, preference=pref,
    )

    assert method == "internal"
    assert model == "qwen2.5:14b"


@pytest.mark.asyncio
async def test_chat_stays_local_unless_allow_chat_external():
    """ADR-0015 Rule 4 giữ nguyên trừ khi tenant mở tường minh."""
    pref = preferences.AiPreference(engine="anthropic", model_chat="claude-opus-5",
                                    allow_chat_external=False)
    pool = _routing_pool(fetchrow_results=[None])   # bảng routing không có rule

    model, method = await routing.resolve_model(
        pool, task="chat.ask", consent_external=True,
        model_hint=None, preference=pref,
    )

    assert method == "internal"


@pytest.mark.asyncio
async def test_chat_goes_external_when_allowed():
    pref = preferences.AiPreference(engine="anthropic", model_chat="claude-opus-5",
                                    allow_chat_external=True)
    pool = _routing_pool(fetchval_results=["anthropic"])

    model, method = await routing.resolve_model(
        pool, task="chat.ask", consent_external=True,
        model_hint=None, preference=pref,
    )

    assert (model, method) == ("claude-opus-5", "external")


@pytest.mark.asyncio
async def test_engine_without_model_uses_cheapest_active_of_provider():
    """Khách bấm 'Claude' là chọn nhà cung cấp, không phải chọn mức
    chi — mặc định phải là model rẻ nhất, không phải đắt nhất."""
    pref = preferences.AiPreference(engine="anthropic")
    pool = _routing_pool(fetchrow_results=[
        None,                              # routing.fallback_model_id không khớp provider
        {"model_id": "claude-haiku-4-5"},  # rẻ nhất đang active
    ])

    model, method = await routing.resolve_model(
        pool, task="analysis_summary", consent_external=True,
        model_hint=None, preference=pref,
    )

    assert (model, method) == ("claude-haiku-4-5", "external")


@pytest.mark.asyncio
async def test_preference_model_from_wrong_provider_falls_back_to_default():
    """Preference lệch registry (model bị deprecate) — không được gọi
    nhầm adapter, phải về model mặc định của đúng provider."""
    pref = preferences.AiPreference(engine="anthropic", model_analysis="gpt-5")
    pool = _routing_pool(
        fetchval_results=["openai"],                       # gpt-5 là của openai
        fetchrow_results=[{"model_id": "claude-sonnet-5"}],  # fallback đúng provider
    )

    model, method = await routing.resolve_model(
        pool, task="analysis_summary", consent_external=True,
        model_hint=None, preference=pref,
    )

    assert (model, method) == ("claude-sonnet-5", "external")


@pytest.mark.asyncio
async def test_no_preference_keeps_legacy_routing_path():
    """Không truyền preference ⇒ y hệt hành vi trước mig 148."""
    pool = _routing_pool(fetchrow_results=[
        {"default_model_id": "qwen2.5:14b", "provider": "ollama"},
    ])

    model, method = await routing.resolve_model(
        pool, task="analysis_summary", consent_external=True, model_hint=None,
    )

    assert (model, method) == ("qwen2.5:14b", "internal")


# ═══════════════════════════════════════════════════════════════════
# providers — L2 registry + breaker
# ═══════════════════════════════════════════════════════════════════

@pytest.mark.asyncio
async def test_dispatch_follows_registry_not_model_name_prefix(monkeypatch):
    """Model tên chẳng giống 'claude' gì cả nhưng provider='anthropic'
    ⇒ vẫn phải đi adapter Anthropic. Đây chính là lỗi L2 đi sửa."""
    monkeypatch.setattr(providers, "EXTERNAL_AI_ENABLED", True)
    called = {}

    async def _fake_anthropic(model, prompt, max_tokens, api_key, base_url):
        called.update(model=model, api_key=api_key, base_url=base_url)
        return "từ anthropic"

    monkeypatch.setitem(providers.PROVIDER_ADAPTERS["anthropic"], "complete", _fake_anthropic)

    completion, model_used = await providers.invoke(
        model_id="ten-model-la-hoac",
        method="external",
        prompt="xin chào",
        max_tokens=100,
        provider="anthropic",
        api_key="khoa-tenant",
        base_url="https://vendor.example.com",
    )

    assert completion == "từ anthropic"
    assert model_used == "ten-model-la-hoac"
    assert called["api_key"] == "khoa-tenant"
    assert called["base_url"] == "https://vendor.example.com"


@pytest.mark.asyncio
async def test_no_key_downgrades_to_ollama_without_raising(monkeypatch):
    monkeypatch.setattr(providers, "EXTERNAL_AI_ENABLED", True)
    monkeypatch.setattr(providers, "ANTHROPIC_API_KEY", "")
    ollama = AsyncMock(return_value="câu trả lời local")
    monkeypatch.setattr(providers, "_call_ollama", ollama)
    monkeypatch.setenv("OLLAMA_MODEL", "qwen2.5:7b")

    completion, model_used = await providers.invoke(
        model_id="claude-opus-5", method="external", prompt="p", max_tokens=10,
        provider="anthropic", api_key=None,
    )

    assert completion == "câu trả lời local"
    assert model_used == "qwen2.5:7b"


@pytest.mark.asyncio
async def test_circuit_breaker_opens_after_repeated_failures(monkeypatch):
    """ADR-0015 Rule 5 — vendor hỏng liên tục thì thôi gõ cửa, về Qwen."""
    monkeypatch.setattr(providers, "EXTERNAL_AI_ENABLED", True)
    monkeypatch.setattr(providers, "_CB_FAILS", 2)
    ollama = AsyncMock(return_value="local")
    monkeypatch.setattr(providers, "_call_ollama", ollama)

    async def _always_fail(*a, **k):
        raise RuntimeError("vendor 503")

    monkeypatch.setitem(providers.PROVIDER_ADAPTERS["openai"], "complete", _always_fail)
    kwargs = dict(model_id="gpt-5", method="external", prompt="p", max_tokens=10,
                  provider="openai", api_key="khoa-x")

    for _ in range(2):
        with pytest.raises(RuntimeError):
            await providers.invoke(**kwargs)

    # Mạch mở — lần thứ ba không gọi vendor nữa, trả lời bằng Qwen.
    completion, _ = await providers.invoke(**kwargs)
    assert completion == "local"
    ollama.assert_awaited_once()

    providers.reset_breakers()


@pytest.mark.asyncio
async def test_successful_call_closes_the_breaker(monkeypatch):
    monkeypatch.setattr(providers, "EXTERNAL_AI_ENABLED", True)
    monkeypatch.setattr(providers, "_CB_FAILS", 2)
    providers.record_provider_failure("openai")
    assert not providers.breaker_open("openai")   # mới 1 lỗi

    async def _ok(*a, **k):
        return "ok"

    monkeypatch.setitem(providers.PROVIDER_ADAPTERS["openai"], "complete", _ok)
    await providers.invoke(model_id="gpt-5", method="external", prompt="p",
                           max_tokens=10, provider="openai", api_key="khoa-x")

    providers.record_provider_failure("openai")
    assert not providers.breaker_open("openai")   # bộ đếm đã được reset
    providers.reset_breakers()


def test_crypto_rejects_tampered_ciphertext():
    key = crypto.WrappedKey(key_bytes=_KEY, version=1)
    blob = bytearray(base64.b64decode(_encrypt("khoa-secret")))
    blob[-1] ^= 0xFF
    with pytest.raises(crypto.CryptoError):
        crypto.decrypt_field(base64.b64encode(bytes(blob)).decode(), key)


def test_crypto_roundtrip_matches_shared_wire_format():
    key = crypto.WrappedKey(key_bytes=_KEY, version=1)
    assert crypto.decrypt_field(_encrypt("khoa-roundtrip"), key) == "khoa-roundtrip"
    assert crypto.decrypt_field("", key) == ""
