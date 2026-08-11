"""
Finding #7 (Kaggle Superstore, 11/08) — scorecard chỉ chấm được 2/7 chiều
trên dữ liệu bán lẻ EN chuẩn. Ba root cause:

  1. ``purpose`` không detect được → completeness/uniqueness N/A ngay.
  2. Vocab drift: consistency/accuracy check ``dtype in ("amount",
     "amount_vnd")`` nhưng Stage-2 emit ``numeric``; cột tiền nhận diện
     theo canonical NAME (revenue/amount/cost/...) mới đúng.
  3. Vocab drift: integrity/required đòi ``customer_id`` trong khi
     dictionary canonical là ``customer_external_id``.

Chuẩn nghiệm thu GĐ1a (PHASE_JOURNAL): đủ 7/7 chiều trên chính shape
Superstore; chiều nào N/A phải có issue ``DIM_NOT_APPLICABLE`` nói lý
do — không im lặng null.

(Ghi chú: phần "mojibake" của finding #7 là FALSE POSITIVE — DB lưu
UTF-8 chuẩn, lỗi ở console cp1252 khi xem. Không cần fix code.)
"""
from __future__ import annotations

import pandas as pd
import pytest

from data_plane.silver.quality import compute_scorecard


def _superstore_df(n: int = 40) -> tuple[pd.DataFrame, dict]:
    """Shape đúng như Silver của Kaggle Superstore sau confirm schema."""
    df = pd.DataFrame({
        "ref":                  range(1, n + 1),
        "order_id":             [f"CA-2017-{i//2:05d}" for i in range(n)],  # có trùng (1 đơn nhiều dòng)
        "date":                 pd.date_range("2017-01-01", periods=n, freq="7D"),
        "ship_date":            pd.date_range("2017-01-04", periods=n, freq="7D"),
        "customer_external_id": [f"CG-{1000 + i % 15}" for i in range(n)],
        "name":                 ["Nguyen Van A"] * n,
        "segment":              ["Consumer", "Corporate"] * (n // 2),
        "state":                ["Kentucky"] * n,
        "postal_code":          ["42420"] * n,
        "product":              ["Bush Somerset Bookcase"] * n,
        "revenue":              [261.96 + i for i in range(n)],
    })
    data_types = {
        "ref": "numeric", "order_id": "text", "date": "date",
        "ship_date": "date", "customer_external_id": "text",
        "name": "text", "segment": "category", "state": "text",
        "postal_code": "text", "product": "text", "revenue": "numeric",
    }
    return df, data_types


def test_superstore_shape_scores_at_least_five_dims():
    df, data_types = _superstore_df()
    card = compute_scorecard(df, data_types, purpose=None)
    dims = card["dimensions"]
    scored = [k for k, v in dims.items() if v is not None]
    # 7 chiều: chỉ integrity được phép N/A (chưa truyền master) —
    # còn lại PHẢI chấm được trên shape giao dịch chuẩn này.
    for dim in ("completeness", "validity", "uniqueness",
                "consistency", "timeliness", "accuracy"):
        assert dims[dim] is not None, f"{dim} vẫn N/A — vocab/purpose chưa align"
    assert len(scored) >= 6


def test_na_dimension_carries_explanation_issue():
    df, data_types = _superstore_df()
    card = compute_scorecard(df, data_types, purpose=None)
    na_dims = {k for k, v in card["dimensions"].items() if v is None}
    explained = {i["dim"] for i in card["issues"]
                 if i["code"] == "DIM_NOT_APPLICABLE"}
    assert na_dims == explained, (
        f"chiều N/A không có lý do: {na_dims - explained}")


def test_purpose_inferred_for_transaction_shape():
    """Không có purpose từ Stage 2 nhưng có ngày + tiền + mã khách →
    coi như transaction_list để completeness/uniqueness chấm được."""
    df, data_types = _superstore_df()
    card = compute_scorecard(df, data_types, purpose=None)
    # completeness chấm trên nhóm cột thay thế: customer_external_id ~
    # customer_id, date ~ transaction_date, revenue ~ amount — full data
    # → điểm 1.0.
    assert card["dimensions"]["completeness"] == pytest.approx(1.0)


def test_consistency_flags_negative_money_by_canonical_name():
    df, data_types = _superstore_df()
    df.loc[3, "revenue"] = -50.0
    card = compute_scorecard(df, data_types, purpose=None)
    codes = {i["code"] for i in card["issues"]}
    assert "CONSISTENCY_NEGATIVE_AMOUNT" in codes
    assert card["dimensions"]["consistency"] is not None
    assert card["dimensions"]["consistency"] < 1.0


def test_integrity_scores_with_customer_external_id_master():
    df, data_types = _superstore_df()
    known = {f"CG-{1000 + i}" for i in range(10)}  # thiếu 5 mã cuối
    card = compute_scorecard(df, data_types, purpose=None,
                             existing_customer_ids=known)
    assert card["dimensions"]["integrity"] is not None
    assert card["dimensions"]["integrity"] < 1.0


def test_legacy_amount_dtype_vocab_still_works():
    """Đường cũ (dtype='amount', purpose truyền sẵn) không được vỡ."""
    df = pd.DataFrame({
        "customer_id":      ["a", "b", "c"],
        "transaction_date": pd.to_datetime(["2026-08-01"] * 3),
        "amount":           [100.0, 200.0, -5.0],
        "transaction_id":   ["t1", "t2", "t3"],
    })
    data_types = {"customer_id": "text", "transaction_date": "date",
                  "amount": "amount", "transaction_id": "text"}
    card = compute_scorecard(df, data_types, purpose="transaction_list")
    assert card["dimensions"]["completeness"] is not None
    assert card["dimensions"]["uniqueness"] == pytest.approx(1.0)
    codes = {i["code"] for i in card["issues"]}
    assert "CONSISTENCY_NEGATIVE_AMOUNT" in codes
