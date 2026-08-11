"""Prompt của Schema Discovery phải khớp ĐÚNG shape mà gateway sẽ validate.

Lý do có file này: 2026-08-03 chạy thật trên qwen2.5:7b, model trả "joins"
thay vì "join_keys" và bỏ "sql_type" → output_schema fail 2 lần → 502 →
DocSage chết ngay bước 1. Prompt cũ chỉ nói "trả JSON theo định dạng đã khai
báo", model nhỏ không suy ra được tên trường.

Test khoá: mọi tên trường bắt buộc của SchemaDefinition phải xuất hiện tường
minh trong system prompt. Đổi model (thêm field mới) mà quên dạy prompt thì
test đỏ ở đây, không phải đỏ ở production sau 4 phút chờ LLM.
"""
from __future__ import annotations

from ai_orchestrator.reasoning.rag.engines.docsage.prompts import (
    PROMPT_VERSION,
    SCHEMA_DISCOVERY_SYSTEM,
)
from ai_orchestrator.reasoning.rag.engines.docsage.types import (
    Column,
    JoinKey,
    SchemaDefinition,
)


def _required_fields(model) -> set[str]:
    return {n for n, f in model.model_fields.items() if f.is_required()}


def test_system_prompt_names_every_required_schema_field():
    for field in _required_fields(SchemaDefinition):
        assert field in SCHEMA_DISCOVERY_SYSTEM, f"prompt chưa dạy trường {field!r}"


def test_system_prompt_names_every_required_column_field():
    for field in _required_fields(Column):
        assert field in SCHEMA_DISCOVERY_SYSTEM, f"prompt chưa dạy cột.{field!r}"


def test_system_prompt_names_join_key_fields():
    for field in _required_fields(JoinKey):
        assert field in SCHEMA_DISCOVERY_SYSTEM, f"prompt chưa dạy join_keys.{field!r}"


def test_system_prompt_warns_against_the_observed_wrong_name():
    # Lỗi thật đã quan sát được — giữ cảnh báo trong prompt.
    assert '"joins"' in SCHEMA_DISCOVERY_SYSTEM


def test_prompt_version_bumped_past_v1():
    # Đổi prompt mà quên bump version thì cache cũ trộn với output mới.
    assert not PROMPT_VERSION.startswith("v1-")
