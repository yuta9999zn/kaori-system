# -*- coding: utf-8 -*-
"""Đường dẫn, đọc/ghi và băm dùng chung của kdocs (Kaori). Chỉ thư viện chuẩn."""
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
DOCS = ROOT / "docs"
SRC = DOCS / "source"            # NGUỒN — chỉ sửa ở đây
BASE = DOCS / "document-base"    # SINH RA — cho agent (Markdown + JSON)
SITE = DOCS / "site"             # SINH RA — cho người (HTML)

# (mã lớp, tên hiển thị) — thứ tự là thứ tự trên thanh bên.
SECTIONS = [
    ("0", "Điểm vào"),
    ("1", "Sản phẩm và chiến lược"),
    ("2", "Nghiệp vụ"),
    ("3", "Kiến trúc"),
    ("4", "Hợp đồng kỹ thuật"),
    ("5", "Đặc tả tính năng"),
    ("6", "Kiểm thử và chất lượng"),
    ("7", "Vận hành"),
    ("8", "Quản trị tài liệu"),
    ("9", "Lưu trữ"),
]
DOC_TYPES = {
    "home": "Trang chủ", "governance": "Quản trị tài liệu", "proposal": "Đề xuất", "plan": "Kế hoạch",
    "architecture": "Kiến trúc", "adr": "Quyết định kiến trúc", "registry": "Sổ đăng ký (sinh tự động)",
    "spec": "Đặc tả tính năng", "runbook": "Hướng dẫn vận hành", "strategy": "Chiến lược", "business": "Nghiệp vụ",
    "test": "Kiểm thử", "glossary": "Thuật ngữ", "archive": "Lưu trữ", "guide": "Hướng dẫn",
    "fdd": "Thiết kế chức năng (FDD)", "prd": "Yêu cầu sản phẩm (PRD)", "srd": "Đặc tả màn hình (SRD)", "entity": "Thực thể dữ liệu",
    "policy": "Chính sách (bản nháp)", "brd": "Yêu cầu nghiệp vụ (BRD)", "srs": "Đặc tả phần mềm (SRS)", "security": "An ninh", "foundation": "Nền móng sản phẩm",
}
STATUS_VI = {"draft": "Bản nháp", "in_review": "Đang duyệt", "approved": "Đã duyệt", "superseded": "Đã thay thế",
             "archived": "Lưu trữ"}
STATUS_COLOR = {"draft": "grey", "in_review": "yellow", "approved": "green", "superseded": "purple", "archived": "grey"}


def read_text(p):
    return Path(p).read_text(encoding="utf-8-sig").replace("\r\n", "\n")


def read_json(p, default=None):
    p = Path(p)
    if not p.exists():
        return default
    return json.loads(read_text(p))


def write_text(p, text):
    p = Path(p)
    p.parent.mkdir(parents=True, exist_ok=True)
    with open(p, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def write_json(p, obj):
    write_text(p, json.dumps(obj, ensure_ascii=False, indent=1) + "\n")


def sha(text):
    if not isinstance(text, str):
        text = json.dumps(text, ensure_ascii=False, sort_keys=True)
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def front_matter(text):
    """Tách front-matter `key: value` đầu tệp. Trả (dict, phần thân)."""
    m = re.match(r"\A---\n(.*?)\n---\n?", text, re.S)
    if not m:
        return {}, text
    fm = {}
    for line in m.group(1).splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        k, _, v = line.partition(":")
        v = v.strip()
        if len(v) >= 2 and v[0] == v[-1] and v[0] in "\"'":
            v = v[1:-1]
        fm[k.strip()] = v
    return fm, text[m.end():]


def natural(code):
    """Khoá sắp xếp: ADR-0002 < ADR-0010, K-2 < K-10."""
    return [int(t) if t.isdigit() else t for t in re.split(r"(\d+)", str(code))]


def cell(v):
    """Giá trị đặt vào ô bảng Markdown."""
    s = "" if v is None else str(v)
    return s.replace("\n", " ").replace("|", "∣").strip()


def table(headers, rows, empty="_Chưa có dữ liệu._"):
    if not rows:
        return empty
    out = ["| " + " | ".join(headers) + " |", "|" + "|".join("---" for _ in headers) + "|"]
    out += ["| " + " | ".join(cell(c) for c in r) + " |" for r in rows]
    return "\n".join(out)
