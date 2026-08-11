"""Insight trang chủ: request path chỉ đọc cache, LLM chạy nền.

Trước 2026-08-04 endpoint gọi LLM thẳng trong request path và tự bảo vệ bằng
một cái trần thời gian. Cách đó thủng theo đúng hai đường đã gặp thật:
  * trần thấp hơn tốc độ mô hình  → ô insight không bao giờ có nội dung;
  * trần cao hơn trần gateway     → gateway cắt ngang, người dùng nhận nguyên
    chuỗi "Response took longer than timeout: PT30S".

Vì thế thứ phải khoá lại KHÔNG phải là một con số timeout, mà là bất biến:
**không có lời gọi LLM nào nằm trong request path của insights_feed.**
"""
from __future__ import annotations

import ast
from pathlib import Path

import pytest

from ai_orchestrator.shared import cache

_DASHBOARD = Path(__file__).resolve().parent.parent / "routers" / "dashboard.py"
_SRC = _DASHBOARD.read_text(encoding="utf-8")
_TREE = ast.parse(_SRC)


def _func(name: str) -> ast.AsyncFunctionDef:
    for node in ast.walk(_TREE):
        if isinstance(node, ast.AsyncFunctionDef) and node.name == name:
            return node
    raise AssertionError(f"không tìm thấy hàm {name}")


def _names_used(node: ast.AST) -> set[str]:
    return {n.id for n in ast.walk(node) if isinstance(n, ast.Name)}


# ─────────────────────── bất biến chính ─────────────────────────────────
def test_request_path_never_calls_the_model():
    """insights_feed không được đụng tới llm_router — dù chỉ một nhánh."""
    body = _func("insights_feed")
    assert "llm_router" not in _names_used(body), (
        "insights_feed đang gọi LLM trong request path — đó là thứ vừa bỏ đi")


def test_heavy_work_lives_in_the_background_helper():
    """Phần nặng vẫn còn, chỉ là đã dời ra khỏi request path."""
    assert "llm_router" in _names_used(_func("_build_insights"))
    assert "_generate_insights_into_cache" in _SRC
    assert "background.add_task" in _SRC


def test_cache_key_carries_tenant_and_run_id():
    """Khoá cache phải mang tenant (K-1) và analysis_run_id.

    Thiếu tenant → tenant này đọc trúng insight của tenant khác.
    Thiếu run_id → phân tích mới xong vẫn hiện insight của lần chạy cũ, phải
    xoá cache tay mới thấy cái mới.
    """
    assert 'f"insights:v1:{x_enterprise_id}:{run_id}:{limit}"' in _SRC


def test_background_helper_always_releases_the_lock():
    """Sinh hỏng mà không nhả khoá thì ô insight kẹt 'đang tạo' tới hết TTL."""
    fn = _func("_generate_insights_into_cache")
    assert any(isinstance(n, ast.Try) and n.finalbody for n in ast.walk(fn)), (
        "thiếu finally: khoá phải được nhả kể cả khi sinh hỏng")


# ─────────────────────── lớp cache degrade ──────────────────────────────
@pytest.mark.asyncio
async def test_cache_degrades_when_redis_is_down(monkeypatch):
    """Redis chết KHÔNG được làm hỏng trang chủ."""
    monkeypatch.setattr(cache, "_get_client", lambda: None)

    assert await cache.get_json("bất kỳ") is None
    assert await cache.set_json("bất kỳ", {"a": 1}, ttl_seconds=60) is False
    await cache.release_lock("bất kỳ")   # không được ném


@pytest.mark.asyncio
async def test_lock_fails_open_when_redis_is_down(monkeypatch):
    """Không giành được khoá vì Redis chết → vẫn phải cho chạy.

    Fail-closed ở đây nghĩa là ô insight kẹt ở "đang tạo" vĩnh viễn: không ai
    giành được khoá thì không ai sinh. Thà chạy trùng còn hơn không bao giờ chạy.
    """
    monkeypatch.setattr(cache, "_get_client", lambda: None)
    assert await cache.acquire_lock("khoá", ttl_seconds=60) is True
