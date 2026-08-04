"""Lớp A (alias tổng hợp) + Lớp D (cổng kiểm câu trả lời).

Ca gốc phải chặn được — quan sát thật 2026-08-03:
    SQL  : SELECT price_per_kg_vnd, SUM(quantity_kg) ... GROUP BY ...
    Trả  : "tổng doanh thu từ mặt hàng này là 48,500 VND"
    Thật : 48.500 là SỐ KG, không phải VNĐ.

Phần cuối file là các ca em CỐ TÌNH đi tìm chỗ lọt — ghi rõ ca nào cổng bắt
được và ca nào KHÔNG, để giới hạn của lớp này là thứ đã biết chứ không phải
thứ bất ngờ.
"""
from __future__ import annotations

from datetime import date
from decimal import Decimal

import pytest

from ai_orchestrator.reasoning.rag.engines.docsage.answer_guard import (
    extract_numbers,
    guard_answer,
    render_facts,
    unit_of_column,
    verify_answer,
)
from ai_orchestrator.reasoning.rag.engines.docsage.sql_reasoning import (
    alias_bare_aggregates,
    anonymous_columns,
)

# Rowset đúng như ca thật.
ROWSET = [{"price_per_kg_vnd": 82750, "tong_quantity_kg": 48500}]


# ─────────────────────── Lớp A — alias ──────────────────────────────────
def test_bare_sum_gets_alias_keeping_unit():
    sql, added = alias_bare_aggregates(
        "SELECT price_per_kg_vnd, SUM(quantity_kg) FROM sales GROUP BY price_per_kg_vnd")
    assert "SUM(quantity_kg) AS tong_quantity_kg" in sql
    assert added == ["tong_quantity_kg"]


def test_existing_alias_is_left_alone():
    original = "SELECT SUM(quantity_kg) AS da_co FROM sales"
    sql, added = alias_bare_aggregates(original)
    assert sql == original and added == []


def test_count_star_gets_row_alias():
    sql, added = alias_bare_aggregates("SELECT COUNT(*) FROM sales")
    assert "COUNT(*) AS so_dong" in sql and added == ["so_dong"]


def test_aggregate_in_having_is_never_aliased():
    """Chèn AS vào HAVING là SQL sai cú pháp — tuyệt đối không đụng."""
    original = ("SELECT item_code, SUM(quantity_kg) FROM sales "
                "GROUP BY item_code HAVING SUM(quantity_kg) > 10")
    sql, _added = alias_bare_aggregates(original)
    assert sql.count(" AS ") == 1
    assert "HAVING SUM(quantity_kg) > 10" in sql


def test_aggregate_in_order_by_is_never_aliased():
    original = "SELECT item_code, SUM(quantity_kg) FROM sales ORDER BY SUM(quantity_kg) DESC"
    sql, _ = alias_bare_aggregates(original)
    assert sql.count(" AS ") == 1
    assert "ORDER BY SUM(quantity_kg) DESC" in sql


def test_nested_commas_inside_function_do_not_split_items():
    sql, added = alias_bare_aggregates(
        "SELECT COALESCE(a_vnd, 0), SUM(b_kg) FROM t")
    assert added == ["tong_b_kg"]
    assert "COALESCE(a_vnd, 0)" in sql


def test_no_aggregate_means_no_change():
    original = "SELECT item_code, price_per_kg_vnd FROM sales"
    assert alias_bare_aggregates(original) == (original, [])


def test_anonymous_columns_detected_for_logging():
    assert anonymous_columns([{"sum": 1, "price_per_kg_vnd": 2}]) == ["sum"]
    assert anonymous_columns([{"tong_quantity_kg": 1}]) == []


# ─────────────────────── đơn vị từ tên cột ──────────────────────────────
@pytest.mark.parametrize("col,unit", [
    ("price_per_kg_vnd", "VND"), ("tong_quantity_kg", "kg"),
    ("ty_le_pct", "%"), ("doanh_thu_usd", "USD"), ("item_code", ""),
])
def test_unit_of_column(col, unit):
    assert unit_of_column(col) == unit


# ─────────────────────── Lớp D — cổng kiểm ──────────────────────────────
def test_the_original_real_world_bug_is_blocked():
    bad = "Tổng doanh thu từ mặt hàng này là 48.500 VND [trang 3-4]."
    result = verify_answer(bad, ROWSET)
    assert result.ok is False
    assert result.violations[0]["kind"] == "unit_mismatch"
    assert result.violations[0]["said"] == "VND"
    assert result.violations[0]["expected"] == ["kg"]


def test_correct_answer_passes():
    good = "Tổng số lượng là 48.500 kg, đơn giá 82.750 VND [trang 3-4]."
    assert verify_answer(good, ROWSET).ok is True


def test_invented_number_is_blocked():
    made_up = "Tổng giá trị lô hàng là 4.013.375.000 VND [trang 3-4]."
    result = verify_answer(made_up, ROWSET)
    assert result.violations[0]["kind"] == "number_not_in_rowset"


def test_page_numbers_in_citations_are_not_treated_as_data():
    """[trang 3-4] chứa số 3 và 4 — tính vào là báo động giả hàng loạt."""
    text = "Đơn giá 82.750 VND [trang 3-4] và số lượng 48.500 kg [trang 12]."
    assert verify_answer(text, ROWSET).ok is True


def test_number_echoed_from_the_question_is_allowed():
    text = "Trong 3 tài liệu, đơn giá là 82.750 VND."
    assert verify_answer(text, ROWSET, question="Xem 3 tài liệu gần nhất").ok is True


def test_number_without_unit_is_accepted_when_value_matches():
    assert verify_answer("Số lượng ghi nhận là 48.500 [trang 3].", ROWSET).ok is True


def test_thousand_separator_style_does_not_matter():
    for style in ("48.500", "48,500", "48500"):
        assert verify_answer(f"Số lượng {style} kg", ROWSET).ok is True


def test_guard_replaces_bad_answer_with_deterministic_render():
    bad = "Tổng doanh thu là 48.500 VND."
    text, result = guard_answer(bad, ROWSET)
    assert result.ok is False
    assert "48.500 kg" in text and "82.750 VND" in text
    assert "doanh thu" not in text.lower()


def test_guard_keeps_a_clean_answer_verbatim():
    good = "Số lượng 48.500 kg với đơn giá 82.750 VND."
    text, result = guard_answer(good, ROWSET)
    assert text == good and result.ok is True


def test_llm_written_citations_are_replaced_by_real_ones():
    """Model từng chép nguyên chữ mẫu '[trang X-Y]' ra màn hình người dùng."""
    from ai_orchestrator.reasoning.rag.engines.docsage.answer_guard import (
        strip_llm_citations,
    )
    raw = "Số lượng 48.500 kg [trang X-Y] và đơn giá 82.750 VND [trang X-Y]."
    assert "[" not in strip_llm_citations(raw)

    text, result = guard_answer(raw, ROWSET, citation_suffix=" [trang 3-4]")
    assert result.ok is True
    assert "trang X-Y" not in text and text.endswith("[trang 3-4]")


def test_citation_suffix_built_from_real_segments():
    from ai_orchestrator.reasoning.rag.engines.docsage.sql_reasoning import (
        _citation_suffix,
    )

    class _C:
        def __init__(self, seg):
            self.source_segment = seg

    assert _citation_suffix([_C((3, 4)), _C((7, 7)), _C((3, 4))]) == " [trang 3-4, 7]"
    assert _citation_suffix([]) == ""


def test_render_facts_labels_units():
    out = render_facts(ROWSET)
    assert "82.750 VND" in out and "48.500 kg" in out


def test_empty_rowset_answer_is_honest():
    text, _ = guard_answer("Doanh thu tăng mạnh.", [])
    assert "Không có dữ liệu" in text


# ═══════════════════ Đi tìm chỗ LỌT (giới hạn đã biết) ═══════════════════
def test_gap_wrong_label_with_no_unit_word_still_slips():
    """LỌT: cột không có hậu tố đơn vị thì gọi sai tên vẫn qua được.

    'item_code' không mang đơn vị nào, nên cổng chỉ kiểm được con số có thật.
    Muốn chặn phải có trường `unit`/`label` tường minh trong schema (Lớp B).
    """
    rowset = [{"item_code": 12, "tong_quantity_kg": 48500}]
    slipped = "Có 12 khách hàng và 48.500 kg hàng."   # 12 là MÃ HÀNG, không phải khách
    assert verify_answer(slipped, rowset).ok is True


def test_swapped_values_between_same_unit_columns_are_caught():
    """ĐÃ VÁ: hai cột cùng đơn vị bị hoán đổi — bắt bằng phép kiểm vị trí nhãn.

    Kiểm đơn vị bó tay ở đây (cả hai đều VND), nên phải so tên cột với chữ
    đứng ngay trước con số.
    """
    rowset = [{"gia_mua_vnd": 100, "gia_ban_vnd": 200}]
    slipped = "Giá mua là 200 VND và giá bán là 100 VND."
    result = verify_answer(slipped, rowset)
    assert result.ok is False
    assert {v["kind"] for v in result.violations} == {"label_value_swap"}


def test_correctly_attributed_same_unit_columns_pass():
    rowset = [{"gia_mua_vnd": 100, "gia_ban_vnd": 200}]
    good = "Giá mua là 100 VND và giá bán là 200 VND."
    assert verify_answer(good, rowset).ok is True


def test_gap_label_check_is_silent_for_english_column_names():
    """LỌT (đã biết): cột đặt tên tiếng Anh thì nhãn không khớp câu tiếng Việt.

    'price_per_kg_vnd' không xuất hiện dưới dạng chữ trong câu trả lời VN nên
    phép kiểm vị trí im lặng. Đóng hẳn cần trường `label`/`unit` tường minh
    trong schema (Lớp B) — chưa làm.
    """
    rowset = [{"price_per_kg_vnd": 100, "cost_per_kg_vnd": 200}]
    slipped = "Đơn giá bán là 200 VND, giá vốn là 100 VND."
    assert verify_answer(slipped, rowset).ok is True


def test_gap_qualitative_claim_carries_no_number_to_check():
    """LỌT: câu định tính không có số thì không có gì để kiểm."""
    rowset = [{"tong_quantity_kg": 48500}]
    assert verify_answer("Sản lượng đang tăng trưởng rất tốt.", rowset).ok is True


def test_caught_rounded_number_is_blocked_not_slipped():
    """BẮT ĐƯỢC: làm tròn 48.500 → 48.000 bị chặn vì không khớp giá trị."""
    assert verify_answer("Khoảng 48.000 kg", ROWSET).ok is False


def test_caught_arithmetic_derived_by_the_model_is_blocked():
    """BẮT ĐƯỢC: model tự nhân 82.750 × 48.500 rồi báo cáo → không có trong rowset."""
    result = verify_answer("Tổng giá trị 4.013.375.000 VND", ROWSET)
    assert result.ok is False and result.violations[0]["kind"] == "number_not_in_rowset"
