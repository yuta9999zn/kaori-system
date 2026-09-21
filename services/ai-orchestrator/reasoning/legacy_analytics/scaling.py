"""
W10 — chuẩn hoá thang đo trước khi đưa vào mô hình.

Trước W10 cả ba mô hình đều dùng ``StandardScaler`` — (x − mean) / std.
Vấn đề: **mean và std chính là hai con số mà ngoại lai bóp méo mạnh
nhất**. Phân nhóm khách hàng theo doanh thu, một khách VIP mua gấp 500
lần đủ kéo mean lên và thổi std phình ra, nên toàn bộ khách còn lại bị
ép vào một dải hẹp gần 0 — K-Means nhìn thấy "mọi người giống nhau" và
đẻ ra một nhóm chứa 99% khách cộng một nhóm chứa đúng ông VIP kia.

Hai việc module này làm, theo đúng thứ tự:

1. **``log1p`` cho cột tiền.** Doanh thu / giá trị đơn là phân phối lệch
   phải rất nặng (log-normal). Lấy log trước khi chuẩn hoá đưa nó về
   gần đối xứng, để khoảng cách Euclid mà K-Means dùng mang nghĩa "gấp
   mấy lần" thay vì "hơn nhau bao nhiêu đồng" — đúng cách người kinh
   doanh so khách với nhau. Chỉ áp dụng khi cột không âm.

2. **``RobustScaler`` thay ``StandardScaler``.** Dùng trung vị và IQR
   thay mean/std, nên một giá trị cực đoan không kéo được thang đo.

Nhắc: đây KHÔNG phải cách xoá ngoại lai — điểm cực đoan vẫn nằm đó và
vẫn được đánh dấu (xem ``outliers.py``). Chuẩn hoá bền chỉ ngăn nó bẻ
cong thang đo của mọi điểm còn lại.

``MinMaxScaler`` cố tình KHÔNG dùng ở đây: nó ép về [0, 1] bằng min và
max — hai thống kê mong manh nhất trước ngoại lai, một giá trị 9.999 là
dồn toàn bộ dữ liệu thật vào khoảng [0, 0.01]. MinMax chỉ hợp khi biên
đã biết trước và dữ liệu đã sạch (ảnh 0-255, tỉ lệ 0-1), không hợp với
dữ liệu kinh doanh thô.

Knob env::

    KAORI_SCALE_LOG_MONEY  (1)  bật/tắt log1p cho cột tiền
"""
from __future__ import annotations

import os
from dataclasses import dataclass, field
from typing import Optional

import numpy as np
import pandas as pd

from .column_picker import UNIT_MONEY, measure_unit


def _log_money_enabled() -> bool:
    return os.getenv("KAORI_SCALE_LOG_MONEY", "1") not in ("0", "false", "False")


@dataclass
class ScalingResult:
    """Ma trận đã chuẩn hoá + nhật ký đủ để giải thích và tái lập."""
    X: np.ndarray
    columns: list[str]
    log_applied: list[str] = field(default_factory=list)
    scaler_name: str = "RobustScaler"
    scaler: object = None

    def as_meta(self) -> dict:
        return {
            "scaler": self.scaler_name,
            "log_transformed_columns": self.log_applied,
            "note": (
                "Cột tiền được lấy log trước khi chuẩn hoá nên khoảng cách "
                "giữa các nhóm mang nghĩa 'gấp mấy lần' thay vì 'hơn nhau "
                "bao nhiêu đồng'."
                if self.log_applied else
                "Chuẩn hoá theo trung vị và khoảng tứ phân vị (RobustScaler) "
                "nên vài giá trị cực đoan không bẻ cong thang đo."
            ),
        }


def is_money_like(col: str, series: pd.Series) -> bool:
    """Cột tiền theo TÊN, và giá trị không âm (log1p đòi x ≥ 0)."""
    if measure_unit(str(col)) != UNIT_MONEY:
        return False
    vals = pd.to_numeric(series, errors="coerce").dropna()
    return bool(len(vals)) and float(vals.min()) >= 0


def robust_scale(df: pd.DataFrame, columns: Optional[list[str]] = None) -> ScalingResult:
    """Chuẩn hoá bền cho một bảng số. Trả kèm nhật ký để giải thích.

    Giữ lại đối tượng scaler trong kết quả: cần nó thì mới chấm được dữ
    liệu mới trên đúng thang đo cũ (K-20 — cùng đầu vào, cùng đầu ra).
    """
    from sklearn.preprocessing import RobustScaler

    cols = list(columns or df.columns)
    work = df[cols].astype(float).copy()

    log_applied: list[str] = []
    if _log_money_enabled():
        for c in cols:
            if is_money_like(c, work[c]):
                work[c] = np.log1p(work[c])
                log_applied.append(str(c))

    scaler = RobustScaler()
    X = scaler.fit_transform(work)
    # RobustScaler chia cho IQR; cột có IQR = 0 (gần như một giá trị) ra
    # inf/NaN và làm hỏng cả ma trận. Ép về 0 — cột hằng không mang tin.
    X = np.nan_to_num(X, nan=0.0, posinf=0.0, neginf=0.0)

    return ScalingResult(
        X=X, columns=[str(c) for c in cols],
        log_applied=log_applied, scaler_name="RobustScaler", scaler=scaler,
    )
