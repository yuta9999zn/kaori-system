"""Xuất báo cáo ra PDF (GĐ1e) — thứ khách cầm đi họp.

Hai tầng tách bạch:
- ``build_sections``: thuần Python, quyết định NỘI DUNG hiển thị từ
  ``content_json`` (schema do template quyết định nên phải chịu được
  cấu trúc lạ — không được nuốt chữ).
- ``render_report_pdf``: vẽ bằng reportlab. Tiếng Việt cần font TTF
  nhúng; thiếu font thì vẫn ra file (mất dấu còn hơn không có báo cáo).

K-24: nhận định trong báo cáo do AI viết → in kèm dòng disclosure.
"""
from __future__ import annotations

import io
import os
from typing import Any, Optional

import structlog

log = structlog.get_logger()

# Font có dấu tiếng Việt. DejaVu đến từ gói fonts-dejavu-core cài trong
# Dockerfile; các đường còn lại để chạy được trên máy dev.
_FONT_CANDIDATES = [
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "C:/Windows/Fonts/arial.ttf",
]
_FONT_CACHE: dict[str, str] = {}

_DISCLOSURE = ("Phần nhận định trong báo cáo này do trợ lý AI của Kaori "
               "soạn từ số liệu đã tính; số liệu do hệ thống tính, không "
               "do AI bịa. Vui lòng đối chiếu trước khi ra quyết định.")


def _vn_number(value: Any) -> str:
    """1200000 → '1.200.000' (K-9 tiền tệ: không rút gọn thành 1.2M)."""
    if isinstance(value, bool):
        return "Có" if value else "Không"
    if isinstance(value, int):
        return f"{value:,}".replace(",", ".")
    if isinstance(value, float):
        if value.is_integer():
            return f"{int(value):,}".replace(",", ".")
        return f"{value:,.2f}".replace(",", "@").replace(".", ",").replace("@", ".")
    return str(value)


# Schema báo cáo do template quyết định và hay dùng key tiếng Anh —
# khách đọc bản in thì phải thấy tiếng Việt (tenet 7). Key lạ vẫn hiển
# thị được (fallback prettify), chỉ là không dịch.
_KEY_LABELS = {
    "trends": "Xu hướng",
    "kpi_overview": "Chỉ số chính",
    "kpis": "Chỉ số chính",
    "recommendations": "Khuyến nghị",
    "summary": "Tóm tắt",
    "executive_summary": "Tóm tắt điều hành",
    "risks": "Rủi ro",
    "highlights": "Điểm nổi bật",
    "next_steps": "Việc cần làm tiếp",
    "period": "Kỳ báo cáo",
    "title": "Nội dung",
    "action": "Việc cần làm",
    "owner_role": "Phụ trách",
    "deadline_relative": "Hạn",
    "deadline": "Hạn",
    "label": "Chỉ số",
    "value": "Giá trị",
    "trend": "Chiều hướng",
    "impact": "Tác động",
    "reason": "Lý do",
    "note": "Ghi chú",
}


def _humanize_key(key: str) -> str:
    k = str(key).strip()
    label = _KEY_LABELS.get(k.lower())
    if label:
        return label
    return k.replace("_", " ").strip().capitalize()


def _flatten_item(item: Any) -> str:
    """Một phần tử danh sách → MỘT dòng đọc được.

    Lỗi 11/08 (soi PDF thật): mảng object bị ``str(dict)`` in nguyên
    ``{'title': ..., 'summary': ...}``. Giờ trải thành "Giá trị chính —
    Nhãn: giá trị · Nhãn: giá trị"."""
    if isinstance(item, dict):
        parts: list[str] = []
        # Trường "chính" (tiêu đề/việc cần làm) đứng trước, không kèm nhãn.
        lead_key = next((k for k in ("title", "action", "label", "name")
                         if k in item and item[k] not in (None, "")), None)
        if lead_key:
            parts.append(str(item[lead_key]))
        for k, v in item.items():
            if k == lead_key or v in (None, "", [], {}):
                continue
            v_text = _flatten_item(v) if isinstance(v, (dict, list)) else _vn_number(v)
            parts.append(f"{_humanize_key(k)}: {v_text}")
        return " — ".join(parts[:1]) + (
            (" · " + " · ".join(parts[1:])) if len(parts) > 1 else "")
    if isinstance(item, (list, tuple)):
        return "; ".join(_flatten_item(i) for i in item if i not in (None, ""))
    if isinstance(item, (int, float)) and not isinstance(item, bool):
        return _vn_number(item)
    return str(item)


def build_sections(report: dict) -> list[dict]:
    """Chuyển một report row thành danh sách khối để vẽ."""
    sections: list[dict] = [{"kind": "title", "text": report.get("title") or "Báo cáo"}]

    created = str(report.get("created_at") or "")[:10]
    meta = f"Ngày lập: {created}" if created else "Ngày lập: —"
    sections.append({"kind": "meta", "text": meta})

    narrative = (report.get("narrative") or "").strip()
    if narrative:
        sections.append({"kind": "narrative", "text": narrative})
        sections.append({"kind": "disclosure", "text": _DISCLOSURE})

    content = report.get("content_json") or {}
    if isinstance(content, dict):
        for key, value in content.items():
            heading = _humanize_key(key)
            if isinstance(value, dict) and value:
                numeric = {k: v for k, v in value.items()
                           if isinstance(v, (int, float)) and not isinstance(v, bool)}
                sections.append({"kind": "heading", "text": heading})
                sections.append({
                    "kind": "table",
                    "rows": [(_humanize_key(str(k)), _vn_number(v))
                             for k, v in value.items()],
                })
                if len(numeric) >= 2:
                    sections.append({
                        "kind": "bars",
                        "data": [(_humanize_key(str(k)), float(v))
                                 for k, v in numeric.items()],
                    })
            elif isinstance(value, (list, tuple)) and value:
                sections.append({"kind": "heading", "text": heading})
                sections.append({
                    "kind": "bullets",
                    "items": [_flatten_item(v) for v in value if v is not None],
                })
            elif value not in (None, "", [], {}):
                sections.append({"kind": "heading", "text": heading})
                sections.append({"kind": "paragraph", "text": str(value)})
    elif content:
        sections.append({"kind": "paragraph", "text": str(content)})

    has_body = any(s["kind"] in {"narrative", "table", "bullets", "paragraph"}
                   for s in sections)
    if not has_body:
        sections.append({
            "kind": "paragraph",
            "text": ("Báo cáo này chưa có nội dung — có thể lần tạo trước bị "
                     "gián đoạn. Hãy tạo lại báo cáo để lấy đầy đủ số liệu."),
        })
    return sections


def _register_font() -> str:
    """Trả về tên font dùng được; rơi về Helvetica nếu máy thiếu TTF."""
    if _FONT_CACHE.get("name"):
        return _FONT_CACHE["name"]
    from reportlab.pdfbase import pdfmetrics
    from reportlab.pdfbase.ttfonts import TTFont

    for path in _FONT_CANDIDATES:
        if os.path.exists(path):
            try:
                pdfmetrics.registerFont(TTFont("KaoriSans", path))
                _FONT_CACHE["name"] = "KaoriSans"
                return "KaoriSans"
            except Exception as exc:  # noqa: BLE001
                log.warning("report_pdf.font_load_failed", path=path,
                            error=str(exc) or type(exc).__name__)
    log.warning("report_pdf.no_unicode_font — dấu tiếng Việt sẽ bị mất")
    _FONT_CACHE["name"] = "Helvetica"
    return "Helvetica"


def render_report_pdf(report: dict) -> bytes:
    """Vẽ báo cáo thành PDF A4. Trả về bytes để router stream về FE."""
    from reportlab.lib import colors
    from reportlab.lib.enums import TA_JUSTIFY
    from reportlab.lib.pagesizes import A4
    from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
    from reportlab.lib.units import mm
    from reportlab.platypus import (
        ListFlowable, ListItem, Paragraph, SimpleDocTemplate, Spacer, Table,
        TableStyle,
    )
    from reportlab.graphics.charts.barcharts import VerticalBarChart
    from reportlab.graphics.shapes import Drawing

    font = _register_font()
    base = getSampleStyleSheet()
    st_title = ParagraphStyle("kTitle", parent=base["Title"], fontName=font,
                              fontSize=18, leading=22, spaceAfter=4)
    st_meta = ParagraphStyle("kMeta", parent=base["Normal"], fontName=font,
                             fontSize=9, textColor=colors.HexColor("#667085"),
                             spaceAfter=10)
    st_head = ParagraphStyle("kHead", parent=base["Heading2"], fontName=font,
                             fontSize=12, leading=15, spaceBefore=10, spaceAfter=4)
    st_body = ParagraphStyle("kBody", parent=base["Normal"], fontName=font,
                             fontSize=10.5, leading=15, alignment=TA_JUSTIFY)
    st_note = ParagraphStyle("kNote", parent=base["Normal"], fontName=font,
                             fontSize=8.5, leading=11,
                             textColor=colors.HexColor("#98A2B3"), spaceBefore=4)

    story: list = []
    for sec in build_sections(report):
        kind = sec["kind"]
        if kind == "title":
            story.append(Paragraph(sec["text"], st_title))
        elif kind == "meta":
            story.append(Paragraph(sec["text"], st_meta))
        elif kind == "heading":
            story.append(Paragraph(sec["text"], st_head))
        elif kind in {"narrative", "paragraph"}:
            story.append(Paragraph(sec["text"], st_body))
        elif kind == "disclosure":
            story.append(Paragraph(sec["text"], st_note))
        elif kind == "bullets":
            story.append(ListFlowable(
                [ListItem(Paragraph(i, st_body)) for i in sec["items"]],
                bulletType="bullet", leftIndent=12))
        elif kind == "table":
            tbl = Table([[k, v] for k, v in sec["rows"]],
                        colWidths=[95 * mm, 65 * mm])
            tbl.setStyle(TableStyle([
                ("FONTNAME", (0, 0), (-1, -1), font),
                ("FONTSIZE", (0, 0), (-1, -1), 10),
                ("ALIGN", (1, 0), (1, -1), "RIGHT"),
                ("ROWBACKGROUNDS", (0, 0), (-1, -1),
                 [colors.white, colors.HexColor("#F5F7FA")]),
                ("LINEBELOW", (0, 0), (-1, -1), 0.25, colors.HexColor("#E4E7EC")),
                ("BOTTOMPADDING", (0, 0), (-1, -1), 5),
                ("TOPPADDING", (0, 0), (-1, -1), 5),
            ]))
            story.append(tbl)
            story.append(Spacer(1, 6))
        elif kind == "bars":
            drawing = Drawing(400, 150)
            chart = VerticalBarChart()
            chart.x, chart.y = 40, 25
            chart.width, chart.height = 330, 105
            chart.data = [[v for _, v in sec["data"]]]
            chart.categoryAxis.categoryNames = [k for k, _ in sec["data"]]
            chart.categoryAxis.labels.fontName = font
            chart.categoryAxis.labels.fontSize = 7
            chart.valueAxis.labels.fontName = font
            chart.valueAxis.labels.fontSize = 7
            chart.bars[0].fillColor = colors.HexColor("#3B82F6")
            drawing.add(chart)
            story.append(drawing)
            story.append(Spacer(1, 6))

    buf = io.BytesIO()
    doc = SimpleDocTemplate(
        buf, pagesize=A4,
        leftMargin=18 * mm, rightMargin=18 * mm,
        topMargin=16 * mm, bottomMargin=16 * mm,
        title=report.get("title") or "Báo cáo Kaori",
        author="Kaori AI",
    )
    doc.build(story)
    return buf.getvalue()
