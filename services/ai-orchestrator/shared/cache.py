"""Cache Redis dùng chung — cho những thứ tính TỐN nhưng đọc NHIỀU.

Lý do có file này: một số ô trên trang chủ cần kết quả do LLM sinh ra. Gọi
LLM ngay trong request path là sai (PR #258): người dùng ngồi chờ, và tới
lúc máy chậm thì hoặc gateway cắt ngang, hoặc phải nới trần timeout — nới
đến đâu cũng chỉ là băng dán, máy khách chậm hơn là lại thủng.

Cách đúng: request path CHỈ đọc cache. Không có cache thì trả ngay trạng
thái "đang tạo" và đẩy việc sinh sang chạy nền. Nhờ vậy trần timeout của
gateway không còn liên quan tới tốc độ của LLM nữa.

Nguyên tắc của lớp này:
* **Redis hỏng KHÔNG được làm hỏng màn hình.** Mọi hàm nuốt lỗi kết nối và
  trả None / no-op; ô nào không có cache thì hiện "đang tạo", tệ nhất là
  người dùng thấy ô trống chứ không phải trang lỗi.
* **Khoá luôn mang tenant_id** (K-1) — sai tenant thì đọc trúng khoá rỗng
  chứ không bao giờ trúng dữ liệu của tenant khác.
* Chống giẫm chân: :func:`acquire_lock` dùng SET NX EX, nên mười người mở
  trang chủ cùng lúc chỉ sinh MỘT lần chứ không gọi LLM mười lần.
"""
from __future__ import annotations

import json
import os
from typing import Any, Optional

import structlog

log = structlog.get_logger()

REDIS_URL = os.getenv("REDIS_URL", "redis://redis:6379")

_client: Any = None
_unavailable = False


def _get_client():
    """Client dùng chung, tạo lười. Không nối được thì thôi, không ném lỗi."""
    global _client, _unavailable
    if _client is not None or _unavailable:
        return _client
    try:
        from redis import asyncio as aioredis
        _client = aioredis.from_url(REDIS_URL, decode_responses=True)
    except Exception as e:  # pragma: no cover - môi trường không có redis
        log.warning("cache.unavailable", error=str(e))
        _unavailable = True
        _client = None
    return _client


async def get_json(key: str) -> Optional[Any]:
    """Đọc giá trị JSON. Không có / Redis hỏng → None."""
    client = _get_client()
    if client is None:
        return None
    try:
        raw = await client.get(key)
    except Exception as e:
        log.warning("cache.get_failed", key=key, error=str(e))
        return None
    if raw is None:
        return None
    try:
        return json.loads(raw)
    except (ValueError, TypeError):
        # Cache hỏng định dạng thì coi như không có, đừng để nó làm sập chỗ gọi.
        return None


async def set_json(key: str, value: Any, *, ttl_seconds: int) -> bool:
    """Ghi giá trị JSON kèm hạn sống. Trả về ghi được hay không."""
    client = _get_client()
    if client is None:
        return False
    try:
        await client.set(key, json.dumps(value, ensure_ascii=False, default=str),
                         ex=ttl_seconds)
        return True
    except Exception as e:
        log.warning("cache.set_failed", key=key, error=str(e))
        return False


async def acquire_lock(key: str, *, ttl_seconds: int) -> bool:
    """Giành quyền chạy một việc nền. Trả True nếu mình là người giành được.

    Redis hỏng → trả True: thà chạy trùng còn hơn không bao giờ chạy (ô trên
    màn hình sẽ kẹt ở "đang tạo" vĩnh viễn).
    """
    client = _get_client()
    if client is None:
        return True
    try:
        return bool(await client.set(key, "1", nx=True, ex=ttl_seconds))
    except Exception as e:
        log.warning("cache.lock_failed", key=key, error=str(e))
        return True


async def release_lock(key: str) -> None:
    client = _get_client()
    if client is None:
        return
    try:
        await client.delete(key)
    except Exception as e:  # pragma: no cover
        log.warning("cache.unlock_failed", key=key, error=str(e))
