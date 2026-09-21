"""
W12 — dữ liệu thiếu: nói ra bao nhiêu dòng bị loại, và đừng loại bừa.

Toàn bộ engine phân tích đang gọi ``dropna()`` trần ở chín chỗ. Nó là
**xoá theo dòng** (listwise deletion): một ô trống ở BẤT KỲ cột nào là
mất cả dòng. Hệ quả cộng dồn rất nhanh và hoàn toàn im lặng — đo trên
bảng 5 cột, mỗi cột thiếu 5% độc lập::

    10.000 dòng vào  →  7.770 dòng được dùng  →  mất 22,3%

Thẻ kết quả ghi ``rows_clustered: 7770`` và không một chữ nào nói 2.230
dòng đã biến mất. Người đọc tưởng đang nhìn toàn bộ khách hàng của mình,
thực ra chỉ nhìn nhóm khách *có đủ thông tin* — mà nhóm đó gần như chắc
chắn khác nhóm thiếu thông tin (khách mới, khách kênh phụ, đơn nhập
tay). Kết luận vì thế lệch có hệ thống, không phải lệch ngẫu nhiên.

Ba việc module này làm:

1. **Đếm và nói ra.** Mọi chỗ loại dòng đều trả kèm số liệu: bao nhiêu
   dòng vào, bao nhiêu còn lại, cột nào gây mất nhiều nhất.
2. **Loại theo đúng cột THỰC DÙNG.** `_clustering` đang `dropna()` trên
   MỌI cột số kể cả cột nó không đưa vào mô hình — mất dòng oan.
3. **Bỏ CỘT thay vì bỏ DÒNG khi cột đó thiếu quá nhiều.** Một cột trống
   40% mà kéo theo 40% số dòng thì thà bỏ cột: giữ được dòng, và các cột
   còn lại vẫn nói lên điều gì đó. Có nói rõ đã bỏ cột nào.

Mất quá ngưỡng thì gắn cờ không đáng tin — cùng tinh thần K-3 và
``churn_ml.trust_note``: thà nhận "kết quả này chỉ đại diện cho một phần
dữ liệu" còn hơn để khách tưởng đang nhìn toàn cảnh.

Một knob env::

    KAORI_MISSING_MAX_DROP_PCT (0.30) mất quá tỉ lệ này thì gắn cờ nặng

Đó là khẩu vị rủi ro — khách khác nhau chấp nhận mức khác nhau. Hai con
số còn lại (ngưỡng bỏ cột, sàn số cột) là hằng số triển khai.
"""
from __future__ import annotations

import os
from dataclasses import dataclass, field
from typing import Optional

import pandas as pd


def _envf(name: str, default: float) -> float:
    try:
        return float(os.getenv(name, default))
    except (TypeError, ValueError):
        return default


def max_drop_pct() -> float:
    return _envf("KAORI_MISSING_MAX_DROP_PCT", 0.30)


# Cột thiếu quá ngần này thì bỏ CỘT thay vì để nó kéo theo hàng loạt dòng.
_MAX_COL_PCT = 0.20

# Không bỏ cột xuống dưới hai cột — dưới đó không còn gì để phân tích.
_MIN_COLS = 2


def max_col_pct() -> float:
    return _MAX_COL_PCT


def min_cols() -> int:
    return _MIN_COLS


@dataclass
class MissingReport:
    """Dữ liệu đã mất trong MỘT bước chuẩn bị, và vì sao."""
    n_input: int
    n_kept: int
    columns_used: list[str] = field(default_factory=list)
    dropped_columns: list[str] = field(default_factory=list)
    by_column: list[dict] = field(default_factory=list)

    @property
    def n_dropped(self) -> int:
        return max(0, self.n_input - self.n_kept)

    @property
    def pct_dropped(self) -> float:
        return round(self.n_dropped / self.n_input, 4) if self.n_input else 0.0

    @property
    def severe(self) -> bool:
        return self.pct_dropped > max_drop_pct()

    @property
    def note(self) -> str:
        if self.n_input == 0:
            return "Không có dòng nào để phân tích."
        parts: list[str] = []
        if self.dropped_columns:
            parts.append(
                "Đã BỎ CỘT " + ", ".join(f"'{c}'" for c in self.dropped_columns)
                + " vì thiếu quá nhiều — bỏ cột giữ được dòng, bỏ dòng thì mất "
                "luôn cả những thông tin khác trên dòng đó."
            )
        if self.n_dropped == 0:
            parts.append(f"Dùng trọn {self.n_input:,} dòng, không dòng nào bị loại.")
        else:
            top = self.by_column[0] if self.by_column else None
            because = (
                f" Cột gây mất nhiều nhất là '{top['column']}' "
                f"(trống {top['pct']:.1%})." if top else ""
            )
            parts.append(
                f"Bỏ {self.n_dropped:,}/{self.n_input:,} dòng "
                f"({self.pct_dropped:.1%}) vì thiếu dữ liệu ở cột cần dùng."
                + because
            )
        if self.severe:
            parts.append(
                "⚠ Hơn "
                f"{max_drop_pct():.0%} dữ liệu không vào được phân tích này. "
                "Kết quả chỉ đại diện cho phần dữ liệu ĐẦY ĐỦ THÔNG TIN — mà "
                "phần thiếu thông tin thường là nhóm khác hẳn (khách mới, đơn "
                "nhập tay, kênh phụ), nên con số có thể lệch theo một hướng. "
                "Hãy bổ sung dữ liệu cho các cột nêu trên trước khi dùng kết "
                "quả này làm căn cứ quyết định."
            )
        return " ".join(parts)

    def as_meta(self) -> dict:
        """Khối gọn để nhét vào stats_card.

        Không mất gì thì chỉ trả MỘT câu. Thấy trên màn hình thật: bộ dữ
        liệu sạch vẫn sinh ra bốn ô "0 / 0,0%" xếp cạnh nhau — đúng nhưng
        là nhiễu, và thẻ phân phối vốn đã mười ô. Chi tiết chỉ có nghĩa
        khi thật sự mất dữ liệu.
        """
        # Không mất gì thì câu `note` ("Dùng trọn 800 dòng, không dòng nào
        # bị loại") đã nói đủ — thêm ô "rows_used: 800" là in lại y nguyên.
        if self.n_dropped == 0 and not self.dropped_columns:
            return {"missing_note": self.note}

        meta: dict = {
            "rows_used": self.n_kept,
            "missing_note": self.note,
            "rows_input": self.n_input,
        }
        meta["rows_dropped_missing"] = self.n_dropped
        meta["rows_dropped_pct"] = self.pct_dropped
        if self.dropped_columns:
            meta["columns_dropped_missing"] = self.dropped_columns
        if self.n_dropped and self.by_column:
            meta["missing_by_column"] = [
                f"{c['column']} ({c['pct']:.1%})" for c in self.by_column[:3]
            ]
        return meta


def _column_stats(df: pd.DataFrame, columns: list[str]) -> list[dict]:
    n = len(df)
    stats = []
    for c in columns:
        miss = int(df[c].isna().sum())
        if miss:
            stats.append({
                "column": str(c),
                "missing": miss,
                "pct": round(miss / n, 4) if n else 0.0,
            })
    return sorted(stats, key=lambda s: s["missing"], reverse=True)


def prepare(
    df: pd.DataFrame,
    columns: list[str],
    *,
    prune_columns: bool = False,
    required: Optional[list[str]] = None,
) -> tuple[pd.DataFrame, MissingReport]:
    """Lấy phần dữ liệu dùng được cho một bước phân tích, kèm báo cáo.

    ``columns`` là các cột THỰC SỰ dùng — không truyền cả bảng vào, vì
    một ô trống ở cột không liên quan cũng đủ giết cả dòng.

    ``prune_columns=True``: cột nào thiếu quá ngưỡng thì bỏ CỘT thay vì
    để nó kéo theo hàng loạt dòng. Dùng cho phân nhóm / hồi quy, nơi
    thiếu một biến không làm hỏng cả phép tính.

    ``required``: cột không bao giờ được bỏ (cột ngày, cột chỉ tiêu) —
    thiếu nó thì dòng đó thật sự không dùng được.
    """
    cols = [c for c in columns if c in df.columns]
    n_in = len(df)
    if not cols:
        return df.iloc[0:0], MissingReport(n_input=n_in, n_kept=0)

    keep_always = set(required or [])
    dropped_cols: list[str] = []

    if prune_columns:
        limit = max_col_pct()
        floor = min_cols()
        # Xét từ cột thiếu nhiều nhất xuống, dừng khi chạm sàn số cột.
        for stat in _column_stats(df, cols):
            if len(cols) - len(dropped_cols) <= floor:
                break
            col = stat["column"]
            if col in keep_always or stat["pct"] <= limit:
                continue
            dropped_cols.append(col)
        cols = [c for c in cols if c not in dropped_cols]

    subset = df[cols]
    by_column = _column_stats(df, cols)
    kept = subset.dropna()

    return kept, MissingReport(
        n_input=n_in, n_kept=len(kept),
        columns_used=[str(c) for c in cols],
        dropped_columns=dropped_cols,
        by_column=by_column,
    )
