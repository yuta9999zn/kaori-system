"""W1 — chọn cột chỉ tiêu theo tên, không lấy bừa cột số đầu tiên.

Lỗi lệch #1 đợt thử nhà phân phối 15/08: Online Retail II có thứ tự cột
`Invoice, StockCode, Quantity, Price, Customer ID` nên `num_cols[0]` làm
"xu hướng doanh thu" vẽ **Quantity**. Con số đúng của một đại lượng sai —
loại lỗi tệ nhất vì nhìn vẫn hợp lý.

Test ở đây khoá ba thứ:
  1. Bộ chọn cột ưu tiên đúng nghĩa (tiền > đơn giá > số lượng) và loại
     cột định danh / cột thời gian dạng số.
  2. Engine khai `target_col` + `target_col_source` để người đọc biết cột
     này do ai chọn.
  3. Registry trả `params` với gợi ý TRÙNG cột engine sẽ chạy — nếu lệch
     thì màn hình nói một đằng kết quả chạy một nẻo.
"""
from __future__ import annotations

import pandas as pd
import pytest

from ai_orchestrator.reasoning.legacy_analytics import column_picker as cp
from ai_orchestrator.reasoning.legacy_analytics.template_registry import (
    columns_from_df,
    get_eligible_templates,
    params_for_template,
)


# Đúng thứ tự cột của Online Retail II — bộ dữ liệu làm lộ lỗi 15/08.
ONLINE_RETAIL_NUMERIC = ["Quantity", "Price", "Customer ID"]


# ─── normalise ───────────────────────────────────────────────────────

@pytest.mark.parametrize("raw,expected", [
    ("Thành tiền", "thanh_tien"),
    ("Doanh thu (VNĐ)", "doanh_thu_vnd"),
    ("Số lượng", "so_luong"),
    ("Mã KH", "ma_kh"),
    ("Customer ID", "customer_id"),
    ("Đơn giá", "don_gia"),
    ("  ", ""),
])
def test_normalise_strips_accents_and_punctuation(raw, expected):
    assert cp.normalise(raw) == expected


# ─── chọn cột chỉ tiêu ───────────────────────────────────────────────

def test_online_retail_picks_price_not_quantity():
    """Chính cảnh 15/08: cột số đầu tiên là Quantity, nhưng chỉ tiêu
    tiền tệ duy nhất là Price."""
    assert cp.suggest_measure_column(ONLINE_RETAIL_NUMERIC) == "Price"


def test_money_beats_unit_price_and_quantity():
    cols = ["Số lượng", "Đơn giá", "Thành tiền"]
    assert cp.suggest_measure_column(cols) == "Thành tiền"


def test_unit_price_beats_quantity():
    assert cp.suggest_measure_column(["Số lượng", "Đơn giá"]) == "Đơn giá"


def test_identifier_columns_are_never_the_measure():
    cols = ["Mã KH", "Số hoá đơn", "Doanh thu"]
    assert cp.suggest_measure_column(cols) == "Doanh thu"


def test_numeric_time_parts_are_not_the_measure():
    """'Năm' và 'Tháng' là số nhưng là trục, không phải chỉ tiêu."""
    assert cp.suggest_measure_column(["Năm", "Tháng", "Tổng tiền"]) == "Tổng tiền"


def test_falls_back_to_first_non_identifier_when_no_name_matches():
    cols = ["Mã KH", "col_a", "col_b"]
    assert cp.suggest_measure_column(cols) == "col_a"


def test_all_identifiers_still_returns_something():
    """Thà chạy trên cột kém còn hơn nổ — nhưng nguồn phải là fallback."""
    col, source = cp.resolve_measure_column(["Mã KH", "Số hoá đơn"])
    assert col == "Mã KH"
    assert source == cp.SOURCE_FALLBACK


def test_empty_candidates_returns_none():
    assert cp.suggest_measure_column([]) is None
    assert cp.resolve_measure_column([]) == (None, cp.SOURCE_FALLBACK)


def test_token_match_does_not_fire_on_substrings():
    """`ma` không được ăn 'email'/'format'; `id` không ăn 'provider'."""
    assert not cp.is_identifier_like("email")
    assert not cp.is_identifier_like("format_version")
    assert not cp.is_identifier_like("provider")
    assert cp.is_identifier_like("Mã KH")
    assert cp.is_identifier_like("customer_id")


def test_tie_inside_a_tier_keeps_original_column_order():
    """Cùng bậc nghĩa ⇒ giữ thứ tự gốc, để cùng dữ liệu cho cùng đáp án."""
    assert cp.suggest_measure_column(["Doanh thu", "Tổng tiền"]) == "Doanh thu"
    assert cp.suggest_measure_column(["Tổng tiền", "Doanh thu"]) == "Tổng tiền"


# ─── nguồn của cột ───────────────────────────────────────────────────

def test_user_choice_wins_over_heuristic():
    col, source = cp.resolve_measure_column(ONLINE_RETAIL_NUMERIC, "Quantity")
    assert col == "Quantity"
    assert source == cp.SOURCE_USER


def test_user_choice_of_missing_column_falls_back_to_heuristic():
    col, source = cp.resolve_measure_column(ONLINE_RETAIL_NUMERIC, "khong_ton_tai")
    assert col == "Price"
    assert source == cp.SOURCE_HEURISTIC


# ─── engine khai nguồn ───────────────────────────────────────────────

def _retail_df(n=60) -> pd.DataFrame:
    return pd.DataFrame({
        "InvoiceDate": pd.date_range("2026-01-01", periods=n, freq="D"),
        "Quantity": list(range(1, n + 1)),
        "Price": [10.0 + i for i in range(n)],
        "Customer ID": [1000 + i for i in range(n)],
    })


def _run(template: str, df: pd.DataFrame, config: dict) -> list[dict]:
    from ai_orchestrator.reasoning.legacy_analytics.engines.statistical import (
        StatisticalEngine,
    )
    engine = StatisticalEngine()
    return getattr(engine, f"_{template}")(df, config)


def test_time_series_measures_price_and_says_so():
    blocks = _run("time_series", _retail_df(), {})
    summary = next(b for b in blocks if b["id"] == "trend_summary")

    assert summary["data"]["target_col"] == "Price"
    assert summary["data"]["target_col_source"] == "heuristic"


def test_time_series_honours_the_user_column():
    blocks = _run("time_series", _retail_df(), {"target_col": "Quantity"})
    summary = next(b for b in blocks if b["id"] == "trend_summary")

    assert summary["data"]["target_col"] == "Quantity"
    assert summary["data"]["target_col_source"] == "user"


def test_distribution_and_anomaly_also_report_the_column():
    dist = next(b for b in _run("distribution", _retail_df(), {})
                if b["id"] == "dist_summary")
    anom = next(b for b in _run("anomaly", _retail_df(), {})
                if b["id"] == "anomaly_summary")

    assert dist["data"]["target_col"] == "Price"
    assert anom["data"]["target_col"] == "Price"
    assert dist["data"]["target_col_source"] == "heuristic"


# ─── registry params ─────────────────────────────────────────────────

def test_columns_from_df_groups_by_kind():
    cols = columns_from_df(_retail_df())

    assert cols["date"] == ["InvoiceDate"]
    assert set(cols["numeric"]) == {"Quantity", "Price", "Customer ID"}
    assert cols["text"] == []


def test_params_default_matches_what_the_engine_will_run():
    """Gợi ý trên form PHẢI trùng cột engine tự chọn — lệch là màn hình
    nói một đằng, kết quả chạy một nẻo."""
    cols = columns_from_df(_retail_df())
    params = params_for_template("time_series", cols)

    target = next(p for p in params if p["key"] == "target_col")
    engine_choice = next(
        b for b in _run("time_series", _retail_df(), {})
        if b["id"] == "trend_summary"
    )["data"]["target_col"]

    assert target["default"] == engine_choice == "Price"
    assert target["options"] == cols["numeric"]
    assert target["required"] is False


def test_params_include_date_axis_for_time_series():
    params = params_for_template("time_series", columns_from_df(_retail_df()))
    keys = [p["key"] for p in params]

    assert keys == ["target_col", "date_col"]
    assert next(p for p in params if p["key"] == "date_col")["default"] == "InvoiceDate"


def test_templates_without_params_return_empty_list():
    assert params_for_template("correlation", columns_from_df(_retail_df())) == []
    assert params_for_template("summary_stats", None) == []


def test_get_eligible_templates_carries_params():
    cols = columns_from_df(_retail_df())
    out = get_eligible_templates({"date", "decimal"}, "transaction_list", 60, cols)
    ts = next(t for t in out if t["template_id"] == "time_series")

    assert [p["key"] for p in ts["params"]] == ["target_col", "date_col"]


def test_get_eligible_templates_without_columns_keeps_old_shape():
    """Caller cũ (không truyền columns) không được đổi hành vi."""
    out = get_eligible_templates({"date", "decimal"}, "transaction_list", 60)

    assert all(t["params"] == [] for t in out)
    assert any(t["eligible"] for t in out)


def test_group_col_includes_numeric_identifier_columns():
    """Bắt khi chạy thật 20/09: `Customer ID` là cột SỐ nên không lọt
    vào danh sách text ⇒ gợi ý nhóm rơi vào `Invoice` (mã từng hoá đơn),
    cohort thành mỗi nhóm một dòng."""
    cols = columns_from_df(pd.DataFrame({
        "Invoice": ["INV1", "INV2"],
        "StockCode": ["A", "B"],
        "Customer ID": [17001, 17002],
        "Price": [10.0, 20.0],
        "InvoiceDate": pd.to_datetime(["2026-01-01", "2026-01-02"]),
    }))
    params = params_for_template("cohort", cols)
    group = next(p for p in params if p["key"] == "group_col")

    assert "Customer ID" in group["options"]
    assert group["default"] == "Customer ID"
    # Cột số KHÔNG phải mã thì không chen vào danh sách nhóm.
    assert "Price" not in group["options"]
