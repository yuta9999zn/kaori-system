"""
Task → model routing.

Thứ tự phân giải (ADR-0015 + L3 của spec 2026-09-03):

  1. ``model_hint``      — caller chỉ định thẳng, dùng nguyên.
  2. Sở thích của tenant — ``tenant_ai_preferences.engine`` khác 'local'
                           VÀ tenant đã bật consent_external. Đây là
                           nhánh mới: trước đây consent chỉ là bật/tắt,
                           khách không chọn được Claude hay ChatGPT.
  3. ``llm_task_routing``— bảng định tuyến của Kaori (hành vi cũ).
  4. Mặc định            — Qwen local.

K-4 giữ nguyên ở mọi nhánh: không có consent_external ⇒ hạ về local,
kể cả khi tenant đã chọn engine external và đã nhập khoá.
"""
from __future__ import annotations

import os
import time
from typing import Optional

import asyncpg
import structlog

from .preferences import AiPreference, TASK_CLASS_CHAT, task_class

log = structlog.get_logger()


# Single source of truth for the local model name, shared with
# providers.py. Env-driven so a pilot box running the 7B model on
# limited RAM (qwen2.5:7b) doesn't 404 against an unpulled 14B default.
_DEFAULT_INTERNAL_MODEL = os.getenv("OLLAMA_MODEL", "qwen2.5:14b")

# provider của mỗi model gần như không đổi — cache trong tiến trình,
# cùng kiểu với _pricing_cache của external_budget.
_PROVIDER_TTL_S = float(os.getenv("KAORI_MODEL_PROVIDER_TTL_S", "300"))
_provider_cache: dict[str, tuple[float, Optional[str]]] = {}

_INTERNAL_PROVIDERS = (None, "ollama", "internal")


def invalidate_provider_cache() -> None:
    """Dùng trong test + sau khi registry model đổi."""
    _provider_cache.clear()


async def _fetchrow(pool: Optional[asyncpg.Pool], sql: str, *args):
    if pool is not None:
        return await pool.fetchrow(sql, *args)
    from .db import acquire_with_retry
    async with acquire_with_retry() as conn:
        return await conn.fetchrow(sql, *args)


async def _fetchval(pool: Optional[asyncpg.Pool], sql: str, *args):
    if pool is not None:
        return await pool.fetchval(sql, *args)
    from .db import acquire_with_retry
    async with acquire_with_retry() as conn:
        return await conn.fetchval(sql, *args)


async def provider_for_model(pool: Optional[asyncpg.Pool], model_id: str) -> Optional[str]:
    """``llm_models.provider`` của một model, hoặc None nếu chưa đăng ký.

    L2 — đây là nguồn sự thật để chọn adapter, thay cho việc đoán theo
    tiền tố tên model (``startswith("claude")``). Model lạ trả None;
    caller quyết định (thường là coi như internal).
    """
    if not model_id:
        return None
    hit = _provider_cache.get(model_id)
    if hit is not None and time.monotonic() < hit[0]:
        return hit[1]
    try:
        provider = await _fetchval(
            pool, "SELECT provider FROM llm_models WHERE model_id = $1", model_id
        )
    except Exception as exc:  # noqa: BLE001
        log.warning("llm_gateway.routing.provider_lookup_failed",
                    model=model_id, error=str(exc)[:200])
        return None
    _provider_cache[model_id] = (time.monotonic() + _PROVIDER_TTL_S, provider)
    return provider


def _method_for_provider(provider: Optional[str]) -> str:
    return "internal" if provider in _INTERNAL_PROVIDERS else "external"


async def _default_model_for_provider(
    pool: Optional[asyncpg.Pool],
    provider: str,
    task: str,
) -> Optional[str]:
    """Model dùng khi tenant chọn engine nhưng chưa chọn model cụ thể.

    Ưu tiên ``llm_task_routing.fallback_model_id`` nếu nó thuộc đúng
    provider — đó là lựa chọn Kaori đã cân nhắc cho task này. Không có
    thì lấy model **rẻ nhất** đang active của provider.

    Vì sao rẻ nhất chứ không phải mạnh nhất: khách bấm "Claude" trên
    /settings/ai là chọn nhà cung cấp, không phải chọn mức chi. Mặc
    định vào model đắt nhất là một cái bẫy hoá đơn. Ai cần mạnh hơn
    thì chọn model tường minh — màn L6 có sẵn ô đó.
    """
    row = await _fetchrow(
        pool,
        """SELECT m.model_id
             FROM llm_task_routing r
             JOIN llm_models m ON m.model_id = r.fallback_model_id
            WHERE r.task_type = $1 AND m.provider = $2 AND m.status = 'active'""",
        task, provider,
    )
    if row is not None:
        return row["model_id"]

    row = await _fetchrow(
        pool,
        """SELECT model_id FROM llm_models
            WHERE provider = $1 AND status = 'active'
            ORDER BY COALESCE(cost_per_1k_prompt, 0) ASC, model_id ASC
            LIMIT 1""",
        provider,
    )
    return row["model_id"] if row is not None else None


async def _from_preference(
    pool: Optional[asyncpg.Pool],
    *,
    task: str,
    preference: AiPreference,
) -> Optional[tuple[str, str]]:
    """(model, 'external') theo sở thích tenant, hoặc None để rơi xuống
    đường định tuyến cũ."""
    cls = task_class(task)

    # ADR-0015 Rule 4 — chat.* chỉ ra vendor khi tenant bật tường minh.
    if cls == TASK_CLASS_CHAT and not preference.allow_chat_external:
        log.info("llm_gateway.routing.chat_external_not_allowed", task=task)
        return None

    chosen = preference.model_for(cls)
    if chosen:
        provider = await provider_for_model(pool, chosen)
        if provider == preference.engine:
            return chosen, "external"
        # Preference lệch registry (model bị deprecate, hoặc dữ liệu cũ)
        # — nói ra rồi dùng mặc định của provider, đừng gọi nhầm adapter.
        log.warning("llm_gateway.routing.preference_model_provider_mismatch",
                    model=chosen, expected_provider=preference.engine,
                    actual_provider=provider)

    default_model = await _default_model_for_provider(pool, preference.engine, task)
    if default_model:
        return default_model, "external"

    log.warning("llm_gateway.routing.no_model_for_engine",
                engine=preference.engine, task=task)
    return None


async def resolve_model(
    pool: asyncpg.Pool,
    *,
    task: str,
    consent_external: bool,
    model_hint: Optional[str],
    preference: Optional[AiPreference] = None,
) -> tuple[str, str]:
    """Trả ``(model_id, method)``; method ∈ {"internal", "external"}.

    `preference` là tuỳ chọn để mọi caller cũ (và test) không phải đổi;
    không truyền ⇒ hành vi y như trước khi có mig 148.

    Model external luôn bị hạ về local khi ``consent_external`` False
    (K-4) — ở cả ba nhánh hint / preference / bảng routing.
    """
    if model_hint:
        provider = await provider_for_model(pool, model_hint)
        method = _method_for_provider(provider)
        if method == "external" and not consent_external:
            log.info("llm_gateway.routing.external_blocked", model=model_hint)
            return _DEFAULT_INTERNAL_MODEL, "internal"
        return model_hint, method

    if consent_external and preference is not None and not preference.is_local:
        picked = await _from_preference(pool, task=task, preference=preference)
        if picked is not None:
            log.info("llm_gateway.routing.by_tenant_preference",
                     task=task, engine=preference.engine, model=picked[0])
            return picked

    sql = """
        SELECT r.default_model_id, m.provider
        FROM llm_task_routing r
        LEFT JOIN llm_models m ON m.model_id = r.default_model_id
        WHERE r.task_type = $1
    """
    row = await _fetchrow(pool, sql, task)
    if row is None:
        log.info("llm_gateway.routing.no_rule_using_default", task=task)
        return _DEFAULT_INTERNAL_MODEL, "internal"

    model_id = row["default_model_id"]
    method = _method_for_provider(row["provider"])
    if method == "external" and not consent_external:
        # Downgrade to a safe local fallback.
        return _DEFAULT_INTERNAL_MODEL, "internal"
    return model_id, method


async def _provider_method(pool: asyncpg.Pool, model_id: str) -> str:
    """Giữ lại cho caller cũ — nay chỉ là lớp mỏng trên provider_for_model."""
    return _method_for_provider(await provider_for_model(pool, model_id))
