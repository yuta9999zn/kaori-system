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


# Ngưỡng nhãn RFM — template churn (ml.py) dùng CHUNG, để "nhóm Cao" mà
# backtest đo đúng là nhóm Cao khách thấy trên màn.
RFM_HIGH_SHARE = 0.4    # tổng điểm ≤ 40% mức tối đa → Cao
RFM_MED_SHARE = 0.65    # ≤ 65% → Trung bình, còn lại Thấp


def rfm_risk_label(total: float, max_score: float) -> str:
    if total <= max_score * RFM_HIGH_SHARE:
        return "Cao"
    if total <= max_score * RFM_MED_SHARE:
        return "Trung bình"
    return "Thấp"


RFM_NEUTRAL_SCORE = 3.0  # chiều không đo được (toàn NaN / mọi khách như nhau)


def rfm_quintile_score(values: pd.Series, *, higher_is_better: bool) -> pd.Series:
    """Điểm 1-5 theo vị trí phần trăm của khách trong phân phối một chiều.

    Trước đây dùng ``pd.qcut(q=5, labels=5 nhãn, duplicates="drop")``. Khi một
    giá trị chiếm quá 20% (72% khách mua đúng 1 lần, 72% không có giá trị —
    dữ liệu M&A Kaori Partners 21/11/2026), qcut gộp mép bin, số nhãn không
    còn khớp, ném ``ValueError`` → MỌI khách nhận điểm trung tính 3 cho chiều
    đó. Hai chiều thoái hoá thì tổng thấp nhất là 3+3+1 = 7, cao hơn ngưỡng
    "Cao" 6 → về cấu trúc không ai bị xếp nguy cơ Cao.

    Nay xếp hạng phần trăm, khách bằng điểm nhau lấy hạng TRUNG BÌNH
    (``method="average"``): hai khách giống hệt luôn cùng điểm (cách sửa phổ
    biến ``rank(method="first")`` chia điểm theo thứ tự dòng — 1.964 nhóm khách
    giống hệt bị chấm khác nhau trên dữ liệu thật), và trên dữ liệu không
    trùng nhiều thì kết quả vẫn là ngũ phân vị như cũ.
    """
    pct = values.rank(method="average", ascending=higher_is_better, pct=True)
    if values.nunique(dropna=True) <= 1:
        # Ai cũng như nhau thì chiều này không phân biệt được ai — trung tính,
        # thay vì đẩy cả tập về một đầu thang.
        return pd.Series(RFM_NEUTRAL_SCORE, index=values.index)
    return np.ceil(pct * 5).clip(1, 5).fillna(RFM_NEUTRAL_SCORE)


def rfm_dimension_scores(feats: pd.DataFrame) -> dict[str, pd.Series]:
    """Điểm 1-5 cho từng chiều RFM có mặt. Recency: càng lâu chưa mua càng
    thấp điểm; frequency/monetary: càng nhiều càng cao điểm."""
    dims = ["recency", "frequency"] + (["monetary"] if "monetary" in feats else [])
    return {dim: rfm_quintile_score(feats[dim], higher_is_better=dim != "recency")
            for dim in dims}


def _rfm_total(feats: pd.DataFrame) -> tuple[pd.Series, float]:
    """Tổng điểm RFM y hệt template churn và mức tối đa. Tổng THẤP = nguy cơ
    cao."""
    scores = rfm_dimension_scores(feats)
    total = pd.Series(0.0, index=feats.index)
    for s in scores.values():
        total += s
    return total, 5.0 * len(scores)


def _flag_metrics(y: pd.Series, flagged: np.ndarray) -> dict:
    """Precision/recall của NHÓM BỊ GẮN "Cao" — thứ khách hành động theo.

    Không ai bị gắn cờ thì precision không xác định → None (không phải 0:
    0% nghĩa là "cảnh báo toàn sai", khác hẳn "không cảnh báo ai").
    """
    truth = y.to_numpy() == 1
    n_flag = int(flagged.sum())
    hits = int((flagged & truth).sum())
    churned = int(truth.sum())
    return {
        "precision": round(hits / n_flag, 4) if n_flag else None,
        "recall": round(hits / churned, 4) if churned else None,
        "flagged_share": round(n_flag / len(y), 4) if len(y) else None,
    }


DECLINE_NOTE = ("Chưa kiểm chứng được độ tin cậy — nhóm nguy cơ dưới đây "
                 "mới ở mức tham khảo.")


def _declined(kind: str, reason: str, **facts) -> dict:
    """Không backtest được: giữ RFM và nói ĐÚNG lý do (trước đây mọi trường
    hợp đều bị báo là "lịch sử còn ngắn", kể cả khi thiếu khách)."""
    return {"report": {
        "method_used": "rfm", "trustworthy": None, "declined": kind,
        "trust_note": DECLINE_NOTE, "reason": reason, **facts,
    }}


def _one_outcome(y: pd.Series) -> Optional[str]:
    if y.nunique() >= 2:
        return None
    return "rời đi" if int(y.iloc[0]) == 1 else "vẫn quay lại mua"


def backtest_and_score(
    df: pd.DataFrame, *, date_col: str, cust_col: str,
    val_col: Optional[str] = None,
) -> dict:
    """Backtest RFM vs ML.

    Trả về::

        {"report": {method_used, trustworthy, trust_note, reason,
                    auc_ml, auc_rfm, churn_rate_test,
                    precision_ml, recall_ml, flagged_share_ml,
                    precision_rfm, recall_rfm, flagged_share_rfm,
                    data_start, train_cutoff, test_cutoff, data_end,
                    n_train, n_test, horizon_days, min_edge, min_trust_auc},
         "probs": DataFrame[cust_col, churn_probability, churn_risk]  # khi dùng ML
        }

    Precision/recall đo trên nhóm mỗi cách gắn "Cao" (RFM: tổng điểm ≤
    ``RFM_HIGH_SHARE``; ML: xác suất ≥ ``KAORI_CHURN_ML_P_HIGH``) — đúng
    nhóm khách sẽ hành động theo. Không backtest được thì ``report`` có
    ``declined`` ∈ {short_history, few_customers, one_outcome} + lý do.
    """
    from sklearn.linear_model import LogisticRegression
    from sklearn.metrics import roc_auc_score
    from sklearn.pipeline import make_pipeline
    from sklearn.preprocessing import StandardScaler

    horizon = _envf("KAORI_CHURN_HORIZON_DAYS", 90)
    min_customers = int(_envf("KAORI_CHURN_MIN_CUSTOMERS", 50))
    min_edge = _envf("KAORI_CHURN_ML_MIN_EDGE", 0.03)
    p_high = _envf("KAORI_CHURN_ML_P_HIGH", 0.66)
    p_med = _envf("KAORI_CHURN_ML_P_MED", 0.33)

    df2 = df[[c for c in {date_col, cust_col, val_col} if c]].copy()
    df2[date_col] = pd.to_datetime(df2[date_col], errors="coerce")
    df2 = df2.dropna(subset=[date_col, cust_col])

    need_days = int(3 * horizon)
    span_days = (int((df2[date_col].max() - df2[date_col].min()).days)
                 if not df2.empty else 0)
    if span_days < need_days:
        log.info("churn_ml.decline.short_history",
                 span_days=span_days, need_days=need_days)
        return _declined(
            "short_history",
            f"Lịch sử mua mới có {span_days} ngày; cần ít nhất {need_days} "
            f"ngày (3 chu kỳ dự báo {int(horizon)} ngày) để vừa học vừa "
            f"kiểm chứng trên giai đoạn mô hình chưa từng thấy.",
            span_days=span_days, need_days=need_days,
            horizon_days=int(horizon))

    max_date = df2[date_col].max()
    t1 = max_date - pd.Timedelta(days=2 * horizon)
    t2 = max_date - pd.Timedelta(days=horizon)

    feat_cols = ["recency", "frequency", "tenure_days", "avg_gap_days"] + (
        ["monetary"] if val_col else [])

    train_x = _features(df2, date_col, cust_col, val_col, t1)
    train_y = _labels(df2, date_col, cust_col, t1, horizon, train_x.index)
    test_x = _features(df2, date_col, cust_col, val_col, t2)
    test_y = _labels(df2, date_col, cust_col, t2, horizon, test_x.index)

    sizes = {"n_train": int(len(train_x)), "n_test": int(len(test_x))}
    if len(train_x) < min_customers or len(test_x) < min_customers:
        log.info("churn_ml.decline.thin_data", **sizes)
        return _declined(
            "few_customers",
            f"Mới có {len(train_x)} khách ở giai đoạn học và {len(test_x)} "
            f"khách ở giai đoạn kiểm chứng; cần ít nhất {min_customers} "
            f"khách mỗi giai đoạn để con số kiểm chứng có ý nghĩa.",
            min_customers=min_customers, **sizes)
    for phase, y in (("học", train_y), ("kiểm chứng", test_y)):
        outcome = _one_outcome(y)
        if outcome:
            log.info("churn_ml.decline.one_outcome", phase=phase, **sizes)
            return _declined(
                "one_outcome",
                f"Ở giai đoạn {phase}, mọi khách đều {outcome} — không có "
                f"hai nhóm để phân biệt nên không đo được mô hình đoán "
                f"đúng hay sai.",
                **sizes)

    model = make_pipeline(
        StandardScaler(),
        LogisticRegression(max_iter=1000, random_state=42),
    )
    model.fit(train_x[feat_cols], train_y)
    ml_prob = model.predict_proba(test_x[feat_cols])[:, 1]
    rfm_total, rfm_max = _rfm_total(test_x)
    auc_ml = float(roc_auc_score(test_y, ml_prob))
    auc_rfm = float(roc_auc_score(test_y, rfm_max - rfm_total))
    ml_flags = _flag_metrics(test_y, ml_prob >= p_high)
    rfm_flags = _flag_metrics(
        test_y, (rfm_total <= rfm_max * RFM_HIGH_SHARE).to_numpy())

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
        # Tỉ lệ rời bỏ THẬT trong kỳ kiểm chứng = mức "đoán bừa". Thiếu nó
        # thì precision 97% nghe như giỏi, dù 97% khách vốn đã rời đi.
        "churn_rate_test": round(float(test_y.mean()), 4),
        **{f"{k}_ml": v for k, v in ml_flags.items()},
        **{f"{k}_rfm": v for k, v in rfm_flags.items()},
        # Mốc thời gian: học = đặc trưng tới train_cutoff, nhãn (train_cutoff,
        # test_cutoff]; kiểm chứng = đặc trưng tới test_cutoff, nhãn
        # (test_cutoff, data_end].
        "data_start": str(df2[date_col].min().date()),
        "train_cutoff": str(t1.date()),
        "test_cutoff": str(t2.date()),
        "data_end": str(max_date.date()),
        **sizes,
        "horizon_days": int(horizon),
        "min_edge": min_edge,
        "min_trust_auc": min_trust_auc,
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
        probs = pd.DataFrame({
            cust_col: now_x.index,
            "churn_probability": np.round(prob_now, 4),
        })
        probs["churn_risk"] = np.where(
            prob_now >= p_high, "Cao",
            np.where(prob_now >= p_med, "Trung bình", "Thấp"))
        out["probs"] = probs
    return out
