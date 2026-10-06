"""
export.py — W3: xuất Silver / Gold ra CSV và Parquet.

Vì sao module này tồn tại
-------------------------
Người làm phân tích (DA/DS) cần mang dữ liệu đã làm sạch ra công cụ của họ.
Silver nằm trong Postgres dưới dạng ``silver_rows.row_data`` JSONB — không có
file Parquet sẵn, nên file tải về phải được sinh từ DB.

Ba quyết định đáng ghi lại:

1. **Kiểu cột của Parquet lấy từ hồ sơ toàn cột, không đoán theo từng lô.**
   Đoán theo lô thì lô đầu toàn ô trống sẽ ra kiểu khác lô sau, và Parquet
   từ chối file có lược đồ đổi giữa chừng. ``SILVER_PROFILE_SQL`` quét cả bộ
   dữ liệu một lần trong DB rồi ``decide_kinds`` chốt kiểu.

   Silver thật lưu gần như mọi giá trị dạng CHUỖI (``"amount": "505.3"``) —
   nguồn là CSV và bước làm sạch không ép kiểu. Kiểu thật nằm ở
   ``canonical_schemas.data_type``, thứ người dùng xác nhận ở bước lược đồ.
   Vì vậy chuỗi chỉ được đổi thành số khi HAI điều cùng đúng: lược đồ khai
   cột là ``integer``/``numeric``, và mọi ô đều đọc được thành số. Cột trông
   như số nhưng khai là chữ (mã bưu chính, số hoá đơn) giữ nguyên chuỗi —
   đổi thành số là mất số 0 đứng đầu.

2. **Dữ liệu không khớp kiểu đã chốt thì hạ cả cột về chuỗi, không biến ô
   lỗi thành null.** Biểu thức chính quy trong hồ sơ chỉ biết "trông giống
   ngày"; ``2026-02-30`` lọt qua nó nhưng không phải ngày có thật. Gặp ô như
   vậy, ``write_parquet`` ghi lại từ đầu với cột đó là chuỗi — người dùng
   nhận đủ nguyên văn thay vì mất dữ liệu mà không biết.

3. **Ghi ra file tạm rồi mới trả**, thay vì đẩy thẳng từng lô về trình
   duyệt. Lỗi lộ ra trước khi phản hồi bắt đầu (thành mã lỗi đàng hoàng
   thay vì file cụt), và kết nối DB được trả lại ngay khi đọc xong chứ
   không bị giữ theo tốc độ mạng của người tải.
"""
from __future__ import annotations

import csv
import io
import json
import os
import unicodedata
from datetime import datetime
from decimal import Decimal
from typing import Any, AsyncIterator, Callable, Iterable, Mapping, Optional
from urllib.parse import quote

import pyarrow as pa
import pyarrow.parquet as pq

# Số dòng mỗi lô đọc từ DB / ghi vào file. Đủ nhỏ để một lô JSONB rộng không
# chiếm quá vài chục MB, đủ lớn để Parquet có row group hợp lý.
EXPORT_CHUNK_ROWS = 20_000

_UTF8_BOM = b"\xef\xbb\xbf"

_ARROW_TYPES: dict[str, pa.DataType] = {
    "int":         pa.int64(),
    "float":       pa.float64(),
    "bool":        pa.bool_(),
    "timestamp":   pa.timestamp("us"),
    "timestamptz": pa.timestamp("us", tz="UTC"),
    "string":      pa.string(),
}

# Hồ sơ kiểu của từng cột trong một bộ Silver. ``FILTER`` để ô null (và ô
# khác loại) không kéo ``bool_and`` về sai; ``COALESCE`` vì cột không có ô
# nào thuộc loại đó thì ``bool_and`` trả NULL.
#
# Hai mẫu số-dạng-chuỗi cố ý KHÔNG nhận số có số 0 đứng đầu ("00123"): đó là
# mã, không phải số lượng.
#
# Mẫu ngày chỉ nhận dạng KHÔNG kèm múi giờ — đúng cái ``rule_parse_date``
# ghi ra (``%Y-%m-%d``). Chuỗi có múi giờ ở lại dạng chuỗi: trộn ngày có và
# không có múi giờ trong một cột là thứ không nên tự quyết thay người dùng.
SILVER_PROFILE_SQL = r"""
    SELECT kv.key,
           bool_or(jsonb_typeof(kv.value) = 'number')             AS has_number,
           bool_or(jsonb_typeof(kv.value) = 'string')             AS has_string,
           bool_or(jsonb_typeof(kv.value) = 'boolean')            AS has_bool,
           bool_or(jsonb_typeof(kv.value) IN ('object', 'array')) AS has_nested,
           COALESCE(bool_and((kv.value #>> '{}') ~ '^-?[0-9]+$')
                    FILTER (WHERE jsonb_typeof(kv.value) = 'number'),
                    FALSE)                                        AS all_int,
           COALESCE(bool_and((kv.value #>> '{}') ~
                    '^[0-9]{4}-[0-9]{2}-[0-9]{2}([T ][0-9]{2}:[0-9]{2}(:[0-9]{2}(\.[0-9]{1,6})?)?)?$')
                    FILTER (WHERE jsonb_typeof(kv.value) = 'string'),
                    FALSE)                                        AS all_iso,
           COALESCE(bool_and((kv.value #>> '{}') ~ '^-?(0|[1-9][0-9]*)$')
                    FILTER (WHERE jsonb_typeof(kv.value) = 'string'),
                    FALSE)                                        AS all_int_text,
           COALESCE(bool_and((kv.value #>> '{}') ~ '^-?(0|[1-9][0-9]*)(\.[0-9]+)?$')
                    FILTER (WHERE jsonb_typeof(kv.value) = 'string'),
                    FALSE)                                        AS all_num_text
      FROM silver_rows sr
     CROSS JOIN LATERAL jsonb_each(sr.row_data) AS kv(key, value)
     WHERE sr.file_id = $1
       AND sr.enterprise_id = $2
     GROUP BY kv.key
"""

# Kiểu cột người dùng đã xác nhận ở bước lược đồ, theo tên cột canonical
# (cũng là khoá trong ``row_data``).
SILVER_DECLARED_TYPES_SQL = """
    SELECT canonical_name, data_type
      FROM canonical_schemas
     WHERE file_id = $1
       AND enterprise_id = $2
"""

_DECLARED_NUMERIC = {"integer", "numeric"}

# Gold có lược đồ cố định (bảng ``gold_features``) nên kiểu khai tĩnh.
# Tiền là NUMERIC(14,4) trong DB (K-9); file xuất dùng float64 để mở ra là
# tính được ngay trong pandas — cùng cách API JSON của Gold đang trả.
GOLD_EXPORT_KINDS: dict[str, str] = {
    "customer_external_id": "string",
    "revenue_at_risk":      "float",
    "last_purchase_at":     "timestamptz",
    "total_purchases":      "float",
    "purchase_count":       "int",
    "avg_purchase_value":   "float",
    "is_actioned":          "bool",
    "actioned_at":          "timestamptz",
    "computed_at":          "timestamptz",
}


class InconsistentColumnsError(Exception):
    """Một dòng có bộ cột khác dòng đầu tiên của bộ dữ liệu."""


class ColumnConversionError(Exception):
    """Giá trị trong ``column`` không đổi được sang kiểu đã chốt."""

    def __init__(self, column: str):
        super().__init__(column)
        self.column = column


def export_max_rows() -> int:
    """Trần số dòng cho một lần tải (``KAORI_EXPORT_MAX_ROWS``)."""
    return int(os.getenv("KAORI_EXPORT_MAX_ROWS", "2000000"))


# ---------------------------------------------------------------------------
# Kiểu cột
# ---------------------------------------------------------------------------

def decide_kinds(
    profiles: Iterable[Mapping[str, Any]],
    declared: Optional[Mapping[str, str]] = None,
) -> dict[str, str]:
    """Hồ sơ cột (``SILVER_PROFILE_SQL``) + kiểu đã khai → kiểu Parquet.

    Chỉ gán kiểu chặt khi cả cột thuần một loại. Cột lẫn nhiều loại, cột có
    giá trị lồng nhau, hoặc cột toàn null đều thành chuỗi — giữ nguyên văn
    an toàn hơn ép kiểu rồi mất ô.

    ``declared`` là ``canonical_schemas.data_type`` theo tên cột. Cột chuỗi
    chỉ thành số khi lược đồ khai nó là số VÀ mọi ô đọc được thành số.
    """
    declared = declared or {}
    kinds: dict[str, str] = {}
    for p in profiles:
        seen = [bool(p["has_number"]), bool(p["has_string"]),
                bool(p["has_bool"]), bool(p["has_nested"])]
        if sum(seen) != 1 or p["has_nested"]:
            kind = "string"
        elif p["has_number"]:
            kind = "int" if p["all_int"] else "float"
        elif p["has_bool"]:
            kind = "bool"
        elif declared.get(p["key"]) in _DECLARED_NUMERIC and p["all_num_text"]:
            whole = declared[p["key"]] == "integer" and p["all_int_text"]
            kind = "int" if whole else "float"
        else:
            kind = "timestamp" if p["all_iso"] else "string"
        kinds[p["key"]] = kind
    return kinds


def _values(columns: list[str], row: Mapping[str, Any]) -> list[Any]:
    if len(row) != len(columns):
        raise InconsistentColumnsError(
            f"row has {len(row)} columns, dataset has {len(columns)}")
    try:
        return [row[c] for c in columns]
    except KeyError as exc:
        raise InconsistentColumnsError(f"row is missing column {exc}") from exc


def _to_text(value: Any) -> Optional[str]:
    if value is None or isinstance(value, str):
        return value
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, (dict, list)):
        return json.dumps(value, ensure_ascii=False)
    if isinstance(value, datetime):
        return value.isoformat()
    if isinstance(value, Decimal):
        return format(value, "f")
    return str(value)


# ---------------------------------------------------------------------------
# CSV
# ---------------------------------------------------------------------------

def _csv_cell(value: Any) -> Any:
    if value is None:
        return ""
    # Số để nguyên cho csv.writer tự in; bool là lớp con của int nên phải
    # loại ra, không thì True thành "True" thay vì "true".
    if isinstance(value, (int, float)) and not isinstance(value, bool):
        return value
    return _to_text(value)


async def write_csv(
    fileobj,
    chunks: AsyncIterator[list[Mapping[str, Any]]],
    columns: Optional[list[str]] = None,
) -> int:
    """Ghi các lô dòng ra ``fileobj`` dạng CSV UTF-8 (có BOM). Trả số dòng.

    ``columns`` bỏ trống thì lấy theo dòng đầu tiên.
    """
    total = 0
    wrote_header = False
    async for chunk in chunks:
        if not chunk:
            continue
        if columns is None:
            columns = list(chunk[0].keys())
        buf = io.StringIO(newline="")
        writer = csv.writer(buf, lineterminator="\r\n")
        if not wrote_header:
            fileobj.write(_UTF8_BOM)
            writer.writerow(columns)
            wrote_header = True
        for row in chunk:
            writer.writerow([_csv_cell(v) for v in _values(columns, row)])
        fileobj.write(buf.getvalue().encode("utf-8"))
        total += len(chunk)
    return total


# ---------------------------------------------------------------------------
# Parquet
# ---------------------------------------------------------------------------

def _naive_timestamp(value: Any) -> Optional[datetime]:
    if value is None or isinstance(value, datetime):
        return value
    return datetime.fromisoformat(value)


def _whole_number(value: Any) -> int:
    # Chỉ nhận chuỗi; float 2.5 mà rơi vào cột int thì phải lỗi để cột bị hạ
    # kiểu, không được cắt lặng lẽ thành 2.
    if not isinstance(value, str):
        raise TypeError(f"not a whole number: {value!r}")
    return int(value)


def _arrow_array(kind: str, values: list[Any]) -> pa.Array:
    arrow_type = _ARROW_TYPES[kind]
    if kind == "int":
        values = [v if v is None or isinstance(v, int) else _whole_number(v)
                  for v in values]
    elif kind == "float":
        values = [None if v is None else float(v) for v in values]
    elif kind == "timestamp":
        values = [_naive_timestamp(v) for v in values]
    elif kind == "string":
        values = [_to_text(v) for v in values]
    return pa.array(values, type=arrow_type)


async def _write_parquet_once(
    fileobj,
    kinds: Mapping[str, str],
    chunks: AsyncIterator[list[Mapping[str, Any]]],
    columns: Optional[list[str]],
) -> int:
    writer: Optional[pq.ParquetWriter] = None
    schema: Optional[pa.Schema] = None
    total = 0
    try:
        async for chunk in chunks:
            if not chunk:
                continue
            if columns is None:
                columns = list(chunk[0].keys())
            if writer is None:
                schema = pa.schema(
                    [(c, _ARROW_TYPES[kinds.get(c, "string")]) for c in columns])
                writer = pq.ParquetWriter(fileobj, schema)
            rows = [_values(columns, row) for row in chunk]
            arrays = []
            for i, column in enumerate(columns):
                try:
                    arrays.append(_arrow_array(
                        kinds.get(column, "string"), [r[i] for r in rows]))
                except (ValueError, TypeError, OverflowError, pa.ArrowException) as exc:
                    raise ColumnConversionError(column) from exc
            writer.write_table(pa.Table.from_arrays(arrays, schema=schema))
            total += len(chunk)
    finally:
        if writer is not None:
            writer.close()
    return total


async def write_parquet(
    fileobj,
    kinds: Mapping[str, str],
    make_chunks: Callable[[], AsyncIterator[list[Mapping[str, Any]]]],
    columns: Optional[list[str]] = None,
) -> tuple[int, dict[str, str]]:
    """Ghi Parquet ra ``fileobj``. Trả ``(số dòng, kiểu cột cuối cùng)``.

    ``make_chunks`` là hàm tạo vòng lặp (không phải vòng lặp) vì có thể phải
    đọc lại từ đầu: cột nào có giá trị không khớp kiểu đã chốt thì bị hạ về
    chuỗi và cả file được ghi lại. Mỗi lần ghi lại hạ đúng một cột, chuỗi thì
    không bao giờ lỗi, nên số lần lặp bị chặn bởi số cột.
    """
    final = dict(kinds)
    while True:
        try:
            total = await _write_parquet_once(fileobj, final, make_chunks(), columns)
            return total, final
        except ColumnConversionError as exc:
            if final.get(exc.column, "string") == "string":
                raise
            final[exc.column] = "string"
            fileobj.seek(0)
            fileobj.truncate()


# ---------------------------------------------------------------------------
# Tên file
# ---------------------------------------------------------------------------

def export_filename(source_filename: str, layer: str, fmt: str,
                    sheet_name: Optional[str] = None) -> str:
    stem, _, ext = source_filename.rpartition(".")
    if not stem:
        stem, ext = source_filename, ""
    # File CSV không có sheet; bước ingest ghi ``sheet_name`` = "csv" cho đủ
    # cột. Đưa nó vào tên chỉ sinh ra "don-hang-csv-silver.parquet".
    if sheet_name and sheet_name.lower() == ext.lower():
        sheet_name = None
    parts = [stem] + ([sheet_name] if sheet_name else []) + [layer]
    return "-".join(parts) + f".{fmt}"


def content_disposition(filename: str) -> str:
    """Header tải file chịu được tên tiếng Việt (RFC 6266 / RFC 5987).

    ``filename=`` là bản không dấu cho trình duyệt cũ; ``filename*=`` mang
    tên thật. Header HTTP phải mã hoá được bằng latin-1 nên không thể nhét
    thẳng tên có dấu vào.
    """
    stripped = unicodedata.normalize("NFKD", filename.replace("đ", "d").replace("Đ", "D"))
    fallback = stripped.encode("ascii", "ignore").decode("ascii")
    fallback = fallback.replace('"', "").replace("\\", "") or "export"
    return f"attachment; filename=\"{fallback}\"; filename*=UTF-8''{quote(filename)}"
