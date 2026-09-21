"""
W12 — dữ liệu thiếu phải được NÓI RA, và không được loại bừa.

Lỗi gốc: chín chỗ `dropna()` trần trong engine. Đó là xoá theo DÒNG —
một ô trống ở bất kỳ cột nào là mất cả dòng — và hoàn toàn im lặng. Đo
trên bảng 5 cột thiếu 5% mỗi cột: 10.000 dòng vào còn 7.770, mất 22,3%
mà thẻ kết quả chỉ ghi `rows_clustered: 7770`.

Nguy hiểm nằm ở chỗ phần bị mất KHÔNG ngẫu nhiên: dòng thiếu thông tin
thường là khách mới, đơn nhập tay, kênh phụ — tức một nhóm khác hẳn. Kết
luận vì thế lệch có hệ thống chứ không phải nhiễu.
"""
import numpy as np
import pandas as pd
import pytest

from reasoning.legacy_analytics import missing_data
from reasoning.legacy_analytics.engines.ml import MLEngine
from reasoning.legacy_analytics.engines.statistical import StatisticalEngine


def _holey(n=400, cols=5, rate=0.05, seed=1):
    """Bảng số với mỗi cột thiếu `rate` NGẪU NHIÊN, độc lập nhau."""
    rng = np.random.default_rng(seed)
    df = pd.DataFrame({f"chi_so_{i}": rng.normal(100, 10, n) for i in range(cols)})
    for c in df.columns:
        df.loc[rng.random(n) < rate, c] = np.nan
    return df


class TestListwiseDeletionIsMeasured:
    def test_independent_gaps_compound_across_columns(self):
        """Neo chính con số đã thuyết phục chọn W12: thiếu 5% mỗi cột
        trên 5 cột KHÔNG phải mất 5%, mà mất hơn 20%."""
        df = _holey(n=10_000, cols=5, rate=0.05)
        _, rep = missing_data.prepare(df, list(df.columns))
        assert rep.pct_dropped > 0.18
        assert rep.n_dropped == rep.n_input - rep.n_kept

    def test_report_names_the_worst_column(self):
        df = _holey(n=1000, cols=3, rate=0.02)
        df.loc[:300, "chi_so_1"] = np.nan          # cột này thủng nặng
        _, rep = missing_data.prepare(df, list(df.columns))
        assert rep.by_column[0]["column"] == "chi_so_1"
        assert "chi_so_1" in rep.note

    def test_no_loss_says_so_plainly(self):
        df = pd.DataFrame({"a": [1.0, 2, 3], "b": [4.0, 5, 6]})
        _, rep = missing_data.prepare(df, ["a", "b"])
        assert rep.n_dropped == 0
        assert "không dòng nào bị loại" in rep.note

    def test_severe_loss_is_flagged_with_a_warning(self):
        df = _holey(n=1000, cols=6, rate=0.15)
        _, rep = missing_data.prepare(df, list(df.columns))
        assert rep.severe is True
        assert "⚠" in rep.note
        assert "lệch" in rep.note          # nói rõ vì sao nguy hiểm

    def test_clean_data_reports_one_sentence_not_four_zero_tiles(self):
        """Thấy trên màn hình thật: bộ dữ liệu sạch vẫn sinh ra bốn ô
        "0 / 0,0%" cạnh nhau — đúng nhưng là nhiễu, mà thẻ phân phối vốn
        đã mười ô. Chi tiết chỉ có nghĩa khi thật sự mất dữ liệu."""
        df = pd.DataFrame({"a": [1.0, 2, 3], "b": [4.0, 5, 6]})
        _, rep = missing_data.prepare(df, ["a", "b"])
        meta = rep.as_meta()
        # Một câu là đủ: "rows_used: 800" chỉ in lại con số đã nằm trong câu.
        assert set(meta) == {"missing_note"}

        holey = _holey(n=500, cols=3, rate=0.1)
        _, rep2 = missing_data.prepare(holey, list(holey.columns))
        assert "rows_dropped_missing" in rep2.as_meta()
        assert "rows_dropped_pct" in rep2.as_meta()

    def test_only_the_columns_actually_used_can_cost_rows(self):
        """Cột không dùng tới mà trống thì KHÔNG được giết dòng."""
        df = pd.DataFrame({
            "dung_toi": [1.0] * 100,
            "khong_dung": [np.nan] * 100,
        })
        kept, rep = missing_data.prepare(df, ["dung_toi"])
        assert len(kept) == 100
        assert rep.n_dropped == 0


class TestColumnPruningKeepsRows:
    def test_a_mostly_empty_column_is_dropped_not_the_rows(self):
        """Cột trống 60% thì bỏ CỘT — bỏ dòng là mất luôn mọi thông tin
        khác nằm trên dòng đó."""
        rng = np.random.default_rng(2)
        n = 500
        df = pd.DataFrame({
            "doanh_thu": rng.normal(1000, 100, n),
            "so_luong": rng.normal(10, 2, n),
            "cot_thung": rng.normal(5, 1, n),
        })
        df.loc[rng.random(n) < 0.6, "cot_thung"] = np.nan

        kept, rep = missing_data.prepare(
            df, list(df.columns), prune_columns=True)
        assert "cot_thung" in rep.dropped_columns
        assert "doanh_thu" in rep.columns_used
        assert len(kept) == n                       # không mất dòng nào
        assert "BỎ CỘT" in rep.note

    def test_required_column_is_never_pruned(self):
        """Chỉ tiêu đang đo thiếu thì dòng đó thật sự vô dụng — không
        được bỏ cột đó để 'cứu' dòng."""
        rng = np.random.default_rng(3)
        n = 300
        df = pd.DataFrame({
            "doanh_thu": rng.normal(1000, 100, n),
            "so_luong": rng.normal(10, 2, n),
        })
        df.loc[rng.random(n) < 0.5, "doanh_thu"] = np.nan

        _, rep = missing_data.prepare(
            df, list(df.columns), prune_columns=True, required=["doanh_thu"])
        assert "doanh_thu" not in rep.dropped_columns
        assert rep.n_dropped > 0

    def test_pruning_stops_at_the_column_floor(self):
        """Không bỏ cột tới mức không còn gì để phân tích."""
        rng = np.random.default_rng(4)
        n = 200
        df = pd.DataFrame({f"c{i}": rng.normal(0, 1, n) for i in range(3)})
        for c in df.columns:
            df.loc[rng.random(n) < 0.8, c] = np.nan   # cả ba đều thủng nặng
        _, rep = missing_data.prepare(df, list(df.columns), prune_columns=True)
        assert len(rep.columns_used) >= missing_data.min_cols()


class TestEnginesReportTheLoss:
    def test_clustering_reports_and_prunes(self):
        rng = np.random.default_rng(5)
        n = 600
        a = rng.normal(0, 1, (n // 2, 2))
        b = rng.normal(10, 1, (n // 2, 2))
        df = pd.DataFrame(np.vstack([a, b]), columns=["doanh_thu", "so_luong"])
        df["ghi_chu_so"] = np.nan                 # cột rỗng hoàn toàn
        df.loc[rng.random(n) < 0.5, "ghi_chu_so"] = 1.0

        blocks = MLEngine(mode="clustering")._clustering(df, {})
        stats = next(b for b in blocks if b["id"] == "cluster_stats")["data"]
        assert "rows_dropped_missing" in stats
        assert "missing_note" in stats
        # Cột thủng bị bỏ, nên KHÔNG mất dòng nào.
        assert stats["rows_used"] == n

    def test_clustering_marks_untrustworthy_when_loss_is_severe(self):
        """Nhóm tách rõ đến mấy cũng không đại diện nếu mất nửa dữ liệu."""
        rng = np.random.default_rng(6)
        n = 600
        a = rng.normal(0, 1, (n // 2, 2))
        b = rng.normal(10, 1, (n // 2, 2))
        df = pd.DataFrame(np.vstack([a, b]), columns=["doanh_thu", "so_luong"])
        # Cả hai cột đều thủng vừa phải → dưới ngưỡng bỏ cột, nên mất dòng.
        for c in df.columns:
            df.loc[rng.random(n) < 0.18, c] = np.nan

        blocks = MLEngine(mode="clustering")._clustering(df, {})
        stats = next(b for b in blocks if b["id"] == "cluster_stats")["data"]
        assert stats["rows_dropped_pct"] > 0.30
        assert stats["trustworthy"] is False
        assert "⚠" in stats["trust_note"]

    def test_regression_reports_loss(self):
        rng = np.random.default_rng(7)
        n = 300
        x = rng.normal(0, 1, n)
        df = pd.DataFrame({
            "doanh_thu": 3 * x + rng.normal(0, 0.3, n),
            "so_luong": x,
        })
        df.loc[rng.random(n) < 0.1, "so_luong"] = np.nan

        blocks = MLEngine(mode="regression")._regression(df, {})
        data = next(b for b in blocks if b["id"] == "regression_summary")["data"]
        assert data["rows_input"] == n
        assert data["rows_dropped_missing"] > 0
        assert data["rows_used"] == data["rows_input"] - data["rows_dropped_missing"]

    def test_time_series_reports_loss(self):
        rng = np.random.default_rng(8)
        n = 200
        df = pd.DataFrame({
            "ngay": pd.date_range("2025-01-01", periods=n, freq="D"),
            "doanh_thu": rng.normal(1000, 100, n),
        })
        df.loc[rng.random(n) < 0.15, "doanh_thu"] = np.nan

        blocks = StatisticalEngine()._time_series(df, {})
        data = next(b for b in blocks if b["id"] == "trend_summary")["data"]
        assert data["rows_dropped_missing"] > 0
        assert "missing_note" in data

    def test_distribution_reports_loss(self):
        rng = np.random.default_rng(9)
        n = 500
        df = pd.DataFrame({"doanh_thu": rng.normal(1000, 100, n)})
        df.loc[rng.random(n) < 0.2, "doanh_thu"] = np.nan

        blocks = StatisticalEngine()._distribution(df, {})
        data = next(b for b in blocks if b["id"] == "dist_summary")["data"]
        assert data["rows_dropped_missing"] > 0
        assert data["rows_used"] < n

    def test_all_empty_target_declines_clearly(self):
        """Cột chỉ tiêu trống sạch: từ chối bằng câu người đọc hiểu, không
        để vỡ ở một phép tính nào đó sâu bên trong."""
        df = pd.DataFrame({
            "doanh_thu": [np.nan] * 50,
            "so_luong": list(range(50)),
        })
        with pytest.raises(ValueError, match="không có giá trị nào"):
            StatisticalEngine()._distribution(df, {"target_col": "doanh_thu"})


# ── Bắt được khi chạy trên dữ liệu THẬT KÍCH THƯỚC THẬT ──────────────

class TestSilhouetteSamplingRegression:
    """W9 tự gây ra một regression hiệu năng, chỉ lộ khi chạy 53.628 dòng.

    `silhouette_score` dựng ma trận khoảng cách TỪNG CẶP nên là O(n²).
    Đo thật: 5.000 dòng = 0,3s · 20.000 dòng = 4,8s. W9 đổi từ MỘT lần
    chấm điểm thành quét k=2..8 tức BẢY lần ⇒ 53.628 dòng mất ~4 phút,
    và 1 triệu dòng (mức W5 vừa hỗ trợ) là hàng giờ.

    Chấm trên mẫu là đủ vì ta chỉ cần SO các k với nhau để chọn đỉnh,
    không cần con số tuyệt đối. Đo đối chứng trên 20.000 dòng: lệch tối
    đa 0,0026 và thứ hạng giữa các k không đổi.
    """

    def _two_blobs(self, n, seed=0):
        rng = np.random.default_rng(seed)
        a = rng.normal(0, 1, (n // 2, 3))
        b = rng.normal(6, 1, (n - n // 2, 3))
        return pd.DataFrame(np.vstack([a, b]),
                            columns=["doanh_thu", "so_luong", "don_gia"])

    def test_large_input_is_scored_on_a_sample(self):
        df = self._two_blobs(12_000)
        blocks = MLEngine(mode="clustering")._clustering(df, {})
        stats = next(b for b in blocks if b["id"] == "cluster_stats")["data"]
        assert stats["silhouette_sampled_rows"] == 5000
        assert stats["rows_clustered"] == 12_000      # vẫn phân nhóm TOÀN BỘ

    def test_small_input_uses_every_row(self):
        df = self._two_blobs(300)
        blocks = MLEngine(mode="clustering")._clustering(df, {})
        stats = next(b for b in blocks if b["id"] == "cluster_stats")["data"]
        assert stats["silhouette_sampled_rows"] == 300

    def test_sampling_still_picks_the_right_k(self):
        """Hai cụm tách rõ thì phải ra k=2, dù chấm trên mẫu."""
        df = self._two_blobs(12_000)
        blocks = MLEngine(mode="clustering")._clustering(df, {})
        stats = next(b for b in blocks if b["id"] == "cluster_stats")["data"]
        assert stats["k"] == 2
        assert stats["trustworthy"] is True

    def test_result_is_deterministic(self):
        """Lấy mẫu mà không cố định seed thì cùng dữ liệu ra hai đáp án —
        K-20 (cùng đầu vào, cùng đầu ra) không cho phép."""
        df = self._two_blobs(12_000)
        eng = MLEngine(mode="clustering")
        a = next(b for b in eng._clustering(df, {}) if b["id"] == "cluster_stats")["data"]
        b = next(b for b in eng._clustering(df, {}) if b["id"] == "cluster_stats")["data"]
        assert a["silhouette_sweep"] == b["silhouette_sweep"]

    def test_sample_size_is_a_constant_not_a_knob(self):
        """Cỡ mẫu chấm điểm KHÔNG phải knob env.

        Nó không phải lựa chọn nghiệp vụ — không khách hàng nào có ý kiến
        về "chấm trên 5.000 hay 8.000 dòng". Để thành knob chỉ làm người
        đọc tưởng mình phải hiểu và chỉnh nó.
        """
        from reasoning.legacy_analytics.engines import ml as ml_mod
        assert ml_mod._SILHOUETTE_SAMPLE == 5000
