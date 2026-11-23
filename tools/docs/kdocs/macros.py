# -*- coding: utf-8 -*-
"""Macro `{{macro:tên tham_số=giá_trị}}`: chiếu dữ liệu có mã thành Markdown.

Trang viết tay không chép dữ liệu; nó gọi macro. Dữ liệu đổi thì nội dung trang
đổi theo, băm của trang đổi theo, và `kdocs check` biết trang nào bị ảnh hưởng.
"""
import re
from .core import table, natural, SECTIONS, DOC_TYPES, STATUS_VI

MACRO = re.compile(r"^\{\{macro:([\w-]+)((?:\s+[\w-]+=\S+)*)\s*\}\}\s*$", re.M)


def _args(s):
    return dict(a.split("=", 1) for a in s.split())


def doc_index(ctx, page, a):
    out = []
    for sid, sname in SECTIONS:
        rows = [p for p in ctx.m.pages if p["section"] == sid and p["code"] != "HOME" and not p["parent"]]
        if a.get("section") and a["section"] != sid:
            continue
        if not rows:
            continue
        out.append(f"### {sname}\n")
        body = []
        for p in rows:
            v = ctx.ver(p["code"])
            kids = sum(1 for q in ctx.m.pages if q["parent"] == p["code"])
            body.append([f"[[page:{p['code']}]]", p["title"] + (f" ({kids} tài liệu con)" if kids else ""),
                         DOC_TYPES.get(p["doc_type"], p["doc_type"]), v["version"], STATUS_VI.get(v["status"], v["status"])])
        out.append(table(["Mã", "Tài liệu", "Loại", "Phiên bản", "Trạng thái"], body) + "\n")
    return "\n".join(out)


def children(ctx, page, a):
    kids = [p for p in ctx.m.pages if p["parent"] == page["code"]]
    kids.sort(key=lambda p: (p["order"], natural(p["code"])))
    rows = []
    for p in kids:
        v = ctx.ver(p["code"])
        rows.append([f"[[page:{p['code']}]]", p["title"], v["version"], STATUS_VI.get(v["status"], v["status"])])
    return table(["Mã", "Tài liệu", "Phiên bản", "Trạng thái"], rows)


def invariants(ctx, page, a):
    rows = [[k["code"], f"**{k['title']}** — {k['rule']}", k.get("why", "")] for k in ctx.m.invariants]
    return table(["Mã", "Bất biến", "Vì sao"], rows)


def glossary(ctx, page, a):
    out, cats = [], {}
    for g in ctx.m.glossary:
        cats.setdefault(g.get("category", "Chung"), []).append(g)
    for cat, items in cats.items():
        out.append(f"### {cat}\n")
        rows = [[f'**{g["term"]}**', g.get("en", ""), g.get("vi", "")]
                for g in sorted(items, key=lambda g: g["term"].lower())]
        out.append(table(["Thuật ngữ", "Tiếng Anh đầy đủ", "Nghĩa"], rows) + "\n")
    return "\n".join(out)


def migrations(ctx, page, a):
    rows = [[m["code"], f"`{m['file']}`", m["description"]] for m in ctx.m.migrations]
    nums = [m["num"] for m in ctx.m.migrations]
    gaps = [n for n in range(1, max(nums) + 1) if n not in set(nums)] if nums else []
    head = (f"Có **{len(nums)}** tệp migration, số lớn nhất **{max(nums)}**."
            + (f" Số bị bỏ trống: {', '.join(str(g) for g in gaps)}." if gaps else "")) if nums else ""
    return head + "\n\n" + table(["Mã", "Tệp", "Mô tả (dòng chú thích đầu của tệp)"], rows)


def api(ctx, page, a):
    svc = a.get("service", "").upper()
    items = [x for x in ctx.m.apis if x["service"] == svc]
    out = [f"Có **{len(items)}** endpoint, đọc từ đặc tả OpenAPI của service.\n"]
    tags = {}
    for x in items:
        tags.setdefault(x["tag"] or "Khác", []).append(x)
    for tag in sorted(tags):
        out.append(f"### {tag}\n")
        out.append(table(["Method", "Path", "Tóm tắt"], [[f"`{x['method']}`", f"`{x['path']}`", x["summary"]] for x in tags[tag]]) + "\n")
    return "\n".join(out)


def api_summary(ctx, page, a):
    by = {}
    for x in ctx.m.apis:
        by.setdefault(x["service_label"], []).append(x)
    rows = [[label, len(v), len({x["tag"] for x in v})] for label, v in sorted(by.items())]
    rows.append(["**Tổng**", sum(r[1] for r in rows), sum(r[2] for r in rows)])
    return table(["Service hiện tại", "Số endpoint", "Số nhóm"], rows)


def knobs(ctx, page, a):
    pre = a.get("prefix", "")
    rows = [[f"`{k['name']}`", "—" if k["default"] is None else f"`{k['default']}`" if k["default"] != "" else "_(rỗng)_",
             ", ".join(k["services"]), "<br>".join(f"`{f.split('/', 2)[2]}`" for f in k["files"][:3])
             + (f" … (+{len(k['files']) - 3})" if len(k["files"]) > 3 else "")]
            for k in ctx.m.knobs if k["name"].startswith(pre)]
    return f"Có **{len(rows)}** knob, quét từ `os.getenv(...)` trong mã các service.\n\n" + table(
        ["Knob", "Mặc định", "Service", "Nơi đọc"], rows)


def history(ctx, page, a):
    rows = []
    for c in reversed(ctx.journal):
        docs = ", ".join(f"{d['code']} {d['from'] or '∅'}→{d['to']}" for d in c["docs"][:8]) + (
            f" … (+{len(c['docs']) - 8})" if len(c["docs"]) > 8 else "")
        rows.append([c["id"], c["at"][:16].replace("T", " "), c["by"], c["message"], docs])
    return table(["Mã", "Lúc", "Người thực hiện", "Nội dung", "Tài liệu đổi phiên bản"], rows,
                 empty="_Chưa có thay đổi nào được ghi._")


def stats(ctx, page, a):
    m = ctx.m
    rows = [["Tài liệu", len(m.pages)], ["Bất biến (K)", len(m.invariants)], ["Thuật ngữ có chú giải", len(m.glossary)],
            ["Migration", len(m.migrations)], ["Endpoint API", len(m.apis)], ["Knob cấu hình", len(m.knobs)],
            ["Mục trong sổ phiên bản", sum(1 for i in m.inventory if i["kind"] != "lockcount")]]
    return table(["Hạng mục", "Số lượng"], rows)


from .macros_ba import MACROS as _BA  # noqa: E402
from .macros_versions import MACROS as _VER  # noqa: E402

MACROS = {**_BA, **_VER, "doc-index": doc_index, "children": children, "invariants": invariants, "glossary": glossary,
          "migrations": migrations, "api": api, "api-summary": api_summary, "knobs": knobs, "history": history,
          "stats": stats}


# Macro chiếu trạng thái của CHÍNH bộ tài liệu (phiên bản, nhật ký, số đếm). Nếu tính
# vào băm thì mỗi lần ghi nhật ký lại làm đổi băm của trang chứa nó — vòng lặp vô tận.
VOLATILE = {"history", "version-log", "doc-index", "children", "stats", "modules", "status-summary"}


def expand(ctx, page, for_hash=False):
    def run(m):
        fn = MACROS.get(m.group(1))
        if not fn:
            raise SystemExit(f"{page['source']}: macro không tồn tại `{m.group(1)}`")
        if for_hash and m.group(1) in VOLATILE:
            return f"<<{m.group(1)}{m.group(2)}>>"
        return fn(ctx, page, _args(m.group(2)))
    return MACRO.sub(run, page["body"])
