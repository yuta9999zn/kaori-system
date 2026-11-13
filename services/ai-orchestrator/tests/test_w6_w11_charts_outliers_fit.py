"""
W6–W11 — khoá hành vi của đợt sửa "làm sạch dữ liệu để báo cáo phân tích".

Mỗi nhóm test dưới đây neo một lỗi ĐÃ xảy ra hoặc đã chứng minh được
trên dữ liệu thật, không phải test cho đủ độ phủ:

  W6  mọi khối biểu đồ phải khai trục + đơn vị (trước đó FE đoán trục
      theo thứ tự khoá — đúng lớp lỗi `num_cols[0]` mà W1 đã diệt ở BE)
  W7  một chính sách ngoại lai duy nhất; đánh dấu chứ không xoá; xu
      hướng phải bền trước điểm cực đoan
  W8  `ml.py` cũng phải dùng bộ chọn cột của W1
  W9  phân biệt được học vẹt với học thiếu
  W10 chuẩn hoá bền, không dùng mean/std trên dữ liệu tiền lệch
  W11 nhận xét phải nhìn thấy cờ tin cậy
"""
import numpy as np
import pandas as pd
import pytest

from reasoning.legacy_analytics import fit_diagnostics, outliers, scaling
from reasoning.legacy_analytics.column_picker import (
    UNIT_COUNT, UNIT_MONEY, UNIT_PLAIN, axis_meta, measure_unit,
)
from reasoning.legacy_analytics.engines.ml import MLEngine, _measure_columns
from reasoning.legacy_analytics.engines.statistical import StatisticalEngine
# `runner` dùng import tương đối vượt gói (`...engine.llm_router`) nên chỉ
# nạp được qua tên gói đầy đủ `ai_orchestrator.*`, giống
# test_analytics_result_serialization.py.
from ai_orchestrator.reasoning.legacy_analytics.runner import (
    _block_summary, _chart_context,
)


# ── W7 — chính sách ngoại lai ────────────────────────────────────────

class TestOutlierPolicy:
    def test_mad_not_masked_by_the_outlier_itself(self):
        """Điểm cực đoan không được tự che mình.

        Đây là lý do bỏ z-score mean/std: một giá trị 10.000 thổi `std`
        phình ra tới mức chính nó tụt xuống dưới ngưỡng z của mình, còn
        MAD dựa trên trung vị nên không bị kéo.
        """
        rng = np.random.default_rng(7)
        s = pd.Series(rng.normal(100, 5, 200).tolist() + [10_000.0])

        mean_std_z = abs(10_000 - s.mean()) / s.std()
        assert mean_std_z < 15  # std đã bị chính nó thổi lên

        rep = outliers.detect(s)
        assert rep.method == "mad"
        assert bool(rep.mask.iloc[-1]) is True

    def test_constant_column_with_placeholders(self):
        """Cột hằng + vài 9999: MAD và IQR đều 0, vẫn phải bắt được."""
        s = pd.Series([100.0] * 40 + [9999.0, 9999.0])
        rep = outliers.detect(s)
        assert rep.method == "constant"
        assert rep.n_outliers == 2

    def test_constant_column_with_too_many_odd_values_declines(self):
        """Khác biệt chiếm quá nhiều thì KHÔNG kết luận — đó là hai nhóm
        giá trị, không phải ngoại lệ (thà nhận không biết, K-3)."""
        s = pd.Series([100.0] * 30 + [200.0] * 20)
        rep = outliers.detect(s)
        assert rep.n_outliers == 0

    def test_too_few_values_declines(self):
        rep = outliers.detect(pd.Series([1.0, 2.0, 99.0]))
        assert rep.method == "none"
        assert "chưa đủ" in rep.reason.lower()

    def test_winsorize_keeps_every_row(self):
        """Cắt ngọn giữ nguyên số dòng — xoá thì tổng doanh thu hụt tiền."""
        s = pd.Series([100.0] * 40 + [9_999_999.0])
        capped = outliers.winsorize(s)
        assert len(capped) == len(s)
        assert capped.notna().all()
        assert capped.iloc[-1] < 9_999_999.0

    def test_theil_sen_survives_one_spike(self):
        """Một kỳ đột biến không được lật dấu kết luận xu hướng.

        Chuỗi giảm đều 100→10, gắn một kỳ 5000 ở GẦN CUỐI: bình phương
        tối thiểu đọc thành 'tăng' (+201/kỳ), Theil–Sen vẫn đọc đúng là
        'giảm'. Vị trí đỉnh có ý nghĩa — đỉnh nằm đầu chuỗi thì chính nó
        lại kéo đường xuống (đo được -99,6/kỳ), không lật dấu.
        """
        y = np.array([100, 90, 80, 70, 60, 50, 40, 30, 5000, 10], dtype=float)
        ols = float(np.polyfit(np.arange(len(y)), y, 1)[0])
        robust = outliers.theil_sen_slope(y)
        assert ols > 0        # bị điểm 5000 kéo lên
        assert robust < 0     # đọc đúng xu hướng thật

        ok, warning = outliers.trend_agreement(ols, robust)
        assert ok is False
        assert warning and "đảo chiều" in warning


class TestTrendReportsBothSlopes:
    def test_time_series_flags_outlier_driven_trend(self):
        dates = pd.date_range("2024-01-31", periods=10, freq="ME")
        df = pd.DataFrame({
            "ngay": dates,
            "doanh_thu": [100, 90, 80, 70, 60, 50, 40, 30, 5000, 10],
        })
        blocks = StatisticalEngine()._time_series(df, {})
        summary = next(b for b in blocks if b["id"] == "trend_summary")["data"]

        assert summary["trend_reliable"] is False
        assert summary["trend_warning"]
        # Kết luận phải bám độ dốc BỀN, không bám con số bị kéo.
        assert summary["trend"] == "giảm"
        assert summary["outlier_periods"] >= 1

    def test_outlier_periods_are_marked_not_dropped(self):
        dates = pd.date_range("2024-01-31", periods=10, freq="ME")
        df = pd.DataFrame({
            "ngay": dates,
            "doanh_thu": [100, 90, 80, 70, 60, 50, 40, 30, 5000, 10],
        })
        blocks = StatisticalEngine()._time_series(df, {})
        rows = next(b for b in blocks if b["id"] == "trend_line")["data"]
        assert len(rows) == 10                       # không mất kỳ nào
        assert any(r["is_outlier"] for r in rows)    # có đánh dấu
        assert sum(r["value"] for r in rows) == 5530  # tổng còn nguyên


# ── W6 — trục toạ độ ─────────────────────────────────────────────────

class TestAxisMeta:
    @pytest.mark.parametrize("name,expected", [
        ("Doanh thu", UNIT_MONEY),
        ("thanh_tien", UNIT_MONEY),
        ("Đơn giá", UNIT_MONEY),
        ("Số lượng", UNIT_COUNT),
        ("quantity", UNIT_COUNT),
        ("Mã khách hàng", UNIT_PLAIN),
        ("tuoi", UNIT_PLAIN),
    ])
    def test_measure_unit_from_name(self, name, expected):
        assert measure_unit(name) == expected

    def test_axis_meta_carries_keys_labels_unit(self):
        m = axis_meta(x_key="date", y_key="value",
                      x_label="Kỳ", y_label="Doanh thu")
        assert m["x_axis"] == "date" and m["y_axis"] == "value"
        assert m["y_label"] == "Doanh thu"
        assert m["y_unit"] == UNIT_MONEY

    def test_every_chart_block_declares_its_axes(self):
        """Không khối biểu đồ nào được ra FE mà thiếu trục.

        Thiếu meta thì renderer rơi về đoán khoá theo thứ tự — người đọc
        thấy đường đi lên nhưng không biết trục tung là tiền hay số lượng.
        """
        rng = np.random.default_rng(3)
        n = 120
        df = pd.DataFrame({
            "ngay": pd.date_range("2024-01-01", periods=n, freq="D"),
            "doanh_thu": rng.normal(1_000_000, 200_000, n).round(),
            "so_luong": rng.integers(1, 40, n),
        })
        eng = StatisticalEngine()
        for blocks in (eng._summary_stats(df, {}), eng._time_series(df, {}),
                       eng._distribution(df, {}), eng._correlation(df, {}),
                       eng._anomaly(df, {})):
            for b in blocks:
                if b["type"] != "chart":
                    continue
                meta = b.get("meta")
                assert meta, f"khối {b['id']} thiếu meta trục"
                assert meta.get("x_label") and meta.get("y_label"), b["id"]


# ── W8 — bộ chọn cột của W1 phải áp cho cả ml.py ─────────────────────

class TestMeasureColumnsInML:
    def test_identifier_and_time_columns_excluded(self):
        df = pd.DataFrame({
            "Invoice": [1, 2, 3],
            "Customer ID": [10, 11, 12],
            "nam": [2024, 2024, 2025],
            "doanh_thu": [100.0, 200.0, 300.0],
            "so_luong": [1, 2, 3],
        })
        assert _measure_columns(df) == ["doanh_thu", "so_luong"]

    def test_regression_target_is_the_money_column_not_the_last(self):
        """`num_cols[-1]` cũ chọn cột số CUỐI bảng: dự báo rất chuẩn cho
        một đại lượng không ai hỏi."""
        rng = np.random.default_rng(5)
        n = 80
        df = pd.DataFrame({
            "doanh_thu": rng.normal(5_000_000, 500_000, n).round(),
            "so_luong": rng.integers(1, 50, n),
            "tuoi_kh": rng.integers(20, 65, n),   # cột số cuối bảng
        })
        blocks = MLEngine(mode="regression")._regression(df, {})
        summary = next(b for b in blocks if b["id"] == "regression_summary")["data"]
        assert summary["target"] == "doanh_thu"
        assert summary["target_col_source"] == "heuristic"

    def test_clustering_refuses_when_only_identifier_columns(self):
        df = pd.DataFrame({
            "Invoice": range(50),
            "Customer ID": range(100, 150),
        })
        with pytest.raises(ValueError, match="mã/định danh"):
            MLEngine(mode="clustering")._clustering(df, {})


# ── W9 — học vẹt vs học thiếu ────────────────────────────────────────

class TestFitDiagnostics:
    def test_overfit_named_when_train_far_above_test(self):
        d = fit_diagnostics.diagnose_regression(
            r2_train=0.95, r2_test=0.40, n_train=200, n_features=5,
            model_name="GradientBoosting")
        assert d["verdict"] == fit_diagnostics.VERDICT_OVERFIT
        assert d["trustworthy"] is False
        assert "HỌC VẸT" in d["trust_note"]

    def test_underfit_named_when_both_low(self):
        d = fit_diagnostics.diagnose_regression(
            r2_train=0.12, r2_test=0.10, n_train=200, n_features=5,
            model_name="LinearRegression")
        assert d["verdict"] == fit_diagnostics.VERDICT_UNDERFIT
        assert "HỌC THIẾU" in d["trust_note"]

    def test_healthy_model_passes(self):
        d = fit_diagnostics.diagnose_regression(
            r2_train=0.72, r2_test=0.68, n_train=500, n_features=4,
            model_name="LinearRegression")
        assert d["verdict"] == fit_diagnostics.VERDICT_OK
        assert d["trustworthy"] is True

    def test_thin_data_warns_even_when_r2_looks_fine(self):
        d = fit_diagnostics.diagnose_regression(
            r2_train=0.80, r2_test=0.78, n_train=20, n_features=8,
            model_name="LinearRegression")
        assert d["warnings"]
        assert "dòng/biến" in d["warnings"][0] or "dòng cho mỗi biến" in d["warnings"][0]

    def test_regression_reports_train_and_test_r2(self):
        """Không có r² trên train thì học vẹt và học thiếu nhìn giống hệt."""
        rng = np.random.default_rng(1)
        n = 120
        x = rng.normal(0, 1, n)
        df = pd.DataFrame({
            "doanh_thu": 3 * x + rng.normal(0, 0.3, n),
            "so_luong": x,
        })
        blocks = MLEngine(mode="regression")._regression(df, {})
        data = next(b for b in blocks if b["id"] == "regression_summary")["data"]
        assert "r2_train" in data and "r2_test" in data
        assert "verdict" in data and "trust_note" in data

    def test_time_series_data_splits_by_time_not_randomly(self):
        """Cắt ngẫu nhiên trên dữ liệu có ngày là rò rỉ tương lai."""
        rng = np.random.default_rng(2)
        n = 150
        df = pd.DataFrame({
            "ngay": pd.date_range("2024-01-01", periods=n, freq="D"),
            "doanh_thu": rng.normal(1_000, 100, n),
            "so_luong": rng.normal(10, 2, n),
        })
        blocks = MLEngine(mode="regression")._regression(df, {})
        data = next(b for b in blocks if b["id"] == "regression_summary")["data"]
        assert "thời gian" in data["split_basis"]

    def test_clustering_sweeps_k_and_reports_it(self):
        rng = np.random.default_rng(4)
        a = rng.normal(0, 1, (60, 2))
        b = rng.normal(12, 1, (60, 2))
        df = pd.DataFrame(np.vstack([a, b]), columns=["doanh_thu", "so_luong"])
        blocks = MLEngine(mode="clustering")._clustering(df, {})
        stats = next(b for b in blocks if b["id"] == "cluster_stats")["data"]
        assert len(stats["silhouette_sweep"]) >= 2
        assert stats["k"] == 2          # hai cụm tách rõ
        assert stats["trustworthy"] is True

    def test_clustering_says_so_when_groups_overlap(self):
        rng = np.random.default_rng(6)
        df = pd.DataFrame(rng.normal(0, 1, (120, 2)),
                          columns=["doanh_thu", "so_luong"])
        blocks = MLEngine(mode="clustering")._clustering(df, {})
        stats = next(b for b in blocks if b["id"] == "cluster_stats")["data"]
        assert stats["trustworthy"] is False
        assert "CHỒNG LẤN" in stats["trust_note"]


# ── W10 — chuẩn hoá bền ──────────────────────────────────────────────

class TestRobustScaling:
    def test_money_column_is_log_transformed(self):
        df = pd.DataFrame({
            "doanh_thu": [1e3, 2e3, 3e3, 5e8],
            "so_luong": [1, 2, 3, 4],
        })
        res = scaling.robust_scale(df)
        assert res.log_applied == ["doanh_thu"]
        assert res.scaler_name == "RobustScaler"

    def test_negative_money_column_skips_log(self):
        """log1p đòi x ≥ 0 — cột lợi nhuận có thể âm."""
        df = pd.DataFrame({"loi_nhuan": [-100.0, 50.0, 80.0, 120.0]})
        assert scaling.robust_scale(df).log_applied == []

    def test_one_giant_value_does_not_squash_everyone_else(self):
        """Đúng lý do bỏ StandardScaler: một khách VIP kéo mean/std làm
        mọi khách còn lại dồn vào một dải hẹp gần 0."""
        from sklearn.preprocessing import StandardScaler

        vals = [100.0] * 50 + [5_000_000.0]
        df = pd.DataFrame({"doanh_thu": vals})

        std_scaled = StandardScaler().fit_transform(df)
        robust = scaling.robust_scale(df).X

        std_spread = float(np.ptp(std_scaled[:50]))
        robust_spread = float(np.ptp(robust[:50]))
        assert std_spread == pytest.approx(0.0, abs=1e-9)
        assert robust_spread >= std_spread

    def test_constant_column_does_not_produce_nan(self):
        df = pd.DataFrame({"a": [5.0] * 20, "b": list(range(20))})
        X = scaling.robust_scale(df).X
        assert np.isfinite(X).all()


# ── W11 — nhận xét phải nhìn thấy cờ tin cậy ─────────────────────────

class TestNarrativeContext:
    def test_summary_keeps_trust_flags_over_leading_keys(self):
        """Trước W11 hàm cắt cứng 3 khoá đầu nên `trust_note` rơi mất."""
        block = {
            "type": "stats_card",
            "data": {
                "q1": 1, "median": 2, "q3": 3,
                "outlier_count": 17,
                "target_col": "doanh_thu",
                "target_col_source": "user",
                "trust_note": "Chưa đủ tín hiệu.",
            },
        }
        s = _block_summary(block)
        assert "target_col=doanh_thu" in s
        assert "trust_note" in s
        assert "outlier_count=17" in s

    def test_summary_is_bounded(self):
        block = {"type": "stats_card",
                 "data": {f"k{i}": "x" * 50 for i in range(40)}}
        assert len(_block_summary(block)) <= 460

    def test_chart_context_names_the_axes(self):
        blocks = [{
            "id": "trend_line", "type": "chart", "title": "Xu hướng",
            "data": [{"date": "2024-01-01", "value": 1}],
            "meta": {"x_axis": "date", "y_axis": "value",
                     "x_label": "Kỳ", "y_label": "Doanh thu"},
        }]
        ctx = _chart_context(blocks)
        assert "Doanh thu" in ctx and "Kỳ" in ctx

    def test_chart_context_skips_blocks_without_meta(self):
        assert _chart_context([{"id": "x", "type": "chart", "data": []}]) == ""


# ── Bắt được khi CHẠY THẬT trên dữ liệu Đồng Xanh (20/09) ────────────
#
# Cả hai lỗi dưới đây lọt qua toàn bộ test ở trên vì test chỉ dựng đúng
# một kịch bản: ngoại lai làm ĐẢO DẤU xu hướng. Dữ liệu thật cho kịch
# bản thứ hai — cùng dấu nhưng sai độ lớn — và hệ thống im lặng cho qua.

class TestFoundByRealDataRun:
    def _demo_frame(self, spike: bool):
        """6 tháng doanh thu tăng đều; `spike` = một đơn gõ thừa số 0."""
        rows = []
        for month in range(1, 7):
            for day in (5, 12, 19, 26):
                rows.append({
                    "ngay": pd.Timestamp(2026, month, day),
                    "doanh_thu": 2_000_000 + month * 300_000,
                })
        df = pd.DataFrame(rows)
        if spike:
            df.loc[len(df) - 3, "doanh_thu"] *= 100
        return df

    def test_same_sign_but_wildly_different_magnitude_is_flagged(self):
        """Hướng đúng, CON SỐ sai vẫn phải cảnh báo.

        Chạy thật: một ô gõ thừa số 0 làm `slope_per_period` ra
        39.335.514₫/tháng trong khi độ dốc bền chỉ 304.000₫/tháng — lệch
        130 lần, CÙNG DẤU nên phiên bản đầu của `trend_agreement` báo
        "đáng tin". Người đọc thấy "mỗi tháng tăng 39 triệu" và đi lập
        kế hoạch theo con số đó.
        """
        blocks = StatisticalEngine()._time_series(self._demo_frame(spike=True), {})
        d = next(b for b in blocks if b["id"] == "trend_summary")["data"]

        assert np.sign(d["slope_per_period"]) == np.sign(d["robust_slope_per_period"])
        assert d["trend_reliable"] is False
        assert "lần" in d["trend_warning"]

    def test_clean_data_is_not_falsely_warned(self):
        """Đối chứng: dữ liệu sạch không được báo động giả."""
        blocks = StatisticalEngine()._time_series(self._demo_frame(spike=False), {})
        d = next(b for b in blocks if b["id"] == "trend_summary")["data"]
        assert d["trend_reliable"] is True
        assert d["trend_warning"] is None
        assert d["outlier_periods"] == 0

    def test_short_period_series_still_gets_checked(self):
        """6 tháng dữ liệu = 6 điểm, dưới sàn mặc định 8.

        Trước khi hạ sàn cho chuỗi đã gộp kỳ, `outlier_periods` ra 0 —
        tháng bị gõ thừa số 0 không hề được đánh dấu trên biểu đồ.
        """
        blocks = StatisticalEngine()._time_series(self._demo_frame(spike=True), {})
        d = next(b for b in blocks if b["id"] == "trend_summary")["data"]
        rows = next(b for b in blocks if b["id"] == "trend_line")["data"]
        assert len(rows) == 6
        assert d["outlier_periods"] == 1

    def test_detect_min_n_override_has_a_hard_floor(self):
        """Hạ sàn được, nhưng không thể hạ xuống mức vô nghĩa."""
        s = pd.Series([1.0, 2.0])
        assert outliers.detect(s, min_n=1).method == "none"

    def test_tight_short_series_is_not_falsely_flagged(self):
        """Hạ sàn mẫu xong thì sinh báo động giả — phải chặn lại.

        Doanh thu 6 tháng THẬT của Đồng Xanh: 32,97tr · 33,55tr · 33,73tr
        · 33,52tr · 33,83tr · 33,77tr. Năm tháng gần như bằng nhau nên MAD
        co xuống 123k, và tháng 1 — lệch trung vị đúng 2% — vượt ngưỡng
        MAD. Gọi chênh 2% là "bất thường" thì người đọc mất niềm tin vào
        mọi cảnh báo sau đó. Sàn tương đối 15% chặn đúng lớp này.
        """
        ts = pd.Series([32_974_000, 33_546_000, 33_729_000,
                        33_522_000, 33_826_000, 33_768_000], dtype=float)
        assert outliers.detect(ts, min_n=5).n_outliers == 0

    def test_relative_floor_still_lets_a_real_spike_through(self):
        ts = pd.Series([32_974_000, 33_546_000, 33_729_000,
                        33_522_000, 33_826_000, 310_000_000], dtype=float)
        assert outliers.detect(ts, min_n=5).n_outliers == 1

    def test_relative_floor_disabled_when_median_is_near_zero(self):
        """Dữ liệu chuẩn hoá quanh gốc: nhân với |trung vị| ≈ 0 thì sàn tự
        tắt, hàng rào thống kê giữ nguyên quyền quyết định."""
        rng = np.random.default_rng(21)
        s = pd.Series(rng.normal(0, 1, 200).tolist() + [40.0])
        assert bool(outliers.detect(s).mask.iloc[-1]) is True


class TestHeavyTailUsesRatioScale:
    """13/11 — bộ M&A thật: giá trị thương vụ q90/q10 = 1.013 (1,78 tr → 1,8
    tỉ USD). Đo theo hiệu, mẫu "Bất thường" gắn cờ 1.745/7.393 (23,6%) —
    toàn thương vụ lớn có thật. Mirror của data-pipeline rule_catalog."""

    @staticmethod
    def _deals(n=600, seed=11):
        rng = np.random.default_rng(seed)
        return pd.Series(np.exp(rng.normal(np.log(1e8), 2.7, n)).round(-3))

    def test_real_long_tail_is_not_called_anomalous(self):
        s = self._deals()
        rep = outliers.detect(s)
        assert rep.pct < 0.01, rep.reason
        assert "thang log" in rep.reason

    def test_absurd_value_is_still_flagged_on_ratio_scale(self):
        s = pd.concat([self._deals(), pd.Series([9.9e17])], ignore_index=True)
        rep = outliers.detect(s)
        assert bool(rep.mask.iloc[-1]) is True
        assert rep.hi is not None and rep.hi < 9.9e17

    def test_switch_matches_data_pipeline_rule(self):
        assert outliers.spans_orders_of_magnitude(self._deals()) is True
        # Đồng Xanh thật: số lượng q90/q10 = 43, thành tiền 16 → giữ thang thường
        retail = pd.Series(np.linspace(12, 518, 200))
        assert outliers.spans_orders_of_magnitude(retail) is False
        assert outliers.spans_orders_of_magnitude(pd.Series([-1.0] + list(self._deals()))) is False

    def test_old_cases_unchanged(self):
        # 9999 lẫn trong số lượng bình thường vẫn bị bắt như trước
        rng = np.random.default_rng(7)
        s = pd.Series(rng.normal(100, 5, 200).tolist() + [10_000.0])
        rep = outliers.detect(s)
        assert rep.method == "mad" and "thang log" not in rep.reason
        assert bool(rep.mask.iloc[-1]) is True
