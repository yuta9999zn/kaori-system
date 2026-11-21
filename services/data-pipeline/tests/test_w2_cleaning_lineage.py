"""
W2 (spec 2026-09-03) — dấu vết làm sạch từng luật.

Nghiệm thu: mỗi luật ghi số dòng chạm + tối đa 3 mẫu trước/sau; endpoint
trả theo thứ tự chạy của lần làm sạch mới nhất; UI hiện đủ.
"""
from __future__ import annotations

import json
import uuid
from contextlib import asynccontextmanager
from datetime import datetime, timezone
from unittest.mock import AsyncMock, MagicMock, patch

import numpy as np
import pandas as pd
import pytest
from fastapi import FastAPI
from fastapi.testclient import TestClient

from data_pipeline.data_plane.silver import rule_catalog as rc

ENT = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"
RUN = "11111111-1111-1111-1111-111111111111"
FILE = "22222222-2222-2222-2222-222222222222"
APPLY = "01a1d367-0000-7000-8000-000000000001"
HEADERS = {"X-Enterprise-ID": ENT}


# ---------------------------------------------------------------------------
# sample_changes — tầng thuần
# ---------------------------------------------------------------------------

class TestSampleChanges:

    def test_column_rule_reports_before_after_with_row_numbers(self):
        before = pd.Series(["  An ", "Bình", " Chi"], name="ten")
        after = pd.DataFrame({"ten": ["An", "Bình", "Chi"]})
        s = rc.sample_changes(before, after, "ten")
        assert s == [
            {"row": 1, "column": "ten", "before": "  An ", "after": "An"},
            {"row": 3, "column": "ten", "before": " Chi", "after": "Chi"},
        ]

    def test_at_most_k_samples(self):
        before = pd.Series([f" x{i} " for i in range(50)])
        after = pd.DataFrame({"c": [f"x{i}" for i in range(50)]})
        assert len(rc.sample_changes(before, after, "c")) == rc.LINEAGE_SAMPLES

    def test_parse_counts_as_a_change_even_if_value_looks_equal(self):
        # "100" (chuỗi) → 100.0 (số) là việc PARSE_CURRENCY làm, phải hiện ra
        before = pd.Series(["100", None, "1.000₫"])
        after = pd.DataFrame({"amount": [100.0, np.nan, 1000.0]})
        s = rc.sample_changes(before, after, "amount")
        assert [x["row"] for x in s] == [1, 3]       # None → NaN không phải thay đổi
        assert s[1] == {"row": 3, "column": "amount", "before": "1.000₫", "after": 1000.0}

    def test_removed_rows_found_after_reset_index(self):
        before = pd.DataFrame({"a": ["x", None, "y", None], "b": [1, None, 2, None]})
        after = before.dropna(how="all").reset_index(drop=True)
        s = rc.sample_changes(before, after, None)
        assert [x["row"] for x in s] == [2, 4]
        assert all(x["after"] is None and x["column"] is None for x in s)
        assert s[0]["before"] == {}                  # dòng trống: không ô nào có giá trị

    def test_duplicate_removal_keeps_first_occurrence_as_survivor(self):
        before = pd.DataFrame({"ma": ["A", "B", "A", "C", "A"], "so": [1, 2, 1, 3, 1]})
        after = before.drop_duplicates().reset_index(drop=True)
        s = rc.sample_changes(before, after, None)
        assert [x["row"] for x in s] == [3, 5]       # hai bản sao sau, không phải bản đầu
        assert s[0]["before"] == {"ma": "A", "so": 1}

    def test_row_level_cell_change_names_the_column(self):
        before = pd.DataFrame({"so_luong": [10, 12, 9999], "ten": ["a", "b", "c"]})
        after = before.copy()
        after.loc[2, "so_luong"] = 50
        s = rc.sample_changes(before, after, None)
        assert s == [{"row": 3, "column": "so_luong", "before": 9999, "after": 50}]

    def test_added_column_shows_none_before(self):
        before = pd.DataFrame({"don_gia": [10.0, 20.0], "so_luong": [2, 3]})
        after = before.assign(line_total=[20.0, 60.0])
        s = rc.sample_changes(before, after, None)
        assert s[0] == {"row": 1, "column": "line_total", "before": None, "after": 20.0}

    def test_samples_are_json_safe(self):
        before = pd.Series([np.nan, pd.Timestamp("2026-01-05"), np.float64(1.5), "x" * 500])
        after = pd.DataFrame({"c": [np.inf, "2026-01-05", np.int64(2), "y"]})
        out = json.dumps(rc.sample_changes(before, after, "c", k=10), allow_nan=False,
                         ensure_ascii=False)
        assert "…" in out and "Infinity" not in out

    def test_broken_input_never_raises(self):
        assert rc.sample_changes(object(), pd.DataFrame({"a": [1]}), None) == []
        assert rc.sample_changes(pd.Series([1, 2]), pd.DataFrame({"a": [1]}), "a") == []


# ---------------------------------------------------------------------------
# apply_rules_to_df(trace=…) — cùng thứ tự với audit, không đổi kết quả
# ---------------------------------------------------------------------------

class TestApplyRulesTrace:

    def _df(self):
        return pd.DataFrame({
            "ten": [" An ", "Bình ", None, " Chi", "Bình "],
            "so_luong": ["12", "15", None, "9", "15"],
        })

    def test_trace_mirrors_audit_order_and_counts(self):
        trace: list[dict] = []
        out, audit = rc.apply_rules_to_df(
            self._df(), ["TRIM_WHITESPACE", "REMOVE_EMPTY_ROWS"], {}, trace=trace)
        assert [(t["rule_id"], t["col"], t["rows_changed"]) for t in trace] == \
               [(r, c, n) for r, c, n in audit]
        assert all(isinstance(t["duration_ms"], int) and t["duration_ms"] >= 0 for t in trace)
        trim = next(t for t in trace if t["rule_id"] == "TRIM_WHITESPACE" and t["col"] == "ten")
        assert trim["samples"][0] == {"row": 1, "column": "ten", "before": " An ", "after": "An"}
        empty = next(t for t in trace if t["rule_id"] == "REMOVE_EMPTY_ROWS")
        assert empty["samples"] and empty["samples"][0]["after"] is None

    def test_without_trace_result_is_unchanged(self):
        out_a, audit_a = rc.apply_rules_to_df(self._df(), ["TRIM_WHITESPACE", "REMOVE_EMPTY_ROWS"], {})
        out_b, audit_b = rc.apply_rules_to_df(
            self._df(), ["TRIM_WHITESPACE", "REMOVE_EMPTY_ROWS"], {}, trace=[])
        assert audit_a == audit_b
        pd.testing.assert_frame_equal(out_a, out_b)


# ---------------------------------------------------------------------------
# GET /pipelines/{run_id}/lineage
# ---------------------------------------------------------------------------

def _row(**kw):
    return MagicMock(__getitem__=lambda _, k: kw[k])


@pytest.fixture
def conn():
    c = AsyncMock()
    c.fetchrow.return_value = None
    c.fetch.return_value = []
    return c


@pytest.fixture
def client(conn):
    @asynccontextmanager
    async def _ctx(_eid):
        yield conn

    with patch("data_pipeline.routers.enterprise_pipelines.acquire_for_tenant", _ctx):
        import data_pipeline.routers.enterprise_pipelines as ep  # noqa: PLC0415
        app = FastAPI()
        app.include_router(ep.router, prefix="/pipelines")
        with TestClient(app) as c:
            yield c


def _run_row():
    return _row(run_id=uuid.UUID(RUN), filename="thuong_vu.csv", status="silver_complete",
                row_count_bronze=4, row_count_silver=3)


def _step(seq, rule, col, n, samples, ms=3):
    return _row(seq=seq, file_id=uuid.UUID(FILE), sheet_name="csv", rule_id=rule,
                rule_category="UNIVERSAL", affected_column=col, rows_affected=n,
                duration_ms=ms, samples=json.dumps(samples),
                applied_at=datetime(2026, 11, 21, tzinfo=timezone.utc))


class TestLineageEndpoint:

    def test_latest_apply_in_run_order_with_totals(self, client, conn):
        conn.fetchrow.side_effect = [
            _run_row(),
            _row(apply_id=uuid.UUID(APPLY), applied_at=datetime(2026, 11, 21, tzinfo=timezone.utc)),
        ]
        conn.fetch.return_value = [
            _step(1, "TRIM_WHITESPACE", "ten", 2,
                  [{"row": 1, "column": "ten", "before": " An ", "after": "An"}]),
            _step(2, "REMOVE_EMPTY_ROWS", None, 1,
                  [{"row": 3, "column": None, "before": {}, "after": None}], ms=1),
        ]
        r = client.get(f"/pipelines/{RUN}/lineage", headers=HEADERS)
        assert r.status_code == 200, r.text
        d = r.json()
        assert d["apply_id"] == APPLY and d["legacy"] is False
        assert [s["rule_id"] for s in d["steps"]] == ["TRIM_WHITESPACE", "REMOVE_EMPTY_ROWS"]
        assert d["steps"][0]["rule_name"] == rc.RULE_BY_ID["TRIM_WHITESPACE"]["name"]
        assert d["steps"][0]["samples"][0]["after"] == "An"
        assert d["totals"] == {"steps": 2, "rules": 2, "files": 1,
                               "rows_touched": 3, "duration_ms": 4}
        # lọc theo đúng lần làm sạch mới nhất, có lọc tenant
        sql, *params = conn.fetch.call_args.args
        assert "cra.apply_id = $3" in sql and params[2] == uuid.UUID(APPLY)
        assert "cra.enterprise_id = $2" in sql

    def test_run_cleaned_before_mig151_is_flagged_legacy(self, client, conn):
        conn.fetchrow.side_effect = [_run_row(), None]
        legacy = _step(None, "TRIM_WHITESPACE", "ten", 2, None, ms=None)
        conn.fetch.return_value = [legacy]
        d = client.get(f"/pipelines/{RUN}/lineage", headers=HEADERS).json()
        assert d["legacy"] is True and d["apply_id"] is None
        assert d["steps"][0]["seq"] == 1 and d["steps"][0]["samples"] == []
        assert d["totals"]["duration_ms"] is None

    def test_never_cleaned_returns_empty_steps(self, client, conn):
        conn.fetchrow.side_effect = [_run_row(), None]
        conn.fetch.return_value = []
        d = client.get(f"/pipelines/{RUN}/lineage", headers=HEADERS).json()
        assert d["steps"] == [] and d["legacy"] is False

    def test_other_tenant_gets_404(self, client, conn):
        conn.fetchrow.side_effect = [None]
        r = client.get(f"/pipelines/{RUN}/lineage", headers=HEADERS)
        assert r.status_code == 404
        assert conn.fetch.call_count == 0
