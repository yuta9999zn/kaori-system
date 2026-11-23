# -*- coding: utf-8 -*-
"""Dựng hai bản đọc từ một nguồn: Markdown + JSON cho agent, HTML cho người."""
import re
import shutil
from pathlib import Path
from .core import ROOT, SRC, BASE, SITE, DOC_TYPES, STATUS_VI, read_text, write_text, write_json, read_json, sha
from .registry import Model
from .macros import expand
from .mdhtml import REF
from . import versions as V
from . import inventory as INV



def tool_state():
    """Băm của chính công cụ: đổi cách dựng thì bản sinh ra bị coi là cũ."""
    here = Path(__file__).resolve().parent
    return sha({f.relative_to(here).as_posix(): sha(read_text(f)) for f in sorted(here.rglob("*"))
                if f.is_file() and f.suffix in (".py", ".css", ".js")})


EMPTY = {"version": "0.0.0", "status": "draft", "updated": "—", "hash": "", "history": []}


class Ctx:
    def __init__(self):
        self.m = Model()
        self.versions = V.load()
        self.journal = V.journal()
        self.version_log = INV.load_log()
        self.version_now = INV.snapshot(self.m.inventory)
        self.version_changes = INV.diff(INV.load_snapshot(), self.version_now)
        self.registry = self.m.registry()
        for c in self.journal:
            self.registry[f"chg:{c['id']}"] = {"kind": "chg", "title": c["message"], "href": f"HISTORY.html#{c['id']}"}
        self.hashes = {p["code"]: sha(p["title"] + "\n" + expand(self, p, for_hash=True)) for p in self.m.pages}
        self.changed = {c: h for c, h in self.hashes.items() if self.versions.get(c, EMPTY)["hash"] != h}

    def ver(self, code):
        return self.versions.get(code, EMPTY)

    def expanded(self, p):
        return expand(self, p)

    def source_state(self):
        return sha({"tool": tool_state(), "pages": self.hashes, "versions": self.versions,
                    "journal": self.journal[-1]["hash"] if self.journal else "",
                    "glossary": self.m.glossary, "invariants": self.m.invariants,
                    "version_log": self.version_log[-1] if self.version_log else ""})

    def data_errors(self):
        from .ba import data_errors
        return data_errors(self.m)

    def broken_refs(self):
        errs = []
        for p in self.m.pages:
            body = re.sub(r"```.*?```", "", self.expanded(p), flags=re.S)
            body = re.sub(r"`[^`\n]+`", "", body)
            for m in REF.finditer(body):
                key = f"{m.group(1)}:{m.group(2)}"
                if key not in self.registry:
                    errs.append(f"{p['code']}: tham chiếu [[{key}]] không có đích")
        return errs


def fhash(path):
    return sha(read_text(path))


def outputs(root):
    """(băm gộp, số tệp) của một thư mục sinh ra, không tính tệp dấu.

    Tệp dấu chỉ lưu MỘT băm gộp. Bản đầu lưu băm từng tệp theo tên tệp, và máy
    quét bí mật (gitleaks, luật generic-api-key) báo nhầm các dòng kiểu
    "pages/API.md": "<64 ký tự hex>" là khoá API.
    """
    files = {f.relative_to(root).as_posix(): fhash(f) for f in sorted(root.rglob("*"))
             if f.is_file() and f.name != "build-stamp.json"}
    return sha(files), len(files)


def write_stamp(ctx, root, note):
    digest, count = outputs(root)
    write_json(root / "build-stamp.json", {"source_state": ctx.source_state(), "outputs": digest, "count": count, "note": note})


def _agent_md(ctx, p):
    v = ctx.ver(p["code"])

    def ref(m):
        kind, code, label = m.group(1), m.group(2), m.group(3)
        return f"[{label or code}]({code}.md)" if kind in ("page", "adr") else (label or code)

    head = (f"---\ncode: {p['code']}\ntitle: \"{p['title']}\"\ndoc_type: {p['doc_type']}\nversion: {v['version']}\n"
            f"status: {v['status']}\nupdated: {v['updated']}\nsource: {p['source']}\nhash: sha256:{ctx.hashes[p['code']]}\n---\n\n")
    return head + f"# {p['title']}\n\n" + REF.sub(ref, ctx.expanded(p))


def write_base(ctx):
    if BASE.exists():
        shutil.rmtree(BASE)
    m = ctx.m
    for p in m.pages:
        write_text(BASE / "pages" / f"{p['code']}.md", _agent_md(ctx, p))
    for name, data in (("glossary", m.glossary), ("invariants", m.invariants), ("migrations", m.migrations),
                       ("apis", m.apis), ("knobs", m.knobs), ("versions", m.inventory)):
        write_json(BASE / "data" / f"{name}.json", data)
    manifest = {"project": "Kaori", "pages": [
        {"code": p["code"], "title": p["title"], "doc_type": p["doc_type"], "section": p["section"], "parent": p["parent"],
         "version": ctx.ver(p["code"])["version"], "status": ctx.ver(p["code"])["status"],
         "path": f"pages/{p['code']}.md", "source": p["source"], "hash": ctx.hashes[p["code"]]} for p in m.pages],
        "data": {n: f"data/{n}.json" for n in ("glossary", "invariants", "migrations", "apis", "knobs", "versions")}}
    write_json(BASE / "manifest.json", manifest)
    approved = [p for p in m.pages if ctx.ver(p["code"])["status"] == "approved"]
    write_text(BASE / "AGENT.md", f"""# AGENT.md — bộ tài liệu Kaori (bản cho agent)

Thư mục này SINH TỰ ĐỘNG từ `docs/source/` bằng `python tools/docs/kdocs.py sync`. Không sửa ở đây.

## Đọc theo thứ tự

1. `manifest.json` — danh sách {len(m.pages)} tài liệu kèm mã, loại, phiên bản, trạng thái, đường dẫn.
2. `pages/HOME.md` — bản đồ bộ tài liệu.
3. `data/invariants.json` — {len(m.invariants)} bất biến K không được phá.
4. Tài liệu theo việc đang làm; trích dẫn kèm mã và phiên bản, ví dụ `ADR-0013 v0.1.0`.

## Quy tắc

- Chỉ tài liệu `status: approved` là căn cứ viết mã (hiện có {len(approved)}/{len(m.pages)}). `in_review` và `draft` còn có thể đổi.
- Muốn đổi nội dung: sửa ở `docs/source/`, rồi chạy `sync -m "<lý do>" --by "<tên>"`. Kết thúc phiên khi `check` báo khớp.
- Việc duyệt (`approve`) là của con người.
- `data/migrations.json`, `data/apis.json`, `data/knobs.json`, `data/versions.json` sinh từ code: tin chúng hơn mọi con số chép tay.
- `data/versions.json`: phiên bản của mọi ngôn ngữ, thư viện, ảnh container, GitHub Actions; trường `file` là nơi sửa khi cần nâng bản.
- Thuật ngữ tiếng Anh và nghĩa tiếng Việt: `data/glossary.json`.
""")
    write_text(BASE / "llms.txt", "# Kaori — bộ tài liệu\n\n" + "\n".join(
        f"- [{p['code']} · {p['title']}](pages/{p['code']}.md): {DOC_TYPES.get(p['doc_type'], p['doc_type'])}, "
        f"v{ctx.ver(p['code'])['version']}, {STATUS_VI.get(ctx.ver(p['code'])['status'], '')}" for p in m.pages) + "\n")
    write_stamp(ctx, BASE, "Bản sinh từ nguồn; lệnh check so băm này với nguồn hiện tại.")


def build(verbose=True):
    from . import site
    ctx = Ctx()
    write_base(ctx)
    site.write(ctx)
    if verbose:
        print(f"Đã dựng {len(ctx.m.pages)} tài liệu → {BASE.relative_to(ROOT).as_posix()} (Markdown) và "
              f"{SITE.relative_to(ROOT).as_posix()} (HTML).")
    return ctx


def stale(ctx):
    """Bản sinh ra có còn khớp nguồn không. Trả danh sách lỗi."""
    errs = []
    for root, name in ((BASE, "bản Markdown"), (SITE, "bản HTML")):
        stamp = read_json(root / "build-stamp.json")
        if not stamp:
            errs.append(f"{name}: chưa dựng (thiếu build-stamp.json)")
            continue
        if stamp["source_state"] != ctx.source_state():
            errs.append(f"{name}: đã cũ so với nguồn")
            continue
        digest, count = outputs(root)
        if stamp.get("outputs") != digest:
            errs.append(f"{name}: tệp sinh ra bị sửa tay hoặc thiếu ({count} tệp, dấu ghi {stamp.get('count')}); chạy lại build rồi xem git diff")
    return errs
