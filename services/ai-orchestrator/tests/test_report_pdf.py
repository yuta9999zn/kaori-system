"""GĐ1e — xuất báo cáo PDF để khách cầm đi họp.

Tách hai tầng: ``build_sections`` (thuần Python — quyết định NỘI DUNG,
test kỹ) và ``render_report_pdf`` (vẽ — smoke test). PDF phải giữ được
tiếng Việt có dấu và mang disclosure K-24 vì nhận định do AI viết.
"""
from __future__ import annotations

import pytest

from ai_orchestrator.reports import pdf as report_pdf


def _report(**over):
    base = {
        "report_id": "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa",
        "title": "Báo cáo kinh doanh tháng 8",
        "narrative": "Doanh thu tăng 12% so với tháng trước nhờ nhóm hàng nông sản.",
        "created_at": "2026-08-11T10:00:00+00:00",
        "content_json": {
            "tom_tat": "Tháng 8 tăng trưởng ổn định.",
            "chi_so": {"Doanh thu": 1200000, "Đơn hàng": 340, "Khách mới": 28},
            "khuyen_nghi": ["Giữ tồn kho nhóm rau củ", "Chăm sóc 20 khách VIP"],
        },
    }
    base.update(over)
    return base


# ─── Nội dung ────────────────────────────────────────────────────


def test_sections_start_with_title_and_date():
    secs = report_pdf.build_sections(_report())
    assert secs[0]["kind"] == "title"
    assert secs[0]["text"] == "Báo cáo kinh doanh tháng 8"
    assert any(s["kind"] == "meta" and "2026-08-11" in s["text"] for s in secs)


def test_narrative_rendered_with_ai_disclosure():
    """K-24: nhận định do AI viết phải nói rõ là AI viết."""
    secs = report_pdf.build_sections(_report())
    kinds = [s["kind"] for s in secs]
    assert "narrative" in kinds
    disclosure = next(s for s in secs if s["kind"] == "disclosure")
    assert "AI" in disclosure["text"]


def test_numeric_map_becomes_table_with_vn_number_format():
    secs = report_pdf.build_sections(_report())
    table = next(s for s in secs if s["kind"] == "table")
    rows = dict(table["rows"])
    assert rows["Doanh thu"] == "1.200.000"
    assert rows["Đơn hàng"] == "340"


def test_numeric_map_also_becomes_bar_chart():
    secs = report_pdf.build_sections(_report())
    bars = next(s for s in secs if s["kind"] == "bars")
    labels = [b[0] for b in bars["data"]]
    assert "Doanh thu" in labels and len(bars["data"]) >= 2


def test_list_becomes_bullets():
    secs = report_pdf.build_sections(_report())
    bullets = next(s for s in secs if s["kind"] == "bullets")
    assert "Giữ tồn kho nhóm rau củ" in bullets["items"]


def test_free_text_sections_survive_unknown_schema():
    """content_json do template quyết định — schema lạ không được mất chữ."""
    secs = report_pdf.build_sections(_report(content_json={
        "phan_tich_moi": "Biên lợi nhuận cải thiện 3 điểm phần trăm.",
    }))
    text = " ".join(s.get("text", "") for s in secs)
    assert "Biên lợi nhuận" in text


def test_empty_content_still_produces_readable_report():
    secs = report_pdf.build_sections(_report(content_json={}, narrative=None))
    assert secs[0]["kind"] == "title"
    assert any("chưa có" in s.get("text", "").lower() for s in secs)


# ─── Vẽ ──────────────────────────────────────────────────────────


def test_renders_valid_pdf_bytes_with_vietnamese():
    data = report_pdf.render_report_pdf(_report())
    assert data[:4] == b"%PDF"
    assert len(data) > 1000


def test_render_survives_missing_font(monkeypatch):
    """Máy thiếu font vẫn phải ra file (mất dấu còn hơn không có báo cáo)."""
    monkeypatch.setattr(report_pdf, "_FONT_CANDIDATES", ["/khong/co/font.ttf"])
    report_pdf._FONT_CACHE.clear()
    data = report_pdf.render_report_pdf(_report())
    assert data[:4] == b"%PDF"


# ─── Lỗi lộ khi soi PDF thật 11/08 ───────────────────────────────


def test_list_of_objects_never_printed_as_python_dict():
    """content_json của template thật chứa MẢNG OBJECT; str(dict) in ra
    "{'title': ..., 'summary': ...}" — khách đọc không hiểu."""
    secs = report_pdf.build_sections(_report(content_json={
        "trends": [
            {"title": "Tổng doanh thu", "summary": "Tăng 12% so tháng trước"},
            {"title": "Đơn hàng", "summary": "Giảm nhẹ 3%"},
        ],
    }))
    bullets = next(s for s in secs if s["kind"] == "bullets")
    joined = " ".join(bullets["items"])
    assert "{" not in joined and "'" not in joined
    assert "Tổng doanh thu" in joined and "Tăng 12%" in joined


def test_english_schema_keys_get_vietnamese_headings():
    secs = report_pdf.build_sections(_report(content_json={
        "trends": ["a"], "kpi_overview": ["b"], "recommendations": ["c"],
    }))
    headings = [s["text"] for s in secs if s["kind"] == "heading"]
    assert "Xu hướng" in headings
    assert "Chỉ số chính" in headings
    assert "Khuyến nghị" in headings


def test_object_fields_are_labelled_in_vietnamese():
    secs = report_pdf.build_sections(_report(content_json={
        "recommendations": [
            {"action": "Chăm sóc khách VIP", "owner_role": "Sales",
             "deadline_relative": "Trong 1 tuần"},
        ],
    }))
    text = " ".join(next(s for s in secs if s["kind"] == "bullets")["items"])
    assert "Chăm sóc khách VIP" in text
    assert "Phụ trách" in text and "Hạn" in text
