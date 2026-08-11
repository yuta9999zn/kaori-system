"""GĐ1c — churn ML + backtest (PHASE_JOURNAL tiêu chuẩn: model đo được,
train/test split THEO THỜI GIAN, chỉ thay RFM khi thắng có ý nghĩa).

Nhãn tự suy từ chính giao dịch: churned = không mua trong horizon sau
mốc cắt. Backtest 2 cửa sổ: train tại T1 = max-2H, đánh giá tại
T2 = max-H — không nhìn trộm tương lai.
"""
from __future__ import annotations

import numpy as np
import pandas as pd
import pytest

from ai_orchestrator.reasoning.legacy_analytics.engines import churn_ml
from ai_orchestrator.reasoning.legacy_analytics.engines.ml import MLEngine


def _synthetic_transactions(n_loyal=120, n_churny=120, seed=7) -> pd.DataFrame:
    """2 năm giao dịch tuần suất khác nhau: nhóm 'churny' mua thưa dần rồi
    ngừng hẳn — pattern học được; nhóm loyal mua đều tới cuối."""
    rng = np.random.default_rng(seed)
    rows = []
    end = pd.Timestamp("2026-06-30")
    start = end - pd.Timedelta(days=730)
    for i in range(n_loyal):
        cust = f"LOY-{i:04d}"
        t = start + pd.Timedelta(days=int(rng.integers(0, 30)))
        while t <= end:
            rows.append((cust, t, float(rng.uniform(50, 500))))
            t += pd.Timedelta(days=int(rng.integers(7, 21)))
    for i in range(n_churny):
        cust = f"CHU-{i:04d}"
        # ngừng mua ở một điểm ngẫu nhiên trong nửa sau
        stop = start + pd.Timedelta(days=int(rng.integers(300, 640)))
        t = start + pd.Timedelta(days=int(rng.integers(0, 30)))
        while t <= stop:
            rows.append((cust, t, float(rng.uniform(50, 500))))
            t += pd.Timedelta(days=int(rng.integers(20, 60)))
    df = pd.DataFrame(rows, columns=["customer_external_id", "date", "revenue"])
    return df.sample(frac=1, random_state=seed).reset_index(drop=True)


def test_backtest_reports_both_aucs_on_learnable_data():
    df = _synthetic_transactions()
    out = churn_ml.backtest_and_score(
        df, date_col="date", cust_col="customer_external_id", val_col="revenue")
    assert out is not None
    report = out["report"]
    assert report["n_train"] >= 50 and report["n_test"] >= 50
    assert 0.5 < report["auc_ml"] <= 1.0, "pattern học được mà AUC không hơn ngẫu nhiên"
    assert 0.0 < report["auc_rfm"] <= 1.0
    assert report["horizon_days"] > 0
    assert report["method_used"] in ("ml", "rfm")


def test_backtest_declines_on_insufficient_history():
    # Chỉ 30 ngày dữ liệu — không đủ 2 cửa sổ horizon.
    df = pd.DataFrame({
        "customer_external_id": ["a", "b", "c"] * 5,
        "date": pd.date_range("2026-06-01", periods=15, freq="D"),
        "revenue": [100.0] * 15,
    })
    assert churn_ml.backtest_and_score(
        df, date_col="date", cust_col="customer_external_id",
        val_col="revenue") is None


def test_scores_cover_all_active_customers_when_ml_used():
    df = _synthetic_transactions()
    out = churn_ml.backtest_and_score(
        df, date_col="date", cust_col="customer_external_id", val_col="revenue")
    assert out is not None
    if out["report"]["method_used"] == "ml":
        probs = out["probs"]
        assert set(probs.columns) >= {"customer_external_id",
                                      "churn_probability", "churn_risk"}
        assert probs["churn_probability"].between(0, 1).all()
        assert set(probs["churn_risk"].unique()) <= {"Cao", "Trung bình", "Thấp"}


@pytest.mark.asyncio
async def test_churn_template_emits_model_report_block():
    df = _synthetic_transactions()
    blocks = await MLEngine(mode="classification").run("churn", df, {})
    by_id = {b["id"]: b for b in blocks}
    assert "model_report" in by_id, "thiếu block backtest cho SME"
    data = by_id["model_report"]["data"]
    assert "method_used" in data and "auc_ml" in data and "auc_rfm" in data
    # Các block cũ vẫn nguyên (contract additive).
    for legacy in ("risk_distribution", "at_risk_customers", "churn_summary"):
        assert legacy in by_id


def test_low_auc_marks_prediction_untrustworthy():
    """Verify sống 11/08 trên Superstore: RFM lẫn ML đều AUC ~0.51 (ngang
    tung đồng xu) nhưng UI vẫn khoe '219 khách nguy cơ CAO'. Khi backtest
    nói mô hình không dự báo được, report PHẢI hạ cờ tin cậy + nói bằng
    tiếng người — không để khách hành động theo nhãn vô nghĩa (|OR|, K-3).
    """
    rng = np.random.default_rng(3)
    rows = []
    end = pd.Timestamp("2026-06-30")
    start = end - pd.Timedelta(days=900)
    # Mua HOÀN TOÀN ngẫu nhiên → không có tín hiệu nào học được.
    for i in range(200):
        cust = f"RND-{i:04d}"
        for _ in range(int(rng.integers(3, 12))):
            t = start + pd.Timedelta(days=int(rng.integers(0, 900)))
            rows.append((cust, t, float(rng.uniform(10, 200))))
    df = pd.DataFrame(rows, columns=["customer_external_id", "date", "revenue"])

    out = churn_ml.backtest_and_score(
        df, date_col="date", cust_col="customer_external_id", val_col="revenue")
    assert out is not None
    report = out["report"]
    assert report["trustworthy"] is False
    assert report["method_used"] == "rfm"
    assert "tham khảo" in report["trust_note"]


def test_learnable_data_is_marked_trustworthy():
    df = _synthetic_transactions()
    out = churn_ml.backtest_and_score(
        df, date_col="date", cust_col="customer_external_id", val_col="revenue")
    assert out["report"]["trustworthy"] is True
    assert out["report"]["trust_note"]


@pytest.mark.asyncio
async def test_churn_summary_carries_trust_flag():
    """Khối tóm tắt (cái SME đọc) phải mang cờ tin cậy, không chỉ block ẩn."""
    rng = np.random.default_rng(11)
    rows = []
    end = pd.Timestamp("2026-06-30")
    start = end - pd.Timedelta(days=900)
    for i in range(200):
        for _ in range(int(rng.integers(3, 12))):
            rows.append((f"RND-{i:04d}",
                         start + pd.Timedelta(days=int(rng.integers(0, 900))),
                         float(rng.uniform(10, 200))))
    df = pd.DataFrame(rows, columns=["customer_external_id", "date", "revenue"])

    blocks = await MLEngine(mode="classification").run("churn", df, {})
    summary = next(b for b in blocks if b["id"] == "churn_summary")["data"]
    assert summary["trustworthy"] is False
    assert "tham khảo" in summary["trust_note"]
