# -*- coding: utf-8 -*-
"""Mô hình dữ liệu của bộ tài liệu Kaori.

Hai loại sổ:
- viết tay, có mã: `docs/source/data/*.json` (thuật ngữ, bất biến);
- SINH TỪ CODE mỗi lần dựng: migration, API, knob cấu hình. Vì đọc thẳng từ
  repo nên tài liệu không thể lệch code mà `kdocs check` không biết.
"""
import re
from .core import ROOT, SRC, read_json, read_text, front_matter, natural

MIG_DIR = ROOT / "infrastructure" / "postgres" / "migrations"
API_DIR = ROOT / "docs" / "api-specs"
SERVICES = ROOT / "services"
KNOB = re.compile(r"""os\.(?:getenv|environ\.get)\(\s*['"]([A-Z][A-Z0-9_]{2,})['"]\s*(?:,\s*(['"])(.*?)\2)?""")
API_SERVICES = {"orchestrator": ("ORCH", "AI Orchestrator"), "pipeline": ("PIPE", "Data Pipeline")}


class Model:
    def __init__(self):
        self.pages = self._pages()
        self.page_by = {p["code"]: p for p in self.pages}
        self.glossary = read_json(SRC / "data" / "glossary.json", [])
        self.invariants = read_json(SRC / "data" / "invariants.json", [])
        self.migrations = self._migrations()
        self.apis = self._apis()
        self.knobs = self._knobs()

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
                "origin": fm.get("origin", ""),
            })
        seen = {}
        for p in pages:
            if p["code"] in seen:
                raise SystemExit(f"Trùng mã tài liệu {p['code']}: {seen[p['code']]} và {p['source']}")
            seen[p["code"]] = p["source"]
        pages.sort(key=lambda p: (p["section"], p["order"], natural(p["code"])))
        for i, p in enumerate(pages, 1):
            p["num"] = f"{i:03d}"
        return pages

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
        for g in self.glossary:
            reg[f"term:{g['term']}"] = {"kind": "term", "title": g.get("en") or g["term"],
                                         "href": f"GLOSSARY.html#{term_id(g['term'])}"}
        return reg


def term_id(term):
    return "t-" + re.sub(r"[^a-z0-9]+", "-", term.lower()).strip("-")
