"""
L1 — BYOK: gateway gọi vendor bằng khoá của chính tenant.

Trước module này, `providers.py` chỉ đọc `ANTHROPIC_API_KEY` /
`OPENAI_API_KEY` từ ENV toàn cục. Bảng `tenant_llm_api_keys` (mig 075)
vẫn được ghi qua `/llm-ops/api-keys/...` nhưng **không ai đọc** — khách
nhập khoá xong vẫn chạy bằng khoá của Kaori, hoặc không chạy gì cả.

Thứ tự phân giải (spec L1):

  1. Khoá của tenant  — `tenant_llm_api_keys`, giải mã bằng khoá field
     của chính tenant (`tenant_field_keys` → Vault / inline / env).
  2. Khoá nền tảng    — ENV, CHỈ khi `KAORI_PLATFORM_KEYS_ALLOWED` bật.
                        Mặc định bật ở dev, **tắt cứng ở production**
                        (K-18: production không xài khoá chung).
  3. Không có khoá    — trả None. Caller hạ về Qwen local và log
                        `external_no_key`. KHÔNG 500: thiếu khoá là
                        cấu hình chưa xong, không phải sự cố.

Cache trong tiến trình có TTL để không phải giải mã + đọc Vault mỗi
request. Khoá đã giải mã nằm trong RAM của gateway trong vòng TTL —
đó là điều kiện cần để gọi vendor, nhưng nó KHÔNG BAO GIỜ được log,
không vào response, không vào audit (chỉ ghi `key_source`).
"""
from __future__ import annotations

import os
import time
from dataclasses import dataclass
from typing import Optional
from uuid import UUID

import asyncpg
import structlog

from . import crypto

log = structlog.get_logger()


# Khoá đổi hiếm → cache 5 phút. "Không có khoá" cache ngắn hơn nhiều để
# khách vừa dán khoá trên /settings/ai là dùng được gần như ngay.
_TTL_S = float(os.getenv("KAORI_TENANT_KEY_TTL_S", "300"))
_MISS_TTL_S = float(os.getenv("KAORI_TENANT_KEY_MISS_TTL_S", "30"))


def _platform_keys_allowed() -> bool:
    """K-18 — production profile không bao giờ dùng khoá ENV dùng chung.

    Đọc env mỗi lần thay vì hằng module: test đổi profile được, và ops
    bật/tắt không cần redeploy.
    """
    if os.getenv("KAORI_PROFILE", "dev") in ("production", "prod"):
        return False
    return os.getenv("KAORI_PLATFORM_KEYS_ALLOWED", "true").lower() == "true"


# provider_key → tên biến môi trường chứa khoá nền tảng.
_PLATFORM_KEY_ENV = {
    "anthropic": "ANTHROPIC_API_KEY",
    "openai": "OPENAI_API_KEY",
}


@dataclass(frozen=True)
class ResolvedKey:
    """Khoá + endpoint để gọi một provider cho một tenant cụ thể."""
    api_key: str
    base_url: str
    # 'tenant' | 'platform' — đi vào log/audit; giá trị khoá thì không.
    source: str


# (enterprise_id, provider_key) → (hết hạn lúc, ResolvedKey | None)
_cache: dict[tuple[str, str], tuple[float, Optional[ResolvedKey]]] = {}


def invalidate(enterprise_id: str | UUID | None = None) -> None:
    """Xoá cache — gọi khi tenant đổi/xoá khoá. `None` = xoá sạch (test)."""
    if enterprise_id is None:
        _cache.clear()
        return
    ent = str(enterprise_id)
    for k in [k for k in _cache if k[0] == ent]:
        _cache.pop(k, None)


def _cache_get(ent: str, provider_key: str) -> tuple[bool, Optional[ResolvedKey]]:
    """(có trong cache?, giá trị). Phân biệt 'cache miss' với
    'đã cache và biết chắc là không có khoá'."""
    hit = _cache.get((ent, provider_key))
    if hit is None:
        return False, None
    expires_at, value = hit
    if time.monotonic() >= expires_at:
        _cache.pop((ent, provider_key), None)
        return False, None
    return True, value


def _cache_put(ent: str, provider_key: str, value: Optional[ResolvedKey]) -> None:
    ttl = _TTL_S if value is not None else _MISS_TTL_S
    _cache[(ent, provider_key)] = (time.monotonic() + ttl, value)


def _normalise_base_url(url: Optional[str]) -> Optional[str]:
    if not url:
        return None
    return url.rstrip("/")


async def _fetch_from_db(
    pool: asyncpg.Pool,
    ent_uuid: UUID,
    provider_key: str,
) -> tuple[Optional[str], Optional[str], Optional[str], Optional[int]]:
    """Đọc DB một lượt: (ciphertext, base_url_override, field_key_ref, version).

    `tenant_llm_api_keys` + `tenant_field_keys` đều RLS (mig 148) — đặt
    GUC trong transaction theo đúng pattern external_budget/tenant_quotas.
    Vẫn filter `enterprise_id = $1` tường minh (K-1: RLS là lưới thứ hai,
    không thay filter).
    """
    async with pool.acquire() as conn:
        async with conn.transaction():
            await conn.execute(
                "SELECT set_config('app.enterprise_id', $1, true)",
                str(ent_uuid),
            )
            row = await conn.fetchrow(
                """SELECT k.api_key_enc,
                          k.base_url_override,
                          p.base_url    AS provider_base_url,
                          f.key_ref,
                          f.version
                     FROM tenant_llm_api_keys k
                     JOIN llm_providers p ON p.provider_id = k.provider_id
                     LEFT JOIN tenant_field_keys f
                            ON f.enterprise_id = k.enterprise_id
                    WHERE k.enterprise_id = $1
                      AND p.provider_key  = $2
                      AND k.enabled       = TRUE
                      AND p.is_active     = TRUE
                    LIMIT 1""",
                ent_uuid, provider_key,
            )
            if row is not None:
                return (
                    row["api_key_enc"],
                    _normalise_base_url(row["base_url_override"])
                    or _normalise_base_url(row["provider_base_url"]),
                    row["key_ref"],
                    row["version"],
                )
            # Không có khoá tenant — vẫn cần base_url của catalog cho
            # đường khoá nền tảng.
            fallback_url = await conn.fetchval(
                "SELECT base_url FROM llm_providers "
                "WHERE provider_key = $1 AND is_active = TRUE",
                provider_key,
            )
            return None, _normalise_base_url(fallback_url), None, None


def _platform_key(provider_key: str, base_url: Optional[str]) -> Optional[ResolvedKey]:
    if not _platform_keys_allowed():
        return None
    env_name = _PLATFORM_KEY_ENV.get(provider_key)
    if not env_name:
        return None
    raw = os.getenv(env_name, "")
    if not raw:
        return None
    if not base_url:
        return None
    return ResolvedKey(api_key=raw, base_url=base_url, source="platform")


async def resolve_api_key(
    pool: asyncpg.Pool,
    enterprise_id: str | UUID,
    provider_key: str,
) -> Optional[ResolvedKey]:
    """Khoá + endpoint cho (tenant, provider), hoặc None nếu không có.

    None KHÔNG phải lỗi — caller hạ về Qwen. Mọi sự cố hạ tầng (Vault
    chết, ciphertext hỏng) cũng trả None sau khi log: một khoá không
    giải mã được không được phép làm hỏng cả request, và im lặng chạy
    local an toàn hơn là 500.
    """
    if not enterprise_id or not provider_key:
        return None
    ent = str(enterprise_id)

    cached, value = _cache_get(ent, provider_key)
    if cached:
        return value

    try:
        ent_uuid = enterprise_id if isinstance(enterprise_id, UUID) else UUID(ent)
    except (ValueError, AttributeError):
        log.warning("tenant_keys.bad_enterprise_id", enterprise_id=ent)
        return None

    try:
        ciphertext, base_url, key_ref, key_version = await _fetch_from_db(
            pool, ent_uuid, provider_key
        )
    except Exception as exc:  # noqa: BLE001
        # Không cache lỗi hạ tầng: lần sau thử lại ngay.
        log.warning("tenant_keys.db_read_failed",
                    enterprise_id=ent, provider=provider_key,
                    error_type=type(exc).__name__, error=str(exc)[:200])
        return None

    resolved: Optional[ResolvedKey] = None

    if ciphertext:
        if key_ref is None:
            # Có khoá vendor nhưng tenant chưa có khoá field để giải mã —
            # dữ liệu không nhất quán, nói rõ thay vì nuốt.
            log.error("tenant_keys.no_field_key",
                      enterprise_id=ent, provider=provider_key,
                      note="tenant_llm_api_keys has a row but tenant_field_keys does not")
        else:
            try:
                field_key = crypto.resolve_tenant_key(
                    tenant_id=ent,
                    key_ref=key_ref,
                    version=int(key_version or 1),
                )
                plaintext = crypto.decrypt_field(ciphertext, field_key)
                if plaintext and base_url:
                    resolved = ResolvedKey(
                        api_key=plaintext, base_url=base_url, source="tenant"
                    )
            except Exception as exc:  # noqa: BLE001 — không bao giờ log khoá
                log.error("tenant_keys.decrypt_failed",
                          enterprise_id=ent, provider=provider_key,
                          error_type=type(exc).__name__)

    if resolved is None:
        resolved = _platform_key(provider_key, base_url)

    _cache_put(ent, provider_key, resolved)
    if resolved is not None:
        log.info("tenant_keys.resolved",
                 enterprise_id=ent, provider=provider_key, source=resolved.source)
    return resolved
