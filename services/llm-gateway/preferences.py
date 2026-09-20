"""
L3 (phần runtime) — đọc sở thích động cơ AI của tenant.

`tenant_ai_preferences` (mig 148) cho khách chọn Qwen local / Claude /
ChatGPT, chọn model theo từng loại việc, và mở riêng chat ra vendor.

Nguyên tắc giữ nguyên ADR-0015: **không có row ⇒ local**. Toàn bộ tenant
đang chạy hôm nay không có row nào, nên hành vi không đổi cho tới khi
khách tự bật trên `/settings/ai` (L6).

Gateway tự đọc bảng này, KHÔNG nhận preference từ body request — cùng
tinh thần K-12 (tenant_id chỉ đến từ JWT thì preference của tenant cũng
chỉ đến từ DB, không để caller tự khai).
"""
from __future__ import annotations

import os
import time
from dataclasses import dataclass
from typing import Optional
from uuid import UUID

import asyncpg
import structlog

log = structlog.get_logger()


_TTL_S = float(os.getenv("KAORI_AI_PREF_TTL_S", "60"))

# Ba loại việc, khớp 3 cột model_* của mig 148.
TASK_CLASS_CHAT = "chat"
TASK_CLASS_DOCUMENTS = "documents"
TASK_CLASS_ANALYSIS = "analysis"

_DOCUMENT_TASK_PREFIXES = ("document_", "dossier_", "doc_")


def task_class(task: str) -> str:
    """Suy loại việc từ tên task để biết dùng cột model nào.

    `chat.*` → chat (ADR-0015 Rule 4 áp ở đây);
    `document_*` / `dossier_*` / `doc_*` → documents;
    còn lại → analysis (mặc định rộng nhất).
    """
    t = (task or "").lower()
    if t.startswith("chat."):
        return TASK_CLASS_CHAT
    if t.startswith(_DOCUMENT_TASK_PREFIXES):
        return TASK_CLASS_DOCUMENTS
    return TASK_CLASS_ANALYSIS


@dataclass(frozen=True)
class AiPreference:
    engine: str = "local"                        # local | anthropic | openai
    model_analysis: Optional[str] = None
    model_chat: Optional[str] = None
    model_documents: Optional[str] = None
    allow_chat_external: bool = False
    monthly_budget_cents: Optional[int] = None

    @property
    def is_local(self) -> bool:
        return self.engine == "local"

    def model_for(self, cls: str) -> Optional[str]:
        """Model tenant đã chọn cho loại việc này; None ⇒ để routing quyết."""
        if cls == TASK_CLASS_CHAT:
            return self.model_chat
        if cls == TASK_CLASS_DOCUMENTS:
            return self.model_documents
        return self.model_analysis


# Tenant chưa cấu hình gì — Qwen local, đúng mặc định ADR-0015.
DEFAULT_PREFERENCE = AiPreference()


# enterprise_id → (hết hạn lúc, preference)
_cache: dict[str, tuple[float, AiPreference]] = {}


def invalidate(enterprise_id: str | UUID | None = None) -> None:
    """Xoá cache sau khi tenant đổi preference. `None` = xoá sạch (test)."""
    if enterprise_id is None:
        _cache.clear()
    else:
        _cache.pop(str(enterprise_id), None)


async def load_preference(
    pool: asyncpg.Pool,
    enterprise_id: str | UUID,
) -> AiPreference:
    """Preference của tenant; luôn trả về một object (không bao giờ None).

    Mọi sự cố đọc DB đều rơi về `DEFAULT_PREFERENCE` (local) sau khi log:
    fail sang **local** là hướng an toàn duy nhất ở đây — hỏng DB không
    được phép biến thành "im lặng gửi dữ liệu khách ra vendor".
    """
    if not enterprise_id:
        return DEFAULT_PREFERENCE
    ent = str(enterprise_id)

    hit = _cache.get(ent)
    if hit is not None and time.monotonic() < hit[0]:
        return hit[1]

    try:
        ent_uuid = enterprise_id if isinstance(enterprise_id, UUID) else UUID(ent)
    except (ValueError, AttributeError):
        log.warning("ai_pref.bad_enterprise_id", enterprise_id=ent)
        return DEFAULT_PREFERENCE

    try:
        async with pool.acquire() as conn:
            async with conn.transaction():
                await conn.execute(
                    "SELECT set_config('app.enterprise_id', $1, true)",
                    str(ent_uuid),
                )
                row = await conn.fetchrow(
                    """SELECT engine, model_analysis, model_chat, model_documents,
                              allow_chat_external, monthly_budget_cents
                         FROM tenant_ai_preferences
                        WHERE enterprise_id = $1""",
                    ent_uuid,
                )
    except Exception as exc:  # noqa: BLE001
        log.warning("ai_pref.read_failed.default_local",
                    enterprise_id=ent,
                    error_type=type(exc).__name__, error=str(exc)[:200])
        return DEFAULT_PREFERENCE

    pref = DEFAULT_PREFERENCE if row is None else AiPreference(
        engine=row["engine"],
        model_analysis=row["model_analysis"],
        model_chat=row["model_chat"],
        model_documents=row["model_documents"],
        allow_chat_external=bool(row["allow_chat_external"]),
        monthly_budget_cents=row["monthly_budget_cents"],
    )
    _cache[ent] = (time.monotonic() + _TTL_S, pref)
    return pref
