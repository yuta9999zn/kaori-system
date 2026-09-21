"""
Statistical analysis engine — summary_stats, time_series, distribution,
correlation, anomaly. No ML dependencies.
"""
import warnings
from typing import Any

import numpy as np

from ..column_picker import axis_meta, measure_unit, resolve_measure_column
from .. import missing_data, outliers
import pandas as pd
import structlog

log = structlog.get_logger()

# Finding #8 — cột định danh không phải số đo. Tên canonical hay gặp
# (khớp language_dictionary) + hậu tố mã.
_ID_COLUMN_NAMES = frozenset({"ref", "postal_code", "phone"})
_ID_COLUMN_SUFFIXES = ("_id", "_code", "_no", "_number")


def _is_identifier_column(name: str, series: pd.Series) -> bool:
    """Định danh: theo TÊN (ref/postal_code/…_id) hoặc theo GIÁ TRỊ —
    cột integer mà mọi giá trị đều khác nhau là khoá dòng, không phải
    đại lượng (doanh thu float all-unique vẫn là số đo, không dính)."""
    lname = name.lower()
    if lname in _ID_COLUMN_NAMES or lname.endswith(_ID_COLUMN_SUFFIXES):
        return True
    non_null = series.dropna()
    if len(non_null) >= 10 and pd.api.types.is_integer_dtype(series):
        return non_null.nunique() == len(non_null)
    return False


# W13 — "trung bình" nói dối trên phân phối lệch.
#
# Đo trên chính 53.628 dòng đang nằm trong hệ thống: trung bình 359,65 ·
# trung vị 196,35 · CHỈ 29% dòng ở trên mức "trung bình". Nói "mỗi đơn
# trung bình 360đ" là sai với 71% số đơn — mà đó lại là con số màn
# "Thống kê mô tả" đem đi vẽ biểu đồ.
#
# Doanh thu, giá trị đơn, số lượng mua đều lệch phải: nhiều giá trị nhỏ,
# ít giá trị rất lớn. Trung bình bị nhóm lớn kéo lên khỏi chỗ đông người,
# còn trung vị thì không. Đây KHÔNG phải chuyện ngoại lai (W7 lo phần
# đó) — dữ liệu sạch hoàn toàn vẫn lệch, vì bản chất nghiệp vụ là vậy.
#
# |độ lệch| > 1 là quy ước thông dụng cho "lệch mạnh". Hằng số, không
# phải knob: không khách hàng nào có ý kiến khác về con số này.
_SKEW_STRONG = 1.0


def _shape(series: pd.Series) -> dict:
    """Trung bình của cột này có đại diện được không?"""
    s = pd.to_numeric(series, errors="coerce").dropna()
    if len(s) < 8:
        return {}
    mean, median = float(s.mean()), float(s.median())
    skew = float(s.skew()) if len(s) > 2 else 0.0
    above = float((s > mean).mean())
    strong = abs(skew) > _SKEW_STRONG

    if not strong:
        note = ("Phân phối khá cân đối — trung bình và trung vị nói cùng "
                "một chuyện, dùng con số nào cũng được.")
    elif skew > 0:
        note = (f"Phân phối LỆCH PHẢI: nhiều giá trị nhỏ, ít giá trị rất lớn. "
                f"Trung bình ({mean:,.0f}) bị nhóm lớn kéo lên, chỉ {above:.0%} "
                f"số dòng đạt tới mức đó — nên trung vị ({median:,.0f}) mới là "
                f"mức 'điển hình'. Dùng trung bình để nói 'mỗi đơn khoảng bao "
                f"nhiêu' là nói sai với phần đông.")
    else:
        note = (f"Phân phối LỆCH TRÁI: trung bình ({mean:,.0f}) bị nhóm giá trị "
                f"thấp kéo xuống dưới mức điển hình — dùng trung vị "
                f"({median:,.0f}) thì đúng hơn.")

    # `skew` và `share_above_mean` KHÔNG ra thẻ: độ lệch là thuật ngữ
    # thống kê người đọc không dùng, còn tỉ lệ đã nằm sẵn trong câu note.
    # Chúng đi ra qua `full` cho bảng thống kê và cho code.
    return {
        "card": {
            "mean_is_representative": not strong,   # phán quyết, quét mắt là thấy
            "shape_note": note,                     # lý do
        },
        "skew": round(skew, 2),
        "share_above_mean": round(above, 4),
    }


class StatisticalEngine:
    async def run(self, template_id: str, df: pd.DataFrame, config: dict) -> list[dict]:
        dispatch = {
            "summary_stats":  self._summary_stats,
            "time_series":    self._time_series,
            "distribution":   self._distribution,
            "correlation":    self._correlation,
            "anomaly":        self._anomaly,
            "cohort":         self._cohort,
            "bank_classify":  self._bank_classify,
        }
        fn = dispatch.get(template_id)
        if fn is None:
            raise ValueError(f"StatisticalEngine cannot handle: {template_id}")
        return fn(df, config)

    # ── summary_stats ──────────────────────────────────────────────────────────
    def _summary_stats(self, df: pd.DataFrame, config: dict) -> list[dict]:
        num_cols = df.select_dtypes(include="number").columns.tolist()
        # Finding #8 (11/08): "trung bình mã bưu điện" là noise — loại cột
        # định danh khỏi thống kê, theo tên canonical + theo giá trị.
        num_cols = [c for c in num_cols if not _is_identifier_column(c, df[c])]
        if not num_cols:
            raise ValueError(
                "Không tìm thấy cột số ĐO LƯỜNG để thống kê — các cột số "
                "trong dữ liệu đều là mã/định danh (ref, mã đơn, mã bưu điện…)."
            )

        desc = df[num_cols].describe().T.reset_index()
        desc.columns = ["column", "count", "mean", "std", "min",
                        "p25", "median", "p75", "max"]

        # Round floats for clean display
        for col in ["mean", "std", "min", "p25", "median", "p75", "max"]:
            desc[col] = desc[col].round(2)

        # W13 — cột nào lệch mạnh thì trung bình của nó không đại diện.
        shapes = {c: _shape(df[c]) for c in num_cols}
        desc["do_lech"] = [shapes[c].get("skew") for c in desc["column"]]
        skewed = [c for c in num_cols
                  if shapes[c] and not shapes[c]["card"]["mean_is_representative"]]

        return [
            {
                "id": "stats_table",
                "type": "chart",
                "title": "Thống kê mô tả",
                "data_shape": "ranked_list",
                "default_chart": "horizontal_bar",
                "data": desc.to_dict("records"),
                # W13 — biểu đồ đổi từ `mean` sang `median`. Trên 53.628
                # dòng thật, trung bình 359,65 vs trung vị 196,35 và chỉ
                # 29% dòng đạt tới mức trung bình: cột vẽ bằng trung bình
                # là cột cao hơn thực tế của phần đông. Bảng bên dưới vẫn
                # có đủ cả hai nên không mất thông tin nào.
                "meta": axis_meta(
                    x_key="column", y_key="median",
                    x_label="Cột dữ liệu", y_label="Giá trị trung vị",
                    y_unit="plain",  # nhiều cột khác đơn vị chung một trục
                ),
            },
            {
                "id": "summary_card",
                "type": "stats_card",
                "title": "Tổng quan",
                "data": {
                    "total_rows": len(df),
                    "numeric_columns": len(num_cols),
                    "null_rate": round(df.isnull().mean().mean(), 3),
                    **({"skewed_columns": skewed,
                        "shape_note": (
                            "Các cột này lệch mạnh nên TRUNG BÌNH của chúng "
                            "không phải mức điển hình — biểu đồ ở trên vẽ "
                            "theo trung vị, bảng có đủ cả hai để đối chiếu."
                        )} if skewed else {}),
                },
            },
        ]

    # ── time_series ────────────────────────────────────────────────────────────
    def _time_series(self, df: pd.DataFrame, config: dict) -> list[dict]:
        date_col = _find_col(df, "datetime64")
        num_cols = df.select_dtypes(include="number").columns.tolist()
        if date_col is None or not num_cols:
            raise ValueError("Cần cột ngày và ít nhất 1 cột số.")

        target, target_source = resolve_measure_column(num_cols, config.get("target_col"))
        granularity = config.get("granularity", "monthly")
        freq = {"daily": "D", "weekly": "W", "monthly": "ME"}.get(granularity, "ME")

        # W12 — loại dòng thiếu dữ liệu thì phải NÓI RA. Cả hai cột đây
        # đều bắt buộc (không có ngày hoặc không có số thì dòng đó thật
        # sự không xếp vào kỳ nào được), nên không bỏ cột.
        df2, missing = missing_data.prepare(df, [date_col, target])
        df2 = df2.copy()
        df2[date_col] = pd.to_datetime(df2[date_col], errors="coerce")
        df2 = df2.dropna(subset=[date_col])
        ts = df2.set_index(date_col).resample(freq)[target].sum().reset_index()
        ts.columns = ["date", "value"]
        ts["date"] = ts["date"].dt.strftime("%Y-%m-%d")

        # MoM delta
        ts["delta_pct"] = ts["value"].pct_change().round(4)

        # W7 — xu hướng đo HAI cách rồi đối chiếu. Bình phương tối thiểu
        # (polyfit) phạt bình phương sai số nên một kỳ cực đoan đủ lật dấu
        # "tăng"/"giảm"; Theil–Sen lấy trung vị độ dốc từng cặp nên không.
        # Lệch dấu ⇒ hướng đi đang do ngoại lai vẽ, phải nói ra (K-3).
        if len(ts) >= 2:
            x = np.arange(len(ts))
            slope = float(np.polyfit(x, ts["value"].values, 1)[0])
            robust_slope = outliers.theil_sen_slope(ts["value"].values)
            trend_reliable, trend_warning = outliers.trend_agreement(slope, robust_slope)
            basis = slope if trend_reliable else robust_slope
            trend_label = "tăng" if basis > 0 else "giảm" if basis < 0 else "ổn định"
        else:
            slope = robust_slope = 0.0
            trend_label = "ổn định"
            trend_reliable, trend_warning = True, None

        # Các kỳ cực đoan — đánh dấu để vẽ, KHÔNG xoá khỏi tổng (một
        # tháng lễ bán gấp năm lần là thật; bỏ đi thì tổng thiếu tiền).
        # Chuỗi đã gộp theo kỳ vốn ngắn — 6 tháng dữ liệu là 6 điểm, dưới
        # sàn mặc định 8 nên trước đây một tháng gõ thừa số 0 lọt lưới
        # (bắt được khi chạy thật trên dữ liệu Đồng Xanh).
        period_outliers = outliers.detect(ts["value"], min_n=5)
        ts["is_outlier"] = period_outliers.mask.astype(bool).tolist()

        forecast_days = config.get("forecast_days", 30)

        return [
            {
                "id": "trend_line",
                "type": "chart",
                "title": f"Xu hướng {target}",
                "data_shape": "time_series",
                "default_chart": "area",
                "data": ts.to_dict("records"),
                "meta": axis_meta(
                    x_key="date", y_key="value",
                    x_label="Kỳ", y_label=str(target),
                    y_unit=measure_unit(str(target)),
                    x_unit="date",
                ),
            },
            {
                "id": "trend_summary",
                "type": "stats_card",
                "title": "Xu hướng",
                "data": {
                    "trend": trend_label,
                    "slope_per_period": round(slope, 2),
                    # W7 — độ dốc bền với ngoại lai, đặt cạnh để so.
                    "robust_slope_per_period": round(robust_slope, 2),
                    "trend_reliable": trend_reliable,
                    "trend_warning": trend_warning,
                    "outlier_periods": period_outliers.n_outliers,
                    "outlier_method": period_outliers.method,
                    "periods_analysed": len(ts),
                    "forecast_horizon_days": forecast_days,
                    # W1 — nói rõ đang đo cột nào và ai chọn cột đó, để
                    # nhận xét + màn kết quả không trình bày một con số
                    # đúng của đại lượng sai như đợt thử 15/08.
                    "target_col": target,
                    "target_col_source": target_source,
                    **missing.as_meta(),
                },
            },
        ]

    # ── distribution ───────────────────────────────────────────────────────────
    def _distribution(self, df: pd.DataFrame, config: dict) -> list[dict]:
        num_cols = df.select_dtypes(include="number").columns.tolist()
        if not num_cols:
            raise ValueError("Không tìm thấy cột số.")

        target, target_source = resolve_measure_column(num_cols, config.get("target_col"))
        _kept, missing = missing_data.prepare(df, [target])
        series = _kept[target]
        if series.empty:
            raise ValueError(
                f"Cột '{target}' không có giá trị nào — toàn bộ dòng đều trống ở cột này.")

        # Histogram buckets (Freedman–Diaconis-ish: 10 bins default)
        n_bins = config.get("n_bins", 10)
        counts, edges = np.histogram(series, bins=n_bins)
        buckets = [
            {
                "label": f"{edges[i]:.1f}–{edges[i+1]:.1f}",
                "count": int(counts[i]),
            }
            for i in range(len(counts))
        ]

        # W7 — MỘT chính sách ngoại lai cho cả hệ thống, thay ngưỡng
        # 1.5×IQR riêng ở đây. Trước W7 mỗi bước một ngưỡng nên Bước 3
        # báo "đã sạch" còn bước này liệt kê cả trăm ngoại lệ.
        report = outliers.detect(df[target])
        # Khối này là `ranked_list` nên mỗi thanh cần một NHÃN. Trước đây
        # chỉ trả đúng một cột giá trị, nên biểu đồ lấy chính con số làm
        # nhãn trục tung: nhìn thấy "-168469.6" ở cả hai trục — chạy thật
        # trên dữ liệu Đồng Xanh mới lộ ra. Nhãn theo VỊ TRÍ DÒNG để người
        # đọc lần ngược về đúng dòng trong bảng.
        _out = (
            df.loc[report.mask, [target]]
            .assign(_rank=lambda d: pd.to_numeric(d[target], errors="coerce").abs())
            .sort_values("_rank", ascending=False)
            .drop(columns="_rank")
            .head(20)
        )
        outliers_df = pd.DataFrame({
            "label": [f"Dòng {int(i) + 1}" for i in _out.index],
            str(target): _out[target].values,
        })
        unit = measure_unit(str(target))
        q1, q3 = series.quantile(0.25), series.quantile(0.75)

        return [
            {
                "id": "histogram",
                "type": "chart",
                "title": f"Phân phối {target}",
                "data_shape": "categorical_count",
                "default_chart": "bar",
                "data": buckets,
                "meta": axis_meta(
                    x_key="label", y_key="count",
                    x_label=f"Khoảng giá trị — {target}", y_label="Số dòng",
                    y_unit="count", x_unit=unit,
                ),
            },
            {
                "id": "outliers",
                "type": "chart",
                "title": f"Giá trị cực đoan ({report.method.upper()})",
                "data_shape": "ranked_list",
                "default_chart": "horizontal_bar",
                "data": outliers_df.to_dict("records"),
                "meta": axis_meta(
                    x_key="label", y_key=str(target),
                    x_label="Vị trí dòng trong dữ liệu",
                    y_label=str(target), y_unit=unit,
                ),
            },
            {
                "id": "dist_summary",
                "type": "stats_card",
                "title": "Phân phối",
                "data": {
                    "q1": round(float(q1), 2),
                    "median": round(float(series.median()), 2),
                    "q3": round(float(q3), 2),
                    **report.as_meta(),
                    **missing.as_meta(),
                    **_shape(df[target]).get("card", {}),
                    "target_col": target,
                    "target_col_source": target_source,
                },
            },
        ]

    # ── correlation ────────────────────────────────────────────────────────────
    def _correlation(self, df: pd.DataFrame, config: dict) -> list[dict]:
        num_cols = df.select_dtypes(include="number").columns.tolist()
        # W8 — cột định danh KHÔNG phải đại lượng. Trước đây ma trận
        # tương quan có cả `Invoice` và `Customer ID`: "mã hoá đơn tương
        # quan 0,9 với doanh thu" chỉ nói lên hoá đơn được đánh số tăng
        # dần. Bộ lọc này đã có ở _summary_stats, giờ dùng chung.
        num_cols = [c for c in num_cols if not _is_identifier_column(c, df[c])]
        if len(num_cols) < 2:
            raise ValueError(
                "Cần ít nhất 2 cột số ĐO LƯỜNG để tính tương quan — sau khi "
                "loại các cột mã/định danh thì không còn đủ cột."
            )

        corr = df[num_cols].corr(method="pearson").round(3)
        # W7 — Spearman đi kèm để phát hiện hệ số do ngoại lai dựng lên.
        # Pearson đo quan hệ TUYẾN TÍNH trên giá trị thô nên một điểm cực
        # đoan kéo được r lên 0,9 từ đám mây vô hướng; Spearman đo trên
        # THỨ HẠNG nên miễn nhiễm. Hai số lệch nhiều = đừng tin Pearson.
        spearman = df[num_cols].corr(method="spearman").round(3)

        # Flatten to list of pairs
        pairs = []
        seen = set()
        for c1 in num_cols:
            for c2 in num_cols:
                if c1 != c2 and (c2, c1) not in seen:
                    pr = float(corr.loc[c1, c2])
                    sr = float(spearman.loc[c1, c2])
                    pairs.append({
                        "col_a": c1, "col_b": c2,
                        "pearson_r": pr,
                        "spearman_r": sr,
                        # Lệch >0,3 giữa hai thước đo là dấu hiệu kinh điển
                        # của quan hệ do ngoại lai/phi tuyến dựng lên.
                        "outlier_driven": bool(abs(pr - sr) > 0.3),
                    })
                    seen.add((c1, c2))
        # Xếp theo Spearman: chọn cặp để vẽ scatter mà dùng Pearson thì
        # đúng vào cái bẫy trên — cặp "mạnh nhất" hoá ra là cặp bẩn nhất.
        pairs.sort(key=lambda x: abs(x["spearman_r"]), reverse=True)

        # Scatter for top pair
        top = pairs[0] if pairs else None
        scatter_data = []
        if top:
            scatter_data = df[[top["col_a"], top["col_b"]]].dropna().rename(
                columns={top["col_a"]: "x", top["col_b"]: "y"}
            ).head(500).to_dict("records")

        # Heatmap matrix
        heatmap_data = [
            {"row": c1, "col": c2, "value": corr.loc[c1, c2]}
            for c1 in num_cols for c2 in num_cols
        ]

        return [
            {
                "id": "correlation_heatmap",
                "type": "chart",
                "title": "Ma trận tương quan",
                "data_shape": "scatter_2d",
                "default_chart": "heatmap",
                "data": heatmap_data,
                # W6 — heatmap FE đọc meta.x_axis/y_axis/value; khối này
                # trước đây gửi {"columns": [...]} nên renderer rơi về
                # mặc định cohort/period/retention và vẽ ra bảng rỗng.
                "meta": {
                    "x_axis": "col", "y_axis": "row", "value": "value",
                    "x_label": "Cột", "y_label": "Cột", "y_unit": "ratio",
                    "value_format": "signed_ratio",
                },
            },
            {
                "id": "top_pairs",
                "type": "chart",
                "title": "Cặp tương quan mạnh nhất",
                "data_shape": "ranked_list",
                "default_chart": "horizontal_bar",
                "data": [
                    {"name": f"{p['col_a']} ↔ {p['col_b']}",
                     "value": p["spearman_r"],
                     "pearson_r": p["pearson_r"],
                     "outlier_driven": p["outlier_driven"]}
                    for p in pairs[:10]
                ],
                "meta": axis_meta(
                    x_key="name", y_key="value",
                    x_label="Cặp cột", y_label="Hệ số tương quan (Spearman)",
                    y_unit="ratio",
                ),
            },
            {
                "id": "scatter_top",
                "type": "chart",
                "title": f"Scatter: {top['col_a']} vs {top['col_b']}" if top else "Scatter",
                "data_shape": "scatter_2d",
                "default_chart": "scatter",
                "data": scatter_data,
                "meta": axis_meta(
                    x_key="x", y_key="y",
                    x_label=str(top["col_a"]) if top else "x",
                    y_label=str(top["col_b"]) if top else "y",
                    y_unit=measure_unit(str(top["col_b"])) if top else "plain",
                    x_unit=measure_unit(str(top["col_a"])) if top else "plain",
                ),
            },
            {
                "id": "correlation_summary",
                "type": "stats_card",
                "title": "Tương quan",
                "data": {
                    "columns_analysed": len(num_cols),
                    "top_pair": f"{top['col_a']} ↔ {top['col_b']}" if top else None,
                    "top_spearman_r": top["spearman_r"] if top else None,
                    "top_pearson_r": top["pearson_r"] if top else None,
                    "outlier_driven_pairs": sum(1 for p in pairs if p["outlier_driven"]),
                    "note": (
                        "Một số cặp có Pearson lệch nhiều so với Spearman — hệ số "
                        "của chúng nhiều khả năng do vài điểm cực đoan dựng lên, "
                        "không phải quan hệ chung. Đã xếp hạng theo Spearman."
                        if any(p["outlier_driven"] for p in pairs) else
                        "Pearson và Spearman thống nhất — quan hệ không bị vài "
                        "điểm cực đoan chi phối."
                    ),
                },
            },
        ]

    # ── anomaly ────────────────────────────────────────────────────────────────
    def _anomaly(self, df: pd.DataFrame, config: dict) -> list[dict]:
        num_cols = df.select_dtypes(include="number").columns.tolist()
        if not num_cols:
            raise ValueError("Không có cột số để detect bất thường.")

        target, target_source = resolve_measure_column(num_cols, config.get("target_col"))
        _kept, missing = missing_data.prepare(df, [target])
        series = _kept[target]
        if series.empty:
            raise ValueError(
                f"Cột '{target}' không có giá trị nào — toàn bộ dòng đều trống ở cột này.")

        # W7 — bỏ z-score mean/std. Doanh thu / số lượng lệch phải nặng,
        # mà mean và std đều bị CHÍNH ngoại lai kéo đi: một giá trị 9.999
        # thổi std phình lên tới mức nó tự chui xuống dưới ngưỡng z của
        # mình (masking), còn cụm bình thường thì bị gắn cờ oan. Chính
        # sách chung dùng MAD — bền vì dựa trên trung vị.
        report = outliers.detect(df[target])
        anomaly_mask = report.mask
        centre = float(series.median())
        spread = float((series - centre).abs().median()) or 1.0

        anomalies = df.loc[anomaly_mask, [target]].copy()
        # Vẫn gọi là z_score để hợp đồng dữ liệu ra FE không đổi, nhưng
        # đây là modified z-score (theo MAD), không phải z của mean/std.
        anomalies["z_score"] = (
            0.6745 * (pd.to_numeric(anomalies[target], errors="coerce") - centre).abs() / spread
        ).round(2)
        anomalies = anomalies.sort_values("z_score", ascending=False)
        # Mức nghiêm trọng neo theo NGƯỠNG PHÁT HIỆN chứ không phải con số
        # cứng: đổi `KAORI_OUTLIER_MAD_Z` thì ba bậc vẫn giữ đúng tỉ lệ.
        thr = outliers.mad_z_threshold()
        anomalies["severity"] = anomalies["z_score"].apply(
            lambda z: "critical" if z > thr * 2.0
            else "high" if z > thr * 1.4 else "medium"
        )

        date_col = _find_col(df, "datetime64")
        timeline_data = []
        if date_col:
            timeline_df = df[[date_col, target]].copy()
            timeline_df["is_anomaly"] = anomaly_mask.values
            timeline_df[date_col] = pd.to_datetime(
                timeline_df[date_col], errors="coerce"
            ).dt.strftime("%Y-%m-%d")
            timeline_data = timeline_df.dropna(
                subset=[date_col]
            ).to_dict("records")

        severity_counts = anomalies["severity"].value_counts().to_dict()

        return [
            {
                "id": "anomaly_table",
                "type": "chart",
                "title": f"Điểm bất thường — {target}",
                "data_shape": "ranked_list",
                "default_chart": "horizontal_bar",
                "data": anomalies.reset_index(drop=True).head(50).to_dict("records"),
                "meta": axis_meta(
                    x_key=str(target), y_key="z_score",
                    x_label=str(target), y_label="Mức lệch (theo MAD)",
                    y_unit="plain", x_unit=measure_unit(str(target)),
                ),
            },
            {
                "id": "anomaly_timeline",
                "type": "chart",
                "title": "Timeline bất thường",
                "data_shape": "time_series",
                "default_chart": "line",
                "data": timeline_data,
                "meta": axis_meta(
                    x_key=str(date_col) if date_col else "date",
                    y_key=str(target),
                    x_label="Ngày", y_label=str(target),
                    y_unit=measure_unit(str(target)), x_unit="date",
                ),
            },
            {
                "id": "anomaly_summary",
                "type": "stats_card",
                "title": "Tổng kết bất thường",
                "data": {
                    "target_col": target,
                    "target_col_source": target_source,
                    "total_anomalies": int(anomaly_mask.sum()),
                    "critical": severity_counts.get("critical", 0),
                    "high": severity_counts.get("high", 0),
                    "medium": severity_counts.get("medium", 0),
                    "method": (
                        "Modified z-score theo MAD — bền với chính các điểm "
                        "cực đoan đang đi tìm"
                        if report.method == "mad" else
                        "Hàng rào tứ phân vị (IQR)"
                    ),
                    **{k: v for k, v in report.as_meta().items()
                       if k not in ("method", "outlier_count")},
                    **missing.as_meta(),
                },
            },
        ]

    # ── cohort ─────────────────────────────────────────────────────────────────
    def _cohort(self, df: pd.DataFrame, config: dict) -> list[dict]:
        date_col = _find_col(df, "datetime64") or _find_date_col(df)
        cust_col = _find_col_by_name(df, ["customer_id", "customer_external_id",
                                          "khach_hang_id", "ma_khach"])
        if not date_col or not cust_col:
            raise ValueError("Cần cột customer_id và date cho Cohort.")

        df2, cohort_missing = missing_data.prepare(df, [cust_col, date_col])
        df2 = df2.copy()
        df2[date_col] = pd.to_datetime(df2[date_col], errors="coerce")
        df2 = df2.dropna(subset=[date_col])
        df2["cohort_month"] = df2.groupby(cust_col)[date_col].transform("min").dt.to_period("M")
        df2["order_month"] = df2[date_col].dt.to_period("M")
        df2["period_num"] = (
            (df2["order_month"] - df2["cohort_month"]).apply(lambda x: x.n)
        )

        cohort_data = df2.groupby(["cohort_month", "period_num"])[cust_col].nunique()
        cohort_sizes = cohort_data.xs(0, level="period_num")
        retention = cohort_data.div(cohort_sizes, level="cohort_month").round(3)

        retention_list = [
            {"cohort": str(cohort), "period": int(period), "retention": float(val)}
            for (cohort, period), val in retention.items()
        ]

        return [
            {
                "id": "cohort_heatmap",
                "type": "chart",
                "title": "Cohort Retention",
                "data_shape": "scatter_2d",
                "default_chart": "heatmap",
                "data": retention_list,
                "meta": {
                    "x_axis": "period", "y_axis": "cohort", "value": "retention",
                    "x_label": "Số kỳ kể từ lần mua đầu",
                    "y_label": "Nhóm khách theo tháng đầu",
                    "y_unit": "ratio",
                },
            },
            {
                "id": "cohort_summary",
                "type": "stats_card",
                "title": "Tổng kết Cohort",
                "data": {
                    **cohort_missing.as_meta(),
                    "cohorts_analysed": len(cohort_sizes),
                    "avg_month1_retention": round(
                        float(retention.xs(1, level="period_num").mean()), 3
                    ) if 1 in retention.index.get_level_values("period_num") else None,
                },
            },
        ]

    # ── bank_classify ──────────────────────────────────────────────────────────
    def _bank_classify(self, df: pd.DataFrame, config: dict) -> list[dict]:
        import json
        import pathlib

        rules_path = pathlib.Path("/app/config/bank_rules.json")
        if not rules_path.exists():
            raise ValueError("config/bank_rules.json không tìm thấy.")

        with open(rules_path) as f:
            rules: dict = json.load(f)

        desc_col = _find_col_by_name(df, ["description", "mo_ta", "noi_dung",
                                          "narration", "detail"])
        amt_col  = _find_col_by_name(df, ["amount", "so_tien", "credit", "debit"])
        if not desc_col or not amt_col:
            raise ValueError("Cần cột mô tả và số tiền.")

        def classify(row):
            desc = str(row[desc_col]).lower()
            for cat, cfg in rules.items():
                for kw in cfg.get("keywords", []):
                    if kw.lower() in desc:
                        return cat
            return "KHÁC"

        df2 = df.copy()
        df2["category"] = df2.apply(classify, axis=1)
        df2[amt_col] = pd.to_numeric(df2[amt_col], errors="coerce").fillna(0)

        cat_summary = (
            df2.groupby("category")[amt_col]
            .agg(["sum", "count"])
            .rename(columns={"sum": "total_amount", "count": "count"})
            .reset_index()
        )
        cat_summary["total_amount"] = cat_summary["total_amount"].round(0)
        cat_summary.sort_values("total_amount", ascending=False, inplace=True)

        unclassified = df2[df2["category"] == "KHÁC"][[desc_col, amt_col]].head(20)

        return [
            {
                "id": "category_breakdown",
                "type": "chart",
                "title": "Phân loại giao dịch",
                "data_shape": "percentage_breakdown",
                "default_chart": "donut",
                "data": cat_summary.to_dict("records"),
            },
            {
                "id": "unclassified_list",
                "type": "chart",
                "title": "Chưa phân loại",
                "data_shape": "ranked_list",
                "default_chart": "horizontal_bar",
                "data": unclassified.to_dict("records"),
            },
            {
                "id": "bank_summary",
                "type": "stats_card",
                "title": "Tổng kết",
                "data": {
                    "total_transactions": len(df2),
                    "classified": int((df2["category"] != "KHÁC").sum()),
                    "unclassified": int((df2["category"] == "KHÁC").sum()),
                    "categories": len(cat_summary),
                },
            },
        ]


# ── Helpers ───────────────────────────────────────────────────────────────────

def _find_col(df: pd.DataFrame, dtype_prefix: str) -> str | None:
    for col in df.columns:
        if df[col].dtype.name.startswith(dtype_prefix):
            return col
    return None


def _find_date_col(df: pd.DataFrame) -> str | None:
    candidates = ["date", "ngay", "ngày", "time", "thoi_gian", "created_at",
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
