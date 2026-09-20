"""
W1 — chọn cột chỉ tiêu theo TÊN, không lấy bừa cột số đầu tiên.

Lỗi lệch #1 của đợt thử nhà phân phối 15/08: `statistical.py` dùng
`config.get("target_col") or num_cols[0]`. Với Online Retail II thứ tự
cột là `Invoice, StockCode, Quantity, Price, Customer ID, ...` nên
"xu hướng doanh thu" thực chất vẽ **Quantity** — con số đúng của một
đại lượng sai. Test xanh, biểu đồ đẹp, kết luận sai.

Module này thay chỗ đó bằng ba việc:

  1. **Loại cột định danh** — `Invoice`, `Mã KH`, `StockCode`, `STT`,
     `năm`, `tháng` là số nhưng không bao giờ là chỉ tiêu.
  2. **Xếp hạng theo nghĩa của tên** — tiền (doanh thu / thành tiền /
     amount) đứng trên đơn giá, đơn giá đứng trên số lượng.
  3. **Khai nguồn** — trả kèm `source` để kết quả + nhận xét nói rõ
     "cột này do bạn chọn" hay "Kaori tự đoán theo tên cột". Người
     đọc biết mức tin cậy của con số mình đang nhìn.

Tiếng Việt có dấu được chuẩn hoá trước khi so ("Thành tiền" →
`thanh_tien`), nên không cần liệt kê cả biến thể có dấu lẫn không.

Không hardcode theo một bộ dữ liệu: đây là từ vựng nghiệp vụ chung,
mở rộng bằng cách thêm từ vào bảng chứ không thêm nhánh if.
"""
from __future__ import annotations

import re
import unicodedata
from typing import Iterable, Optional

# Nguồn của cột đã chọn — đi thẳng vào kết quả phân tích.
SOURCE_USER = "user"            # người dùng chọn trên giao diện
SOURCE_HEURISTIC = "heuristic"  # đoán được theo nghĩa của tên cột
SOURCE_FALLBACK = "fallback"    # không tên nào có nghĩa → lấy cột đầu

# Bậc ưu tiên. Bậc nhỏ hơn thắng. Trong cùng bậc, giữ thứ tự cột gốc.
_MEASURE_TIERS: list[tuple[int, tuple[str, ...]]] = [
    # Bậc 1 — tiền đã thành tổng: cái SME gọi là "doanh thu".
    (1, (
        "doanh_thu", "thanh_tien", "tong_tien", "tong_cong", "so_tien",
        "gia_tri", "loi_nhuan", "revenue", "amount", "total", "sales",
        "turnover", "gross", "net", "profit", "subtotal", "linetotal",
    )),
    # Bậc 2 — tiền trên một đơn vị.
    (2, ("don_gia", "unit_price", "price", "gia_ban", "gia")),
    # Bậc 3 — đếm được nhưng không phải tiền.
    (3, ("so_luong", "quantity", "qty", "sl", "count", "volume")),
]

# Không bao giờ là chỉ tiêu, dù kiểu số.
_IDENTIFIER_PATTERNS: tuple[str, ...] = (
    "id", "ma", "code", "stt", "so_thu_tu", "index", "idx", "key",
    "sku", "barcode", "invoice", "hoa_don", "so_hd", "don_hang",
    "order_no", "phone", "dien_thoai", "zip", "postal", "cccd", "cmnd",
    "mst", "tax_code", "so_tai_khoan", "account_no",
)

# Cột thời gian dạng số — là trục, không phải chỉ tiêu.
_TIME_PART_PATTERNS: tuple[str, ...] = (
    "nam", "thang", "ngay", "quy", "tuan",
    "year", "month", "day", "quarter", "week", "hour", "minute",
)


def normalise(name: str) -> str:
    """'Thành tiền (VNĐ)' → 'thanh_tien_vnd'. Bỏ dấu, gom ký tự lạ."""
    if not name:
        return ""
    decomposed = unicodedata.normalize("NFD", str(name))
    stripped = "".join(c for c in decomposed if unicodedata.category(c) != "Mn")
    # đ/Đ không phải dấu tổ hợp nên NFD không tách được.
    stripped = stripped.replace("đ", "d").replace("Đ", "D")
    return re.sub(r"_+", "_", re.sub(r"[^a-z0-9]+", "_", stripped.lower())).strip("_")


def _tokens(norm: str) -> list[str]:
    return [t for t in norm.split("_") if t]


def _matches(norm: str, patterns: Iterable[str]) -> bool:
    """Khớp theo TOKEN, không khớp theo chuỗi con.

    Khớp chuỗi con làm `ma` ăn cả `email`, `format`, `thanh_toan`; và
    `id` ăn cả `provide`. Token hoá rồi so bằng nhau tránh hẳn lớp lỗi
    đó, đổi lại phải liệt kê cả cụm nhiều từ (`don_gia`) — chấp nhận
    được vì bảng từ vựng nhỏ và đọc được.
    """
    toks = _tokens(norm)
    if not toks:
        return False
    tokset = set(toks)
    for p in patterns:
        if "_" in p:
            if p in norm:
                return True
        elif p in tokset:
            return True
    return False


def is_identifier_like(name: str) -> bool:
    """Cột định danh (mã, số chứng từ, số điện thoại) — không phải chỉ tiêu."""
    return _matches(normalise(name), _IDENTIFIER_PATTERNS)


def is_time_part(name: str) -> bool:
    """Cột 'năm'/'tháng' dạng số — trục thời gian, không phải chỉ tiêu."""
    return _matches(normalise(name), _TIME_PART_PATTERNS)


def _measure_tier(name: str) -> Optional[int]:
    norm = normalise(name)
    for tier, patterns in _MEASURE_TIERS:
        if _matches(norm, patterns):
            return tier
    return None


def suggest_measure_column(candidates: Iterable[str]) -> Optional[str]:
    """Cột chỉ tiêu gợi ý, hoặc None nếu không còn ứng viên nào.

    Ưu tiên: bậc nghĩa (tiền > đơn giá > số lượng) → cột không phải
    định danh/thời gian → cột đầu tiên. Trong cùng bậc giữ thứ tự gốc
    để kết quả tất định (cùng dữ liệu, cùng câu trả lời).
    """
    cols = [c for c in candidates if c is not None]
    if not cols:
        return None

    best: Optional[tuple[int, int, str]] = None
    for order, col in enumerate(cols):
        tier = _measure_tier(col)
        if tier is None:
            continue
        if is_identifier_like(col):
            # 'Mã đơn giá' kiểu này là mã, không phải tiền.
            continue
        key = (tier, order, col)
        if best is None or key < best:
            best = key
    if best is not None:
        return best[2]

    neutral = [c for c in cols if not is_identifier_like(c) and not is_time_part(c)]
    return neutral[0] if neutral else cols[0]


def resolve_measure_column(
    candidates: Iterable[str],
    configured: Optional[str] = None,
) -> tuple[Optional[str], str]:
    """``(cột, nguồn)`` cho một lần chạy phân tích.

    `configured` là giá trị người dùng chọn trên giao diện (W1). Có thì
    dùng nguyên — kể cả khi heuristic nghĩ khác, vì người dùng biết dữ
    liệu của họ. Chỉ bỏ qua khi cột đó không có trong dữ liệu.
    """
    cols = [c for c in candidates if c is not None]
    if configured and configured in cols:
        return configured, SOURCE_USER

    suggested = suggest_measure_column(cols)
    if suggested is None:
        return None, SOURCE_FALLBACK
    source = SOURCE_HEURISTIC if _measure_tier(suggested) is not None else SOURCE_FALLBACK
    return suggested, source


# ─── Trục thời gian + cột nhóm ───────────────────────────────────────

_DATE_HINTS: tuple[str, ...] = (
    "ngay", "thoi_gian", "date", "datetime", "timestamp", "created",
    "invoicedate", "order_date", "ngay_ban", "ngay_lap",
)

_GROUP_HINTS: tuple[str, ...] = (
    "khach_hang", "customer", "client", "nhom", "loai", "danh_muc",
    "category", "segment", "region", "khu_vuc", "chi_nhanh", "branch",
    "kenh", "channel", "nhan_vien", "staff", "country", "quoc_gia",
)


def suggest_date_column(candidates: Iterable[str]) -> Optional[str]:
    cols = [c for c in candidates if c is not None]
    if not cols:
        return None
    for col in cols:
        if _matches(normalise(col), _DATE_HINTS):
            return col
    return cols[0]


def suggest_group_column(candidates: Iterable[str]) -> Optional[str]:
    """Cột để nhóm/xẻ theo. Ở đây cột định danh KHÔNG bị loại —
    'Mã khách hàng' chính là thứ ta muốn nhóm theo."""
    cols = [c for c in candidates if c is not None]
    if not cols:
        return None
    for col in cols:
        if _matches(normalise(col), _GROUP_HINTS):
            return col
    return cols[0]


# ─── Đơn vị của cột — để biểu đồ ghi đúng trục (W6) ──────────────────

UNIT_MONEY = "vnd"        # tiền: trục format "25 triệu ₫"
UNIT_COUNT = "count"      # đếm được: "1.250"
UNIT_RATIO = "ratio"      # tỉ lệ 0..1: "12,5%"
UNIT_PLAIN = "plain"      # không biết → để nguyên số


_RATIO_HINTS: tuple[str, ...] = (
    "ty_le", "tile", "rate", "ratio", "pct", "percent", "phan_tram",
    "retention", "conversion", "margin_pct", "growth",
)


def measure_unit(name: str) -> str:
    """Đơn vị hiển thị của một cột chỉ tiêu, suy từ TÊN cột.

    Chỉ suy từ tên chứ không nhìn giá trị: một cột doanh thu toàn số nhỏ
    (đơn vị nghìn đồng) vẫn là tiền, còn một cột "số lượng" giá trị hàng
    triệu vẫn là đếm. Tên là thứ người dùng đặt theo nghiệp vụ, đáng tin
    hơn khoảng giá trị.

    Trả về một trong ``UNIT_*``. Nhánh 'không biết' cố ý trả PLAIN thay
    vì đoán bừa — thà không ghi đơn vị còn hơn ghi "₫" lên một cột tuổi.
    """
    norm = normalise(name)
    if not norm:
        return UNIT_PLAIN
    if _matches(norm, _RATIO_HINTS):
        return UNIT_RATIO
    tier = _measure_tier(name)
    if tier in (1, 2) and not is_identifier_like(name):
        return UNIT_MONEY
    if tier == 3:
        return UNIT_COUNT
    return UNIT_PLAIN


def axis_meta(
    *,
    x_key: str,
    y_key: str,
    x_label: Optional[str] = None,
    y_label: Optional[str] = None,
    y_unit: Optional[str] = None,
    x_unit: Optional[str] = None,
) -> dict[str, str]:
    """Khối ``meta`` chuẩn cho một khối biểu đồ.

    Biểu đồ không có tên trục thì người đọc thấy đường đi lên nhưng không
    biết trục tung là tiền hay số lượng — đúng lớp lỗi mà W1 đã diệt ở
    khâu chọn cột (số đúng của một đại lượng sai). ``x_key``/``y_key`` là
    TÊN TRƯỜNG trong data để FE khỏi phải đoán theo thứ tự khoá.
    """
    meta = {
        "x_axis": x_key,
        "y_axis": y_key,
        "x_label": x_label or x_key,
        "y_label": y_label or y_key,
        "y_unit": y_unit or measure_unit(y_label or y_key),
    }
    if x_unit:
        meta["x_unit"] = x_unit
    return meta
