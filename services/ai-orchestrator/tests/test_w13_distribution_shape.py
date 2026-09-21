"""
W13 — "trung bình" nói dối trên phân phối lệch.

Đo trên chính 53.628 dòng đang nằm trong hệ thống (Đồng Xanh, bảng
`silver_rows`):

    trung bình 359,65  ·  trung vị 196,35  ·  chỉ 29% dòng ở trên trung bình

Nói "mỗi đơn trung bình 360đ" là nói sai với 71% số đơn — mà đó lại
đúng là con số màn "Thống kê mô tả" đem đi vẽ biểu đồ (`y_key: mean`).

Đây KHÔNG phải chuyện ngoại lai (W7 lo phần đó). Dữ liệu sạch hoàn toàn
vẫn lệch, vì doanh thu / giá trị đơn / số lượng bản chất là vậy: nhiều
giá trị nhỏ, ít giá trị rất lớn. Trung bình bị nhóm lớn kéo ra khỏi chỗ
đông người; trung vị thì không.
"""
import numpy as np
import pandas as pd

from reasoning.legacy_analytics.engines.statistical import (
    StatisticalEngine, _shape,
)


def _revenue(n=3000, seed=1):
    """Doanh thu kiểu thật: log-normal, lệch phải nặng, KHÔNG có ngoại lai."""
    rng = np.random.default_rng(seed)
    return pd.Series(rng.lognormal(6, 1.2, n))


def _symmetric(n=3000, seed=2):
    rng = np.random.default_rng(seed)
    return pd.Series(rng.normal(50, 8, n))


class TestShapeDetection:
    def test_skewed_revenue_says_mean_is_not_representative(self):
        rep = _shape(_revenue())
        assert rep["card"]["mean_is_representative"] is False
        assert rep["skew"] > 1
        # Neo đúng điều làm nên W13: phần đông nằm DƯỚI mức trung bình.
        assert rep["share_above_mean"] < 0.40
        assert "LỆCH PHẢI" in rep["card"]["shape_note"]
        assert "trung vị" in rep["card"]["shape_note"]

    def test_symmetric_data_is_not_warned(self):
        """Đối chứng — không được báo động giả trên dữ liệu cân đối."""
        rep = _shape(_symmetric())
        assert rep["card"]["mean_is_representative"] is True
        assert "cân đối" in rep["card"]["shape_note"]

    def test_left_skew_is_named_correctly(self):
        rng = np.random.default_rng(5)
        s = pd.Series(100 - rng.lognormal(3, 1.0, 2000))
        rep = _shape(s)
        assert rep["card"]["mean_is_representative"] is False
        assert "LỆCH TRÁI" in rep["card"]["shape_note"]

    def test_too_few_values_says_nothing(self):
        """Ít dữ liệu thì im lặng, đừng phán bừa."""
        assert _shape(pd.Series([1.0, 2.0, 3.0])) == {}

    def test_dong_xanh_shape_matches_the_measurement(self):
        """Tái lập đúng con số đã thuyết phục chọn W13."""
        rng = np.random.default_rng(7)
        s = pd.Series(rng.lognormal(5.3, 1.0, 53_628))
        rep = _shape(s)
        assert rep["card"]["mean_is_representative"] is False
        assert 0.20 < rep["share_above_mean"] < 0.40


class TestSummaryStatsStopsLeadingWithMean:
    def test_chart_plots_median_not_mean(self):
        """Biểu đồ "Thống kê mô tả" trước đây vẽ bằng `mean` — chính là
        con số sai với phần đông. Bảng vẫn giữ đủ cả hai."""
        df = pd.DataFrame({"doanh_thu": _revenue(), "so_luong": _symmetric()})
        blocks = StatisticalEngine()._summary_stats(df, {})
        chart = next(b for b in blocks if b["id"] == "stats_table")
        assert chart["meta"]["y_axis"] == "median"
        assert "trung vị" in chart["meta"]["y_label"].lower()

        row = chart["data"][0]
        assert "mean" in row and "median" in row      # không mất thông tin

    def test_table_carries_skew_per_column(self):
        df = pd.DataFrame({"doanh_thu": _revenue(), "so_luong": _symmetric()})
        chart = next(b for b in StatisticalEngine()._summary_stats(df, {})
                     if b["id"] == "stats_table")
        by_col = {r["column"]: r for r in chart["data"]}
        assert by_col["doanh_thu"]["do_lech"] > 1
        assert abs(by_col["so_luong"]["do_lech"]) < 1

    def test_card_names_the_skewed_columns(self):
        df = pd.DataFrame({"doanh_thu": _revenue(), "so_luong": _symmetric()})
        card = next(b for b in StatisticalEngine()._summary_stats(df, {})
                    if b["id"] == "summary_card")["data"]
        assert card["skewed_columns"] == ["doanh_thu"]
        assert "TRUNG BÌNH" in card["shape_note"]

    def test_card_stays_quiet_when_nothing_is_skewed(self):
        df = pd.DataFrame({"a": _symmetric(seed=3), "b": _symmetric(seed=4)})
        card = next(b for b in StatisticalEngine()._summary_stats(df, {})
                    if b["id"] == "summary_card")["data"]
        assert "skewed_columns" not in card
        assert "shape_note" not in card


class TestDistributionCarriesShape:
    def test_card_gets_only_the_two_reader_facing_keys(self):
        """Quy tắc độ phức tạp: `skew` là thuật ngữ người đọc không dùng,
        `share_above_mean` đã nằm sẵn trong câu note — cả hai không lên
        thẻ, chỉ đi ra cho bảng thống kê và cho code."""
        rep = _shape(_revenue())
        assert set(rep["card"]) == {"mean_is_representative", "shape_note"}
        assert "skew" in rep and "share_above_mean" in rep

    def test_distribution_card_explains_the_shape(self):
        df = pd.DataFrame({"doanh_thu": _revenue()})
        card = next(b for b in StatisticalEngine()._distribution(df, {})
                    if b["id"] == "dist_summary")["data"]
        assert card["mean_is_representative"] is False
        assert "shape_note" in card
        assert card["target_col"] == "doanh_thu"
