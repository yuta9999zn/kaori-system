"""
test_w3_export.py — W3: tải Silver / Gold về máy (CSV / Parquet).

Hai tầng:
  * ``data_plane/export.py`` thuần — kế hoạch cột, hạ kiểu, CSV, Parquet
    stream theo lô, tên file có dấu.
  * Hai endpoint trong ``routers/data_explorer.py`` với asyncpg giả — mã
    trạng thái 404/413, header, và quan trọng nhất: **file tải về mở
    được bằng pandas với đúng dtype từ điển** (tiêu chuẩn nghiệm thu W3).
"""
from __future__ import annotations

import csv
import io
from contextlib import asynccontextmanager
from datetime import datetime, timezone
from decimal import Decimal
from unittest.mock import AsyncMock, MagicMock, patch

import pandas as pd
import pytest
from fastapi import FastAPI
from fastapi.testclient import TestClient

from data_pipeline.data_plane import export as ex


ENTERPRISE_A = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"
HEADERS_A = {"X-Enterprise-ID": ENTERPRISE_A}
FILE_ID = "11111111-2222-3333-4444-555555555555"


def _read(data: bytes) -> pd.DataFrame:
    # numpy_nullable: int/bool KHÔNG bị pandas đổi sang float64/object khi
    # cột có null — dtype đọc ra chính là kiểu ghi trong file Parquet.
    return pd.read_parquet(io.BytesIO(data), dtype_backend="numpy_nullable")


# ---------------------------------------------------------------------------
# Tầng thuần
# ---------------------------------------------------------------------------

class TestPlanColumns:

    def test_schema_order_then_extra_keys_sorted(self):
        cols = ex.plan_columns(
            [("date", "date"), ("amount", "numeric"), ("gone", "text")],
            ["zeta", "amount", "line_total", "date"],
        )
        assert [c.name for c in cols] == ["date", "amount", "line_total", "zeta"]
        assert [c.kind for c in cols] == ["date", "numeric", "text", "text"]

    def test_unknown_data_type_is_text(self):
        assert ex.kind_of("category") == "text"
        assert ex.kind_of(None) == "text"
        assert ex.kind_of("Money") == "numeric"
        assert ex.kind_of("datetime") == "date"

    def test_underscore_keys_never_collide_with_meta(self):
        cols = ex.plan_columns([], ["_row_index", "x"])
        assert [c.name for c in cols] == ["x"]

    def test_demote_only_columns_with_violations(self):
        cols = [ex.ColumnSpec("a", "integer"), ex.ColumnSpec("b", "date"),
                ex.ColumnSpec("c", "text")]
        out, demoted = ex.demote_columns(cols, {"a": 0, "b": 3})
        assert demoted == ["b"]
        assert [c.kind for c in out] == ["integer", "text", "text"]

    def test_export_max_rows_env(self, monkeypatch):
        monkeypatch.setenv("KAORI_EXPORT_MAX_ROWS", "5000")
        assert ex.export_max_rows() == 5000
        monkeypatch.setenv("KAORI_EXPORT_MAX_ROWS", "rác")
        assert ex.export_max_rows() == 2_000_000
        monkeypatch.setenv("KAORI_EXPORT_MAX_ROWS", "10")
        assert ex.export_max_rows() == 1_000  # sàn — không cho trần vô nghĩa


class TestCsvStream:

    def test_bom_header_crlf_quoting_none_nested(self):
        cols = [ex.ColumnSpec("tên", "text"), ex.ColumnSpec("amount", "numeric"),
                ex.ColumnSpec("tags", "text")]
        s = ex.CsvStream(cols)
        data = s.header() + s.write([
            {"tên": 'Nguyễn "A", B', "amount": 1000.5, "tags": ["x", "y"]},
            {"tên": None, "amount": None, "tags": {"k": "v"}},
        ]) + s.close()
        assert data.startswith("﻿".encode("utf-8"))
        text = data.decode("utf-8-sig")
        assert "\r\n" in text
        rows = list(csv.reader(io.StringIO(text)))
        assert rows[0] == ["tên", "amount", "tags"]
        assert rows[1] == ['Nguyễn "A", B', "1000.5", '["x", "y"]']
        assert rows[2] == ["", "", '{"k": "v"}']

    def test_booleans_and_datetimes_are_portable(self):
        cols = [ex.ColumnSpec("ok", "boolean"), ex.ColumnSpec("at", "date")]
        s = ex.CsvStream(cols)
        text = s.write([{"ok": True, "at": datetime(2026, 5, 1, 10, tzinfo=timezone.utc)}]).decode()
        assert text.strip() == "true,2026-05-01T10:00:00+00:00"


class TestParquetStream:

    def _roundtrip(self, cols, batches):
        s = ex.ParquetStream(cols)
        parts = [s.header()] + [s.write(b) for b in batches] + [s.close()]
        return _read(b"".join(parts)), parts

    def test_dtypes_follow_dictionary(self):
        cols = [ex.ColumnSpec("qty", "integer"), ex.ColumnSpec("amount", "numeric"),
                ex.ColumnSpec("date", "date"), ex.ColumnSpec("flag", "boolean"),
                ex.ColumnSpec("name", "text")]
        df, _ = self._roundtrip(cols, [[
            {"qty": 3, "amount": "1200.50", "date": "2026-01-31", "flag": "true", "name": "A"},
            {"qty": 5.0, "amount": Decimal("7.25"), "date": "2026-02-01T08:00:00", "flag": False, "name": 7},
            {"qty": None, "amount": None, "date": None, "flag": None, "name": None},
        ]])
        assert str(df["qty"].dtype) == "Int64"
        assert str(df["amount"].dtype) == "Float64"
        assert str(df["date"].dtype) == "datetime64[us, UTC]"
        assert str(df["flag"].dtype) == "boolean"
        assert list(df["qty"].astype("object")) == [3, 5, pd.NA]
        assert df["amount"].tolist()[:2] == [1200.5, 7.25]
        assert df["name"].tolist()[:2] == ["A", "7"]
        assert pd.isna(df["name"].iloc[2])

    def test_each_batch_is_a_row_group_streamed_out(self):
        cols = [ex.ColumnSpec("v", "integer")]
        df, parts = self._roundtrip(cols, [[{"v": i} for i in range(10)]] * 3)
        assert len(df) == 30
        # header rỗng, 3 lô có bytes, footer có bytes — RAM chỉ giữ một lô
        assert parts[0] == b""
        assert all(len(p) > 0 for p in parts[1:])

    def test_empty_batch_writes_nothing(self):
        s = ex.ParquetStream([ex.ColumnSpec("v", "integer")])
        assert s.write([]) == b""
        df = _read(s.close())
        assert len(df) == 0 and list(df.columns) == ["v"]


class TestFilename:

    def test_disposition_has_ascii_and_utf8_names(self):
        d = ex.content_disposition("Doanh thu Q1-Sheet1-silver", "csv")
        assert 'filename="Doanh-thu-Q1-Sheet1-silver.csv"' in d
        assert "filename*=UTF-8''Doanh%20thu%20Q1-Sheet1-silver.csv" in d

    def test_disposition_strips_path_separators(self):
        d = ex.content_disposition('..\\..\\x/y:"z"', "parquet")
        assert "\\" not in d and "/" not in d.split("filename*=")[0]

    def test_silver_stem(self):
        assert ex.silver_stem("ban-hang.xlsx", "Tháng 1") == "ban-hang-Tháng 1-silver"
        assert ex.silver_stem("a.csv", None) == "a-silver"
        # file phẳng: sheet_name = đuôi file (ingest đặt vậy) → không lặp đuôi
        assert ex.silver_stem("don_hang.csv", "csv") == "don_hang-silver"
        assert ex.silver_stem("don_hang.CSV", "csv") == "don_hang-silver"
        assert ex.silver_stem(None, None) == "silver-silver"


# ---------------------------------------------------------------------------
# Endpoint — asyncpg giả
# ---------------------------------------------------------------------------

def _row(**kwargs):
    return MagicMock(__getitem__=lambda _, k: kwargs[k])


def _aiter(items):
    async def gen():
        for it in items:
            yield it
    return gen()


def _make_conn(cursor_rows=()):
    conn = AsyncMock()
    conn.fetchrow.return_value = None
    conn.fetch.return_value = []
    conn.fetchval.return_value = 0
    # conn.cursor(...) là factory async-iterable, KHÔNG phải coroutine.
    conn.cursor = MagicMock(side_effect=lambda *a, **k: _aiter(list(cursor_rows)))
    return conn


@pytest.fixture
def conn():
    return _make_conn()


@pytest.fixture
def app_client(conn):
    @asynccontextmanager
    async def _ctx(_eid):
        yield conn

    with patch("data_pipeline.routers.data_explorer.acquire_for_tenant", _ctx):
        import data_pipeline.routers.data_explorer as _explorer  # noqa: PLC0415
        app = FastAPI()
        app.include_router(_explorer.router, prefix="/data")
        with TestClient(app, raise_server_exceptions=True) as client:
            yield client


def _silver_meta(row_count=3, source_filename="ban-hang.xlsx", sheet_name="T1"):
    return _row(file_id=FILE_ID, sheet_name=sheet_name,
                source_filename=source_filename, row_count=row_count)


def _silver_recs():
    # row_data là CHUỖI như asyncpg trả JSONB khi pool không gắn codec.
    return [
        _row(row_index=0, quality_score=Decimal("0.9500"),
             row_data='{"date":"2026-01-05","amount":1000,"customer":"A","line_total":2000}'),
        _row(row_index=1, quality_score=None,
             row_data={"date": "2026-01-06", "amount": 250.5, "customer": "B", "line_total": None}),
        _row(row_index=2, quality_score=Decimal("1.0000"),
             row_data='{"date":null,"amount":null,"customer":"Nguyễn, C","line_total":1}'),
    ]


def _wire_silver(conn, *, fmt_parquet=False, violations=(0, 0)):
    conn.cursor = MagicMock(side_effect=lambda *a, **k: _aiter(_silver_recs()))
    fetchrows = [_silver_meta()]
    if fmt_parquet:
        fetchrows.append(_row(v0=violations[0], v1=violations[1]))
    conn.fetchrow.side_effect = fetchrows
    conn.fetch.side_effect = [
        [_row(canonical_name="date", data_type="date"),
         _row(canonical_name="amount", data_type="numeric"),
         _row(canonical_name="customer", data_type="text")],
        [_row(k="customer"), _row(k="line_total"), _row(k="amount"), _row(k="date")],
    ]


class TestSilverExport:

    def test_csv_streams_all_rows_with_meta_columns(self, app_client, conn):
        _wire_silver(conn)
        r = app_client.get(f"/data/silver/datasets/{FILE_ID}/export?fmt=csv",
                           headers=HEADERS_A)
        assert r.status_code == 200
        assert r.headers["content-type"].startswith("text/csv")
        assert 'filename="ban-hang-T1-silver.csv"' in r.headers["content-disposition"]
        assert r.headers["x-kaori-export-rows"] == "3"
        rows = list(csv.reader(io.StringIO(r.content.decode("utf-8-sig"))))
        assert rows[0] == ["date", "amount", "customer", "line_total",
                           "_row_index", "_quality_score"]
        assert rows[1] == ["2026-01-05", "1000", "A", "2000", "0", "0.95"]
        assert rows[2][4:] == ["1", ""]
        assert rows[3][2] == "Nguyễn, C"
        # cursor được gọi với prefetch theo lô, không fetch cả bảng
        assert conn.cursor.call_args.kwargs["prefetch"] == ex.EXPORT_CHUNK_ROWS

    def test_parquet_opens_in_pandas_with_dictionary_dtypes(self, app_client, conn):
        _wire_silver(conn, fmt_parquet=True)
        r = app_client.get(f"/data/silver/datasets/{FILE_ID}/export?fmt=parquet",
                           headers=HEADERS_A)
        assert r.status_code == 200
        assert r.headers["content-type"] == "application/vnd.apache.parquet"
        assert "x-kaori-export-demoted" not in r.headers
        df = _read(r.content)
        assert list(df.columns) == ["date", "amount", "customer", "line_total",
                                    "_row_index", "_quality_score"]
        assert str(df["date"].dtype) == "datetime64[us, UTC]"
        assert str(df["amount"].dtype) == "Float64"
        assert str(df["_row_index"].dtype) == "Int64"
        assert df["amount"].tolist()[:2] == [1000.0, 250.5]
        assert df["line_total"].tolist()[0] == "2000"  # không có trong từ điển → chuỗi

    def test_parquet_demotes_column_whose_values_break_type(self, app_client, conn):
        # cột `date` có 2 giá trị không phải ISO → cả cột về chuỗi, nói ra ở header
        _wire_silver(conn, fmt_parquet=True, violations=(2, 0))
        r = app_client.get(f"/data/silver/datasets/{FILE_ID}/export?fmt=parquet",
                           headers=HEADERS_A)
        assert r.status_code == 200
        assert r.headers["x-kaori-export-demoted"] == "date"
        df = _read(r.content)
        assert str(df["date"].dtype) in ("object", "string")
        assert df["date"].tolist()[0] == "2026-01-05"
        # câu SQL đếm vi phạm mang đúng regex của từng họ kiểu
        sql, *params = conn.fetchrow.call_args_list[1].args
        assert "FILTER" in sql and params[2] == "date"
        assert params[3] == ex.KIND_VALUE_REGEX["date"]
        assert params[5] == ex.KIND_VALUE_REGEX["numeric"]

    def test_csv_skips_violation_scan(self, app_client, conn):
        _wire_silver(conn)
        app_client.get(f"/data/silver/datasets/{FILE_ID}/export?fmt=csv", headers=HEADERS_A)
        assert conn.fetchrow.call_count == 1

    def test_not_in_tenant_returns_404(self, app_client, conn):
        conn.fetchrow.side_effect = [None]
        r = app_client.get(f"/data/silver/datasets/{FILE_ID}/export", headers=HEADERS_A)
        assert r.status_code == 404
        assert conn.cursor.call_count == 0

    def test_never_cleaned_returns_404(self, app_client, conn):
        conn.fetchrow.side_effect = [_silver_meta(row_count=0)]
        r = app_client.get(f"/data/silver/datasets/{FILE_ID}/export", headers=HEADERS_A)
        assert r.status_code == 404

    def test_over_max_rows_returns_413_without_streaming(self, app_client, conn, monkeypatch):
        monkeypatch.setenv("KAORI_EXPORT_MAX_ROWS", "1000")
        conn.fetchrow.side_effect = [_silver_meta(row_count=1001)]
        r = app_client.get(f"/data/silver/datasets/{FILE_ID}/export", headers=HEADERS_A)
        assert r.status_code == 413
        assert "1,000" in r.json()["detail"]
        assert conn.cursor.call_count == 0

    def test_bad_fmt_returns_422(self, app_client, conn):
        r = app_client.get(f"/data/silver/datasets/{FILE_ID}/export?fmt=xlsx", headers=HEADERS_A)
        assert r.status_code == 422

    def test_missing_enterprise_header_returns_422(self, app_client, conn):
        r = app_client.get(f"/data/silver/datasets/{FILE_ID}/export")
        assert r.status_code == 422


def _gold_recs():
    return [
        _row(customer_external_id="KH-002", revenue_at_risk=Decimal("1500000.0000"),
             last_purchase_at=datetime(2026, 1, 10, tzinfo=timezone.utc),
             total_purchases=Decimal("9000000.0000"), purchase_count=12,
             avg_purchase_value=Decimal("750000.0000"), is_actioned=False,
             actioned_at=None, computed_at=datetime(2026, 5, 1, 3, tzinfo=timezone.utc)),
        _row(customer_external_id="KH-001", revenue_at_risk=Decimal("0"),
             last_purchase_at=None, total_purchases=None, purchase_count=0,
             avg_purchase_value=None, is_actioned=True,
             actioned_at=datetime(2026, 4, 2, tzinfo=timezone.utc),
             computed_at=datetime(2026, 5, 1, 3, tzinfo=timezone.utc)),
    ]


class TestGoldExport:

    def test_csv_whole_tenant(self, app_client, conn):
        conn.fetchval.return_value = 2
        conn.cursor = MagicMock(side_effect=lambda *a, **k: _aiter(_gold_recs()))
        r = app_client.get("/data/gold/customers/export?fmt=csv", headers=HEADERS_A)
        assert r.status_code == 200
        assert "gold-customers-" in r.headers["content-disposition"]
        rows = list(csv.reader(io.StringIO(r.content.decode("utf-8-sig"))))
        assert rows[0][:3] == ["customer_external_id", "revenue_at_risk", "last_purchase_at"]
        assert rows[1][0] == "KH-002" and rows[1][1] == "1500000.0000"
        assert rows[1][6] == "false" and rows[2][6] == "true"
        # SQL đếm + SQL stream đều mang enterprise_id (K-1)
        assert "enterprise_id = $1" in conn.fetchval.call_args.args[0]
        assert "enterprise_id = $1" in conn.cursor.call_args.args[0]

    def test_parquet_numeric_from_decimal_and_timestamps(self, app_client, conn):
        conn.fetchval.return_value = 2
        conn.cursor = MagicMock(side_effect=lambda *a, **k: _aiter(_gold_recs()))
        r = app_client.get("/data/gold/customers/export?fmt=parquet", headers=HEADERS_A)
        assert r.status_code == 200
        df = _read(r.content)
        assert df["revenue_at_risk"].tolist() == [1500000.0, 0.0]
        assert str(df["purchase_count"].dtype) == "Int64"
        assert str(df["is_actioned"].dtype) == "boolean"
        assert str(df["last_purchase_at"].dtype) == "datetime64[us, UTC]"
        assert pd.isna(df["last_purchase_at"].iloc[1])

    def test_actioned_filter_is_forwarded(self, app_client, conn):
        conn.fetchval.return_value = 1
        conn.cursor = MagicMock(side_effect=lambda *a, **k: _aiter(_gold_recs()[:1]))
        r = app_client.get("/data/gold/customers/export?actioned=false", headers=HEADERS_A)
        assert r.status_code == 200
        sql, *params = conn.cursor.call_args.args
        assert "is_actioned = $2" in sql and params[1] is False

    def test_empty_gold_returns_404(self, app_client, conn):
        conn.fetchval.return_value = 0
        r = app_client.get("/data/gold/customers/export", headers=HEADERS_A)
        assert r.status_code == 404
        assert conn.cursor.call_count == 0

    def test_over_max_rows_returns_413(self, app_client, conn, monkeypatch):
        monkeypatch.setenv("KAORI_EXPORT_MAX_ROWS", "1000")
        conn.fetchval.return_value = 5000
        r = app_client.get("/data/gold/customers/export", headers=HEADERS_A)
        assert r.status_code == 413


# ---------------------------------------------------------------------------
# Review W3 (2026-11-13) — bốn lỗi tìm thấy khi soát trước khi merge
# ---------------------------------------------------------------------------

class TestReviewFixes:

    # 1. Header tên cột tiếng Việt: Starlette mã hoá header bằng latin-1,
    #    "số_lượng" làm cả lần tải Parquet thành 500.
    def test_demoted_header_is_latin1_safe_and_round_trips(self):
        from urllib.parse import unquote
        names = ["số_lượng", "a,b", "ngày"]
        h = ex.demoted_header(names)
        h.encode("latin-1")  # không ném
        assert [unquote(p) for p in h.split(",")] == names

    def test_parquet_export_with_vietnamese_demoted_column_returns_200(self, app_client, conn):
        conn.cursor = MagicMock(side_effect=lambda *a, **k: _aiter([
            _row(row_index=0, quality_score=None, row_data={"số_lượng": "N/A"}),
            _row(row_index=1, quality_score=None, row_data={"số_lượng": "3"}),
        ]))
        conn.fetchrow.side_effect = [_silver_meta(row_count=2), _row(v0=1)]
        conn.fetch.side_effect = [
            [_row(canonical_name="số_lượng", data_type="integer")],
            [_row(k="số_lượng")],
        ]
        r = app_client.get(f"/data/silver/datasets/{FILE_ID}/export?fmt=parquet",
                           headers=HEADERS_A)
        assert r.status_code == 200
        assert r.headers["x-kaori-export-demoted"] == "s%E1%BB%91_l%C6%B0%E1%BB%A3ng"
        assert _read(r.content)["số_lượng"].tolist() == ["N/A", "3"]

    # 2. CSV injection: ô do khách tải lên mở bằng Excel không được chạy.
    def test_csv_neutralises_formula_cells_but_keeps_numbers(self):
        s = ex.CsvStream([ex.ColumnSpec("=cmd", "text"), ex.ColumnSpec("v", "text")])
        head = list(csv.reader(io.StringIO(s.header().decode("utf-8-sig"))))[0]
        assert head == ["'=cmd", "v"]
        body = list(csv.reader(io.StringIO(s.write([
            {"=cmd": '=HYPERLINK("http://x","bấm")', "v": "-5"},
            {"=cmd": "+84 912 345 678", "v": "@SUM(A1)"},
            {"=cmd": "1e5", "v": -2.5},
        ]).decode("utf-8"))))
        assert body[0] == ["'=HYPERLINK(\"http://x\",\"bấm\")", "-5"]
        assert body[1] == ["'+84 912 345 678", "'@SUM(A1)"]
        assert body[2] == ["1e5", "-2.5"]

    # 3. Số nguyên lớn có null không được đi qua float64.
    def test_integer_column_with_nulls_keeps_exact_digits(self):
        cols = [ex.ColumnSpec("id", "integer")]
        t = ex.rows_to_table([{"id": "123456789012345678"}, {"id": None}, {"id": 5.0}],
                             cols, ex.arrow_schema(cols))
        assert t.column("id").to_pylist() == [123456789012345678, None, 5]

    def test_integer_regex_rejects_values_beyond_int64(self):
        import re as _re
        rx = _re.compile(ex.KIND_VALUE_REGEX["integer"])
        assert rx.match("123456789012345678")          # 18 chữ số
        assert rx.match("-42.0")
        assert not rx.match("1234567890123456789")     # 19 chữ số → hạ về chuỗi
        assert not rx.match("99999999999999999999")

    # 4. Ngày: regex cũ chỉ soát 10 ký tự đầu, "2026-02-30" lọt rồi bị
    #    errors="coerce" biến thành null âm thầm.
    def test_date_regex_is_anchored_and_validates_month_day(self):
        import re as _re
        rx = _re.compile(ex.KIND_VALUE_REGEX["date"])
        for ok in ("2026-01-05", "2026-01-05 10:00:00", "2026-01-05T10:00:00Z",
                   "2026-01-05T10:00:00+07:00", "2026-01-05T10:00:00.123+0700"):
            assert rx.match(ok), ok
        for bad in ("2026-13-01", "2026-01-32", "2026-01-05 garbage", "05/01/2026"):
            assert not rx.match(bad), bad

    def test_date_violation_sql_checks_calendar_with_constant_regexes(self):
        sql = ex.violation_sql("date", "(row_data->>$3)", "$4")
        assert "(row_data->>$3) !~ $4" in sql
        assert ex._DATE_IMPOSSIBLE_RX in sql and ex._DATE_LEAP_FEB29_RX in sql
        # không gọi hàm theo dòng (make_date đọc lại JSONB nhiều lần → chậm 14×)
        assert "make_date" not in sql
        assert ex.violation_sql("numeric", "x", "$9") == "x !~ $9"

    @pytest.mark.parametrize("value,bad", [
        ("2026-01-05", False), ("2026-02-30", True), ("2026-04-31", True),
        ("2024-02-29", False), ("2025-02-29", True), ("2000-02-29", False),
        ("1900-02-29", True), ("2026-12-31", False), ("2026-01-05 garbage", True),
    ])
    def test_date_calendar_regexes_match_python_calendar(self, value, bad):
        import re as _re
        is_bad = (not _re.match(ex.KIND_VALUE_REGEX["date"], value)
                  or bool(_re.match(ex._DATE_IMPOSSIBLE_RX, value))
                  or (bool(_re.match(ex._DATE_FEB29_RX, value))
                      and not _re.match(ex._DATE_LEAP_FEB29_RX, value)))
        assert is_bad is bad

    def test_router_counts_date_violations_with_calendar_check(self, app_client, conn):
        _wire_silver(conn, fmt_parquet=True)
        app_client.get(f"/data/silver/datasets/{FILE_ID}/export?fmt=parquet", headers=HEADERS_A)
        sql = conn.fetchrow.call_args_list[1].args[0]
        assert ex._DATE_LEAP_FEB29_RX in sql
