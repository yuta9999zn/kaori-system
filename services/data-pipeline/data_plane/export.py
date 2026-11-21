"""
W3 — Tải Silver / Gold về máy dưới dạng CSV hoặc Parquet.

Module này chỉ chứa phần THUẦN (không DB, không HTTP) để test được bằng
vài dòng dữ liệu giả; router ``data_explorer`` ghép nó với cursor asyncpg.

Ba quyết định đáng ghi lại:

1. **Kiểu cột lấy từ từ điển, không đoán.** ``canonical_schemas.data_type``
   là thứ người dùng đã xác nhận ở bước 2. Parquet ghi đúng kiểu đó
   (integer → int64, numeric → float64, date → timestamp UTC, boolean →
   bool, còn lại → string) nên ``pd.read_parquet`` mở lên là dùng được,
   không phải ép kiểu lại. CSV không mang kiểu — ghi chuỗi như Silver lưu.

2. **Stream theo lô, không gom cả bảng.** 2 triệu dòng × JSONB không thể
   nạp hết vào RAM của một request. Cursor kéo ``EXPORT_CHUNK_ROWS`` dòng
   mỗi lượt; CSV đẩy từng lô ra ngay; Parquet ghi mỗi lô thành một row
   group vào bộ đệm xả dần (``_DrainSink``) — pyarrow chỉ cần ``tell()``,
   không cần ``seek()``, nên phần đã ghi được trả cho client ngay.

3. **Cột khai kiểu số/ngày mà dữ liệu Silver không khớp → hạ về string
   cho CẢ cột, nói ra bằng header, KHÔNG âm thầm biến giá trị thành
   null.** Lược đồ Parquet cố định từ row group đầu, nên quyết định này
   phải có trước khi ghi — router đếm vi phạm bằng một câu SQL rồi gọi
   ``demote_columns``.

Knob duy nhất: ``KAORI_EXPORT_MAX_ROWS`` (mặc định 2 triệu) — một khách
có thể muốn trần khác tuỳ máy chủ của họ. Cỡ lô là hằng số triển khai.
"""
from __future__ import annotations

import csv
import io
import json
import os
import re
import unicodedata
from dataclasses import dataclass
from datetime import date, datetime
from decimal import Decimal, InvalidOperation
from typing import Any, Iterable, Sequence
from urllib.parse import quote

import pandas as pd
import pyarrow as pa
import pyarrow.parquet as pq

# Số dòng mỗi lô: cursor prefetch + một row group Parquet. 50k dòng × ~30
# cột ≈ vài chục MB khi dựng DataFrame — đủ nhỏ cho worker 2 tiến trình,
# đủ lớn để row group Parquet nén tốt.
EXPORT_CHUNK_ROWS = 50_000

# Số dòng lấy mẫu để biết Silver có những khoá nào (cột suy ra từ rule như
# ``line_total`` không nằm trong canonical_schemas). JSONB không giữ thứ
# tự khoá nên thứ tự cột lấy theo lược đồ; khoá thừa xếp sau, theo abc.
KEY_SAMPLE_ROWS = 1_000

# Tên cột siêu dữ liệu đính kèm cuối mỗi dòng Silver — khoá để nối ngược
# về mẫu xem trước / dấu vết làm sạch (W2).
META_COLUMNS: tuple[tuple[str, str], ...] = (
    ("_row_index", "integer"),
    ("_quality_score", "numeric"),
)

# Từ vựng data_type của từ điển + bộ đoán kiểu → 5 họ kiểu Parquet.
# Không có trong bảng = text (an toàn: không mất gì, chỉ không có kiểu).
DATA_TYPE_KIND: dict[str, str] = {
    "integer": "integer",
    "int": "integer",
    "numeric": "numeric",
    "number": "numeric",
    "float": "numeric",
    "decimal": "numeric",
    "money": "numeric",
    "amount": "numeric",
    "currency": "numeric",
    "date": "date",
    "datetime": "date",
    "timestamp": "date",
    "boolean": "boolean",
    "bool": "boolean",
}

# Regex Postgres (POSIX) kiểm "giá trị text của JSONB có đúng họ kiểu
# không". Dùng trong câu SQL đếm vi phạm trước khi chốt lược đồ Parquet.
# integer chấp nhận ``5.0`` vì pandas hay ghi số nguyên dưới dạng float.
#
# integer giới hạn 18 chữ số: số 19 chữ số trở lên có thể vượt int64
# (9.22e18) → cả cột về chuỗi thay vì vỡ giữa lúc đang stream.
# date bắt đủ cả chuỗi (không chỉ 10 ký tự đầu) và tháng/ngày hợp lệ;
# ngày không có thật trong lịch (30/02, 29/02 năm thường) do
# ``violation_sql`` bắt thêm.
KIND_VALUE_REGEX: dict[str, str] = {
    "integer": r"^-?[0-9]{1,18}(\.0+)?$",
    "numeric": r"^-?[0-9]+(\.[0-9]+)?([eE][-+]?[0-9]+)?$",
    "date": (r"^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])"
             r"([ T][0-9]{2}:[0-9]{2}(:[0-9]{2}(\.[0-9]+)?)?)?"
             r"(Z|[+-][0-9]{2}(:?[0-9]{2})?)?$"),
    "boolean": r"^(true|false)$",
}

# Số đúng nghĩa số (để KHÔNG gắn dấu nháy chống công thức cho "-5").
_NUMBER_RE = re.compile(r"^[-+]?([0-9]+(\.[0-9]*)?|\.[0-9]+)([eE][-+]?[0-9]+)?$")

# Ô bắt đầu bằng những ký tự này Excel/Sheets hiểu là công thức
# (CSV injection, OWASP). Dữ liệu Silver do khách tải lên nên không tin được.
_FORMULA_TRIGGERS = ("=", "+", "-", "@", "\t", "\r")


# Ngày không có thật trong lịch, bắt bằng regex chứ không bằng make_date():
# bản make_date + interval đọc lại `row_data->>'col'` (JSONB) ~6 lần mỗi
# dòng → quét 30.887 dòng mất 14,9 s thay vì 1,1 s (đo trên Postgres thật
# 13/11). Ba regex dưới chỉ là hằng, chạy ~0,95 s và đúng cả năm nhuận thế kỷ.
_DATE_IMPOSSIBLE_RX = r"^[0-9]{4}-(02-3[01]|0[469]-31|11-31)"
_DATE_FEB29_RX = r"^[0-9]{4}-02-29"
_DATE_LEAP_FEB29_RX = (r"^([0-9]{2}(0[48]|[2468][048]|[13579][26])"
                       r"|([02468][048]|[13579][26])00)-02-29")


def violation_sql(kind: str, value_sql: str, regex_param: str) -> str:
    """Biểu thức SQL đúng khi ``value_sql`` (text, đã khác NULL) KHÔNG thuộc
    họ kiểu ``kind``. Ngày còn phải có thật trong lịch: regex họ kiểu chặn
    tháng 13 / ngày 32; ba regex hằng bắt 30/02, 31/04 và 29/02 năm không
    nhuận (1900, 2025) — 2000-02-29 hợp lệ."""
    if kind != "date":
        return f"{value_sql} !~ {regex_param}"
    return (
        f"({value_sql} !~ {regex_param}"
        f" OR {value_sql} ~ '{_DATE_IMPOSSIBLE_RX}'"
        f" OR ({value_sql} ~ '{_DATE_FEB29_RX}' AND {value_sql} !~ '{_DATE_LEAP_FEB29_RX}'))"
    )


def demoted_header(names: Sequence[str]) -> str:
    """Giá trị header ``X-Kaori-Export-Demoted``. Header HTTP chỉ chở
    latin-1, còn tên cột có thể là tiếng Việt ("số_lượng") → mã hoá phần
    trăm từng tên; dấu phẩy trong tên cũng bị mã hoá nên tách an toàn."""
    return ",".join(quote(n, safe="") for n in names)

MEDIA_TYPES = {
    "csv": "text/csv; charset=utf-8",
    "parquet": "application/vnd.apache.parquet",
}


def export_max_rows() -> int:
    """Trần số dòng một lần tải. Vượt → 413, không cắt bớt âm thầm."""
    try:
        return max(1_000, int(os.getenv("KAORI_EXPORT_MAX_ROWS", "2000000")))
    except ValueError:
        return 2_000_000


@dataclass(frozen=True)
class ColumnSpec:
    name: str
    kind: str  # integer | numeric | date | boolean | text


def kind_of(data_type: str | None) -> str:
    return DATA_TYPE_KIND.get((data_type or "").strip().lower(), "text")


def plan_columns(schema_types: Sequence[tuple[str, str]],
                 sampled_keys: Iterable[str]) -> list[ColumnSpec]:
    """Thứ tự + kiểu cột cho một dataset Silver.

    ``schema_types`` là ``[(canonical_name, data_type), …]`` theo thứ tự
    lược đồ; ``sampled_keys`` là tập khoá thật sự có trong row_data. Cột
    lược đồ không xuất hiện trong dữ liệu thì bỏ (rule có thể đã xoá);
    khoá không có trong lược đồ thì thêm vào cuối, kiểu text.
    """
    present = set(sampled_keys)
    seen: set[str] = set()
    cols: list[ColumnSpec] = []
    for name, data_type in schema_types:
        if name in present and name not in seen:
            cols.append(ColumnSpec(name, kind_of(data_type)))
            seen.add(name)
    for name in sorted(present - seen):
        if name.startswith("_"):
            continue  # tránh đụng tên với META_COLUMNS
        cols.append(ColumnSpec(name, "text"))
    return cols


def with_meta_columns(cols: Sequence[ColumnSpec]) -> list[ColumnSpec]:
    return [*cols, *(ColumnSpec(n, k) for n, k in META_COLUMNS)]


def demote_columns(cols: Sequence[ColumnSpec],
                   violations: dict[str, int]) -> tuple[list[ColumnSpec], list[str]]:
    """Cột có ≥1 giá trị không đúng họ kiểu → hạ về text. Trả về
    (cột mới, tên các cột đã hạ) để router ghi header + log."""
    demoted: list[str] = []
    out: list[ColumnSpec] = []
    for c in cols:
        if c.kind != "text" and violations.get(c.name, 0) > 0:
            out.append(ColumnSpec(c.name, "text"))
            demoted.append(c.name)
        else:
            out.append(c)
    return out, demoted


# ---------------------------------------------------------------------------
# Giá trị ô
# ---------------------------------------------------------------------------

def decode_row_data(raw: Any) -> dict:
    """asyncpg trả JSONB dưới dạng chuỗi khi pool không gắn codec — mirror
    cách gold/aggregator.py đọc. Giá trị không phải object → dòng rỗng."""
    if isinstance(raw, str):
        try:
            raw = json.loads(raw)
        except (ValueError, TypeError):
            return {}
    return raw if isinstance(raw, dict) else {}


def _cell_text(v: Any) -> str | None:
    if v is None:
        return None
    if isinstance(v, str):
        return v
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, (dict, list)):
        return json.dumps(v, ensure_ascii=False)
    if isinstance(v, (datetime, date)):
        return v.isoformat()
    return str(v)


def csv_safe(text: str) -> str:
    """Chống CSV injection: ô chữ bắt đầu bằng ``= + - @ TAB CR`` được thêm
    dấu nháy đơn để Excel hiển thị nguyên văn thay vì chạy công thức. Số
    thật (``-5``, ``+3.2``, ``1e5``) giữ nguyên để cột số vẫn là số."""
    if text and text.startswith(_FORMULA_TRIGGERS) and not _NUMBER_RE.match(text):
        return "'" + text
    return text


def _to_int(v: Any):
    """Số nguyên CHÍNH XÁC, không đi qua float64. ``pd.to_numeric`` trên cột
    có None trả float64 → 1234567890123456789 thành ...768. Giá trị đã qua
    regex 18 chữ số ở router nên luôn nằm trong int64."""
    if v is None:
        return None
    if isinstance(v, bool):
        return int(v)
    if isinstance(v, int):
        return v
    if isinstance(v, float):
        return int(v) if v.is_integer() else None
    try:
        d = Decimal(str(v).strip())
    except (InvalidOperation, ValueError):
        return None
    return int(d) if d == d.to_integral_value() else None


# ---------------------------------------------------------------------------
# CSV
# ---------------------------------------------------------------------------

class CsvStream:
    """Ghi CSV UTF-8 có BOM (Excel tiếng Việt mở đúng dấu), CRLF, quoting
    chuẩn RFC 4180 qua ``csv.writer``. Mỗi ``write`` trả bytes của lô đó."""

    def __init__(self, cols: Sequence[ColumnSpec]):
        self._names = [c.name for c in cols]

    def header(self) -> bytes:
        return "﻿".encode("utf-8") + self._encode(
            [[csv_safe(n) for n in self._names]])

    def write(self, rows: Sequence[dict]) -> bytes:
        return self._encode(
            [[csv_safe(_cell_text(r.get(n)) or "") for n in self._names] for r in rows]
        )

    def close(self) -> bytes:
        return b""

    @staticmethod
    def _encode(lines: Iterable[Sequence[str]]) -> bytes:
        buf = io.StringIO()
        w = csv.writer(buf, lineterminator="\r\n")
        w.writerows(lines)
        return buf.getvalue().encode("utf-8")


# ---------------------------------------------------------------------------
# Parquet
# ---------------------------------------------------------------------------

_ARROW_TYPES = {
    "integer": pa.int64(),
    "numeric": pa.float64(),
    "date": pa.timestamp("us", tz="UTC"),
    "boolean": pa.bool_(),
    "text": pa.string(),
}

_TRUE = {"true", "1", "yes", "y", "t"}
_FALSE = {"false", "0", "no", "n", "f"}


def arrow_schema(cols: Sequence[ColumnSpec]) -> pa.Schema:
    return pa.schema([(c.name, _ARROW_TYPES[c.kind]) for c in cols])


def _to_bool(v: Any):
    if v is None or isinstance(v, bool):
        return v
    s = str(v).strip().lower()
    if s in _TRUE:
        return True
    if s in _FALSE:
        return False
    return None


def rows_to_table(rows: Sequence[dict], cols: Sequence[ColumnSpec],
                  schema: pa.Schema) -> pa.Table:
    """Một lô dict → pa.Table đúng ``schema``. Giá trị đã được router
    kiểm trước (``demote_columns``) nên ``errors="coerce"`` ở đây chỉ còn
    là lưới cuối cho ký tự lạ, không phải cơ chế nuốt lỗi."""
    # dtype=object để pandas KHÔNG tự suy kiểu lúc dựng: [2000, None, 1]
    # mà để mặc định sẽ thành float64 (2000.0) rồi cột text in ra "2000.0".
    df = pd.DataFrame({
        c.name: pd.Series([r.get(c.name) for r in rows], dtype=object)
        for c in cols
    })
    for c in cols:
        s = df[c.name]
        if c.kind == "integer":
            df[c.name] = pd.array([_to_int(v) for v in s], dtype="Int64")
        elif c.kind == "numeric":
            df[c.name] = pd.to_numeric(s, errors="coerce").astype("float64")
        elif c.kind == "date":
            df[c.name] = pd.to_datetime(s, errors="coerce", utc=True, format="mixed")
        elif c.kind == "boolean":
            df[c.name] = s.map(_to_bool).astype("boolean")
        else:
            df[c.name] = s.map(_cell_text).astype("string")
    return pa.Table.from_pandas(df, schema=schema, preserve_index=False)


class _DrainSink:
    """File-like chỉ ghi, không seek: pyarrow ParquetWriter chỉ gọi
    ``write``/``tell``/``flush``. ``drain()`` lấy phần đã ghi ra để đẩy
    cho client rồi xoá khỏi bộ đệm — RAM chỉ giữ một row group."""

    def __init__(self):
        self._buf = bytearray()
        self._pos = 0
        self.closed = False

    def write(self, b) -> int:
        self._buf += b
        self._pos += len(b)
        return len(b)

    def tell(self) -> int:
        return self._pos

    def flush(self) -> None:
        return None

    def close(self) -> None:
        self.closed = True

    def seekable(self) -> bool:
        return False

    def writable(self) -> bool:
        return True

    def readable(self) -> bool:
        return False

    def drain(self) -> bytes:
        out = bytes(self._buf)
        self._buf = bytearray()
        return out


class ParquetStream:
    """Mỗi ``write`` = một row group; ``close`` trả footer. Ghép tất cả
    bytes theo thứ tự là một file Parquet hợp lệ."""

    def __init__(self, cols: Sequence[ColumnSpec]):
        self._cols = list(cols)
        self._schema = arrow_schema(self._cols)
        self._sink = _DrainSink()
        self._pafile = pa.PythonFile(self._sink, mode="w")
        self._writer = pq.ParquetWriter(self._pafile, self._schema,
                                        compression="snappy")

    def header(self) -> bytes:
        return b""

    def write(self, rows: Sequence[dict]) -> bytes:
        if not rows:
            return b""
        self._writer.write_table(rows_to_table(rows, self._cols, self._schema))
        return self._sink.drain()

    def close(self) -> bytes:
        self._writer.close()
        self._pafile.close()
        return self._sink.drain()


def make_stream(fmt: str, cols: Sequence[ColumnSpec]):
    return ParquetStream(cols) if fmt == "parquet" else CsvStream(cols)


# ---------------------------------------------------------------------------
# Tên file
# ---------------------------------------------------------------------------

def _ascii_slug(s: str) -> str:
    base = unicodedata.normalize("NFKD", s).encode("ascii", "ignore").decode()
    base = re.sub(r"[^A-Za-z0-9._-]+", "-", base).strip("-.")
    return base or "export"


def content_disposition(stem: str, ext: str) -> str:
    """``attachment; filename="<ascii>"; filename*=UTF-8''<utf8>`` — trình
    duyệt hiểu RFC 5987 lấy tên có dấu, client cũ lấy bản ASCII."""
    stem = re.sub(r"[\\/:*?\"<>|\r\n]+", "-", stem).strip() or "export"
    ascii_name = f"{_ascii_slug(stem)}.{ext}"
    utf8_name = quote(f"{stem}.{ext}", safe="")
    return f'attachment; filename="{ascii_name}"; filename*=UTF-8\'\'{utf8_name}'


def silver_stem(source_filename: str | None, sheet_name: str | None) -> str:
    name = source_filename or "silver"
    base = re.sub(r"\.[^.]+$", "", name)
    ext = name[len(base):].lstrip(".").lower()
    # File phẳng (CSV/TSV) được ingest với sheet_name = đuôi file → không
    # phải tên sheet thật, đừng in "don_hang-csv-silver".
    if not sheet_name or sheet_name.strip().lower() == ext:
        return f"{base}-silver"
    return f"{base}-{sheet_name}-silver"
