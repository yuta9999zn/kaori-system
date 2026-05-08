"""
Tests for shared.kaori_vault — KV v2 wrapper.

P1-S2 (K-18 prep) — exercises path builders + HTTP roundtrip with a
mocked httpx client (no live Vault container needed).
"""
from __future__ import annotations

from unittest.mock import AsyncMock, MagicMock, patch
from uuid import UUID

import httpx
import pytest

from ai_orchestrator.shared.kaori_vault import (
    KaoriVault,
    VaultError,
    get_default_client,
)


# ---------------------------------------------------------------------------
# Path builders
# ---------------------------------------------------------------------------


def test_platform_path_format():
    assert KaoriVault.platform_path("api_keys", "anthropic") == "platform/api_keys/anthropic"


def test_tenant_path_with_uuid():
    eid = UUID("11111111-1111-1111-1111-111111111111")
    assert KaoriVault.tenant_path(eid, "oauth_tokens", "google") == \
        "tenant/11111111-1111-1111-1111-111111111111/oauth_tokens/google"


def test_tenant_path_with_string_id():
    """Workspace_id-style identifiers (Phase 1 legacy) pass through verbatim."""
    assert KaoriVault.tenant_path("ws-abc-123", "connectors", "misa") == \
        "tenant/ws-abc-123/connectors/misa"


def test_service_path_format():
    assert KaoriVault.service_path("auth-service", "mfa_master_key") == \
        "service/auth-service/mfa_master_key"


# ---------------------------------------------------------------------------
# get() happy path + error mapping
# ---------------------------------------------------------------------------


def _mock_response(status: int, json_body: dict | None = None, text: str = ""):
    resp = MagicMock(spec=httpx.Response)
    resp.status_code = status
    resp.json = MagicMock(return_value=json_body or {})
    resp.text = text
    return resp


@pytest.mark.asyncio
async def test_get_returns_data_dict_from_kv_v2_envelope():
    """KV v2 wraps data: { "data": { "data": {...}, "metadata": {...} } }
    The wrapper unpacks the inner ``data`` so callers see plain dict."""
    body = {"data": {"data": {"api_key": "sk-anthropic-xxx"}, "metadata": {"version": 3}}}

    async def _get(url, headers):
        return _mock_response(200, body)

    client_cm = MagicMock()
    client_cm.__aenter__ = AsyncMock(return_value=MagicMock(get=_get))
    client_cm.__aexit__ = AsyncMock(return_value=False)

    with patch("httpx.AsyncClient", return_value=client_cm):
        v = KaoriVault(addr="http://vault:8200", token="dev-token")
        result = await v.get("platform/api_keys/anthropic")

    assert result == {"api_key": "sk-anthropic-xxx"}


@pytest.mark.asyncio
async def test_get_404_raises_path_not_found():
    async def _get(url, headers):
        return _mock_response(404)

    client_cm = MagicMock()
    client_cm.__aenter__ = AsyncMock(return_value=MagicMock(get=_get))
    client_cm.__aexit__ = AsyncMock(return_value=False)

    with patch("httpx.AsyncClient", return_value=client_cm):
        v = KaoriVault(token="dev-token")
        with pytest.raises(VaultError, match="path not found"):
            await v.get("platform/missing/key")


@pytest.mark.asyncio
async def test_get_403_raises_forbidden():
    async def _get(url, headers):
        return _mock_response(403, text="permission denied")

    client_cm = MagicMock()
    client_cm.__aenter__ = AsyncMock(return_value=MagicMock(get=_get))
    client_cm.__aexit__ = AsyncMock(return_value=False)

    with patch("httpx.AsyncClient", return_value=client_cm):
        v = KaoriVault(token="dev-token")
        with pytest.raises(VaultError, match="forbidden"):
            await v.get("tenant/forbidden/api_keys/x")


@pytest.mark.asyncio
async def test_get_network_error_wraps_in_vault_error():
    async def _get(url, headers):
        raise httpx.ConnectError("connection refused")

    client_cm = MagicMock()
    client_cm.__aenter__ = AsyncMock(return_value=MagicMock(get=_get))
    client_cm.__aexit__ = AsyncMock(return_value=False)

    with patch("httpx.AsyncClient", return_value=client_cm):
        v = KaoriVault(token="dev-token")
        with pytest.raises(VaultError, match="network error"):
            await v.get("platform/api_keys/x")


@pytest.mark.asyncio
async def test_get_unexpected_response_shape_raises():
    """If the body isn't the expected KV v2 envelope, fail loud rather
    than return None and let downstream null-deref."""
    bad_body = {"data": "not a dict"}

    async def _get(url, headers):
        return _mock_response(200, bad_body)

    client_cm = MagicMock()
    client_cm.__aenter__ = AsyncMock(return_value=MagicMock(get=_get))
    client_cm.__aexit__ = AsyncMock(return_value=False)

    with patch("httpx.AsyncClient", return_value=client_cm):
        v = KaoriVault(token="dev-token")
        with pytest.raises(VaultError, match="response shape unexpected"):
            await v.get("platform/api_keys/x")


# ---------------------------------------------------------------------------
# put() + delete()
# ---------------------------------------------------------------------------


@pytest.mark.asyncio
async def test_put_wraps_data_in_kv_v2_payload():
    captured = {}

    async def _post(url, headers, json):
        captured["url"] = url
        captured["json"] = json
        return _mock_response(200, {"data": {"version": 1}})

    client_cm = MagicMock()
    client_cm.__aenter__ = AsyncMock(return_value=MagicMock(post=_post))
    client_cm.__aexit__ = AsyncMock(return_value=False)

    with patch("httpx.AsyncClient", return_value=client_cm):
        v = KaoriVault(token="dev-token")
        await v.put("platform/smtp/credentials", {"host": "smtp", "user": "kaori"})

    # KV v2 requires { "data": { ... } } envelope
    assert captured["json"] == {"data": {"host": "smtp", "user": "kaori"}}
    assert captured["url"].endswith("/v1/secret/data/platform/smtp/credentials")


@pytest.mark.asyncio
async def test_delete_treats_404_as_success():
    """Deleting a missing path is idempotent — caller's intent ('it
    should be gone') is met whether or not the path existed."""
    async def _delete(url, headers):
        return _mock_response(404)

    client_cm = MagicMock()
    client_cm.__aenter__ = AsyncMock(return_value=MagicMock(delete=_delete))
    client_cm.__aexit__ = AsyncMock(return_value=False)

    with patch("httpx.AsyncClient", return_value=client_cm):
        v = KaoriVault(token="dev-token")
        await v.delete("platform/api_keys/old")  # must not raise


# ---------------------------------------------------------------------------
# Auth header + missing token
# ---------------------------------------------------------------------------


def test_missing_token_raises_on_auth_attempt():
    v = KaoriVault(token="")  # empty token
    with pytest.raises(VaultError, match="VAULT_TOKEN not configured"):
        v._auth_headers()


def test_token_passed_through_as_x_vault_token_header():
    v = KaoriVault(token="hvs.dev-root-token")
    assert v._auth_headers() == {"X-Vault-Token": "hvs.dev-root-token"}


# ---------------------------------------------------------------------------
# Lazy singleton
# ---------------------------------------------------------------------------


def test_get_default_client_returns_same_instance():
    """Process-global client is built once + reused. Tests that need
    isolation should NOT use the singleton."""
    import ai_orchestrator.shared.kaori_vault as mod
    mod._default_client = None  # reset for this test
    a = get_default_client()
    b = get_default_client()
    assert a is b
