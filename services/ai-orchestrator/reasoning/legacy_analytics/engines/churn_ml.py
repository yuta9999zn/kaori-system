"""Churn ML + backtest theo thời gian (GĐ1c — PHASE_JOURNAL tiêu chuẩn).

Nguyên tắc:
- Nhãn tự suy từ giao dịch: churned = KHÔNG mua trong ``horizon`` ngày
  sau mốc cắt. Không cần khách gắn nhãn tay.
- Backtest 2 cửa sổ, không nhìn trộm tương lai:
      T1 = max_date - 2*H  → train (features@T1, nhãn từ (T1, T1+H])
      T2 = max_date - H    → test  (features@T2, nhãn từ (T2, max])
- So model (LogisticRegression + scaler) với baseline RFM trên CÙNG tập
  test bằng AUC; chỉ dùng ML khi thắng ≥ ``KAORI_CHURN_ML_MIN_EDGE``
  (mặc định 0.03) — thua hay dữ liệu mỏng thì giữ RFM và nói rõ lý do.
- Mọi ngưỡng qua env ``KAORI_CHURN_*`` đọc lúc gọi.
"""
from __future__ import annotations

import os
from typing import Optional

import numpy as np
import pandas as pd
import structlog

log = structlog.get_logger()


def _envf(name: str, default: float) -> float:
    try:
        return float(os.getenv(name, "") or default)
    except ValueError:
        return default


def _features(df: pd.DataFrame, date_col: str, cust_col: str,
              val_col: Optional[str], asof: pd.Timestamp) -> pd.DataFrame:
    """Đặc trưng hành vi tính từ giao dịch TRƯỚC ``asof`` (không rò rỉ)."""
    past = df[df[date_col] <= asof]
    grouped = past.groupby(cust_col)[date_col]
    feats = pd.DataFrame({
        "recency": (asof - grouped.max()).dt.days,
        "frequency": grouped.count(),
        "tenure_days": (asof - grouped.min()).dt.days,
    })
    # Nhịp mua trung bình — khách mua 1 lần: gap = tenure (thận trọng).
    feats["avg_gap_days"] = (
        feats["tenure_days"] / (feats["frequency"] - 1).clip(lower=1)
    )
    if val_col:
        feats["monetary"] = past.groupby(cust_col)[val_col].sum()
    return feats.fillna(0.0)


def _labels(df: pd.DataFrame, date_col: str, cust_col: str,
            asof: pd.Timestamp, horizon_days: float,
            index: pd.Index) -> pd.Series:
    horizon_end = asof + pd.Timedelta(days=horizon_days)
    future = df[(df[date_col] > asof) & (df[date_col] <= horizon_end)]
    active_future = set(future[cust_col].unique())
    return pd.Series([0 if c in active_future else 1 for c in index],
                     index=index, name="churned")


def _rfm_churn_score(feats: pd.DataFrame) -> pd.Series:
    """Baseline RFM y hệt heuristic template: qcut 1-5 mỗi chiều, tổng
    THẤP = nguy cơ cao → score churn = max_total - tổng."""
    dims = ["recency", "frequency"] + (["monetary"] if "monetary" in feats else [])
    total = pd.Series(0.0, index=feats.index)
    for dim in dims:
        labels = [5, 4, 3, 2, 1] if dim == "recency" else [1, 2, 3, 4, 5]
        try:
            scores = pd.qcut(feats[dim], q=5, labels=labels,
                             duplicates="drop").astype(float)
        except ValueError:
            scores = pd.Series(3.0, index=feats.index)
        total += scores.fillna(3.0)
    return 5.0 * len(dims) - total


def backtest_and_score(
    df: pd.DataFrame, *, date_col: str, cust_col: str,
    val_col: Optional[str] = None,
) -> Optional[dict]:
    """Backtest RFM vs ML; trả None khi dữ liệu không đủ 2 cửa sổ.

    Trả về::

        {"report": {method_used, auc_ml, auc_rfm, precision, recall,
                    n_train, n_test, horizon_days, reason},
         "probs": DataFrame[cust_col, churn_probability, churn_risk]  # khi dùng ML
        }
    """
    from sklearn.linear_model import LogisticRegression
    from sklearn.metrics import precision_score, recall_score, roc_auc_score
    from sklearn.pipeline import make_pipeline
    from sklearn.preprocessing import StandardScaler

    horizon = _envf("KAORI_CHURN_HORIZON_DAYS", 90)
    min_customers = int(_envf("KAORI_CHURN_MIN_CUSTOMERS", 50))
    min_edge = _envf("KAORI_CHURN_ML_MIN_EDGE", 0.03)

    df2 = df[[c for c in {date_col, cust_col, val_col} if c]].copy()
    df2[date_col] = pd.to_datetime(df2[date_col], errors="coerce")
    df2 = df2.dropna(subset=[date_col, cust_col])
    if df2.empty:
        return None

    max_date = df2[date_col].max()
    span_days = (max_date - df2[date_col].min()).days
    if span_days < 3 * horizon:
        log.info("churn_ml.decline.short_history",
                 span_days=span_days, need_days=3 * horizon)
        return None

    t1 = max_date - pd.Timedelta(days=2 * horizon)
    t2 = max_date - pd.Timedelta(days=horizon)

    feat_cols = ["recency", "frequency", "tenure_days", "avg_gap_days"] + (
        ["monetary"] if val_col else [])

    train_x = _features(df2, date_col, cust_col, val_col, t1)
    train_y = _labels(df2, date_col, cust_col, t1, horizon, train_x.index)
    test_x = _features(df2, date_col, cust_col, val_col, t2)
    test_y = _labels(df2, date_col, cust_col, t2, horizon, test_x.index)

    if (len(train_x) < min_customers or len(test_x) < min_customers
            or train_y.nunique() < 2 or test_y.nunique() < 2):
        log.info("churn_ml.decline.thin_data",
                 n_train=len(train_x), n_test=len(test_x))
        return None

    model = make_pipeline(
        StandardScaler(),
        LogisticRegression(max_iter=1000, random_state=42),
    )
    model.fit(train_x[feat_cols], train_y)
    ml_prob = model.predict_proba(test_x[feat_cols])[:, 1]
    auc_ml = float(roc_auc_score(test_y, ml_prob))
    auc_rfm = float(roc_auc_score(test_y, _rfm_churn_score(test_x)))
    ml_pred = (ml_prob >= 0.5).astype(int)
    precision = float(precision_score(test_y, ml_pred, zero_division=0))
    recall = float(recall_score(test_y, ml_pred, zero_division=0))

    use_ml = auc_ml >= auc_rfm + min_edge

    # Verify sống 11/08 (Superstore): cả hai cách đều AUC ~0.51 — ngang
    # tung đồng xu — mà UI vẫn khoe "219 khách nguy cơ CAO". Đo được thì
    # phải NÓI RA: dưới ngưỡng tin cậy, nhãn nguy cơ chỉ là tham khảo
    # (tinh thần |OR| + K-3: thà nhận không biết còn hơn để khách hành
    # động theo con số vô nghĩa).
    min_trust_auc = _envf("KAORI_CHURN_MIN_TRUST_AUC", 0.60)
    best_auc = max(auc_ml, auc_rfm)
    trustworthy = best_auc >= min_trust_auc
    trust_note = (
        f"Kiểm chứng trên {len(test_x)} khách: mô hình đoán đúng thứ tự "
        f"nguy cơ ở mức {best_auc:.0%} — đủ tin để hành động theo nhóm "
        f"nguy cơ cao."
        if trustworthy else
        f"Kiểm chứng trên {len(test_x)} khách cho thấy dữ liệu hiện tại "
        f"CHƯA đủ tín hiệu để dự báo khách rời bỏ (độ chính xác "
        f"{best_auc:.0%}, gần mức ngẫu nhiên 50%). Hãy xem nhóm nguy cơ "
        f"như thông tin tham khảo, đừng dùng làm căn cứ duy nhất — bổ "
        f"sung lịch sử mua dài hơn hoặc dữ liệu tương tác khách hàng để "
        f"cải thiện."
    )

    report = {
        "method_used": "ml" if use_ml else "rfm",
        "trustworthy": trustworthy,
        "trust_note": trust_note,
        "auc_ml": round(auc_ml, 4),
        "auc_rfm": round(auc_rfm, 4),
        "precision": round(precision, 4),
        "recall": round(recall, 4),
        "n_train": int(len(train_x)),
        "n_test": int(len(test_x)),
        "horizon_days": int(horizon),
        "reason": (
            f"Model ML thắng backtest (AUC {auc_ml:.2f} vs RFM {auc_rfm:.2f}) "
            f"trên {len(test_x)} khách kiểm chứng — dùng ML xếp nguy cơ."
            if use_ml else
            f"RFM giữ nguyên: ML chưa thắng đủ rõ (AUC {auc_ml:.2f} vs "
            f"RFM {auc_rfm:.2f}, cần hơn ≥ {min_edge:.02f})."
        ),
    }
    out: dict = {"report": report}

    if use_ml:
        # Retrain trên cửa sổ mới nhất có nhãn (T2) rồi chấm HIỆN TẠI.
        model.fit(test_x[feat_cols], test_y)
        now_x = _features(df2, date_col, cust_col, val_col, max_date)
        prob_now = model.predict_proba(now_x[feat_cols])[:, 1]
        p_high = _envf("KAORI_CHURN_ML_P_HIGH", 0.66)
        p_med = _envf("KAORI_CHURN_ML_P_MED", 0.33)
        probs = pd.DataFrame({
            cust_col: now_x.index,
            "churn_probability": np.round(prob_now, 4),
        })
        probs["churn_risk"] = np.where(
            prob_now >= p_high, "Cao",
            np.where(prob_now >= p_med, "Trung bình", "Thấp"))
        out["probs"] = probs
    return out
