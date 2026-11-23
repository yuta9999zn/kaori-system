# -*- coding: utf-8 -*-
"""Mô hình dữ liệu của bộ tài liệu Kaori.

Hai loại sổ:
- viết tay, có mã: `docs/source/data/*.json` (thuật ngữ, bất biến);
- SINH TỪ CODE mỗi lần dựng: migration, API, knob cấu hình, phiên bản (`inventory.py`). Vì đọc thẳng từ
  repo nên tài liệu không thể lệch code mà `kdocs check` không biết.
"""
import re
from .core import ROOT, SRC, read_json, read_text, front_matter, natural
from . import ba, inventory

MIG_DIR = ROOT / "infrastructure" / "postgres" / "migrations"
API_DIR = ROOT / "docs" / "api-specs"
SERVICES = ROOT / "services"
KNOB = re.compile(r"""os\.(?:getenv|environ\.get)\(\s*['"]([A-Z][A-Z0-9_]{2,})['"]\s*(?:,\s*(['"])(.*?)\2)?""")
WINDOWS_RESERVED = {"CON", "PRN", "AUX", "NUL"} | {f"{d}{i}" for d in ("COM", "LPT") for i in range(1, 10)}
# loại tài liệu sinh cho mỗi phân hệ: (tiêu đề, doc_type, lớp, tài liệu cha)
MODULE_DOCS = {
    "FDD": ("Thiết kế chức năng", "fdd", "2", "FDD"),
    "PRD": ("Yêu cầu sản phẩm", "prd", "5", "PRD"),
    "SRD": ("Đặc tả màn hình", "srd", "5", "PRD-{code}"),
    "ENT": ("Thực thể dữ liệu", "entity", "4", "DOMAIN"),
    "API": ("API", "registry", "4", "API"),
    "TC": ("Ca kiểm thử", "test", "6", "TC"),
}
API_SERVICES = {"orchestrator": ("ORCH", "AI Orchestrator"), "pipeline": ("PIPE", "Data Pipeline")}


class Model:
    def __init__(self):
        self.project = read_json(SRC / "project.json", {})
        self.modules = ba.load_modules(self.project.get("module_order", []))
        self.module_by = {m["code"]: m for m in self.modules}
        self.entities = ba.load_entities()
        self.routes = ba.load_routes()
        self.db = ba.load_databases()
        self.pages = self._pages()
        self.page_by = {p["code"]: p for p in self.pages}
        self.glossary = read_json(SRC / "data" / "glossary.json", [])
        self.invariants = read_json(SRC / "data" / "invariants.json", [])
        self.migrations = self._migrations()
        self.apis = self._apis()
        self.knobs = self._knobs()
        self.inventory = inventory.scan()

    # ------------------------------------------------------------ pages
    def _pages(self):
        pages = []
        for f in sorted((SRC / "pages").rglob("*.md")):
            fm, body = front_matter(read_text(f))
            if "code" not in fm:
                raise SystemExit(f"{f.relative_to(ROOT)}: thiếu `code` trong front-matter")
            pages.append({
                "code": fm["code"], "title": fm.get("title", fm["code"]), "doc_type": fm.get("doc_type", "guide"),
                "section": str(fm.get("section", "8")), "order": float(fm.get("order", 100)), "parent": fm.get("parent", ""),
                "source": f.relative_to(ROOT).as_posix(), "body": body.strip() + "\n",
                "origin": fm.get("origin", ""), "status": fm.get("status", ""),
            })
        pages += self._module_pages()
        seen = {}
        for p in pages:
            # Mã trang thành tên tệp. Windows dành riêng các tên này cho thiết bị:
            # tệp `PRN.md` tạo được nhưng git không mở được.
            if p["code"].upper() in WINDOWS_RESERVED:
                raise SystemExit(f"{p['source']}: mã tài liệu `{p['code']}` là tên thiết bị dành riêng của Windows; chọn mã khác")
            if p["code"] in seen:
                raise SystemExit(f"Trùng mã tài liệu {p['code']}: {seen[p['code']]} và {p['source']}")
            seen[p["code"]] = p["source"]
        pages.sort(key=lambda p: (p["section"], p["order"], natural(p["code"])))
        for i, p in enumerate(pages, 1):
            p["num"] = f"{i:03d}"
        return pages

    def _module_pages(self):
        """Sáu tài liệu sinh từ khuôn cho mỗi phân hệ: FDD, PRD, SRD, ENT, API, TC."""
        out = []
        for kind, (title, typ, section, parent) in MODULE_DOCS.items():
            tpl = SRC / "templates" / f"{kind.lower()}.md"
            if not tpl.exists():
                continue
            _, body = front_matter(read_text(tpl))
            for i, m in enumerate(self.modules):
                text = body
                for k in ("code", "name", "name_en", "description", "purpose"):
                    text = text.replace("{{doc." + k + "}}", str(m.get(k, "")))
                out.append({
                    "code": f"{kind}-{m['code']}", "title": f"{title}: {m.get('name', m['code'])}", "doc_type": typ, "section": section,
                    "order": 100 + i, "parent": parent.replace("{code}", m["code"]), "origin": "", "status": "",
                    "source": f"{tpl.relative_to(ROOT).as_posix()} + {m['_file']}", "body": text.strip() + "\n",
                })
        return out

    # ------------------------------------------------------------ sổ sinh từ code
    def _migrations(self):
        out = []
        if not MIG_DIR.exists():
            return out
        for f in sorted(MIG_DIR.glob("*.sql")):
            m = re.match(r"^(\d+)_+(.+)\.sql$", f.name)
            if not m:
                continue
            desc = ""
            for line in read_text(f).splitlines()[:40]:
                t = line.strip()
                if not t.startswith("--"):
                    if t:
                        break            # tới câu SQL đầu tiên mà chưa có chú thích
                    continue
                t = t.lstrip("-").strip()
                if not t or set(t) <= set("=-*#"):
                    continue
                t = re.sub(r"^(?:Migration\s+)?\S*\.sql\s*[—:–-]*\s*", "", t)   # bỏ tên tệp đứng đầu
                if t:
                    desc = t
                    break
            out.append({"code": f"MIG-{int(m.group(1)):03d}", "num": int(m.group(1)), "name": m.group(2),
                        "file": f.name, "description": desc[:200]})
        return out

    def _apis(self):
        out = []
        for key, (short, label) in API_SERVICES.items():
            spec = read_json(API_DIR / f"{key}.openapi.json")
            if not spec:
                continue
            for path, ops in sorted(spec.get("paths", {}).items()):
                for method, op in ops.items():
                    if method.lower() not in ("get", "post", "put", "patch", "delete"):
                        continue
                    out.append({"service": short, "service_label": label, "method": method.upper(), "path": path,
                                "summary": (op.get("summary") or "").strip(), "tag": (op.get("tags") or [""])[0]})
        return out

    def _knobs(self):
        found = {}
        for f in sorted(SERVICES.rglob("*.py")):
            rel = f.relative_to(ROOT).as_posix()
            if "/tests/" in rel or "/.venv/" in rel or "/node_modules/" in rel or "__pycache__" in rel:
                continue
            try:
                text = f.read_text(encoding="utf-8", errors="ignore")
            except OSError:
                continue
            for m in KNOB.finditer(text):
                name = m.group(1)
                if not name.startswith(("KAORI_", "ANALYSIS_", "NARRATIVE_", "PIPELINE_")):
                    continue
                k = found.setdefault(name, {"name": name, "default": None, "services": set(), "files": set()})
                if m.group(3) is not None and k["default"] is None:
                    k["default"] = m.group(3)
                k["services"].add(rel.split("/")[1])
                k["files"].add(rel)
        return [{"name": k["name"], "default": k["default"], "services": sorted(k["services"]),
                 "files": sorted(k["files"])} for k in sorted(found.values(), key=lambda k: k["name"])]

    # ------------------------------------------------------------ sổ tham chiếu [[kind:CODE]]
    def registry(self):
        reg = {}
        for p in self.pages:
            href = "index.html" if p["code"] == "HOME" else f"{p['code']}.html"
            reg[f"page:{p['code']}"] = {"kind": "page", "title": p["title"], "href": href}
            if p["doc_type"] == "adr":
                reg[f"adr:{p['code']}"] = {"kind": "adr", "title": p["title"], "href": href}
        for k in self.invariants:
            reg[f"k:{k['code']}"] = {"kind": "k", "title": k["title"], "href": f"INV.html#{k['code']}"}
        for m in self.migrations:
            reg[f"mig:{m['code']}"] = {"kind": "mig", "title": m["name"], "href": f"MIG.html#{m['code']}"}
        for m in self.modules:
            c = m["code"]
            for r in m.get("requirements", []):
                reg[f"req:{r['code']}"] = {"kind": "req", "title": r.get("title", ""), "href": f"FDD-{c}.html#{r['code']}"}
            for r in m.get("rules", []):
                reg[f"rule:{r['code']}"] = {"kind": "rule", "title": r.get("rule", "")[:90], "href": f"FDD-{c}.html#{r['code']}"}
            for u in m.get("use_cases", []):
                reg[f"uc:{u['code']}"] = {"kind": "uc", "title": u.get("name", ""), "href": f"PRD-{c}.html#{u['code']}"}
            for sc in m.get("screens", []):
                reg[f"scr:{sc['code']}"] = {"kind": "scr", "title": sc.get("name", ""), "href": f"SRD-{c}.html#{sc['code']}"}
        hrefs = {"gaps": ("gap", "GAPS"), "principles": ("prn", "PRINCIPLES"), "stakeholders": ("stk", "STAKEHOLDERS"), "raid": ("raid", "RAID"), "requirements": ("req", "BRD"),
                 "changes": ("cr", "CR"), "acceptance": ("ac", "BRD"), "messages": ("msg", "MSG"), "validation_rules": ("vr", "VR")}
        for name, (kind, pg) in hrefs.items():
            for item in self.db[name]:
                reg[f"{kind}:{item['code']}"] = {"kind": kind, "title": str(item.get("title") or item.get("name") or item.get("message") or "")[:90],
                                                 "href": f"{pg}.html#{item['code']}"}
        for g in self.glossary:
            reg[f"term:{g['term']}"] = {"kind": "term", "title": g.get("en") or g["term"],
                                         "href": f"GLOSSARY.html#{term_id(g['term'])}"}
        return reg


def term_id(term):
    return "t-" + re.sub(r"[^a-z0-9]+", "-", term.lower()).strip("-")
