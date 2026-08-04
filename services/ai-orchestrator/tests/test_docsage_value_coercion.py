"""Ép kiểu giá trị trước khi nạp TEMP TABLE.

Lỗi thật 2026-08-03 chạy live: trích xuất trả "2026-07-05" (chuỗi) cho cột
DATE → asyncpg ném ``'str' object has no attribute 'toordinal'`` → câu hỏi
chết ở BƯỚC CUỐI, sau khi đã trả tiền cho toàn bộ LLM phía trước. Đây là kiểu
hỏng đắt nhất nên khoá bằng test.
"""
from __future__ import annotations

from datetime import date, datetime
from decimal import Decimal

import pytest

from ai_orchestrator.reasoning.rag.engines.docsage.sql_reasoning import (
    build_insert_statements,
    coerce_value,
)
from ai_orchestrator.reasoning.rag.engines.docsage.types import (
    Column,
    Row,
    SchemaDefinition,
    Table,
)


@pytest.mark.parametrize("raw,expected", [
    ("2026-07-05", date(2026, 7, 5)),
    ("05/07/2026", date(2026, 7, 5)),
    ("05-07-2026", date(2026, 7, 5)),
    (date(2026, 7, 5), date(2026, 7, 5)),
    (datetime(2026, 7, 5, 10, 30), date(2026, 7, 5)),
])
def test_date_forms_are_coerced(raw, expected):
    assert coerce_value(raw, "DATE") == expected


def test_numeric_uses_decimal_not_float():
    """K-9: tiền không bao giờ đi qua float."""
    out = coerce_value("1.200.000,50", "NUMERIC")
    assert out == Decimal("1200000.50")
    assert isinstance(out, Decimal)


@pytest.mark.parametrize("raw,expected", [
    ("1,200,000.50", Decimal("1200000.50")),
    ("12000", Decimal("12000")),
    (Decimal("5.5"), Decimal("5.5")),
])
def test_numeric_separator_forms(raw, expected):
    assert coerce_value(raw, "NUMERIC") == expected


def test_integer_strips_thousand_separators():
    assert coerce_value("1.200", "INTEGER") == 1200
    assert coerce_value("1,200", "INTEGER") == 1200


@pytest.mark.parametrize("raw,expected", [
    ("true", True), ("Có", True), ("1", True), ("no", False), ("", None),
])
def test_boolean_forms(raw, expected):
    assert coerce_value(raw, "BOOLEAN") == expected


def test_unparseable_value_becomes_null_not_an_exception():
    # Mất một ô còn hơn mất cả câu trả lời.
    assert coerce_value("chưa cập nhật", "DATE") is None
    assert coerce_value("n/a", "NUMERIC") is None


def test_none_and_empty_stay_null():
    assert coerce_value(None, "DATE") is None
    assert coerce_value("   ", "NUMERIC") is None


def test_text_column_is_never_reinterpreted():
    # Mã đơn "0012" phải giữ số 0 đứng đầu, không được thành 12.
    assert coerce_value("0012", "TEXT") == "0012"


def _schema() -> SchemaDefinition:
    return SchemaDefinition(
        question_class="aggregation",
        tables=[Table(name="sales", columns=[
            Column(name="doc_date", sql_type="DATE", role="attribute"),
            Column(name="amount_vnd", sql_type="NUMERIC", role="measure"),
            Column(name="item_code", sql_type="TEXT", role="key"),
        ])],
    )


def test_insert_values_are_typed_for_asyncpg():
    rows = [Row(table="sales", values={
        "doc_date": "2026-07-05", "amount_vnd": "12.000", "item_code": "0012"})]
    (_sql, values), = build_insert_statements(_schema(), rows)
    assert values[0] == date(2026, 7, 5)
    assert values[1] == Decimal("12000")
    assert values[2] == "0012"


def test_missing_column_in_row_binds_null():
    rows = [Row(table="sales", values={"item_code": "A1"})]
    (_sql, values), = build_insert_statements(_schema(), rows)
    assert values[0] is None and values[1] is None and values[2] == "A1"
