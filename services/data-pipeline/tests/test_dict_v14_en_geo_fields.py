"""Regression — language_dictionary v1.4 EN retail/geo fields.

Finding 2026-08-11 (Kaggle Superstore, run c31a36f3): header tiếng Anh
kiểu US-retail bị map sai TỰ TIN CAO hoặc rớt hẳn:

  • State       → delivery_status 0.95 (alias "delivery state" —
                  token_set_ratio coi "state" ⊂ "delivery state" = 100)
  • Postal Code → model 0.66 (alias "product code" — trùng token "code")
  • Ship Date + Order Date cùng → date (đụng cột)
  • Product ID + Product Name cùng → product (đụng cột)
  • City / Segment / Category / Sub-Category / Ship Mode → no_match

Fix là DATA, không phải code (giống v1.3): thêm canonical mới có alias
exact — cascade Step 1 (exact) thắng trước Step 2 (fuzzy) nên hết bị
fuzzy cướp.
"""
from __future__ import annotations

import importlib
import os
from pathlib import Path

import pytest

_REAL_DICT = Path(__file__).resolve().parents[3] / "config" / "language_dictionary.json"


@pytest.fixture(scope="module")
def real_mapper():
    if not _REAL_DICT.exists():
        pytest.skip(f"real dict not found at {_REAL_DICT}")
    prev = os.environ.get("LANGUAGE_DICT_PATH")
    os.environ["LANGUAGE_DICT_PATH"] = str(_REAL_DICT)
    import data_plane.bronze.column_mapper as cm
    cm = importlib.reload(cm)
    yield cm
    if prev is None:
        os.environ.pop("LANGUAGE_DICT_PATH", None)
    else:
        os.environ["LANGUAGE_DICT_PATH"] = prev
    importlib.reload(cm)


def _by_source(mappings):
    return {m["source_column"]: m for m in mappings}


SUPERSTORE_HEADERS = [
    "Row ID", "Order ID", "Order Date", "Ship Date", "Ship Mode",
    "Customer ID", "Customer Name", "Segment", "Country", "City",
    "State", "Postal Code", "Region", "Product ID", "Category",
    "Sub-Category", "Product Name", "Sales",
]


def test_geo_fields_exact_match(real_mapper):
    m = _by_source(real_mapper.map_columns(["State", "City", "Postal Code"]))
    assert m["State"]["canonical_name"] == "state"
    assert m["State"]["method"] == "exact_match"
    assert m["City"]["canonical_name"] == "city"
    assert m["City"]["method"] == "exact_match"
    assert m["Postal Code"]["canonical_name"] == "postal_code"
    assert m["Postal Code"]["method"] == "exact_match"


def test_retail_dimension_fields_exact_match(real_mapper):
    m = _by_source(real_mapper.map_columns(
        ["Segment", "Category", "Sub-Category", "Ship Mode"]))
    assert m["Segment"]["canonical_name"] == "segment"
    assert m["Category"]["canonical_name"] == "category"
    assert m["Sub-Category"]["canonical_name"] == "sub_category"
    assert m["Ship Mode"]["canonical_name"] == "ship_mode"
    for col in ["Segment", "Category", "Sub-Category", "Ship Mode"]:
        assert m[col]["method"] == "exact_match", col


def test_date_and_product_columns_no_longer_collide(real_mapper):
    m = _by_source(real_mapper.map_columns(
        ["Order Date", "Ship Date", "Product ID", "Product Name"]))
    assert m["Ship Date"]["canonical_name"] == "ship_date"
    assert m["Product ID"]["canonical_name"] == "product_code"
    # Hai cột còn lại giữ canonical cũ — không đụng nhau nữa.
    assert m["Order Date"]["canonical_name"] != m["Ship Date"]["canonical_name"]
    assert m["Product Name"]["canonical_name"] != m["Product ID"]["canonical_name"]


def test_state_no_longer_stolen_by_delivery_status(real_mapper):
    m = _by_source(real_mapper.map_columns(["State", "Delivery Status"]))
    assert m["State"]["canonical_name"] == "state"
    # Cột trạng thái giao hàng thật vẫn về đúng chỗ cũ.
    assert m["Delivery Status"]["canonical_name"] == "delivery_status"


def test_full_superstore_header_has_no_duplicate_canonicals(real_mapper):
    mappings = real_mapper.map_columns(SUPERSTORE_HEADERS)
    matched = [m["canonical_name"] for m in mappings if m["method"] != "no_match"]
    assert len(matched) == len(set(matched)), (
        f"duplicate canonicals: {sorted(c for c in matched if matched.count(c) > 1)}")
