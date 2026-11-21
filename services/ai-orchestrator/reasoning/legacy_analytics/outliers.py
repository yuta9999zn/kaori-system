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

Chỉ MỘT knob env::

    KAORI_OUTLIER_MAD_Z (3.5) — "cực đoan tới mức nào thì gọi là cực đoan"

Đó là câu hỏi mà một khách hàng có thể trả lời khác đi. Mọi con số còn
lại trong file là HẰNG SỐ triển khai: chúng không phải lựa chọn nghiệp
vụ, chỉ là tham số kỹ thuật đã cân chỉnh theo dữ liệu thật, nên để
thành knob chỉ làm người đọc tưởng mình phải hiểu và chỉnh chúng.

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


# Hàng rào Tukey khi phải lùi về IQR — 1.5 là quy ước chuẩn của Tukey.
_IQR_K = 1.5

# Dưới ngần này giá trị thì không đủ cơ sở kết luận gì.
_MIN_SAMPLE = 8

# Cột gần-hằng: nhóm khác biệt phải NHỎ mới coi là ngoại lệ; lớn hơn thì
# đó là hai nhóm giá trị, không phải lỗi.
_CONST_MAX_SHARE = 0.10

# "Cực đoan" phải có nghĩa nghiệp vụ, không chỉ nghĩa thống kê: lệch dưới
# 15% so với trung vị thì không ai gọi là bất thường. Chặn báo động giả
# trên chuỗi ngắn và đều — đo trên doanh thu 6 tháng Đồng Xanh, MAD co
# xuống 123k nên tháng lệch 2% cũng vượt ngưỡng MAD.
_MIN_REL_DEV = 0.15

# Hai cách đo độ dốc chênh nhau quá ngần này lần thì con số không dùng
# được, dù hướng đi có thể vẫn đúng.
_TREND_MAX_RATIO = 3.0


def mad_z_threshold() -> float:
    """Knob DUY NHẤT của file — xem docstring đầu file."""
    return _envf("KAORI_OUTLIER_MAD_Z", 3.5)


def min_sample() -> int:
    return _MIN_SAMPLE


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
        """Khối gọn cho stats_card — CHỈ thứ chưa có trong `reason`.

        Câu `reason` đã nói đủ: "57/800 giá trị nằm ngoài khoảng
        [-797 … 1.577] theo độ lệch tuyệt đối trung vị (MAD), ngưỡng 3.5."
        Tách thêm method / hai ngưỡng / tổng số giá trị thành ô riêng là
        in lại cùng một thông tin bốn lần — thẻ phồng lên 14 ô và người
        đọc không biết nhìn đâu. Code cần số thô thì đọc thẳng `rep.lo`,
        `rep.hi`, `rep.method`.
        """
        return {
            "outlier_count": self.n_outliers,
            "outlier_pct": self.pct,
            "reason": self.reason,
        }


# Bách phân vị 90 gấp ≥ 100 lần bách phân vị 10 (hai bậc độ lớn) thì
# khoảng cách tự nhiên của dữ liệu là tỉ lệ, không phải hiệu. Đo theo hiệu
# trên bộ M&A 13/11, mẫu "Bất thường" gắn cờ 1.745/7.393 giá trị (23,6%) —
# toàn thương vụ lớn có thật. Hằng số triển khai, không phải knob.
_LOG_SCALE_SPAN = 100.0


def spans_orders_of_magnitude(series: pd.Series) -> bool:
    """True khi cột không âm và giá trị điển hình trải ≥ 2 bậc độ lớn.

    ⚠️ Mirror của data-pipeline rule_catalog._spans_orders_of_magnitude.
    """
    v = pd.to_numeric(series, errors="coerce").dropna()
    if len(v) < 8 or (v < 0).any():
        return False
    pos = v[v > 0]
    if len(pos) < 8:
        return False
    q10, q90 = float(pos.quantile(0.10)), float(pos.quantile(0.90))
    return q10 > 0 and q90 / q10 >= _LOG_SCALE_SPAN


def _empty_report(series: pd.Series, reason: str) -> OutlierReport:
    return OutlierReport(
        mask=pd.Series(False, index=series.index, dtype=bool),
        lo=None, hi=None, method="none",
        n_checked=int(series.notna().sum()), n_outliers=0, reason=reason,
    )


def detect(series: pd.Series, *, min_n: Optional[int] = None) -> OutlierReport:
    """Soi ngoại lai một cột số. Không sửa dữ liệu, chỉ đánh dấu.

    Ưu tiên modified z-score theo MAD; khi MAD = 0 (quá nửa giá trị bằng
    nhau nên độ lệch tuyệt đối trung vị triệt tiêu) thì lùi về hàng rào
    Tukey trên tứ phân vị — vẫn bền với ngoại lai vì dựa trên thứ hạng.

    ``min_n`` hạ sàn số mẫu cho chuỗi vốn ngắn tự nhiên. Chạy thật trên
    dữ liệu Đồng Xanh cho thấy sàn mặc định 8 là quá chặt với chuỗi đã
    GỘP THEO KỲ: 6 tháng dữ liệu = 6 điểm, nên một tháng bị gõ thừa số 0
    không hề bị đánh dấu. Sàn thấp hơn ở đó vẫn an toàn vì trung vị và
    MAD chỉ cần vài điểm là ổn định — cái thiếu là độ tin, không phải
    tính đúng, và mỗi điểm ở đây là tổng của cả trăm dòng gốc.
    """
    floor = min_sample() if min_n is None else max(3, int(min_n))
    s = pd.to_numeric(series, errors="coerce")
    present = s.notna()
    n = int(present.sum())
    if n < floor:
        return _empty_report(
            series,
            f"Chỉ có {n} giá trị số — chưa đủ {floor} để kết luận ngoại lai.",
        )

    vals = s[present]
    median_raw = float(vals.median())
    # Dữ liệu trải nhiều bậc độ lớn → khoảng cách tự nhiên là TỈ LỆ. Đo trên
    # log1p rồi đổi ngưỡng ngược về giá trị (xem spans_orders_of_magnitude).
    log_scale = spans_orders_of_magnitude(vals)
    if log_scale:
        s = np.log1p(s)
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
            k = _IQR_K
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
            max_share = _CONST_MAX_SHARE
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
    if log_scale:
        s = np.expm1(s)
        lo, hi = float(np.expm1(lo)), float(np.expm1(hi))
        label += " — đo theo tỉ lệ (thang log) vì dữ liệu trải nhiều bậc độ lớn"

    # Sàn tương đối: "cực đoan" phải có nghĩa về NGHIỆP VỤ, không chỉ về
    # thống kê. Trên chuỗi ngắn và đều, MAD co lại rất nhỏ nên một chênh
    # lệch tí hon cũng vượt ngưỡng — chạy thật trên doanh thu 6 tháng của
    # Đồng Xanh (32,97tr … 33,83tr), MAD chỉ 123k nên tháng 1 bị gắn cờ
    # dù chỉ lệch 2% so với trung vị. Không ai gọi đó là bất thường.
    #
    # Nhân với |trung vị| chứ không phải với độ tản: khi trung vị xấp xỉ 0
    # (dữ liệu đã chuẩn hoá quanh gốc) thì sàn này tự tắt và hàng rào
    # thống kê giữ nguyên quyền quyết định.
    rel = _MIN_REL_DEV
    if rel > 0 and abs(median_raw) > 0:
        material = (s - median_raw).abs() >= rel * abs(median_raw)
        mask = mask & material.fillna(False)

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

    Hai kiểu sai, không chỉ một:

    1. **Lệch DẤU** — câu "doanh thu đang tăng" do đúng một kỳ cực đoan
       nói hộ, thực tế đang giảm.
    2. **Lệch ĐỘ LỚN** — hướng thì đúng nhưng con số thì vô nghĩa. Chạy
       thật trên dữ liệu Đồng Xanh (một đơn hàng gõ thừa số 0):
       ``slope_per_period`` ra 39.335.514₫/tháng trong khi độ dốc bền chỉ
       304.000₫/tháng — lệch 130 lần, cùng dấu nên phiên bản đầu của hàm
       này im lặng cho qua. Người đọc thấy "mỗi tháng tăng 39 triệu" và
       đi lập kế hoạch theo con số đó.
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

    a, b = abs(float(ols_slope)), abs(float(robust_slope))
    hi, lo = max(a, b), min(a, b)
    limit = _TREND_MAX_RATIO
    if lo > 0 and hi / lo > limit:
        return False, (
            f"Mức tăng/giảm mỗi kỳ chênh nhau {hi / lo:.0f} lần giữa hai cách "
            f"đo ({hi:,.0f} so với {lo:,.0f}) — hướng đi thì rõ nhưng CON SỐ "
            f"đang bị vài kỳ cực đoan thổi lên. Dùng mức bền ({lo:,.0f}/kỳ) "
            f"khi lập kế hoạch, và kiểm tra lại các kỳ được đánh dấu xem có "
            f"phải nhập sai không."
        )
    if lo == 0 and hi > 0:
        return False, (
            "Một trong hai cách đo cho mức thay đổi bằng 0 còn cách kia thì "
            "không — dữ liệu chưa đủ ổn định để kết luận xu hướng."
        )
    return True, None
