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
    out = churn_ml.backtest_and_score(
        df, date_col="date", cust_col="customer_external_id",
        val_col="revenue")
    # W4: không còn trả None — nói rõ lý do để màn backtest hiện đúng.
    report = out["report"]
    assert report["declined"] == "short_history"
    assert report["method_used"] == "rfm" and report["trustworthy"] is None
    assert report["span_days"] == 14 and report["need_days"] == 270
    assert "14 ngày" in report["reason"] and "270" in report["reason"]
    assert "probs" not in out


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


# ─── W4 · màn backtest: report phải đủ số cho bảng RFM | ML ─────────────

def _report(df=None, **kw):
    df = _synthetic_transactions() if df is None else df
    return churn_ml.backtest_and_score(
        df, date_col="date", cust_col="customer_external_id",
        val_col="revenue", **kw)["report"]


def test_report_has_flag_metrics_for_both_methods_and_base_rate():
    """Trước W4 precision/recall chỉ của ML (ngưỡng 0,5 — không phải nhóm
    nào khách thấy) và không có tỉ lệ rời bỏ thật để so: precision 97,6%
    của run M&A nghe giỏi, nhưng không biết 'đoán bừa' được bao nhiêu."""
    r = _report()
    assert "precision" not in r and "recall" not in r
    for m in ("ml", "rfm"):
        for k in ("precision", "recall", "flagged_share"):
            v = r[f"{k}_{m}"]
            assert v is None or 0.0 <= v <= 1.0, (k, m, v)
    assert 0.0 < r["churn_rate_test"] < 1.0
    assert r["min_edge"] == 0.03 and r["min_trust_auc"] == 0.60


def test_rfm_flag_matches_the_high_risk_label_customers_see():
    """Nhóm RFM được kiểm chứng PHẢI là nhóm 'Cao' trên màn (cùng ngưỡng
    rfm_risk_label), không phải một ngưỡng riêng của backtest."""
    df = _synthetic_transactions()
    r = _report(df)
    df2 = df.assign(date=pd.to_datetime(df["date"]))
    t2 = pd.Timestamp(r["test_cutoff"])
    feats = churn_ml._features(df2, "date", "customer_external_id",
                               "revenue", t2)
    total, max_score = churn_ml._rfm_total(feats)
    labels = total.apply(lambda s: churn_ml.rfm_risk_label(s, max_score))
    assert r["flagged_share_rfm"] == round(float((labels == "Cao").mean()), 4)


def test_windows_are_ordered_and_one_horizon_apart():
    r = _report()
    start, t1, t2, end = (pd.Timestamp(r[k]) for k in
                          ("data_start", "train_cutoff", "test_cutoff", "data_end"))
    assert start < t1 < t2 < end
    assert (t2 - t1).days == r["horizon_days"] == (end - t2).days


def test_precision_is_none_when_nobody_is_flagged(monkeypatch):
    """Không gắn cờ ai ≠ cảnh báo toàn sai: phải là None, không phải 0."""
    monkeypatch.setenv("KAORI_CHURN_ML_P_HIGH", "1.01")
    r = _report()
    assert r["flagged_share_ml"] == 0.0
    assert r["precision_ml"] is None
    assert r["recall_ml"] == 0.0


def test_declines_with_few_customers_says_so(monkeypatch):
    monkeypatch.setenv("KAORI_CHURN_MIN_CUSTOMERS", "5000")
    r = _report()
    assert r["declined"] == "few_customers"
    assert r["min_customers"] == 5000 and r["n_test"] > 0
    assert "lịch sử" not in r["reason"], "lý do sai kiểu cũ: thiếu khách ≠ lịch sử ngắn"


def test_declines_when_everyone_churns_in_test_window():
    """60 khách mua tới ngày 100/150 rồi ngừng; 1 khách mới mua đúng ngày
    300 làm dài lịch sử. Kỳ kiểm chứng (210, 300]: cả 60 khách đều rời đi
    → không có hai nhóm để đo."""
    base = pd.Timestamp("2026-01-01")
    rows = []
    for i in range(60):
        last = 100 if i % 2 else 150
        for d in range(0, last + 1, 10):
            rows.append((f"C{i:03d}", base + pd.Timedelta(days=d), 100.0))
    rows.append(("NEW", base + pd.Timedelta(days=300), 100.0))
    df = pd.DataFrame(rows, columns=["customer_external_id", "date", "revenue"])
    r = _report(df)
    assert r["declined"] == "one_outcome"
    assert "kiểm chứng" in r["reason"] and "rời đi" in r["reason"]


@pytest.mark.asyncio
async def test_backtest_crash_is_reported_as_error_not_short_history(monkeypatch):
    def boom(*a, **k):
        raise RuntimeError("x")
    monkeypatch.setattr(churn_ml, "backtest_and_score", boom)
    blocks = await MLEngine(mode="classification").run(
        "churn", _synthetic_transactions(), {})
    data = next(b for b in blocks if b["id"] == "model_report")["data"]
    assert data["declined"] == "error"
    assert "lỗi" in data["reason"] and "lịch sử" not in data["reason"]


# ── Điểm RFM 1-5 khi dữ liệu trùng nhiều (phát hiện 21/11/2026) ──────────────

def test_rfm_scores_survive_a_dimension_dominated_by_one_value():
    """72% khách mua 1 lần + 72% không có giá trị: qcut cũ ném ValueError →
    mọi khách 3 điểm ở 2 chiều → tổng thấp nhất 7 > ngưỡng Cao 6."""
    from ai_orchestrator.reasoning.legacy_analytics.engines import churn_ml
    n = 1000
    rng = np.random.default_rng(7)
    one_timer = np.arange(n) < 720
    feats = pd.DataFrame({
        "recency": rng.integers(0, 2000, n),
        "frequency": np.where(one_timer, 1, rng.integers(2, 20, n)),
        "monetary": np.where(one_timer, 0.0, rng.uniform(1, 1e6, n)),
    })
    total, max_score = churn_ml._rfm_total(feats)
    labels = total.apply(lambda s: churn_ml.rfm_risk_label(s, max_score))
    assert (labels == "Cao").any()
    # Khách mua nhiều lần phải được điểm tần suất cao hơn khách mua 1 lần.
    freq = churn_ml.rfm_quintile_score(feats["frequency"], higher_is_better=True)
    assert freq[~one_timer].min() > freq[one_timer].max()


def test_rfm_identical_customers_always_get_identical_scores():
    from ai_orchestrator.reasoning.legacy_analytics.engines import churn_ml
    feats = pd.DataFrame({"recency": [30] * 50 + list(range(50)),
                          "frequency": [1] * 50 + list(range(1, 51)),
                          "monetary": [0.0] * 50 + list(range(50))})
    total, _ = churn_ml._rfm_total(feats)
    assert total.iloc[:50].nunique() == 1


def test_rfm_scores_are_quintiles_on_untied_data_and_neutral_when_all_equal():
    from ai_orchestrator.reasoning.legacy_analytics.engines import churn_ml
    s = pd.Series(np.arange(1000, dtype=float))
    up = churn_ml.rfm_quintile_score(s, higher_is_better=True)
    assert up.value_counts().to_dict() == {1.0: 200, 2.0: 200, 3.0: 200, 4.0: 200, 5.0: 200}
    down = churn_ml.rfm_quintile_score(s, higher_is_better=False)
    assert down.iloc[0] == 5.0 and down.iloc[-1] == 1.0  # recency: lâu nhất = 1
    flat = churn_ml.rfm_quintile_score(pd.Series([4.0] * 10), higher_is_better=True)
    assert (flat == churn_ml.RFM_NEUTRAL_SCORE).all()
