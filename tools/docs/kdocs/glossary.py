# -*- coding: utf-8 -*-
"""Chú giải thuật ngữ: bọc thuật ngữ tiếng Anh trong HTML để rê chuột là thấy nghĩa.

Nguồn duy nhất là `docs/source/data/glossary.json`. Mỗi mục:
  {"term": "RLS", "en": "Row-Level Security", "vi": "…nghĩa tiếng Việt…",
   "category": "Dữ liệu", "aliases": ["row-level security"], "ci": false}
`ci: true` cho từ thường (tenant, pipeline) — khớp cả khi viết hoa chữ đầu.
"""
import re
from html import escape

SKIP = {"a", "code", "pre", "script", "style", "h1", "h2", "h3", "h4", "h5", "h6", "button", "select", "textarea"}
TAG = re.compile(r"<(/?)([a-zA-Z][\w-]*)([^>]*)>|<!--.*?-->", re.S)


class Glossary:
    def __init__(self, items):
        self.items = items
        self.lookup, forms = {}, []
        for g in items:
            for form in [g["term"]] + list(g.get("aliases", [])):
                variants = {form}
                if g.get("ci"):
                    variants |= {form.lower(), form[:1].upper() + form[1:]}
                for v in variants:
                    self.lookup.setdefault(v, g["term"])
                    forms.append(v)
        forms = sorted(set(forms), key=len, reverse=True)
        self.rx = re.compile(r"(?<![\w/.@#&-])(" + "|".join(re.escape(f) for f in forms) + r")(?![\w/@-])") if forms else None

    def data(self):
        return {g["term"]: {"en": g.get("en", ""), "vi": g.get("vi", "")} for g in self.items}

    def wrap(self, html):
        """Bọc thuật ngữ trong các nút văn bản, bỏ qua mã, liên kết và tiêu đề."""
        if not self.rx:
            return html
        out, pos, skip = [], 0, []
        for m in TAG.finditer(html):
            out.append(self._text(html[pos:m.start()]) if not skip else html[pos:m.start()])
            out.append(m.group(0))
            pos = m.end()
            name = (m.group(2) or "").lower()
            if not name or m.group(3).rstrip().endswith("/") or name in ("br", "img", "hr", "input", "meta", "link"):
                continue
            blocked = name in SKIP or 'class="term"' in m.group(3) or "mermaid" in m.group(3)
            if m.group(1):
                if skip and skip[-1] == name:
                    skip.pop()
            elif blocked or skip:
                skip.append(name)
        out.append(self._text(html[pos:]) if not skip else html[pos:])
        return "".join(out)

    def _text(self, text):
        if not text.strip():
            return text
        return self.rx.sub(lambda m: f'<span class="term" tabindex="0" data-term="{escape(self.lookup[m.group(1)])}">{m.group(1)}</span>', text)
