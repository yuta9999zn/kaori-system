# -*- coding: utf-8 -*-
"""Macro của sổ phiên bản (trang VERSIONS). Dữ liệu từ `inventory.scan()`."""
import re
from collections import Counter

from .core import table
from .inventory import PIN_VI, KIND_VI, ECO_VI, describe

PIN_ORDER = ["exact", "lock", "partial", "none"]


def _pin(i):
    return {"none": "⚠ ", "partial": "◐ "}.get(i["pin"], "") + PIN_VI[i["pin"]]


def _items(ctx, a):
    out = [i for i in ctx.m.inventory if i["kind"] != "lockcount"]
    for k in ("kind", "ecosystem"):
        if a.get(k):
            out = [i for i in out if i[k] == a[k]]
    if a.get("component"):
        out = [i for i in out if i["component"] == a["component"]]
    return out


def versions(ctx, page, a):
    items = _items(ctx, a)
    if a.get("kind") == "library":
        out = []
        by = {}
        for i in items:
            by.setdefault(i["file"], []).append(i)
        for f in sorted(by):
            rows = [[f"`{i['name']}`", f"`{i['spec']}`" if i["spec"] else "", f"`{i['version']}`" if i["version"] else "—",
                     _pin(i), "phát triển" if i["dev"] else "chạy", i["note"]]
                    for i in sorted(by[f], key=lambda i: (i["dev"], i["name"].lower()))]
            out.append(f"#### `{f}` ({len(rows)})\n\n" + table(["Thư viện", "Khai báo", "Bản đang dùng", "Ghim", "Dùng khi", "Ghi chú"], rows) + "\n")
        return "\n".join(out) or "_Không có._"
    rows = [[i["name"], f"`{i['version']}`" if i["version"] else "—", _pin(i), f"`{i['file']}`", i["note"]]
            for i in sorted(items, key=lambda i: (i["name"].lower(), i["file"]))]
    return table(["Thành phần", "Phiên bản", "Ghim", "Khai ở", "Ghi chú"], rows)


def versions_summary(ctx, page, a):
    inv = ctx.m.inventory
    locks = {}
    for i in inv:
        if i["kind"] == "lockcount":
            locks[i["ecosystem"]] = locks.get(i["ecosystem"], 0) + int(i["version"] or 0)
    rows = []
    for eco in ECO_VI:
        items = [i for i in inv if i["ecosystem"] == eco and i["kind"] != "lockcount"]
        if not items:
            continue
        c = Counter(i["pin"] for i in items)
        kinds = Counter(i["kind"] for i in items)
        rows.append([ECO_VI[eco], ", ".join(f"{KIND_VI[k].lower()} {n}" for k, n in kinds.items()),
                     locks.get(eco, "—"), *[c.get(p, 0) for p in PIN_ORDER]])
    total = [i for i in inv if i["kind"] != "lockcount"]
    c = Counter(i["pin"] for i in total)
    rows.append(["**Tổng**", f"{len(total)} mục", sum(locks.values()) or "—", *[f"**{c.get(p, 0)}**" for p in PIN_ORDER]])
    return table(["Hệ", "Mục khai trực tiếp", "Gói trong tệp khoá (cả gián tiếp)", *[PIN_VI[p] for p in PIN_ORDER]], rows)


def versions_unpinned(ctx, page, a):
    """Mục không ghim (mọi loại) và ảnh/nền chạy chỉ ghim một phần."""
    items = [i for i in ctx.m.inventory if i["kind"] != "lockcount" and
             (i["pin"] == "none" or (i["pin"] == "partial" and i["kind"] in ("image", "runtime")))]
    items.sort(key=lambda i: (PIN_ORDER.index(i["pin"]) * -1, i["kind"], i["name"].lower()))
    rows = [[_pin(i), KIND_VI.get(i["kind"], i["kind"]), f"`{i['name']}`", f"`{i['spec']}`" if i["spec"] else "—", f"`{i['file']}`"]
            for i in items]
    return f"Có **{sum(1 for i in items if i['pin'] == 'none')}** mục không ghim và **{sum(1 for i in items if i['pin'] == 'partial')}** " \
           "ảnh hoặc nền chạy chỉ ghim một phần.\n\n" + table(["Mức", "Loại", "Thành phần", "Khai báo", "Khai ở"], rows)


def version_log(ctx, page, a):
    rows = []
    for e in reversed(ctx.version_log):
        items = e["items"]
        shown = "<br>".join(describe(c) for c in items[:12]) + (f"<br>… và {len(items) - 12} mục nữa" if len(items) > 12 else "")
        chg = f"[[chg:{e['change']}]]" if e.get("change") else "—"
        rows.append([e["at"][:16].replace("T", " "), e["by"], e["message"], chg, shown])
    return table(["Lúc", "Người thực hiện", "Lý do", "Bản ghi tài liệu", "Thay đổi"], rows, empty="_Chưa có lần cập nhật nào được ghi._")


LANG_IMAGES = {"python": "Python", "node": "Node.js", "rust": "Rust", "eclipse-temurin": "Java", "maven": "Java"}


def _lang(i):
    if i["kind"] == "image":
        return LANG_IMAGES.get(i["name"].rsplit("/", 1)[-1])
    if i["kind"] == "runtime":
        for lang in ("Python", "Node.js", "Java", "Rust"):
            if i["name"].lower().startswith(lang.lower()):
                return lang
        return i["name"].split(" ")[0]
    return None


def versions_languages(ctx, page, a):
    """Mỗi ngôn ngữ: các phiên bản đang khai ở mọi nơi (CI, ảnh container, tệp dự án)."""
    by = {}
    for i in ctx.m.inventory:
        lang = _lang(i)
        if lang:
            v = i["version"].split("-")[0] if i["kind"] == "image" else i["version"]
            if i["kind"] == "image" and i["name"].endswith("maven"):
                # `maven:3.9-eclipse-temurin-21`: 3.9 là Maven, Java là 21.
                m = re.search(r"temurin-(\d+)", i["version"])
                v = m.group(1) if m else v
            by.setdefault(lang, {}).setdefault(v, []).append(f"`{i['file']}`" + (f" ({i['name']}:{i['version']})" if i["kind"] == "image" else ""))
    rows = []
    for lang in sorted(by):
        vs = by[lang]
        places = "<br>".join(f"**{v}**: " + ", ".join(sorted(set(p))) for v, p in sorted(vs.items()))
        rows.append([lang, ", ".join(sorted(vs)), "⚠ lệch nhau" if len(vs) > 1 else "khớp", places])
    return table(["Ngôn ngữ", "Phiên bản đang khai", "Đồng bộ", "Ở đâu"], rows)


def _block(fn):
    """Kết thúc bằng một dòng trống: macro thay cả dòng xuống của chính nó, nên
    hai macro bảng đứng liền nhau sẽ dính thành một bảng."""
    return lambda ctx, page, a: fn(ctx, page, a).rstrip("\n") + "\n\n"


MACROS = {name: _block(fn) for name, fn in {
    "versions-languages": versions_languages, "versions": versions, "versions-summary": versions_summary,
    "versions-unpinned": versions_unpinned, "version-log": version_log}.items()}
