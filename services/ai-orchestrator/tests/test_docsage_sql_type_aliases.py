"""Quy đổi tên kiểu SQL đồng nghĩa do LLM trả về.

Quan sát thật 2026-08-03 trên qwen2.5:7b: model trả "VARCHAR" thay "TEXT" →
gateway output_schema fail 2 lần → 502 → DocSage chết ở bước Schema Discovery.
Dạy prompt không chữa được vì không gian đồng nghĩa quá rộng, nên quy đổi tất
định trong Column.sql_type.

Điều KHÔNG được phép mất: whitelist. Giá trị này bị nội suy thẳng vào
CREATE TEMP TABLE ở D5, nên sau khi quy đổi vẫn phải nằm trong đúng 6 kiểu.
"""
from __future__ import annotations

import pytest
from pydantic import ValidationError

from ai_orchestrator.reasoning.rag.engines.docsage.types import Column, _SQL_TYPES


def _col(sql_type: str) -> Column:
    return Column(name="amount", sql_type=sql_type, role="measure")


@pytest.mark.parametrize("alias,expected", [
    ("VARCHAR", "TEXT"), ("varchar", "TEXT"), ("STRING", "TEXT"), ("CHAR", "TEXT"),
    ("INT", "INTEGER"), ("BIGINT", "INTEGER"), ("smallint", "INTEGER"),
    ("DECIMAL", "NUMERIC"), ("FLOAT", "NUMERIC"), ("double precision", "NUMERIC"),
    ("MONEY", "NUMERIC"), ("DATETIME", "TIMESTAMP"), ("BOOL", "BOOLEAN"),
])
def test_alias_is_normalised(alias, expected):
    assert _col(alias).sql_type == expected


@pytest.mark.parametrize("canonical", sorted(_SQL_TYPES))
def test_canonical_types_pass_through(canonical):
    assert _col(canonical).sql_type == canonical


@pytest.mark.parametrize("bad", ["JSONB", "GEOMETRY", "TEXT; DROP TABLE x", "", "BLOB"])
def test_unknown_type_still_rejected(bad):
    # Nới đồng nghĩa KHÔNG được biến thành nới whitelist.
    with pytest.raises(ValidationError):
        _col(bad)


def test_every_alias_maps_into_the_whitelist():
    from ai_orchestrator.reasoning.rag.engines.docsage.types import _SQL_TYPE_ALIASES
    assert set(_SQL_TYPE_ALIASES.values()) <= _SQL_TYPES


def test_gateway_schema_does_not_enum_sql_type_anymore():
    """Nếu ai đó đưa enum trở lại vào output_schema thì 502 tái diễn."""
    from ai_orchestrator.reasoning.rag.engines.docsage.schema_discovery import (
        _schema_definition_json_schema,
    )
    col_props = (_schema_definition_json_schema()["properties"]["tables"]["items"]
                 ["properties"]["columns"]["items"]["properties"])
    assert "enum" not in col_props["sql_type"]
    # role thì vẫn enum — vocab nhỏ, model trả đúng, giữ chặt.
    assert "enum" in col_props["role"]
