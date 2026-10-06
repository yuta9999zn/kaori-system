"""
test_w3_export.py — W3: tải Silver / Gold ra CSV và Parquet.

Tiêu chuẩn nghiệm thu (spec 2026-09-03 §7, mục #9): "Silver tải về mở được
bằng pandas với dtype đúng". Vì vậy phần lớn test ở đây đọc lại file bằng
pandas rồi mới khẳng định — không dừng ở "endpoint trả 200".

Ba nhóm:
  * Hàm thuần trong ``data_plane/export.py`` — quyết định kiểu cột, ghi CSV,
    ghi Parquet, hạ kiểu khi dữ liệu không khớp kiểu đã đoán.
  * Endpoint Silver ``GET /data/silver/datasets/{file_id}/export``.
  * Endpoint Gold   ``GET /data/gold/customers/export``.
  * Hai lỗi chỉ lộ ra khi bấm trên màn hình thật với dữ liệu Đồng Xanh:
    Silver thật lưu số dạng chuỗi, và bảng xem mẫu nhận JSON dạng chuỗi.
"""
from __future__ import annotations

import io
import json
from contextlib import asynccontextmanager
from datetime import datetime, timezone
from decimal import Decimal
from unittest.mock import AsyncMock, MagicMock, patch

import pandas as pd
import pytest
from fastapi import FastAPI
from fastapi.testclient import TestClient


ENTERPRISE_A = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"
HEADERS_A = {"X-Enterprise-ID": ENTERPRISE_A}
FILE_ID = "11111111-1111-1111-1111-111111111111"


# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------

async def _chunks(*chunks):
    for chunk in chunks:
        yield chunk


def _profile(key, *, number=False, string=False, boolean=False, nested=False,
             all_int=False, all_iso=False, all_int_text=False, all_num_text=False):
    return {
        "key": key, "has_number": number, "has_string": string,
        "has_bool": boolean, "has_nested": nested,
        "all_int": all_int, "all_iso": all_iso,
        "all_int_text": all_int_text, "all_num_text": all_num_text,
    }


class _AsyncRows:
    """Giả lập ``conn.cursor(...)`` của asyncpg — chỉ cần ``async for``."""

    def __init__(self, rows):
        self._rows = list(rows)

    def __aiter__(self):
        return self._gen()

    async def _gen(self):
        for row in self._rows:
            yield row


def _wire_cursor(conn, rows):
    # side_effect để mỗi lần gọi trả một vòng lặp MỚI — ghi Parquet có thể
    # đọc lại từ đầu khi phải hạ kiểu một cột.
    conn.cursor = MagicMock(side_effect=lambda *a, **k: _AsyncRows(rows))


# ---------------------------------------------------------------------------
# Hàm thuần — quyết định kiểu cột
# ---------------------------------------------------------------------------

class TestDecideKinds:
    def _kind(self, **kwargs):
        from data_pipeline.data_plane.export import decide_kinds
        return decide_kinds([_profile("c", **kwargs)])["c"]

    def test_whole_numbers_become_int(self):
        assert self._kind(number=True, all_int=True) == "int"

    def test_any_fraction_becomes_float(self):
        assert self._kind(number=True, all_int=False) == "float"

    def test_iso_strings_become_timestamp(self):
        assert self._kind(string=True, all_iso=True) == "timestamp"

    def test_plain_strings_stay_string(self):
        assert self._kind(string=True, all_iso=False) == "string"

    def test_boolean(self):
        assert self._kind(boolean=True) == "bool"

    def test_mixed_number_and_string_falls_back_to_string(self):
        # Cột vừa số vừa chữ: ép về số sẽ làm mất các ô chữ. Giữ nguyên văn.
        assert self._kind(number=True, string=True, all_int=True) == "string"

    def test_all_null_column_is_string(self):
        assert self._kind() == "string"

    def test_nested_values_are_string(self):
        assert self._kind(nested=True) == "string"


class TestDecideKindsForTextNumbers:
    """Silver thật lưu số dạng chuỗi; kiểu thật nằm ở lược đồ đã xác nhận."""

    def _kind(self, declared_type, **kwargs):
        from data_pipeline.data_plane.export import decide_kinds
        return decide_kinds([_profile("c", string=True, **kwargs)],
                            {"c": declared_type})["c"]

    def test_declared_integer_with_whole_text_is_int(self):
        assert self._kind("integer", all_int_text=True, all_num_text=True) == "int"

    def test_declared_numeric_is_float_even_when_all_whole(self):
        assert self._kind("numeric", all_int_text=True, all_num_text=True) == "float"

    def test_declared_integer_with_decimals_is_float(self):
        assert self._kind("integer", all_num_text=True) == "float"

    def test_number_looking_text_declared_text_stays_string(self):
        # Mã bưu chính, số hoá đơn: trông như số nhưng người dùng khai là
        # chữ. Đổi thành số là mất số 0 đứng đầu.
        assert self._kind("text", all_int_text=True, all_num_text=True) == "string"

    def test_declared_number_but_not_all_readable_stays_string(self):
        assert self._kind("numeric", all_num_text=False) == "string"

    def test_undeclared_column_stays_string(self):
        from data_pipeline.data_plane.export import decide_kinds
        kinds = decide_kinds(
            [_profile("c", string=True, all_int_text=True, all_num_text=True)])
        assert kinds["c"] == "string"


# ---------------------------------------------------------------------------
# Hàm thuần — CSV
# ---------------------------------------------------------------------------

class TestWriteCsv:
    async def _write(self, *chunks, columns=None):
        from data_pipeline.data_plane.export import write_csv
        buf = io.BytesIO()
        total = await write_csv(buf, _chunks(*chunks), columns=columns)
        return total, buf.getvalue()

    @pytest.mark.asyncio
    async def test_header_once_and_rows_across_chunks(self):
        total, raw = await self._write(
            [{"ten": "An", "tien": 10}],
            [{"ten": "Bình", "tien": 20.5}],
        )
        assert total == 2
        assert raw.startswith(b"\xef\xbb\xbf")          # BOM cho Excel tiếng Việt
        df = pd.read_csv(io.BytesIO(raw))
        assert list(df.columns) == ["ten", "tien"]
        assert df["ten"].tolist() == ["An", "Bình"]
        assert df["tien"].tolist() == [10.0, 20.5]

    @pytest.mark.asyncio
    async def test_null_is_empty_and_special_chars_are_quoted(self):
        _, raw = await self._write(
            [{"ghi_chu": 'có "ngoặc", có phẩy', "tien": None}],
        )
        df = pd.read_csv(io.BytesIO(raw))
        assert df["ghi_chu"].iloc[0] == 'có "ngoặc", có phẩy'
        assert pd.isna(df["tien"].iloc[0])

    @pytest.mark.asyncio
    async def test_inconsistent_row_fails_loud(self):
        # Dòng sau có cột lạ: bỏ qua im lặng = người dùng tải về thiếu dữ
        # liệu mà không biết. Phải nổ.
        from data_pipeline.data_plane.export import InconsistentColumnsError
        with pytest.raises(InconsistentColumnsError):
            await self._write([{"a": 1}, {"a": 2, "b": 3}])


# ---------------------------------------------------------------------------
# Hàm thuần — Parquet
# ---------------------------------------------------------------------------

class TestWriteParquet:
    @pytest.mark.asyncio
    async def test_roundtrip_dtypes_in_pandas(self):
        from data_pipeline.data_plane.export import write_parquet
        kinds = {"ten": "string", "so_luong": "int", "tien": "float",
                 "ngay": "timestamp"}
        chunk1 = [{"ten": "An", "so_luong": 2, "tien": None,
                   "ngay": "2026-01-05"}]
        chunk2 = [{"ten": "Bình", "so_luong": 3, "tien": 19.5,
                   "ngay": "2026-01-06 10:30:00"}]
        buf = io.BytesIO()
        total, final = await write_parquet(
            buf, kinds, lambda: _chunks(chunk1, chunk2))

        assert total == 2 and final == kinds
        df = pd.read_parquet(io.BytesIO(buf.getvalue()))
        assert list(df.columns) == ["ten", "so_luong", "tien", "ngay"]
        assert df["so_luong"].dtype == "int64"
        assert df["tien"].dtype == "float64"
        assert pd.api.types.is_datetime64_any_dtype(df["ngay"])
        assert df["ngay"].iloc[1] == pd.Timestamp("2026-01-06 10:30:00")
        assert df["ten"].tolist() == ["An", "Bình"]
        assert pd.isna(df["tien"].iloc[0])

    @pytest.mark.asyncio
    async def test_bad_value_demotes_column_instead_of_losing_data(self):
        # Hồ sơ cột nói "toàn chuỗi dạng ngày", nhưng 2026-02-30 không phải
        # ngày có thật. Không được biến nó thành null: hạ cả cột về chuỗi
        # và giữ nguyên văn mọi ô.
        from data_pipeline.data_plane.export import write_parquet
        rows = [{"ngay": "2026-02-28"}, {"ngay": "2026-02-30"}]
        buf = io.BytesIO()
        total, final = await write_parquet(
            buf, {"ngay": "timestamp"}, lambda: _chunks(rows))

        assert total == 2
        assert final == {"ngay": "string"}
        df = pd.read_parquet(io.BytesIO(buf.getvalue()))
        assert df["ngay"].tolist() == ["2026-02-28", "2026-02-30"]

    @pytest.mark.asyncio
    async def test_text_numbers_become_real_numbers(self):
        from data_pipeline.data_plane.export import write_parquet
        rows = [{"so_luong": "166", "tien": "505.3"},
                {"so_luong": "60", "tien": None}]
        buf = io.BytesIO()
        await write_parquet(buf, {"so_luong": "int", "tien": "float"},
                            lambda: _chunks(rows))
        df = pd.read_parquet(io.BytesIO(buf.getvalue()))
        assert df["so_luong"].dtype == "int64"
        assert df["so_luong"].tolist() == [166, 60]
        assert df["tien"].iloc[0] == 505.3 and pd.isna(df["tien"].iloc[1])

    @pytest.mark.asyncio
    async def test_fraction_in_int_column_demotes_instead_of_truncating(self):
        from data_pipeline.data_plane.export import write_parquet
        buf = io.BytesIO()
        _, final = await write_parquet(
            buf, {"so_luong": "int"}, lambda: _chunks([{"so_luong": 2.5}]))
        assert final == {"so_luong": "string"}
        df = pd.read_parquet(io.BytesIO(buf.getvalue()))
        assert df["so_luong"].tolist() == ["2.5"]

    @pytest.mark.asyncio
    async def test_unprofiled_column_defaults_to_string(self):
        from data_pipeline.data_plane.export import write_parquet
        buf = io.BytesIO()
        await write_parquet(buf, {}, lambda: _chunks([{"x": 1}, {"x": "a"}]))
        df = pd.read_parquet(io.BytesIO(buf.getvalue()))
        assert df["x"].tolist() == ["1", "a"]


class TestFilename:
    def test_stem_layer_and_sheet(self):
        from data_pipeline.data_plane.export import export_filename
        assert export_filename("ban-hang.xlsx", "silver", "csv",
                               sheet_name="T1") == "ban-hang-T1-silver.csv"
        assert export_filename("sales.csv", "silver", "parquet") \
            == "sales-silver.parquet"

    def test_csv_placeholder_sheet_is_not_part_of_the_name(self):
        # Ingest ghi sheet_name="csv" cho file CSV. Lần tải thật đầu tiên ra
        # "don_hang_ngay_ISO-csv-silver.parquet".
        from data_pipeline.data_plane.export import export_filename
        assert export_filename("don_hang.csv", "silver", "parquet",
                               sheet_name="csv") == "don_hang-silver.parquet"

    def test_content_disposition_survives_vietnamese(self):
        from data_pipeline.data_plane.export import content_disposition
        header = content_disposition("bán hàng-silver.csv")
        header.encode("latin-1")                # header HTTP phải là latin-1
        assert "filename*=UTF-8''b%C3%A1n%20h%C3%A0ng-silver.csv" in header
        assert 'filename="ban hang-silver.csv"' in header


# ---------------------------------------------------------------------------
# Endpoint fixtures
# ---------------------------------------------------------------------------

@pytest.fixture
def conn() -> AsyncMock:
    conn = AsyncMock()
    conn.fetchrow.return_value = None
    conn.fetch.return_value = []
    return conn


@pytest.fixture
def app_client(conn):
    @asynccontextmanager
    async def _ctx(_enterprise_id):
        yield conn

    with patch("data_pipeline.routers.data_explorer.acquire_for_tenant", _ctx):
        import data_pipeline.routers.data_explorer as _explorer  # noqa: PLC0415

        test_app = FastAPI(title="Kaori Data Pipeline (test)")
        test_app.include_router(_explorer.router, prefix="/data")
        with TestClient(test_app, raise_server_exceptions=True) as client:
            yield client


def _silver_meta(row_count=2, source_filename="ban-hang.xlsx", sheet_name="T1"):
    return {"source_filename": source_filename, "sheet_name": sheet_name,
            "row_count": row_count}


# asyncpg trả JSONB dạng chuỗi (pool không đăng ký codec) — test giữ đúng thế.
_SILVER_ROWS = [
    {"row_data": json.dumps({"ten": "An", "so_luong": 2, "tien": 10.5,
                             "ngay": "2026-01-05"}, ensure_ascii=False)},
    {"row_data": json.dumps({"ten": "Bình", "so_luong": 3, "tien": 20.0,
                             "ngay": "2026-01-06"}, ensure_ascii=False)},
]

_SILVER_PROFILES = [
    _profile("ten", string=True),
    _profile("so_luong", number=True, all_int=True),
    _profile("tien", number=True),
    _profile("ngay", string=True, all_iso=True),
]


# ---------------------------------------------------------------------------
# Endpoint — Silver
# ---------------------------------------------------------------------------

class TestSilverExport:
    URL = f"/data/silver/datasets/{FILE_ID}/export"

    def test_csv_download(self, app_client, conn):
        conn.fetchrow.return_value = _silver_meta()
        _wire_cursor(conn, _SILVER_ROWS)

        r = app_client.get(self.URL, params={"fmt": "csv"}, headers=HEADERS_A)

        assert r.status_code == 200
        assert r.headers["content-type"].startswith("text/csv")
        assert "ban-hang-T1-silver.csv" in r.headers["content-disposition"]
        assert int(r.headers["content-length"]) == len(r.content)
        df = pd.read_csv(io.BytesIO(r.content))
        assert df["ten"].tolist() == ["An", "Bình"]
        assert df["tien"].tolist() == [10.5, 20.0]

    def test_parquet_download_has_real_dtypes(self, app_client, conn):
        conn.fetchrow.return_value = _silver_meta()
        conn.fetch.side_effect = [_SILVER_PROFILES, []]
        _wire_cursor(conn, _SILVER_ROWS)

        r = app_client.get(self.URL, params={"fmt": "parquet"}, headers=HEADERS_A)

        assert r.status_code == 200
        assert "ban-hang-T1-silver.parquet" in r.headers["content-disposition"]
        df = pd.read_parquet(io.BytesIO(r.content))
        assert df["so_luong"].dtype == "int64"
        assert df["tien"].dtype == "float64"
        assert pd.api.types.is_datetime64_any_dtype(df["ngay"])
        assert df["ten"].tolist() == ["An", "Bình"]

    def test_default_format_is_csv(self, app_client, conn):
        conn.fetchrow.return_value = _silver_meta()
        _wire_cursor(conn, _SILVER_ROWS)
        r = app_client.get(self.URL, headers=HEADERS_A)
        assert r.headers["content-type"].startswith("text/csv")

    def test_unknown_dataset_is_404(self, app_client, conn):
        # Bộ dữ liệu của tenant khác: RLS + filter tường minh khiến truy vấn
        # không thấy dòng nào → 404, không lộ là nó có tồn tại.
        conn.fetchrow.return_value = None
        r = app_client.get(self.URL, headers=HEADERS_A)
        assert r.status_code == 404

    def test_never_cleaned_dataset_is_404(self, app_client, conn):
        conn.fetchrow.return_value = _silver_meta(row_count=0)
        r = app_client.get(self.URL, headers=HEADERS_A)
        assert r.status_code == 404

    def test_over_cap_is_413_before_reading_rows(self, app_client, conn, monkeypatch):
        monkeypatch.setenv("KAORI_EXPORT_MAX_ROWS", "1")
        conn.fetchrow.return_value = _silver_meta(row_count=2)
        _wire_cursor(conn, _SILVER_ROWS)

        r = app_client.get(self.URL, headers=HEADERS_A)

        assert r.status_code == 413
        conn.cursor.assert_not_called()

    def test_bad_format_is_422(self, app_client, conn):
        r = app_client.get(self.URL, params={"fmt": "xlsx"}, headers=HEADERS_A)
        assert r.status_code == 422

    def test_every_query_filters_tenant_explicitly(self, app_client, conn):
        # K-1: không dựa một mình vào RLS.
        conn.fetchrow.return_value = _silver_meta()
        conn.fetch.side_effect = [_SILVER_PROFILES, []]
        _wire_cursor(conn, _SILVER_ROWS)

        app_client.get(self.URL, params={"fmt": "parquet"}, headers=HEADERS_A)

        calls = [conn.fetchrow.call_args, *conn.fetch.call_args_list,
                 conn.cursor.call_args]
        assert len(calls) == 4
        for call in calls:
            sql, *params = call.args
            assert "enterprise_id = $2" in sql
            assert str(params[1]) == ENTERPRISE_A


    def test_parquet_of_real_shaped_silver(self, app_client, conn):
        # Hình dạng đúng như Silver của Đồng Xanh: MỌI giá trị là chuỗi, kiểu
        # nằm ở canonical_schemas. Bản đầu của W3 xanh hết test mà file tải
        # từ màn hình thật ra toàn cột chữ.
        rows = [
            {"row_data": json.dumps({"amount": "505.3", "quantity": "166",
                                     "date": "2009-12-01", "postal_code": "00700",
                                     "order_id": "489434"})},
            {"row_data": json.dumps({"amount": "145.8", "quantity": "60",
                                     "date": "2009-12-01", "postal_code": "10000",
                                     "order_id": "C489435"})},
        ]
        profiles = [
            _profile("amount", string=True, all_num_text=True),
            _profile("quantity", string=True, all_int_text=True, all_num_text=True),
            _profile("date", string=True, all_iso=True),
            # "00700" có số 0 đứng đầu → không khớp mẫu số
            _profile("postal_code", string=True),
            _profile("order_id", string=True),
        ]
        declared = [
            {"canonical_name": "amount", "data_type": "numeric"},
            {"canonical_name": "quantity", "data_type": "integer"},
            {"canonical_name": "date", "data_type": "date"},
            {"canonical_name": "postal_code", "data_type": "text"},
            {"canonical_name": "order_id", "data_type": "text"},
        ]
        conn.fetchrow.return_value = _silver_meta(source_filename="don_hang.csv",
                                                  sheet_name="csv")
        conn.fetch.side_effect = [profiles, declared]
        _wire_cursor(conn, rows)

        r = app_client.get(self.URL, params={"fmt": "parquet"}, headers=HEADERS_A)

        assert r.status_code == 200
        assert 'filename="don_hang-silver.parquet"' in r.headers["content-disposition"]
        df = pd.read_parquet(io.BytesIO(r.content))
        assert df["amount"].dtype == "float64" and df["amount"].sum() == pytest.approx(651.1)
        assert df["quantity"].dtype == "int64" and df["quantity"].tolist() == [166, 60]
        assert pd.api.types.is_datetime64_any_dtype(df["date"])
        assert df["postal_code"].tolist() == ["00700", "10000"]
        assert df["order_id"].tolist() == ["489434", "C489435"]


# ---------------------------------------------------------------------------
# Xem mẫu — JSONB về dạng chuỗi
# ---------------------------------------------------------------------------

class TestSampleRowsDecodeJsonStrings:
    """asyncpg trả JSONB dạng chuỗi (pool không có codec). Trả thẳng chuỗi
    ra API thì bảng xem mẫu vẽ mỗi ký tự JSON vào một cột — thấy khi mở màn
    Silver thật; test cũ không bắt vì mock đưa sẵn dict."""

    def test_silver_sample_row(self):
        from data_pipeline.routers.data_explorer import _serialise_silver_row
        out = _serialise_silver_row({
            "row_index": 0, "row_data": '{"cash": "8", "date": "2009-12-01"}',
            "applied_rules": [], "quality_score": None, "created_at": None,
        })
        assert out["clean_data"] == {"cash": "8", "date": "2009-12-01"}

    def test_bronze_sample_row(self):
        from data_pipeline.routers.data_explorer import _json_obj
        assert _json_obj('{"Số lượng": "8"}') == {"Số lượng": "8"}
        assert _json_obj({"a": 1}) == {"a": 1}


# ---------------------------------------------------------------------------
# Endpoint — Gold
# ---------------------------------------------------------------------------

_GOLD_ROWS = [
    {
        "customer_external_id": "KH001",
        "revenue_at_risk":      Decimal("1500000.5000"),
        "last_purchase_at":     datetime(2026, 1, 5, 3, 0, tzinfo=timezone.utc),
        "total_purchases":      Decimal("9000000.0000"),
        "purchase_count":       4,
        "avg_purchase_value":   None,
        "is_actioned":          False,
        "actioned_at":          None,
        "computed_at":          datetime(2026, 1, 6, 0, 0, tzinfo=timezone.utc),
    },
]


class TestGoldExport:
    URL = "/data/gold/customers/export"

    def test_csv_download(self, app_client, conn):
        conn.fetchrow.return_value = {"row_count": 1}
        _wire_cursor(conn, _GOLD_ROWS)

        r = app_client.get(self.URL, headers=HEADERS_A)

        assert r.status_code == 200
        assert "gold-khach-hang.csv" in r.headers["content-disposition"]
        df = pd.read_csv(io.BytesIO(r.content))
        assert df["customer_external_id"].tolist() == ["KH001"]
        assert df["revenue_at_risk"].iloc[0] == 1500000.5
        assert pd.isna(df["avg_purchase_value"].iloc[0])

    def test_parquet_download_has_real_dtypes(self, app_client, conn):
        conn.fetchrow.return_value = {"row_count": 1}
        _wire_cursor(conn, _GOLD_ROWS)

        r = app_client.get(self.URL, params={"fmt": "parquet"}, headers=HEADERS_A)

        assert r.status_code == 200
        df = pd.read_parquet(io.BytesIO(r.content))
        assert df["revenue_at_risk"].dtype == "float64"
        assert df["purchase_count"].dtype == "int64"
        assert df["is_actioned"].dtype == "bool"
        assert pd.api.types.is_datetime64_any_dtype(df["computed_at"])
        assert df["revenue_at_risk"].iloc[0] == 1500000.5

    def test_empty_gold_is_404(self, app_client, conn):
        conn.fetchrow.return_value = {"row_count": 0}
        r = app_client.get(self.URL, headers=HEADERS_A)
        assert r.status_code == 404

    def test_over_cap_is_413(self, app_client, conn, monkeypatch):
        monkeypatch.setenv("KAORI_EXPORT_MAX_ROWS", "0")
        conn.fetchrow.return_value = {"row_count": 1}
        r = app_client.get(self.URL, headers=HEADERS_A)
        assert r.status_code == 413

    def test_queries_filter_tenant_explicitly(self, app_client, conn):
        conn.fetchrow.return_value = {"row_count": 1}
        _wire_cursor(conn, _GOLD_ROWS)

        app_client.get(self.URL, headers=HEADERS_A)

        for call in (conn.fetchrow.call_args, conn.cursor.call_args):
            sql, *params = call.args
            assert "enterprise_id = $1" in sql
            assert str(params[0]) == ENTERPRISE_A
