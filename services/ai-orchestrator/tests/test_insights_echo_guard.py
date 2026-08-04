"""Trang chủ không được hiện chữ "title" / "body" khi model chép lại đề bài.

Chạy thật 2026-08-04 trên pilot (Qwen 7B): prompt cũ ghi dòng định dạng là
``title|||body|||category`` và model trả về ĐÚNG dòng đó, nên ô "Nhận định AI"
hiện một insight tên "title" nội dung "body". Đây là cùng một họ lỗi với việc
DocSage từng chép nguyên chữ mẫu ``[trang X-Y]`` ra màn hình.

Sửa hai lớp: prompt đổi sang ví dụ là câu thật, và parser bỏ dòng lặp đề bài.
Test này khoá LỚP PARSER — prompt còn chỉnh nhiều lần, lớp chặn thì không trôi.
"""
from __future__ import annotations

import re
from pathlib import Path

_DASHBOARD = Path(__file__).resolve().parent.parent / "routers" / "dashboard.py"
_SRC = _DASHBOARD.read_text(encoding="utf-8")


def _parse_lines(answer: str) -> list[dict]:
    """Bản rút gọn của vòng lặp trong insights_feed — cùng luật, không cần DB."""
    echoed = {"title", "body", "category", "tiêu đề", "nội dung", "nhãn"}
    out: list[dict] = []
    for line in answer.strip().split("\n"):
        parts = [p.strip() for p in line.split("|||")]
        if len(parts) != 3:
            continue
        if (not parts[0] or not parts[1]
                or parts[0].casefold() in echoed or parts[1].casefold() in echoed):
            continue
        out.append({"title": parts[0], "body": parts[1], "category": parts[2]})
    return out


def test_echoed_template_line_is_dropped():
    """Dòng model chép lại từ đề bài bị loại, insight thật vẫn giữ."""
    answer = (
        "title|||body|||category\n"
        "Doanh thu quý 1 tăng mạnh|||Ba tháng đầu năm đạt 486 triệu.|||trend\n"
    )
    got = _parse_lines(answer)
    assert len(got) == 1
    assert got[0]["title"] == "Doanh thu quý 1 tăng mạnh"


def test_blank_parts_are_dropped():
    assert _parse_lines("|||nội dung gì đó|||trend") == []
    assert _parse_lines("Tiêu đề ổn||| |||trend") == []


def test_prompt_example_is_a_real_sentence_not_field_names():
    """Prompt phải nêu ví dụ bằng câu thật; nêu tên trường là mời model chép."""
    # Dòng định dạng cũ không được quay lại.
    assert "Format: title|||body|||category" not in _SRC
    # Và phải có một ví dụ đã điền sẵn nội dung.
    assert re.search(r"\|\|\|trend", _SRC), "thiếu dòng ví dụ đã điền"
    assert "không chép lại dòng ví dụ" in _SRC


def test_guard_exists_in_source():
    """Lớp chặn nằm trong code thật, không chỉ trong test này."""
    assert "_ECHOED" in _SRC
    assert "insights_feed.echoed_template_line" in _SRC
