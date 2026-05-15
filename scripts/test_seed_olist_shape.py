"""Pure-function tests for seed_olist_into_kaori.py shape logic.

Doesn't touch the DB — just verifies the CSV → row mapping is correct.
Run from repo root:  python -m pytest scripts/test_seed_olist_shape.py
"""
from __future__ import annotations

import sys
import tempfile
from pathlib import Path

import pytest

# Add scripts/ to path so the seed module imports clean.
sys.path.insert(0, str(Path(__file__).resolve().parent))

from seed_olist_into_kaori import (  # type: ignore[import-not-found]
    OLIST_PLAN,
    SeedSummary,
    iter_rows,
    sha256_of_file,
)


def test_olist_plan_covers_4_departments():
    """The 8 Olist CSVs should hit 4 of the 6 fixed departments."""
    depts = {p.dept_type for p in OLIST_PLAN}
    assert depts == {"sales", "customer_service", "warehouse", "finance"}


def test_olist_plan_file_count_per_dept():
    """Sales has the bulk of business data (4 files); CS + Finance have 1 each."""
    by_dept: dict[str, int] = {}
    for p in OLIST_PLAN:
        by_dept[p.dept_type] = by_dept.get(p.dept_type, 0) + 1
    assert by_dept["sales"] == 4              # customers + orders + items + sellers
    assert by_dept["customer_service"] == 1   # reviews
    assert by_dept["warehouse"] == 2          # products + geolocation
    assert by_dept["finance"] == 1            # payments


def test_olist_plan_filenames_match_kaggle_release():
    """Lock the exact CSV names — defends against typos when a Kaggle
    re-release changes naming."""
    names = {p.filename for p in OLIST_PLAN}
    assert names == {
        "olist_customers_dataset.csv",
        "olist_orders_dataset.csv",
        "olist_order_items_dataset.csv",
        "olist_sellers_dataset.csv",
        "olist_order_reviews_dataset.csv",
        "olist_products_dataset.csv",
        "olist_geolocation_dataset.csv",
        "olist_order_payments_dataset.csv",
    }


def test_olist_plan_dept_types_are_valid_enum():
    """dept_type values must match the CHECK constraint in mig 046."""
    valid = {"marketing", "sales", "customer_service",
             "warehouse", "hr", "finance", "custom"}
    for p in OLIST_PLAN:
        assert p.dept_type in valid, f"{p.filename}: bad dept_type {p.dept_type!r}"


def test_seed_summary_add_file_accumulates():
    s = SeedSummary()
    s.add_file("sales", row_count=100, size_bytes=1024)
    s.add_file("sales", row_count=50, size_bytes=512)
    s.add_file("warehouse", row_count=200, size_bytes=2048)
    assert s.files_by_dept == {"sales": 2, "warehouse": 1}
    assert s.rows_by_dept == {"sales": 150, "warehouse": 200}
    assert s.total_bytes == 1024 + 512 + 2048


def test_sha256_of_file_deterministic(tmp_path):
    f1 = tmp_path / "a.csv"
    f1.write_bytes(b"hello,world\n1,2\n")
    f2 = tmp_path / "b.csv"
    f2.write_bytes(b"hello,world\n1,2\n")
    # Same content → same hash.
    assert sha256_of_file(f1) == sha256_of_file(f2)
    # Different content → different hash.
    f3 = tmp_path / "c.csv"
    f3.write_bytes(b"hello,world\n3,4\n")
    assert sha256_of_file(f1) != sha256_of_file(f3)


def test_iter_rows_respects_sample_limit(tmp_path):
    csv = tmp_path / "small.csv"
    csv.write_text("col1,col2\nA,1\nB,2\nC,3\nD,4\nE,5\n", encoding="utf-8")
    rows = list(iter_rows(csv, sample_rows=3))
    assert len(rows) == 3
    assert rows[0] == {"col1": "A", "col2": "1"}


def test_iter_rows_sample_zero_reads_all(tmp_path):
    csv = tmp_path / "small.csv"
    csv.write_text("col1\nA\nB\nC\n", encoding="utf-8")
    rows = list(iter_rows(csv, sample_rows=0))
    assert len(rows) == 3


def test_iter_rows_preserves_strings_not_pandas_NaN(tmp_path):
    """We pass dtype=str + keep_default_na=False so empty cells stay
    as empty strings, not NaN (JSONB serialisation would choke)."""
    csv = tmp_path / "small.csv"
    csv.write_text("col1,col2\nA,\n,B\n", encoding="utf-8")
    rows = list(iter_rows(csv, sample_rows=0))
    assert rows[0] == {"col1": "A", "col2": ""}
    assert rows[1] == {"col1": "", "col2": "B"}
