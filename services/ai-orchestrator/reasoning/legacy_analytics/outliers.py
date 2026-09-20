"""
W7 — chính sách ngoại lai DÙNG CHUNG cho mọi bước phân tích.

Trước W7 mỗi chỗ tự nghĩ ra một ngưỡng:

  * `rule_catalog.rule_flag_outliers` (Bước 3 làm sạch) — Tukey 3×IQR
  * `statistical._distribution`                        — Tukey 1.5×IQR
  * `statistical._anomaly`                             — z-score mean/std > 2.5

Cùng một bộ dữ liệu, Bước 3 báo "đã sạch" còn bước phân tích lại liệt kê
hai trăm ngoại lệ. Người đọc thấy hệ thống tự mâu thuẫn.

Hai quyết định của module này:

1. **Chỉ dùng thước đo BỀN với ngoại lai.** ``mean``/``std`` bị chính
   ngoại lai kéo đi — một giá trị 9.999 làm ``std`` phình ra tới mức nó
   tự chui xuống dưới ngưỡng z của chính mình (*masking effect*), trong
   khi cụm giá trị bình thường bị đẩy ra ngoài. Doanh thu / số lượng là
   phân phối lệch phải, đúng kiểu dữ liệu mà mean/std nói dối nặng nhất.
   Thay bằng **modified z-score theo MAD** (Iglewicz–Hoaglin), lùi về
   **hàng rào IQR** khi MAD = 0 (cột nhiều giá trị trùng).

2. **Không bao giờ XOÁ, chỉ ĐÁNH DẤU.** Một ngày lễ bán gấp năm lần là
   cực đoan nhưng CÓ THẬT; xoá nó đi thì tổng doanh thu tháng thiếu tiền
   — sai nghiêm trọng hơn cái nó định sửa. Module trả về mặt nạ để bên
   gọi tự quyết: vẽ đánh dấu, tính song song hai kịch bản, hay cắt ngọn.

Ngưỡng lấy từ env, không hardcode theo một bộ dữ liệu::

    KAORI_OUTLIER_MAD_Z    (3.5)  ngưỡng modified z-score
    KAORI_OUTLIER_IQR_K    (1.5)  hệ số hàng rào Tukey khi lùi về IQR
    KAORI_OUTLIER_MIN_N    (8)    số giá trị tối thiểu mới dám kết luận

⚠️ Bản sao của chính sách này sống ở
``services/data-pipeline/data_plane/silver/rule_catalog.py::rule_flag_outliers``
(hai service, hai image, không import chéo được — cùng kiểu "mirror in
app layer" mà K-21 đã dùng cho ``shared/ids.py``). Sửa một bên thì sửa
cả hai; test ``test_outliers_w7.py`` khoá cho hai bên ra cùng con số.
"""
from __future__ import annotations

import os
from dataclasses import dataclass
from typing import Optional

import numpy as np
import pandas as pd

# 0.6745 = Φ⁻¹(0.75) — hệ số đưa MAD về cùng thang với độ lệch chuẩn của
# phân phối chuẩn, để ngưỡng 3.5 đọc được như "3,5 lần độ lệch".
_MAD_TO_SIGMA = 0.6745


def _envf(name: str, default: float) -> float:
    try:
        return float(os.getenv(name, default))
    except (TypeError, ValueError):
        return default


def mad_z_threshold() -> float:
    return _envf("KAORI_OUTLIER_MAD_Z", 3.5)


def iqr_k() -> float:
    return _envf("KAORI_OUTLIER_IQR_K", 1.5)


def min_sample() -> int:
    return int(_envf("KAORI_OUTLIER_MIN_N", 8))


@dataclass
class OutlierReport:
    """Kết quả soi ngoại lai của MỘT cột số.

    ``mask`` căn theo index của series đầu vào — bên gọi dùng thẳng để
    tô màu điểm trên biểu đồ hoặc tách hai kịch bản có/không ngoại lai.
    """
    mask: pd.Series          # bool, cùng index với series đầu vào
    lo: Optional[float]      # ngưỡng dưới (None khi không kết luận được)
    hi: Optional[float]      # ngưỡng trên
    method: str              # 'mad' | 'iqr' | 'none'
    n_checked: int
    n_outliers: int
    reason: str              # câu tiếng Việt giải thích, đi thẳng ra UI

    @property
    def pct(self) -> float:
        return round(self.n_outliers / self.n_checked, 4) if self.n_checked else 0.0

    def as_meta(self) -> dict:
        """Khối gọn để nhét vào stats_card / meta của biểu đồ."""
        return {
            "method": self.method,
            "lower_bound": None if self.lo is None else round(float(self.lo), 2),
            "upper_bound": None if self.hi is None else round(float(self.hi), 2),
            "outlier_count": self.n_outliers,
            "outlier_pct": self.pct,
            "checked_values": self.n_checked,
            "reason": self.reason,
        }


def _empty_report(series: pd.Series, reason: str) -> OutlierReport:
    return OutlierReport(
        mask=pd.Series(False, index=series.index, dtype=bool),
        lo=None, hi=None, method="none",
        n_checked=int(series.notna().sum()), n_outliers=0, reason=reason,
    )


def detect(series: pd.Series) -> OutlierReport:
    """Soi ngoại lai một cột số. Không sửa dữ liệu, chỉ đánh dấu.

    Ưu tiên modified z-score theo MAD; khi MAD = 0 (quá nửa giá trị bằng
    nhau nên độ lệch tuyệt đối trung vị triệt tiêu) thì lùi về hàng rào
    Tukey trên tứ phân vị — vẫn bền với ngoại lai vì dựa trên thứ hạng.
    """
    s = pd.to_numeric(series, errors="coerce")
    present = s.notna()
    n = int(present.sum())
    if n < min_sample():
        return _empty_report(
            series,
            f"Chỉ có {n} giá trị số — chưa đủ {min_sample()} để kết luận ngoại lai.",
        )

    vals = s[present]
    median = float(vals.median())
    mad = float((vals - median).abs().median())

    if mad > 0:
        z = _MAD_TO_SIGMA * (s - median).abs() / mad
        thr = mad_z_threshold()
        mask = present & (z > thr)
        half = thr * mad / _MAD_TO_SIGMA
        lo, hi = median - half, median + half
        method = "mad"
        label = f"độ lệch tuyệt đối trung vị (MAD), ngưỡng {thr:g}"
    else:
        q1, q3 = float(vals.quantile(0.25)), float(vals.quantile(0.75))
        iqr = q3 - q1
        if iqr > 0:
            k = iqr_k()
            lo, hi = q1 - k * iqr, q3 + k * iqr
            mask = present & ((s < lo) | (s > hi))
            method = "iqr"
            label = f"hàng rào tứ phân vị (IQR), hệ số {k:g}"
        else:
            # Cột HẰNG + vài giá trị lạ: cả MAD lẫn IQR đều bằng 0 nên hai
            # nhánh trên đều bó tay — mà đây chính là ca 9999-placeholder
            # kinh điển (mọi dòng ghi 100, vài dòng ghi 1.000.000).
            # Không có "độ tản" để đo, nhưng khi nhóm khác biệt đủ NHỎ thì
            # bản thân sự khác biệt đã là bằng chứng: chúng là ngoại lệ.
            odd = present & (s != median)
            share = int(odd.sum()) / n
            max_share = _envf("KAORI_OUTLIER_CONST_MAX_SHARE", 0.10)
            if int(odd.sum()) == 0 or share > max_share:
                return _empty_report(
                    series,
                    "Cột gần như chỉ có một giá trị — không có độ tản để nói "
                    "giá trị nào là cực đoan.",
                )
            lo = hi = median
            mask = odd
            method = "constant"
            label = (
                f"cột gần như hằng (mọi dòng bằng {median:,.0f}), "
                f"{share:.1%} giá trị khác biệt"
            )

    mask = mask.fillna(False).astype(bool)
    k_out = int(mask.sum())
    return OutlierReport(
        mask=mask, lo=lo, hi=hi, method=method,
        n_checked=n, n_outliers=k_out,
        reason=(
            f"{k_out}/{n} giá trị nằm ngoài khoảng "
            f"[{lo:,.0f} … {hi:,.0f}] theo {label}."
            if k_out else
            f"Không có giá trị nào vượt khoảng [{lo:,.0f} … {hi:,.0f}] theo {label}."
        ),
    )


def winsorize(series: pd.Series, report: Optional[OutlierReport] = None) -> pd.Series:
    """Cắt ngọn: kéo giá trị vượt rào về đúng mép rào, GIỮ NGUYÊN dòng.

    Dùng khi cần một con số tổng không bị một ô gõ nhầm thổi bay, mà vẫn
    không được phép làm mất doanh thu của dòng đó (xoá thì tổng thiếu
    tiền — sai nặng hơn). Trả về series mới, không sửa tại chỗ.
    """
    rep = report or detect(series)
    if rep.lo is None or rep.hi is None:
        return series.copy()
    return pd.to_numeric(series, errors="coerce").clip(lower=rep.lo, upper=rep.hi)


# ─── Xu hướng bền với ngoại lai ──────────────────────────────────────

def theil_sen_slope(y: np.ndarray) -> float:
    """Độ dốc Theil–Sen: trung vị của mọi độ dốc từng cặp điểm.

    ``np.polyfit`` bậc 1 là bình phương tối thiểu — phạt bình phương sai
    số nên MỘT điểm cực đoan đủ kéo cả đường, thậm chí **lật dấu** kết
    luận "tăng"/"giảm". Theil–Sen chịu được tới ~29% điểm hỏng mà không
    đổi dấu, nên hai con số đặt cạnh nhau chính là phép thử: lệch dấu =
    xu hướng đang do ngoại lai vẽ ra, không phải do dữ liệu.

    O(n²) theo số điểm — chuỗi ở đây là điểm ĐÃ gộp theo kỳ (tháng/tuần)
    nên n vài chục; vẫn chặn trần để không có bất ngờ.
    """
    y = np.asarray(y, dtype=float)
    n = len(y)
    if n < 2:
        return 0.0
    if n > 400:  # gộp kỳ xong mà vẫn >400 điểm thì lấy mẫu đều
        idx = np.linspace(0, n - 1, 400).astype(int)
        y = y[idx]
        x = idx.astype(float)
    else:
        x = np.arange(n, dtype=float)
    i, j = np.triu_indices(len(y), k=1)
    dx = x[j] - x[i]
    ok = dx != 0
    if not ok.any():
        return 0.0
    return float(np.median((y[j] - y[i])[ok] / dx[ok]))


def trend_agreement(ols_slope: float, robust_slope: float) -> tuple[bool, Optional[str]]:
    """``(đáng tin, cảnh báo)`` cho một kết luận xu hướng.

    Không tin khi hai cách đo lệch DẤU — lúc đó câu "doanh thu đang tăng"
    chỉ là một điểm cực đoan nói hộ.
    """
    if ols_slope == 0 and robust_slope == 0:
        return True, None
    if np.sign(ols_slope) != np.sign(robust_slope) and robust_slope != 0:
        return False, (
            "Xu hướng đảo chiều khi bỏ ảnh hưởng của các kỳ cực đoan — "
            "hướng đi lên/xuống này đang do một vài kỳ bất thường vẽ ra, "
            "chưa phải xu thế chung. Hãy xem kỹ các điểm được đánh dấu "
            "trước khi kết luận."
        )
    return True, None
