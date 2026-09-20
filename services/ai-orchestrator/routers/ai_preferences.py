"""
L4 — API sở thích động cơ AI theo tenant (spec 2026-09-03, PR 2/8).

Mặt API cho màn P2 `/settings/ai` (L6). Ghi vào hai bảng mà PR 1 (BYOK)
đã dạy gateway đọc:

  * ``tenant_ai_preferences``  (mig 148) — engine + model theo việc +
    mở chat ra vendor + ngân sách tháng.
  * ``tenant_llm_api_keys``    (mig 075 + ``base_url_override`` mig 149)
    — khoá vendor của khách, mã hoá bằng khoá field của chính tenant.

Endpoints (mounted at /ai-preferences)
--------------------------------------
    GET    /ai-preferences                    trạng thái đầy đủ cho màn hình
    PUT    /ai-preferences                    đổi engine/model/ngân sách   (MANAGER)
    POST   /ai-preferences/keys/{provider}    lưu khoá + endpoint riêng    (MANAGER)
    DELETE /ai-preferences/keys/{provider}    xoá khoá                     (MANAGER)
    POST   /ai-preferences/test               chạy thử một câu, xem đi đâu

K-rules
-------
K-1/K-12  tenant từ ``X-Enterprise-ID`` (JWT), không bao giờ từ body.
K-4       ``engine`` external chỉ có tác dụng khi
          ``tenant_settings.consent_external_ai`` bật. API **không** tự bật
          hộ — nó trả ``consent_external_ai`` để màn hình dẫn khách sang
          đúng chỗ. Đổi engine khi chưa consent vẫn lưu được, nhưng
          response nói thẳng là chưa có hiệu lực.
K-6       mọi PUT/POST/DELETE ghi ``decision_audit_log`` (ai đổi, đổi gì).
K-13      Idempotency-Key trên POST lưu khoá.
K-18      khoá mã hoá bằng khoá field của tenant (Vault ở production).
K-20      chỉ cho chọn model có trong ``llm_models`` và đúng provider.

**Khoá thô không bao giờ đi ra**: response chỉ có ``last4``. Đây là lý do
GET phải giải mã — và giải mã hỏng thì ``last4=None``, không 500.
"""
from __future__ import annotations

import os
from datetime import date, datetime
from typing import Any, Optional
from uuid import UUID

import httpx
import structlog
from fastapi import APIRouter, Header, HTTPException, Path
from pydantic import BaseModel, Field

from ..shared import audit
from ..shared.crypto import decrypt_field, encrypt_field, resolve_tenant_key
from ..shared.db import acquire_for_tenant
from ..shared.idempotency_helper import (
    idempotency_short_circuit,
    record_idempotency_outcome,
)

log = structlog.get_logger()

router = APIRouter(prefix="/ai-preferences")

LLM_GATEWAY_URL = os.getenv("LLM_GATEWAY_URL", "http://llm-gateway:8095")
# Câu thử phải ngắn + vô hại + không có PII — nó đi ra vendor thật.
PROBE_PROMPT = "Trả lời đúng một từ: OK"
PROBE_TASK = "ai_pref_probe"
PROBE_TIMEOUT_S = float(os.getenv("KAORI_AI_PROBE_TIMEOUT_S", "60"))

_ENGINES = ("local", "anthropic", "openai")
# engine ↔ provider_key của llm_providers. 'local' không có khoá.
_ENGINE_PROVIDER = {"anthropic": "anthropic", "openai": "openai"}


# ─── Shapes ──────────────────────────────────────────────────────────


class KeyStatus(BaseModel):
    provider_key: str
    display_name: str
    has_key: bool
    label: Optional[str] = None
    # 4 ký tự cuối để khách nhận ra mình đã dán khoá nào. None khi chưa
    # có khoá HOẶC khi giải mã hỏng (xem docstring module).
    last4: Optional[str] = None
    base_url: Optional[str] = None
    base_url_override: Optional[str] = None
    created_at: Optional[datetime] = None
    rotated_at: Optional[datetime] = None


class ModelOption(BaseModel):
    model_id: str
    provider: str
    display_name: str
    cost_per_1k_prompt: Optional[str] = None
    cost_per_1k_completion: Optional[str] = None


class SpendOut(BaseModel):
    """Đã tiêu tháng này, theo `llm_token_usage_daily`."""
    period_month: str
    total_cost_usd: str
    by_provider: dict[str, str]
    monthly_budget_cents: Optional[int] = None


class PreferenceOut(BaseModel):
    engine: str
    model_analysis: Optional[str] = None
    model_chat: Optional[str] = None
    model_documents: Optional[str] = None
    allow_chat_external: bool = False
    monthly_budget_cents: Optional[int] = None
    updated_at: Optional[datetime] = None
    # K-4 — engine external chỉ chạy khi cờ này bật ở tenant_settings.
    consent_external_ai: bool = False
    # True khi khách đã chọn vendor nhưng thiếu một mảnh (consent hoặc
    # khoá) ⇒ thực tế vẫn chạy Qwen. Màn hình dùng để cảnh báo.
    effective_local: bool = True
    effective_local_reason: Optional[str] = None


class PreferenceState(BaseModel):
    preference: PreferenceOut
    keys: list[KeyStatus]
    models: list[ModelOption]
    spend: SpendOut


class PreferenceUpdate(BaseModel):
    engine: str = Field(..., description="local | anthropic | openai")
    model_analysis: Optional[str] = Field(default=None, max_length=64)
    model_chat: Optional[str] = Field(default=None, max_length=64)
    model_documents: Optional[str] = Field(default=None, max_length=64)
    allow_chat_external: bool = False
    monthly_budget_cents: Optional[int] = Field(default=None, ge=0)


class KeyCreate(BaseModel):
    api_key: str = Field(..., min_length=8, max_length=500)
    label: Optional[str] = Field(default=None, max_length=100)
    base_url_override: Optional[str] = Field(
        default=None, max_length=500,
        description="Endpoint riêng (Azure OpenAI / OpenRouter / vLLM). "
                    "Không kèm đường dẫn /v1/..., không có / ở cuối.",
    )


class ProbeOut(BaseModel):
    model_used: str
    method: str
    latency_ms: int
    disclosure: Optional[dict[str, Any]] = None
    completion_preview: str


# ─── Helpers ─────────────────────────────────────────────────────────


def _require_manager(role: Optional[str]) -> None:
    """Đổi động cơ AI = đổi nơi dữ liệu công ty đi tới, và đổi hoá đơn.
    Chỉ MANAGER (hoặc admin nền tảng) được bấm."""
    if role in ("MANAGER", "SUPER_ADMIN", "ADMIN"):
        return
    raise HTTPException(
        status_code=403,
        detail="Chỉ MANAGER mới đổi được cài đặt AI của doanh nghiệp.",
    )


async def _tenant_field_key(conn, tenant_id: UUID):
    row = await conn.fetchrow(
        "SELECT key_ref, version FROM tenant_field_keys WHERE enterprise_id = $1",
        tenant_id,
    )
    if row is None:
        raise HTTPException(
            status_code=400,
            detail=("Doanh nghiệp chưa có khoá mã hoá. Gọi "
                    "POST /p2/auth/field-key/rotate trước khi lưu khoá AI."),
        )
    return resolve_tenant_key(
        tenant_id=str(tenant_id),
        key_ref=row["key_ref"],
        version=int(row["version"]),
    )


def _last4(plaintext: str) -> Optional[str]:
    return plaintext[-4:] if plaintext and len(plaintext) >= 4 else None


async def _validate_models(conn, engine: str, body: PreferenceUpdate) -> None:
    """K-20 — model phải có trong registry VÀ thuộc provider của engine.

    engine='local' ⇒ không cho gán model vendor: lưu được thì màn hình
    sẽ hiển thị một lựa chọn không bao giờ chạy, đúng kiểu cấu hình ma.
    """
    chosen = {
        "model_analysis": body.model_analysis,
        "model_chat": body.model_chat,
        "model_documents": body.model_documents,
    }
    for field, model_id in chosen.items():
        if not model_id:
            continue
        if engine == "local":
            raise HTTPException(
                status_code=422,
                detail=f"{field}: động cơ 'local' không nhận model vendor. "
                       f"Bỏ trống để Kaori tự chọn model Qwen.",
            )
        row = await conn.fetchrow(
            "SELECT provider, status FROM llm_models WHERE model_id = $1",
            model_id,
        )
        if row is None:
            raise HTTPException(
                status_code=422,
                detail=f"{field}: model '{model_id}' không có trong registry.",
            )
        if row["status"] != "active":
            raise HTTPException(
                status_code=422,
                detail=f"{field}: model '{model_id}' đang ở trạng thái "
                       f"'{row['status']}', không chọn được.",
            )
        if row["provider"] != engine:
            raise HTTPException(
                status_code=422,
                detail=f"{field}: model '{model_id}' thuộc nhà cung cấp "
                       f"'{row['provider']}', không khớp động cơ '{engine}'.",
            )


async def _read_consent(conn, tenant_id: UUID) -> bool:
    row = await conn.fetchrow(
        "SELECT consent_external_ai FROM tenant_settings WHERE enterprise_id = $1",
        tenant_id,
    )
    return bool(row["consent_external_ai"]) if row else False


async def _read_keys(conn, tenant_id: UUID) -> list[KeyStatus]:
    """Trạng thái khoá cho MỌI provider ngoài trong catalog — kể cả
    provider chưa có khoá, để màn hình vẽ đủ thẻ."""
    rows = await conn.fetch(
        """SELECT p.provider_key, p.display_name, p.base_url,
                  k.api_key_enc, k.label, k.base_url_override,
                  k.created_at, k.rotated_at
             FROM llm_providers p
             LEFT JOIN tenant_llm_api_keys k
                    ON k.provider_id = p.provider_id
                   AND k.enterprise_id = $1
                   AND k.enabled = TRUE
            WHERE p.is_active = TRUE AND p.requires_api_key = TRUE
            ORDER BY p.provider_key""",
        tenant_id,
    )
    if not rows:
        return []

    field_key = None
    if any(r["api_key_enc"] for r in rows):
        try:
            field_key = await _tenant_field_key(conn, tenant_id)
        except HTTPException:
            # Chưa có khoá field mà lại có ciphertext — dữ liệu lệch.
            # Vẫn trả danh sách, chỉ là không có last4.
            log.error("ai_pref.no_field_key_for_existing_ciphertext",
                      tenant_id=str(tenant_id))

    out: list[KeyStatus] = []
    for r in rows:
        last4 = None
        if r["api_key_enc"] and field_key is not None:
            try:
                last4 = _last4(decrypt_field(r["api_key_enc"], field_key))
            except Exception:  # noqa: BLE001 — không bao giờ log nội dung khoá
                log.warning("ai_pref.last4_decrypt_failed",
                            tenant_id=str(tenant_id),
                            provider=r["provider_key"])
        out.append(KeyStatus(
            provider_key=r["provider_key"],
            display_name=r["display_name"],
            has_key=bool(r["api_key_enc"]),
            label=r["label"],
            last4=last4,
            base_url=r["base_url"],
            base_url_override=r["base_url_override"],
            created_at=r["created_at"],
            rotated_at=r["rotated_at"],
        ))
    return out


async def _read_spend(conn, tenant_id: UUID,
                      budget_cents: Optional[int]) -> SpendOut:
    today = date.today()
    month_start = today.replace(day=1)
    rows = await conn.fetch(
        """SELECT p.provider_key, COALESCE(SUM(u.cost_usd), 0) AS cost
             FROM llm_token_usage_daily u
             JOIN llm_providers p ON p.provider_id = u.provider_id
            WHERE u.enterprise_id = $1 AND u.period_day >= $2
            GROUP BY p.provider_key""",
        tenant_id, month_start,
    )
    by_provider = {r["provider_key"]: str(r["cost"]) for r in rows}
    total = sum((r["cost"] for r in rows), start=0)
    return SpendOut(
        period_month=month_start.strftime("%Y-%m"),
        total_cost_usd=str(total),
        by_provider=by_provider,
        monthly_budget_cents=budget_cents,
    )


def _effective_local(pref_engine: str, consent: bool,
                     keys: list[KeyStatus]) -> tuple[bool, Optional[str]]:
    """Khách chọn vendor nhưng thực tế vẫn chạy Qwen thì phải nói ra —
    im lặng ở đây là kiểu bug 'API xanh mà tính năng không chạy'."""
    if pref_engine == "local":
        return True, None
    if not consent:
        return True, ("Chưa bật 'cho phép AI bên ngoài' trong Cài đặt — "
                      "mọi câu vẫn chạy bằng AI tại máy (K-4).")
    provider = _ENGINE_PROVIDER.get(pref_engine)
    if not any(k.provider_key == provider and k.has_key for k in keys):
        return True, (f"Chưa có khoá API cho {pref_engine} — "
                      f"mọi câu vẫn chạy bằng AI tại máy.")
    return False, None


# ─── Endpoints ───────────────────────────────────────────────────────


@router.get("", response_model=PreferenceState)
async def get_preferences(
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
) -> PreferenceState:
    """Toàn bộ trạng thái màn `/settings/ai` trong một lần gọi."""
    async with acquire_for_tenant(x_enterprise_id) as conn:
        pref_row = await conn.fetchrow(
            """SELECT engine, model_analysis, model_chat, model_documents,
                      allow_chat_external, monthly_budget_cents, updated_at
                 FROM tenant_ai_preferences WHERE enterprise_id = $1""",
            x_enterprise_id,
        )
        consent = await _read_consent(conn, x_enterprise_id)
        keys = await _read_keys(conn, x_enterprise_id)
        model_rows = await conn.fetch(
            """SELECT model_id, provider, display_name,
                      cost_per_1k_prompt, cost_per_1k_completion
                 FROM llm_models
                WHERE status = 'active' AND provider NOT IN ('ollama', 'internal')
                ORDER BY provider, COALESCE(cost_per_1k_prompt, 0), model_id"""
        )
        budget = pref_row["monthly_budget_cents"] if pref_row else None
        spend = await _read_spend(conn, x_enterprise_id, budget)

    engine = pref_row["engine"] if pref_row else "local"
    eff_local, reason = _effective_local(engine, consent, keys)

    pref = PreferenceOut(
        engine=engine,
        model_analysis=pref_row["model_analysis"] if pref_row else None,
        model_chat=pref_row["model_chat"] if pref_row else None,
        model_documents=pref_row["model_documents"] if pref_row else None,
        allow_chat_external=bool(pref_row["allow_chat_external"]) if pref_row else False,
        monthly_budget_cents=budget,
        updated_at=pref_row["updated_at"] if pref_row else None,
        consent_external_ai=consent,
        effective_local=eff_local,
        effective_local_reason=reason,
    )
    return PreferenceState(
        preference=pref,
        keys=keys,
        models=[ModelOption(
            model_id=m["model_id"], provider=m["provider"],
            display_name=m["display_name"],
            cost_per_1k_prompt=(str(m["cost_per_1k_prompt"])
                                if m["cost_per_1k_prompt"] is not None else None),
            cost_per_1k_completion=(str(m["cost_per_1k_completion"])
                                    if m["cost_per_1k_completion"] is not None else None),
        ) for m in model_rows],
        spend=spend,
    )


@router.put("", response_model=PreferenceOut)
async def put_preferences(
    body: PreferenceUpdate,
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
    x_user_id: Optional[UUID] = Header(default=None, alias="X-User-ID"),
    x_user_role: Optional[str] = Header(default=None, alias="X-User-Role"),
) -> PreferenceOut:
    _require_manager(x_user_role)
    if body.engine not in _ENGINES:
        raise HTTPException(
            status_code=422,
            detail=f"engine phải là một trong {_ENGINES}, nhận '{body.engine}'.",
        )

    async with acquire_for_tenant(x_enterprise_id) as conn:
        await _validate_models(conn, body.engine, body)
        row = await conn.fetchrow(
            """INSERT INTO tenant_ai_preferences
                   (enterprise_id, engine, model_analysis, model_chat,
                    model_documents, allow_chat_external,
                    monthly_budget_cents, updated_by, updated_at)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, NOW())
               ON CONFLICT (enterprise_id) DO UPDATE SET
                   engine               = EXCLUDED.engine,
                   model_analysis       = EXCLUDED.model_analysis,
                   model_chat           = EXCLUDED.model_chat,
                   model_documents      = EXCLUDED.model_documents,
                   allow_chat_external  = EXCLUDED.allow_chat_external,
                   monthly_budget_cents = EXCLUDED.monthly_budget_cents,
                   updated_by           = EXCLUDED.updated_by,
                   updated_at           = NOW()
               RETURNING engine, model_analysis, model_chat, model_documents,
                         allow_chat_external, monthly_budget_cents, updated_at""",
            x_enterprise_id, body.engine, body.model_analysis, body.model_chat,
            body.model_documents, body.allow_chat_external,
            body.monthly_budget_cents, x_user_id,
        )
        consent = await _read_consent(conn, x_enterprise_id)
        keys = await _read_keys(conn, x_enterprise_id)

    eff_local, reason = _effective_local(body.engine, consent, keys)

    # K-6 — ai đổi động cơ AI, đổi thành gì.
    await audit.log_decision(
        enterprise_id=str(x_enterprise_id),
        decision_type="ai_preference_update",
        subject="tenant_ai_preferences",
        chosen_value=body.engine,
        method="manual",
        reasoning=(f"user={x_user_id} engine={body.engine} "
                   f"analysis={body.model_analysis} chat={body.model_chat} "
                   f"documents={body.model_documents} "
                   f"allow_chat_external={body.allow_chat_external} "
                   f"budget_cents={body.monthly_budget_cents} "
                   f"effective_local={eff_local}"),
    )
    log.info("ai_pref.updated", tenant_id=str(x_enterprise_id),
             engine=body.engine, effective_local=eff_local)

    return PreferenceOut(
        engine=row["engine"],
        model_analysis=row["model_analysis"],
        model_chat=row["model_chat"],
        model_documents=row["model_documents"],
        allow_chat_external=bool(row["allow_chat_external"]),
        monthly_budget_cents=row["monthly_budget_cents"],
        updated_at=row["updated_at"],
        consent_external_ai=consent,
        effective_local=eff_local,
        effective_local_reason=reason,
    )


@router.post("/keys/{provider_key}", response_model=KeyStatus, status_code=201)
async def put_key(
    body: KeyCreate,
    provider_key: str = Path(..., min_length=1, max_length=32),
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
    x_user_id: Optional[UUID] = Header(default=None, alias="X-User-ID"),
    x_user_role: Optional[str] = Header(default=None, alias="X-User-Role"),
    idempotency_key: Optional[str] = Header(default=None, alias="Idempotency-Key"),
) -> KeyStatus:
    """Lưu khoá vendor của khách (mã hoá) + endpoint riêng nếu có.

    Một tenant một khoá mỗi provider — gọi lại là thay khoá (rotate).
    """
    _require_manager(x_user_role)
    cached = await idempotency_short_circuit(
        x_enterprise_id, idempotency_key, side_effect_class="write_idempotent")
    if cached is not None:
        return KeyStatus(**cached)

    base_url_override = (body.base_url_override or "").strip().rstrip("/") or None
    if base_url_override and not base_url_override.startswith(("http://", "https://")):
        raise HTTPException(
            status_code=422,
            detail="base_url_override phải bắt đầu bằng http:// hoặc https://",
        )

    async with acquire_for_tenant(x_enterprise_id) as conn:
        provider = await conn.fetchrow(
            """SELECT provider_id, display_name, base_url, requires_api_key
                 FROM llm_providers
                WHERE provider_key = $1 AND is_active = TRUE""",
            provider_key,
        )
        if provider is None:
            raise HTTPException(status_code=404, detail="Nhà cung cấp không có trong danh mục.")
        if not provider["requires_api_key"]:
            raise HTTPException(
                status_code=400,
                detail=f"Nhà cung cấp '{provider_key}' không cần khoá API.",
            )

        field_key = await _tenant_field_key(conn, x_enterprise_id)
        row = await conn.fetchrow(
            """INSERT INTO tenant_llm_api_keys
                   (enterprise_id, provider_id, api_key_enc, label,
                    base_url_override, enabled)
               VALUES ($1, $2, $3, $4, $5, TRUE)
               ON CONFLICT (enterprise_id, provider_id) DO UPDATE SET
                   api_key_enc       = EXCLUDED.api_key_enc,
                   label             = EXCLUDED.label,
                   base_url_override = EXCLUDED.base_url_override,
                   enabled           = TRUE,
                   rotated_at        = NOW()
               RETURNING created_at, rotated_at""",
            x_enterprise_id, provider["provider_id"],
            encrypt_field(body.api_key, field_key), body.label, base_url_override,
        )

    await audit.log_decision(
        enterprise_id=str(x_enterprise_id),
        decision_type="ai_api_key_stored",
        subject=provider_key,
        chosen_value=f"last4={_last4(body.api_key)}",
        method="manual",
        reasoning=f"user={x_user_id} base_url_override={base_url_override}",
    )
    log.info("ai_pref.key_stored", tenant_id=str(x_enterprise_id),
             provider=provider_key)

    out = KeyStatus(
        provider_key=provider_key,
        display_name=provider["display_name"],
        has_key=True,
        label=body.label,
        last4=_last4(body.api_key),
        base_url=provider["base_url"],
        base_url_override=base_url_override,
        created_at=row["created_at"],
        rotated_at=row["rotated_at"],
    )
    await record_idempotency_outcome(x_enterprise_id, idempotency_key, out.model_dump())
    return out


@router.delete("/keys/{provider_key}", status_code=204)
async def delete_key(
    provider_key: str = Path(..., min_length=1, max_length=32),
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
    x_user_id: Optional[UUID] = Header(default=None, alias="X-User-ID"),
    x_user_role: Optional[str] = Header(default=None, alias="X-User-Role"),
) -> None:
    _require_manager(x_user_role)
    async with acquire_for_tenant(x_enterprise_id) as conn:
        await conn.execute(
            """DELETE FROM tenant_llm_api_keys
                WHERE enterprise_id = $1
                  AND provider_id = (SELECT provider_id FROM llm_providers
                                      WHERE provider_key = $2)""",
            x_enterprise_id, provider_key,
        )
    await audit.log_decision(
        enterprise_id=str(x_enterprise_id),
        decision_type="ai_api_key_deleted",
        subject=provider_key,
        method="manual",
        reasoning=f"user={x_user_id}",
    )
    log.info("ai_pref.key_deleted", tenant_id=str(x_enterprise_id),
             provider=provider_key)


@router.post("/test", response_model=ProbeOut)
async def probe(
    x_enterprise_id: UUID = Header(..., alias="X-Enterprise-ID"),
) -> ProbeOut:
    """Chạy thử một câu ngắn và trả về **model thật đã chạy**.

    Đây là câu trả lời cho câu hỏi khách hay hỏi nhất — "dữ liệu của tôi
    đi đâu". Không đoán từ cấu hình: gọi thẳng gateway rồi đọc
    ``model_used`` + ``disclosure`` (K-24) của chính lần gọi đó. Cấu hình
    nói external mà kết quả trả về Qwen thì màn hình hiện đúng Qwen.
    """
    async with acquire_for_tenant(x_enterprise_id) as conn:
        consent = await _read_consent(conn, x_enterprise_id)

    body = {
        "task": PROBE_TASK,
        "prompt": PROBE_PROMPT,
        "enterprise_id": str(x_enterprise_id),
        "consent_external": consent,
        "max_tokens": 16,
    }
    started = datetime.now()
    try:
        async with httpx.AsyncClient(timeout=PROBE_TIMEOUT_S) as client:
            resp = await client.post(f"{LLM_GATEWAY_URL}/v1/infer", json=body)
            resp.raise_for_status()
            payload = resp.json()
    except httpx.HTTPError as exc:
        log.warning("ai_pref.probe_failed", tenant_id=str(x_enterprise_id),
                    error=str(exc))
        raise HTTPException(
            status_code=502,
            detail="Không gọi được động cơ AI. Thử lại sau ít phút.",
        ) from exc

    latency_ms = int((datetime.now() - started).total_seconds() * 1000)
    completion = (payload.get("completion") or "").strip()
    return ProbeOut(
        model_used=payload.get("model_used", ""),
        method=payload.get("method", ""),
        latency_ms=latency_ms,
        disclosure=payload.get("disclosure"),
        completion_preview=completion[:120],
    )
