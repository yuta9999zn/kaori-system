"""
ML analysis engine — clustering, churn (RFM classification), regression.
Falls back gracefully to statistical methods when data is insufficient.
"""
import warnings
from typing import Any

import numpy as np
import pandas as pd
import structlog

from .. import fit_diagnostics, missing_data, scaling
from ..column_picker import (
    axis_meta, is_identifier_like, is_time_part, measure_unit,
    resolve_measure_column,
)

log = structlog.get_logger()

# Số dòng lấy mẫu để chấm độ tách nhóm. Không phải knob: 5.000 đủ để xếp
# hạng các k (đo đối chứng trên 20.000 dòng, lệch tối đa 0,0026 và thứ
# hạng không đổi), còn chấm đủ thì O(n²) — 53.628 dòng mất ~35s mỗi lần,
# nhân bảy lần quét k là ~4 phút.
_SILHOUETTE_SAMPLE = 5000


def _measure_columns(df: pd.DataFrame) -> list[str]:
    """Cột số ĐO LƯỜNG — đã loại mã/định danh và cột năm/tháng dạng số.

    W8: lỗ hổng W1 chỉ được vá ở `statistical.py`; `ml.py` vẫn lấy thẳng
    `select_dtypes(include="number")` nên phân nhóm khách hàng chạy trên
    `Invoice` và `Customer ID`, còn hồi quy lấy `num_cols[-1]` làm chỉ
    tiêu. Cùng một lớp lỗi "số đúng của đại lượng sai".
    """
    num_cols = df.select_dtypes(include="number").columns.tolist()
    return [
        c for c in num_cols
        if not is_identifier_like(str(c)) and not is_time_part(str(c))
    ]


# W14 — hai cột nói cùng một chuyện thì bảng "Tầm quan trọng biến" nói dối.
#
# Bảng tính thật hay có cả "Thành tiền" lẫn "Doanh thu", hoặc amount và
# amount_vnd — hai cột gần như trùng nhau. Hồi quy tuyến tính không biết
# chia phần ảnh hưởng cho cặp đó thế nào, nên nó chia TUỲ TIỆN. Dựng thử
# y phụ thuộc `thanh_tien` (0,10×) và `so_luong` (300×), thêm `doanh_thu`
# là bản sao 98% của `thanh_tien`, rồi chạy ba lần trên ba mẫu con:
#
#     lần 1: thanh_tien= 4%   doanh_thu=11%   so_luong=85%
#     lần 2: thanh_tien= 3%   doanh_thu=17%   so_luong=80%
#     lần 3: thanh_tien= 9%   doanh_thu= 6%   so_luong=85%
#
# Biến THỰC SỰ chi phối kết quả đọc ra chỉ 3-9%, và thứ hạng nhảy loạn
# giữa các lần. Người đọc kết luận "thành tiền hầu như không ảnh hưởng"
# — sai hoàn toàn. VIF của cặp đó: 9.679.
#
# VIF > 10 là quy ước thông dụng cho "đa cộng tuyến nặng". Hằng số.
_VIF_LIMIT = 10.0


def _vif(X: pd.DataFrame) -> dict[str, float]:
    """VIF từng cột theo ĐÚNG định nghĩa: hồi quy cột đó lên các cột còn
    lại, VIF = 1/(1−R²).

    Bản đầu tính qua `pinv` của ma trận tương quan cho gọn — và test bắt
    được ngay là nó BỎ SÓT ĐÚNG CA TỆ NHẤT: hai cột trùng khít làm ma
    trận suy biến, mà pseudo-inverse của ma trận suy biến lại cho ra số
    hữu hạn nhỏ. Định nghĩa gốc thì không có chỗ nào để trượt: trùng khít
    ⇒ R² = 1 ⇒ VIF vô cực.
    """
    vals = X.values.astype(float)
    out: dict[str, float] = {}
    for i, col in enumerate(X.columns):
        y = vals[:, i]
        others = np.delete(vals, i, axis=1)
        ss_tot = float(((y - y.mean()) ** 2).sum())
        if others.shape[1] == 0 or ss_tot <= 0:
            out[str(col)] = 1.0
            continue
        A = np.column_stack([others, np.ones(len(others))])
        coef, *_ = np.linalg.lstsq(A, y, rcond=None)
        ss_res = float(((y - A @ coef) ** 2).sum())
        r2 = 1.0 - ss_res / ss_tot
        out[str(col)] = float("inf") if r2 >= 1 - 1e-10 else 1.0 / max(1e-12, 1.0 - r2)
    return out


def _drop_collinear(X: pd.DataFrame) -> tuple[list[str], list[str]]:
    """``(cột giữ lại, câu giải thích cho từng cột đã bỏ)``.

    Bỏ dần cột có VIF cao nhất cho tới khi mọi cột dưới ngưỡng. Bỏ CỘT
    chứ không chỉ cảnh báo: cột trùng không mang thêm thông tin nào, giữ
    nó lại chỉ để bảng tầm quan trọng chia phần tuỳ tiện.
    """
    cols = [str(c) for c in X.columns]
    notes: list[str] = []
    while len(cols) > 1:
        vifs = _vif(X[cols])
        worst = max(vifs, key=vifs.get)
        if vifs[worst] <= _VIF_LIMIT:
            break
        others = [c for c in cols if c != worst]
        # Cột nào nó trùng nhất — để câu giải thích gọi đúng tên.
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            corrs = {c: abs(float(np.corrcoef(X[worst], X[c])[0, 1])) for c in others}
        twin = max(corrs, key=corrs.get) if corrs else None
        notes.append(
            f"Đã bỏ biến '{worst}' vì nó gần như trùng với '{twin}' "
            f"(giống nhau {corrs[twin]:.0%}) — hai cột nói cùng một chuyện. "
            f"Giữ cả hai thì mức đóng góp bị chia tuỳ tiện giữa chúng và cả "
            f"hai đều trông như không quan trọng."
            if twin else f"Đã bỏ biến '{worst}' vì trùng lặp với các biến khác."
        )
        cols = others
    return cols, notes


class MLEngine:
    def __init__(self, mode: str):
        self.mode = mode

    async def run(self, template_id: str, df: pd.DataFrame, config: dict) -> list[dict]:
        dispatch = {
            "clustering":     self._clustering,
            "churn":          self._churn,
            "regression":     self._regression,
        }
        fn = dispatch.get(template_id)
        if fn is None:
            raise ValueError(f"MLEngine({self.mode}) cannot handle: {template_id}")
        return fn(df, config)

    # ── clustering (K-means) ───────────────────────────────────────────────────
    def _clustering(self, df: pd.DataFrame, config: dict) -> list[dict]:
        from sklearn.cluster import KMeans
        from sklearn.decomposition import PCA
        from sklearn.metrics import silhouette_score

        num_cols = _measure_columns(df)
        if len(num_cols) < 2:
            raise ValueError(
                "Cần ≥2 cột số ĐO LƯỜNG để phân nhóm — sau khi loại các cột "
                "mã/định danh (mã KH, số hoá đơn, năm/tháng) thì không còn đủ."
            )

        # W12 — chỗ mất dòng nặng nhất toàn hệ thống: `dropna()` trên MỌI
        # cột số, nên một ô trống ở cột bất kỳ là mất cả dòng. Đo trên
        # bảng 5 cột thiếu 5% mỗi cột: 10.000 dòng vào còn 7.770 — mất
        # 22,3% mà thẻ kết quả chỉ ghi "rows_clustered: 7770".
        # Phân nhóm không cần đủ mọi biến, nên cột nào thiếu quá ngưỡng
        # thì BỎ CỘT để giữ dòng.
        X, missing = missing_data.prepare(df, num_cols, prune_columns=True)
        num_cols = missing.columns_used or num_cols
        if len(num_cols) < 2:
            raise ValueError(
                "Sau khi loại các cột thiếu quá nhiều dữ liệu thì không còn "
                "đủ 2 cột để phân nhóm.")
        if len(X) < 10:
            raise ValueError(
                f"Chỉ còn {len(X)} dòng có đủ dữ liệu ở các cột cần dùng "
                f"(cần ít nhất 10) — {missing.note}")

        # W10 — log1p cho cột tiền rồi RobustScaler. StandardScaler cũ
        # dùng mean/std, mà một khách VIP mua gấp 500 lần đủ thổi std
        # phình ra khiến toàn bộ khách còn lại bị ép vào một dải hẹp.
        scaled = scaling.robust_scale(X, num_cols)
        X_scaled = scaled.X

        # W9 — quét k thay vì chốt một giá trị. `min(4, n//10)` cũ không
        # nhìn dữ liệu, nên không ai biết 4 nhóm là đỉnh thật hay chỉ là
        # số mặc định; và một điểm silhouette đơn lẻ không nói được các
        # nhóm có tách thật hay đang chồng lấn.
        # `silhouette_score` là O(n²) — nó dựng ma trận khoảng cách từng
        # cặp. Đo thật: 5.000 dòng = 0,3s · 20.000 dòng = 4,8s. Ngoại suy
        # 53.628 dòng của Đồng Xanh ra ~35s MỘT LẦN, mà W9 quét k=2..8
        # tức BẢY lần ⇒ ~4 phút chỉ để chọn số nhóm; với 1 triệu dòng
        # (mức W5 vừa hỗ trợ) là hàng giờ. Đây là regression do chính W9
        # gây ra — trước đó chỉ gọi một lần.
        # Chấm điểm trên MẪU là đủ: ta chỉ cần so các k với nhau để chọn
        # đỉnh, không cần con số tuyệt đối chính xác tới số lẻ thứ ba.
        # `random_state` cố định nên cùng dữ liệu vẫn ra cùng đáp án.
        sil_sample = _SILHOUETTE_SAMPLE
        sampled = len(X) > sil_sample
        sil_kwargs = ({"sample_size": sil_sample, "random_state": 42}
                      if sampled else {})

        k_req = config.get("k")
        k_max = max(2, min(8, len(X) // 5))
        sweep: list[dict] = []
        best = None
        candidates = [int(k_req)] if k_req else list(range(2, k_max + 1))
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            for k_try in candidates:
                # Vẫn kẹp 2..8 như trước W9: k do người dùng gửi cũng phải
                # nằm trong khoảng đọc được (8 nhóm đã là nhiều với SME).
                k_try = max(2, min(int(k_try), 8, max(2, len(X) - 1)))
                km_try = KMeans(n_clusters=k_try, random_state=42, n_init=10)
                lbl = km_try.fit_predict(X_scaled)
                if len(set(lbl)) < 2:
                    continue
                s = float(silhouette_score(X_scaled, lbl, **sil_kwargs))
                sweep.append({"k": k_try, "silhouette": round(s, 3)})
                if best is None or s > best[1]:
                    best = (k_try, s, lbl)

        if best is None:
            raise ValueError("Không tách được nhóm nào từ dữ liệu này.")
        k, sil_raw, labels = best
        sil = round(float(sil_raw), 3)
        fit = fit_diagnostics.diagnose_clustering(
            best_k=k, best_silhouette=sil_raw, sweep=sweep,
        )

        result_df = X.copy()
        result_df["cluster"] = labels.astype(str)

        cluster_summary = (
            result_df.groupby("cluster")[num_cols]
            .mean()
            .round(2)
            .reset_index()
        )
        cluster_counts = (
            result_df["cluster"].value_counts().rename("count").reset_index()
        )
        cluster_counts.columns = ["cluster", "count"]

        # W8 — trục scatter phải là hai trục TÁCH NHÓM RÕ NHẤT, không
        # phải hai cột số đầu bảng. Với Online Retail thứ tự cột cho ra
        # trục hoành = `Invoice`: đám mây vô nghĩa, nhóm nhìn như trộn
        # lẫn dù phân nhóm chạy đúng. PCA trên ma trận ĐÃ chuẩn hoá lấy
        # đúng hai hướng biến thiên lớn nhất.
        pca = PCA(n_components=2, random_state=42)
        coords = pca.fit_transform(X_scaled)
        var_pct = [round(float(v), 4) for v in pca.explained_variance_ratio_]
        # Cột đóng góp nhiều nhất cho mỗi trục — để đặt TÊN trục bằng
        # ngôn ngữ nghiệp vụ thay vì "PC1"/"PC2" (tenet 7).
        axis_names = [
            str(num_cols[int(np.argmax(np.abs(pca.components_[i])))])
            for i in range(2)
        ]
        scatter_df = pd.DataFrame({
            "x": coords[:, 0], "y": coords[:, 1],
            "cluster": result_df["cluster"].values,
        })
        scatter_data = scatter_df.head(500).to_dict("records")

        return [
            {
                "id": "cluster_scatter",
                "type": "chart",
                "title": f"Phân nhóm ({k} nhóm)",
                "data_shape": "scatter_2d",
                "default_chart": "scatter",
                "data": scatter_data,
                "meta": axis_meta(
                    x_key="x", y_key="y",
                    x_label=f"Trục 1 — chủ yếu theo {axis_names[0]} "
                            f"({var_pct[0]:.0%} khác biệt)",
                    y_label=f"Trục 2 — chủ yếu theo {axis_names[1]} "
                            f"({var_pct[1]:.0%} khác biệt)",
                    y_unit="plain", x_unit="plain",
                ),
            },
            {
                "id": "cluster_summary",
                "type": "chart",
                "title": "Đặc điểm từng nhóm",
                "data_shape": "multi_dimensional",
                "default_chart": "radar",
                "data": cluster_summary.to_dict("records"),
                "meta": axis_meta(
                    x_key="cluster", y_key=str(num_cols[0]),
                    x_label="Nhóm", y_label="Giá trị trung bình",
                    y_unit="plain",
                ),
            },
            {
                "id": "cluster_sizes",
                "type": "chart",
                "title": "Kích thước nhóm",
                "data_shape": "categorical_count",
                "default_chart": "donut",
                "data": cluster_counts.to_dict("records"),
                "meta": axis_meta(
                    x_key="cluster", y_key="count",
                    x_label="Nhóm", y_label="Số dòng", y_unit="count",
                ),
            },
            {
                "id": "cluster_stats",
                "type": "stats_card",
                "title": "K-Means",
                "data": {
                    **fit,
                    "silhouette_score": sil,
                    "rows_clustered": len(X),
                    "columns_used": [str(c) for c in num_cols],
                    "silhouette_sampled_rows": sil_sample if sampled else len(X),
                    **scaled.as_meta(),
                    **missing.as_meta(),
                    # Mất quá nhiều dữ liệu thì kết quả không còn đại diện
                    # cho toàn bộ khách, dù các nhóm có tách rõ đến đâu.
                    **({"trustworthy": False,
                        "trust_note": missing.note} if missing.severe else {}),
                },
            },
        ]

    # ── churn (RFM + classifier) ───────────────────────────────────────────────
    def _churn(self, df: pd.DataFrame, config: dict) -> list[dict]:
        date_col = _find_date_col(df)
        cust_col = _find_col_by_name(df, ["customer_id", "customer_external_id",
                                          "ma_khach", "khach_hang_id"])
        val_col  = _find_col_by_name(df, ["amount", "so_tien", "revenue",
                                          "doanh_thu", "value"])
        if not date_col or not cust_col:
            raise ValueError("Cần cột customer_id và date cho Churn RFM.")

        df2 = df.copy()
        df2[date_col] = pd.to_datetime(df2[date_col], errors="coerce")
        df2 = df2.dropna(subset=[date_col])
        as_of = df2[date_col].max()

        # RFM computation
        rfm = df2.groupby(cust_col).agg(
            recency=(date_col, lambda x: (as_of - x.max()).days),
            frequency=(date_col, "count"),
            **({"monetary": (val_col, "sum")} if val_col else {}),
        ).reset_index()

        # RFM score (1-5 per dimension)
        for dim in ["recency", "frequency"] + (["monetary"] if val_col else []):
            labels = [5, 4, 3, 2, 1] if dim == "recency" else [1, 2, 3, 4, 5]
            try:
                scores = pd.qcut(rfm[dim], q=5, labels=labels, duplicates="drop")
            except ValueError:
                # Fewer than 5 unique values — assign neutral mid-score
                scores = pd.Series(3.0, index=rfm.index)
            rfm[f"{dim}_score"] = scores.astype(float).fillna(3)

        score_cols = [c for c in rfm.columns if c.endswith("_score")]
        rfm["rfm_total"] = rfm[score_cols].sum(axis=1)

        # Segment
        max_score = 5 * len(score_cols)
        rfm["churn_risk"] = rfm["rfm_total"].apply(
            lambda s: "Cao" if s <= max_score * 0.4
            else ("Trung bình" if s <= max_score * 0.65 else "Thấp")
        )

        # GĐ1c — thử model ML với backtest 2 cửa sổ thời gian; CHỈ thay
        # RFM khi thắng có ý nghĩa (tiêu chuẩn PHASE_JOURNAL). ML là
        # nâng cấp best-effort: lỗi/thiếu dữ liệu → giữ nguyên RFM.
        from . import churn_ml
        ml_out = None
        try:
            ml_out = churn_ml.backtest_and_score(
                df2, date_col=date_col, cust_col=cust_col, val_col=val_col)
        except Exception as exc:  # noqa: BLE001
            log.warning("churn_ml.failed", error=str(exc) or type(exc).__name__)
        method_label = "RFM heuristic"
        if ml_out and ml_out["report"]["method_used"] == "ml":
            ml_probs = ml_out["probs"].rename(columns={"churn_risk": "ml_risk"})
            rfm = rfm.merge(ml_probs, on=cust_col, how="left")
            rfm["churn_risk"] = rfm["ml_risk"].fillna(rfm["churn_risk"])
            method_label = "ML (logistic) — thắng backtest"

        risk_counts = rfm["churn_risk"].value_counts().rename("count").reset_index()
        risk_counts.columns = ["risk_level", "count"]

        rank_col = ("churn_probability"
                    if "churn_probability" in rfm.columns else "recency")
        at_risk_cols = ([cust_col, "recency", "frequency"]
                        + (["monetary"] if val_col else [])
                        + (["churn_probability"]
                           if "churn_probability" in rfm.columns else [])
                        + ["churn_risk"])
        at_risk = rfm[rfm["churn_risk"] == "Cao"].nlargest(
            20, rank_col
        )[at_risk_cols]

        # Block backtest cho SME: model nào đang dùng, thắng/thua bao nhiêu,
        # và QUAN TRỌNG NHẤT — nhãn nguy cơ này có đáng tin không.
        model_report = (ml_out["report"] if ml_out else {
            "method_used": "rfm",
            "trustworthy": None,
            "trust_note": ("Chưa kiểm chứng được độ tin cậy vì lịch sử mua "
                           "còn ngắn — nhóm nguy cơ dưới đây mới ở mức tham "
                           "khảo. Có thêm dữ liệu dài hơn, hệ thống sẽ tự "
                           "kiểm chứng và báo lại."),
            "reason": ("Chưa đủ lịch sử để kiểm chứng model ML (cần dữ "
                       "liệu dài ≥ 3× chu kỳ dự đoán) — dùng RFM heuristic."),
        })

        return [
            {
                "id": "risk_distribution",
                "type": "chart",
                "title": "Phân bố nguy cơ churn",
                "data_shape": "categorical_count",
                "default_chart": "donut",
                "data": risk_counts.to_dict("records"),
                "meta": axis_meta(
                    x_key="churn_risk", y_key="count",
                    x_label="Mức nguy cơ", y_label="Số khách hàng",
                    y_unit="count",
                ),
            },
            {
                "id": "model_report",
                "type": "stats_card",
                "title": "Kiểm chứng model dự đoán (backtest)",
                "data": model_report,
            },
            {
                "id": "at_risk_customers",
                "type": "chart",
                "title": "Khách hàng nguy cơ cao",
                "data_shape": "ranked_list",
                "default_chart": "horizontal_bar",
                "data": at_risk.to_dict("records"),
                "meta": axis_meta(
                    x_key=str(cust_col), y_key="churn_probability",
                    x_label="Khách hàng", y_label="Xác suất rời bỏ",
                    y_unit="ratio",
                ),
            },
            {
                "id": "rfm_scatter",
                "type": "chart",
                "title": "RFM — Recency vs Frequency",
                "data_shape": "scatter_2d",
                "default_chart": "scatter",
                "data": rfm[["recency", "frequency", "churn_risk"]].rename(
                    columns={"recency": "x", "frequency": "y",
                             "churn_risk": "cluster"}
                ).head(500).to_dict("records"),
                "meta": axis_meta(
                    x_key="x", y_key="y",
                    x_label="Số ngày kể từ lần mua gần nhất",
                    y_label="Số lần mua",
                    y_unit="count", x_unit="count",
                ),
            },
            {
                "id": "churn_summary",
                "type": "stats_card",
                "title": "Churn RFM",
                "data": {
                    "total_customers": len(rfm),
                    "high_risk": int((rfm["churn_risk"] == "Cao").sum()),
                    "medium_risk": int((rfm["churn_risk"] == "Trung bình").sum()),
                    "low_risk": int((rfm["churn_risk"] == "Thấp").sum()),
                    "as_of_date": str(as_of.date()),
                    "method": method_label,
                    # Cờ tin cậy đi kèm ngay khối tóm tắt — đây là chỗ SME
                    # đọc, không thể để họ chỉ thấy "219 khách nguy cơ CAO".
                    "trustworthy": model_report.get("trustworthy"),
                    "trust_note": model_report.get("trust_note"),
                },
            },
        ]

    # ── regression ────────────────────────────────────────────────────────────
    def _regression(self, df: pd.DataFrame, config: dict) -> list[dict]:
        from sklearn.ensemble import GradientBoostingRegressor
        from sklearn.linear_model import LinearRegression
        from sklearn.model_selection import train_test_split
        from sklearn.metrics import r2_score, mean_absolute_error

        num_cols = _measure_columns(df)
        if len(num_cols) < 2:
            raise ValueError(
                "Cần ≥2 cột số ĐO LƯỜNG cho hồi quy — sau khi loại các cột "
                "mã/định danh thì không còn đủ cột."
            )

        # W8 — `num_cols[-1]` (cột số CUỐI bảng) là đúng lớp lỗi mà W1 đã
        # diệt ở `statistical.py` nhưng chưa vá ở đây: dự báo rất chuẩn
        # cho một đại lượng không ai hỏi. Dùng chung bộ chọn cột.
        target, target_source = resolve_measure_column(num_cols, config.get("target_col"))
        features = [c for c in num_cols if c != target]
        if not features:
            raise ValueError("Không còn biến nào để giải thích chỉ tiêu này.")

        # W12 — chỉ tiêu là cột BẮT BUỘC (không có nó thì dòng đó không
        # dạy được gì cho mô hình), còn biến giải thích thiếu quá nhiều
        # thì bỏ biến đó đi hơn là bỏ hàng loạt dòng.
        _kept, missing = missing_data.prepare(
            df, features + [target], prune_columns=True, required=[target])
        features = [c for c in missing.columns_used if c != target]
        if not features:
            raise ValueError(
                "Sau khi loại các biến thiếu quá nhiều dữ liệu thì không còn "
                "biến nào để giải thích chỉ tiêu này.")
        X, y = _kept[features], _kept[target]

        # W14 — bỏ biến trùng lặp TRƯỚC khi fit, nếu không bảng "Tầm quan
        # trọng biến" sẽ chia phần tuỳ tiện giữa các cột nói cùng một chuyện.
        kept_features, collinear_notes = _drop_collinear(X)
        if collinear_notes:
            features = kept_features
            X = X[features]

        if len(X) < 20:
            raise ValueError(
                f"Chỉ còn {len(X)} dòng có đủ dữ liệu (cần ít nhất 20) — "
                f"{missing.note}")

        # W9 — cắt train/test theo THỜI GIAN khi dữ liệu có cột ngày.
        # `train_test_split` ngẫu nhiên trên dữ liệu chuỗi thời gian là rò
        # rỉ tương lai: mô hình học vài dòng tháng 12 rồi "dự báo" tháng
        # 6, r² đẹp giả và không tái lập được khi chạy thật.
        date_col = _find_date_col(df)
        split_basis = "ngẫu nhiên"
        cut = None
        if date_col is not None:
            order = pd.to_datetime(df.loc[X.index, date_col], errors="coerce")
            if order.notna().sum() >= len(X) * 0.8:
                ordered_idx = order.sort_values().index
                X, y = X.loc[ordered_idx], y.loc[ordered_idx]
                cut = fit_diagnostics.time_aware_split_index(len(X), 0.2)

        if cut is not None:
            X_train, X_test = X.iloc[:cut], X.iloc[cut:]
            y_train, y_test = y.iloc[:cut], y.iloc[cut:]
            split_basis = "theo thời gian (học quá khứ, kiểm chứng trên kỳ sau)"
        else:
            X_train, X_test, y_train, y_test = train_test_split(
                X, y, test_size=0.2, random_state=42
            )

        use_gbm = len(X) >= 200
        if use_gbm:
            # W9 — early stopping. GBM 100 cây trên 200 dòng gần như chắc
            # chắn thuộc lòng dữ liệu; `n_iter_no_change` cho nó tự dừng
            # khi tập kiểm chứng nội bộ hết cải thiện.
            model = GradientBoostingRegressor(
                n_estimators=300, random_state=42,
                validation_fraction=0.15, n_iter_no_change=15, tol=1e-4,
            )
            model.fit(X_train, y_train)
            preds = model.predict(X_test)
            preds_train = model.predict(X_train)
            importances = model.feature_importances_
            model_name = "GradientBoosting"
            model_detail = f"GradientBoosting — {model.n_estimators_} cây (tự dừng sớm)"
        else:
            # W10 — chuẩn hoá bền thay StandardScaler; và scaler giờ chỉ
            # dựng ở nhánh THỰC SỰ cần (trước đây nhánh GBM vẫn fit một
            # scaler rồi vứt đi vì cây không cần chuẩn hoá).
            from sklearn.preprocessing import RobustScaler
            scaler = RobustScaler()
            X_train_s = np.nan_to_num(scaler.fit_transform(X_train))
            X_test_s = np.nan_to_num(scaler.transform(X_test))
            model = LinearRegression()
            model.fit(X_train_s, y_train)
            preds = model.predict(X_test_s)
            preds_train = model.predict(X_train_s)
            importances = np.abs(model.coef_) / (np.abs(model.coef_).sum() + 1e-9)
            model_name = "LinearRegression"
            model_detail = "LinearRegression trên thang đo bền (RobustScaler)"

        r2  = round(float(r2_score(y_test, preds)), 4)
        mae = round(float(mean_absolute_error(y_test, preds)), 2)
        # W9 — r² trên TRAIN là con số thiếu trước đây; không có nó thì
        # học vẹt và học thiếu nhìn giống hệt nhau trên báo cáo.
        r2_train = float(r2_score(y_train, preds_train))
        fit = fit_diagnostics.diagnose_regression(
            r2_train=r2_train, r2_test=float(r2),
            n_train=len(X_train), n_features=len(features),
            model_name=model_name,
        )

        feature_imp = sorted(
            [{"feature": f, "importance": round(float(imp), 4)}
             for f, imp in zip(features, importances)],
            key=lambda x: x["importance"], reverse=True,
        )

        actual_vs_pred = [
            {"actual": round(float(a), 2), "predicted": round(float(p), 2)}
            for a, p in zip(y_test[:100], preds[:100])
        ]

        return [
            {
                "id": "feature_importance",
                "type": "chart",
                "title": "Tầm quan trọng biến",
                "data_shape": "ranked_list",
                "default_chart": "horizontal_bar",
                "data": feature_imp,
                "meta": axis_meta(
                    x_key="feature", y_key="importance",
                    x_label="Biến giải thích",
                    y_label="Mức đóng góp vào dự báo",
                    y_unit="ratio",
                ),
            },
            {
                "id": "actual_vs_predicted",
                "type": "chart",
                "title": "Thực tế vs Dự đoán",
                "data_shape": "scatter_2d",
                "default_chart": "scatter",
                "data": actual_vs_pred,
                "meta": axis_meta(
                    x_key="actual", y_key="predicted",
                    x_label=f"{target} — thực tế",
                    y_label=f"{target} — dự đoán",
                    y_unit=measure_unit(str(target)),
                    x_unit=measure_unit(str(target)),
                ),
            },
            {
                "id": "regression_summary",
                "type": "stats_card",
                "title": "Hồi quy",
                "data": {
                    "target": target,
                    # W1/W8 — nói rõ ai chọn chỉ tiêu này.
                    "target_col": target,
                    "target_col_source": target_source,
                    "features": [str(f) for f in features],
                    "r2_score": r2,
                    "mae": mae,
                    "train_size": len(X_train),
                    "test_size": len(X_test),
                    "split_basis": split_basis,
                    **fit,
                    **missing.as_meta(),
                    **({"collinear_note": " ".join(collinear_notes)}
                       if collinear_notes else {}),
                    # `model` giữ tên trần để hợp đồng ra FE không đổi;
                    # chi tiết cấu hình đi riêng ở `model_detail`.
                    "model": model_name,
                    "model_detail": model_detail,
                    **({"trustworthy": False,
                        "trust_note": missing.note + " " + fit["trust_note"]}
                       if missing.severe else {}),
                },
            },
        ]


# ── Helpers ───────────────────────────────────────────────────────────────────

def _find_date_col(df: pd.DataFrame) -> str | None:
    for col in df.columns:
        if df[col].dtype.name.startswith("datetime64"):
            return col
    candidates = ["date", "ngay", "ngày", "time", "created_at",
                  "order_date", "transaction_date"]
    for col in df.columns:
        if col.lower() in candidates:
            return col
    return None


def _find_col_by_name(df: pd.DataFrame, candidates: list[str]) -> str | None:
    for col in df.columns:
        if col.lower() in [c.lower() for c in candidates]:
            return col
    return None
