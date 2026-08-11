"""
Finding #8 (Kaggle Superstore, 11/08) — summary_stats tính mean/median
cho cả ``ref`` (số thứ tự dòng) và ``postal_code``: "trung bình mã bưu
điện = 55273" là noise làm khách mất tin. Cột định danh phải bị loại
khỏi bảng thống kê: theo TÊN canonical (ref, *_id, *_code, postal_code,
phone) và theo GIÁ TRỊ (cột integer toàn giá trị khác nhau = khoá dòng).
"""
from __future__ import annotations

import pandas as pd
import pytest

from ai_orchestrator.reasoning.legacy_analytics.engines.statistical import (
    StatisticalEngine,
)


def _stats_columns(blocks: list[dict]) -> list[str]:
    table = next(b for b in blocks if b["id"] == "stats_table")
    return [row["column"] for row in table["data"]]


def test_id_columns_excluded_from_stats_table():
    n = 60
    df = pd.DataFrame({
        "ref":         range(1, n + 1),            # row counter — loại
        "postal_code": [42420 + i for i in range(n)],  # định danh — loại
        "revenue":     [100.5 + (i % 7) for i in range(n)],
        "quantity":    [1 + i % 5 for i in range(n)],
    })
    blocks = StatisticalEngine()._summary_stats(df, {})
    cols = _stats_columns(blocks)
    assert "revenue" in cols and "quantity" in cols
    assert "ref" not in cols, "cột số thứ tự dòng vẫn bị thống kê"
    assert "postal_code" not in cols, "mã bưu điện vẫn bị thống kê"


def test_all_unique_integer_column_treated_as_identifier():
    """Không cần tên gợi ý — cột integer toàn giá trị khác nhau là khoá."""
    n = 50
    df = pd.DataFrame({
        "so_phieu": range(1000, 1000 + n),   # tên không nằm trong deny-list
        "revenue":  [50.0 + i % 3 for i in range(n)],
    })
    blocks = StatisticalEngine()._summary_stats(df, {})
    cols = _stats_columns(blocks)
    assert cols == ["revenue"]


def test_raises_clear_error_when_only_id_columns():
    df = pd.DataFrame({"ref": range(1, 31), "order_no": range(100, 130)})
    with pytest.raises(ValueError):
        StatisticalEngine()._summary_stats(df, {})
