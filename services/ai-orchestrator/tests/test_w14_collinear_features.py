"""
W14 — hai cột nói cùng một chuyện thì bảng "Tầm quan trọng biến" nói dối.

Bảng tính thật hay có cả "Thành tiền" lẫn "Doanh thu", hoặc `amount` và
`amount_vnd` — hai cột gần như trùng nhau. Hồi quy tuyến tính không biết
chia phần ảnh hưởng cho cặp đó thế nào nên nó chia TUỲ TIỆN.

Đo được, y phụ thuộc `thanh_tien` (0,10×) và `so_luong` (300×), thêm
`doanh_thu` là bản sao 98% của `thanh_tien`, chạy ba lần trên ba mẫu con:

    trước W14   lần 1: thanh_tien= 4%  doanh_thu=11%  so_luong=85%
                lần 2: thanh_tien= 3%  doanh_thu=17%  so_luong=80%
                lần 3: thanh_tien= 9%  doanh_thu= 6%  so_luong=85%

    sau W14     lần 1: so_luong=96%  thanh_tien=4%
                lần 2: so_luong=97%  thanh_tien=3%
                lần 3: so_luong=96%  thanh_tien=4%

Cái hỏng KHÔNG phải con số tuyệt đối mà là THỨ HẠNG NHẢY LOẠN giữa các
lần chạy, và một cột sao chép không mang thông tin nào lại chiếm tới
17%. Người đọc không thể tin bảng đó.
"""
import numpy as np
import pandas as pd

from reasoning.legacy_analytics.engines.ml import (
    MLEngine, _drop_collinear, _vif, _VIF_LIMIT,
)


def _frame(n=2000, seed=0):
    rng = np.random.default_rng(seed)
    tt = rng.lognormal(9, 0.8, n)
    df = pd.DataFrame({
        "thanh_tien": tt,
        # Bản sao 98% — đúng kiểu "Thành tiền" vs "Doanh thu" trong file thật.
        "doanh_thu": tt * 0.98 + rng.normal(0, tt.std() * 0.01, n),
        "so_luong": rng.lognormal(3, 0.6, n),
    })
    df["loi_nhuan"] = (0.10 * df.thanh_tien + 300 * df.so_luong
                       + rng.normal(0, 500, n))
    return df


class TestVif:
    def test_duplicate_columns_blow_up_vif(self):
        df = _frame()[["thanh_tien", "doanh_thu", "so_luong"]]
        v = _vif(df)
        assert v["thanh_tien"] > _VIF_LIMIT
        assert v["doanh_thu"] > _VIF_LIMIT
        assert v["so_luong"] < _VIF_LIMIT       # biến độc lập thì bình thường

    def test_independent_columns_are_left_alone(self):
        rng = np.random.default_rng(3)
        df = pd.DataFrame({f"c{i}": rng.normal(0, 1, 500) for i in range(3)})
        kept, notes = _drop_collinear(df)
        assert notes == []
        assert set(kept) == set(df.columns)

    def test_exact_duplicate_does_not_crash(self):
        """Cột trùng KHÍT làm ma trận suy biến — đúng ca đang đi tìm, không
        được ném lỗi (dùng `pinv` chứ không `inv`)."""
        rng = np.random.default_rng(4)
        a = rng.normal(0, 1, 300)
        df = pd.DataFrame({"a": a, "a_ban_sao": a, "b": rng.normal(0, 1, 300)})
        kept, notes = _drop_collinear(df)
        assert len(notes) == 1
        assert len(kept) == 2

    def test_never_drops_below_one_column(self):
        a = np.random.default_rng(5).normal(0, 1, 200)
        df = pd.DataFrame({"a": a, "b": a, "c": a})
        kept, _ = _drop_collinear(df)
        assert len(kept) >= 1


class TestRegressionRanking:
    def test_the_duplicate_column_is_dropped_and_named(self):
        blocks = MLEngine(mode="regression")._regression(
            _frame(), {"target_col": "loi_nhuan"})
        data = next(b for b in blocks if b["id"] == "regression_summary")["data"]
        assert "doanh_thu" not in data["features"]
        assert "thanh_tien" in data["features"]
        note = data["collinear_note"]
        assert "doanh_thu" in note and "thanh_tien" in note

    def test_importance_ranking_is_stable_across_subsamples(self):
        """Đây mới là lỗi thật: trước W14 thứ hạng nhảy loạn giữa các lần."""
        df = _frame()
        rng = np.random.default_rng(9)
        tops = []
        for _ in range(3):
            sub = df.iloc[rng.choice(len(df), 1500, replace=False)].reset_index(drop=True)
            blocks = MLEngine(mode="regression")._regression(
                sub, {"target_col": "loi_nhuan"})
            imp = next(b for b in blocks if b["id"] == "feature_importance")["data"]
            tops.append(imp[0]["feature"])
        assert len(set(tops)) == 1          # cùng một biến đứng đầu cả ba lần

    def test_clean_data_gets_no_note(self):
        """Đối chứng — dữ liệu không trùng lặp thì im lặng."""
        rng = np.random.default_rng(11)
        n = 600
        df = pd.DataFrame({
            "so_luong": rng.normal(50, 10, n),
            "so_ngay_tre": rng.normal(5, 2, n),
        })
        df["doanh_thu"] = 3 * df.so_luong + rng.normal(0, 5, n)
        blocks = MLEngine(mode="regression")._regression(df, {})
        data = next(b for b in blocks if b["id"] == "regression_summary")["data"]
        assert "collinear_note" not in data
