# -*- coding: utf-8 -*-
"""Chuyển Markdown (tập con dùng trong bộ tài liệu) sang HTML cho bản đọc của con người."""
import re
from html import escape

CAND = re.compile(r"(<a\b.*?</a>|<code>.*?</code>|<[^>]+>)|(?<![\w/#.-])((?:SYS-ERR|USR-ERR|CFM|SUC|INF|WRN)\d+|[A-Z]{1,5}(?:-[A-Z_]+)*-\d{1,4}(?:-[A-Z]+\d*)?)(?![\w-])", re.S)
REF = re.compile(r"\[\[(\w+):([^\]|]+)(?:\|([^\]]*))?\]\]")
COLORS = {"grey", "blue", "green", "yellow", "red", "purple"}
# Loại đối tượng được tự liên kết khi mã của nó xuất hiện trong văn bản (Kaori).
AUTO_KINDS = ("k", "adr", "mig", "gap", "req", "rule", "uc", "scr", "msg", "vr", "prn", "raid", "stk", "ac", "cr", "chg", "page")


def slug(text):
    s = re.sub(r"<[^>]+>", "", text).lower()
    s = re.sub(r"[^\w\s-]", "", s, flags=re.U)
    return re.sub(r"\s+", "-", s.strip())[:60] or "muc"


class Renderer:
    def __init__(self, registry, page_code="", entity_names=()):
        self.reg, self.page, self.ents = registry, page_code, set(entity_names)
        self.ids, self.toc, self.reserved, self.depth = set(), [], set(), 0

    # ------------------------------------------------------------ inline
    def link(self, key, label=None, cls="ref"):
        r = self.reg.get(key)
        code = key.split(":", 1)[-1]
        text = escape(label or code)
        if not r:
            return f'<span class="ref broken" title="Tham chiếu chưa có đích">{text}</span>'
        href = r["href"] if not r["href"].startswith(self.page + ".html#") else r["href"][len(self.page) + 5:]
        return f'<a class="{cls} k-{r["kind"]}" href="{escape(href)}" title="{escape(r["title"])}">{text}</a>'

    def inline(self, text):
        hold = []

        def keep(html):
            hold.append(html)
            return f"\x00{len(hold) - 1}\x00"

        text = re.sub(r"`([^`]+)`", lambda m: keep("<code>" + escape(m.group(1)) + "</code>"), text)
        text = REF.sub(lambda m: keep(self.link(("ent:" + m.group(2).split(".")[0]) if m.group(1) == "ent" else f"{m.group(1)}:{m.group(2)}", m.group(3) or m.group(2))), text)
        text = re.sub(r"\{\{status:([^|}]+)\|(\w+)\}\}", lambda m: keep(f'<span class="loz loz-{m.group(2) if m.group(2) in COLORS else "grey"}">{escape(m.group(1))}</span>'), text)
        text = re.sub(r"<br\s*/?>", lambda m: keep("<br>"), text)
        text = text.replace("&nbsp;", keep("&nbsp;"))
        text = escape(text, quote=False)
        text = re.sub(r"!\[([^\]]*)\]\(([^)]+)\)", lambda m: keep(f'<img alt="{escape(m.group(1))}" src="{escape(m.group(2))}">'), text)
        text = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", lambda m: keep(f'<a href="{escape(m.group(2))}">{m.group(1)}</a>'), text)
        text = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", text)
        text = re.sub(r"(?<![\w*])\*(?!\s)([^*]+?)(?<!\s)\*(?![\w*])", r"<em>\1</em>", text)
        text = re.sub(r"(?<![\w_])_(?!\s)([^_]+?)(?<!\s)_(?![\w_])", r"<em>\1</em>", text)

        def auto(m):
            if m.group(1):
                return m.group(1)
            code = m.group(2)
            for kind in AUTO_KINDS:
                if f"{kind}:{code}" in self.reg:
                    return self.link(f"{kind}:{code}", code, "ref auto")
            return code

        text = CAND.sub(auto, text)
        return re.sub(r"\x00(\d+)\x00", lambda m: hold[int(m.group(1))], text)

    # ------------------------------------------------------------ JSON có chú thích nguồn
    def autolink(self, text):
        def auto(m):
            if m.group(1):
                return m.group(1)
            code = m.group(2)
            for kind in AUTO_KINDS:
                if f"{kind}:{code}" in self.reg:
                    return self.link(f"{kind}:{code}", code, "ref auto")
            return code
        return CAND.sub(auto, text)

    def hl_comment(self, text):
        t = escape(text, quote=False)

        def src(m):
            sym, tab, col = m.group(1), m.group(2), m.group(3)
            r = self.reg.get("tbl:" + tab)
            label = f"{sym} {tab}" + (f".{col}" if col else "")
            inner = f'<a href="{escape(r["href"])}" title="{escape(r["title"])}">{label}</a>' if r else label
            return f'<span class="src {"main" if sym == "◆" else "rel"}">{inner}</span>'

        t = re.sub(r"([◆◇]) ([a-z_]+)(?:\.([a-z_]+))?", src, t)
        t = re.sub(r"○ ([^·<]+)", lambda m: f'<span class="src calc">○ {m.group(1).strip()}</span> ', t)
        t = t.replace("bắt buộc", '<span class="req">bắt buộc</span>')
        t = re.sub(r"^// (GET|POST|PUT|PATCH|DELETE) (\S+)", lambda m: f'// <span class="mth mth-{m.group(1)}">{m.group(1)}</span> <span class="pth">{m.group(2)}</span>', t)
        t = re.sub(r"^// (\d{3}) ·", lambda m: f'// <span class="st st{m.group(1)[0]}">{m.group(1)}</span> ·', t)
        return '<span class="jc">' + self.autolink(t) + "</span>"

    def hl_json(self, code):
        out = []
        for line in code.split("\n"):
            i, n, buf = 0, len(line), []
            while i < n:
                ch = line[i]
                if ch == '"':
                    j = i + 1
                    while j < n and line[j] != '"':
                        j += 2 if line[j] == "\\" else 1
                    tok = line[i:j + 1]
                    cls = "jk" if line[j + 1:].lstrip().startswith(":") else "js"
                    buf.append(f'<span class="{cls}">{escape(tok, quote=False)}</span>')
                    i = j + 1
                elif line.startswith("//", i):
                    buf.append(self.hl_comment(line[i:]))
                    break
                else:
                    m = re.match(r"-?\d+(?:\.\d+)?|true|false|null", line[i:])
                    if m and (i == 0 or not (line[i - 1].isalnum() or line[i - 1] == "_")):
                        buf.append(f'<span class="{"jb" if m.group(0)[0] in "tfn" else "jn"}">{m.group(0)}</span>')
                        i += len(m.group(0))
                    else:
                        buf.append(escape(ch, quote=False))
                        i += 1
            out.append("".join(buf))
        return "\n".join(out)

    # ------------------------------------------------------------ block
    def uid(self, base):
        i, s = 2, base
        while s in self.ids:
            s = f"{base}-{i}"
            i += 1
        self.ids.add(s)
        return s

    def heading(self, level, text):
        plain = re.sub(r"[`*_]", "", REF.sub(lambda m: m.group(2), text)).strip()
        first = plain.split(" ")[0].rstrip(":·")
        if plain in self.ents:
            hid = self.uid("ent-" + plain)
        elif re.match(r"^[A-Z][A-Z_]*(-[A-Z_]+)*-?\d+$", first) or re.match(r"^(SYS-ERR|USR-ERR|CFM|SUC|INF|WRN)\d+$", first):
            hid = self.uid(first)
        else:
            hid = self.uid(slug(plain))
        if level in (2, 3) or (level == 4 and hid == first):
            self.toc.append((level, hid, plain))
        return f'<h{level} id="{hid}">{self.inline(text)}<a class="anchor" href="#{hid}" aria-label="Liên kết tới mục này">#</a></h{level}>'

    def table(self, lines):
        split = lambda ln: [c.strip().replace("\\|", "|") for c in re.split(r"(?<!\\)\|", ln.strip().strip("|"))]
        head, body = split(lines[0]), [split(l) for l in lines[2:]]
        cc = lambda c: ' class="c-main"' if c.startswith("◆") else ' class="c-rel"' if c.startswith("◇") else ""
        tcls = ' class="matrix"' if len(head) > 8 and head[0] == "API" else ' class="sit"' if head[:2] == ["Mã ca", "Tiêu đề"] else ""
        out = [f'<div class="table-wrap"><table{tcls}><thead><tr>' + "".join(f"<th>{self.inline(h)}</th>" for h in head) + "</tr></thead><tbody>"]
        for row in body:
            row += [""] * (len(head) - len(row))
            key = re.sub(r"[`\[\]]", "", row[0]).split("|")[0].split(":")[-1].strip() if row else ""
            rid = ""
            if key and re.match(r"^[A-Z][\w-]*\d[\w-]*$", key) and key not in self.ids and key not in self.reserved and " " not in key:
                self.ids.add(key)
                rid = f' id="{key}"'
            if not row[0] and len(row) > 1 and not any(row[2:]):  # dòng nhóm của bảng ca SIT: **UI**, _UF-… · tên luồng_
                rid += ' class="sec"' if row[1].startswith("**") else ' class="grp"' if row[1].startswith("_") else ""
            out.append(f"<tr{rid}>" + "".join(f"<td{cc(c)}>{self.inline(c)}</td>" for c in row[: len(head)]) + "</tr>")
        out.append("</tbody></table></div>")
        return "".join(out)

    def lists(self, lines):
        out, stack = [], []

        def close(to):
            while len(stack) > to:
                out.append(f"</li></{stack.pop()}>")

        for ln in lines:
            m = re.match(r"^(\s*)([-*]|\d+\.)\s+(.*)$", ln)
            if not m:
                out.append(" " + self.inline(ln.strip()))
                continue
            depth = min(len(m.group(1)) // 2, 3) + 1
            tag = "ol" if m.group(2)[0].isdigit() else "ul"
            if depth > len(stack):
                while depth > len(stack):
                    out.append(f"<{tag}><li>")
                    stack.append(tag)
            else:
                close(depth)
                out.append("</li><li>")
            item = m.group(3)
            chk = re.match(r"^\[( |x)\]\s+(.*)$", item)
            if chk:
                item = ("☑ " if chk.group(1) == "x" else "☐ ") + chk.group(2)
            out.append(self.inline(item))
        close(0)
        return "".join(out)

    def render(self, md):
        if not self.depth:  # mã đứng đầu tiêu đề giữ điểm neo; dòng bảng cùng mã không lấy mất
            self.reserved = set(re.findall(r"(?m)^#{1,6}[ \t]+`?([A-Z][A-Z_]*(?:-[A-Z_]+)*-?\d+)`?(?=[ \t]|$)", md))
        self.depth += 1
        try:
            return self._render(md)
        finally:
            self.depth -= 1

    def _render(self, md):
        lines = md.replace("\r", "").split("\n")
        out, i, n = [], 0, len(lines)
        while i < n:
            ln = lines[i]
            s = ln.strip()
            if not s:
                i += 1
            elif s == "<!--raw-->":
                j = i + 1
                while j < n and lines[j].strip() != "<!--/raw-->":
                    j += 1
                out.append("\n".join(lines[i + 1:j]))
                i = j + 1
            elif s.startswith("<!--"):
                while i < n and "-->" not in lines[i]:
                    i += 1
                i += 1
            elif s.startswith("```"):
                lang = s[3:].strip()
                j = i + 1
                while j < n and not lines[j].strip().startswith("```"):
                    j += 1
                code = "\n".join(lines[i + 1:j])
                if lang == "mermaid":
                    out.append(f'<div class="diagram"><pre class="mermaid">{escape(code)}</pre></div>')
                elif lang in ("jsonc", "json"):
                    out.append('<pre class="code json"><code>' + self.hl_json(code) + "</code></pre>")
                else:
                    out.append(f'<pre class="code"><code>{escape(code)}</code></pre>')
                i = j + 1
            elif s.startswith(":::"):
                m = re.match(r"^:::(\w+)\s*(.*)$", s)
                j, depth = i + 1, 1
                while j < n:
                    t = lines[j].strip()
                    if t == ":::":
                        depth -= 1
                        if depth == 0:
                            break
                    elif t.startswith(":::"):
                        depth += 1
                    j += 1
                inner = self.render("\n".join(lines[i + 1:j]))
                kind, title = (m.group(1), m.group(2)) if m else ("info", "")
                if kind == "expand":
                    out.append(f"<details><summary>{self.inline(title or 'Xem thêm')}</summary>{inner}</details>")
                else:
                    out.append(f'<div class="panel panel-{kind}">' + (f'<div class="panel-title">{self.inline(title)}</div>' if title else "") + inner + "</div>")
                i = j + 1
            elif re.match(r"^#{1,6}\s", s):
                lvl = len(s) - len(s.lstrip("#"))
                out.append(self.heading(lvl, s[lvl:].strip()))
                i += 1
            elif s.startswith("|") and i + 1 < n and re.match(r"^\|[\s:|-]+\|?$", lines[i + 1].strip()):
                j = i
                while j < n and lines[j].strip().startswith("|"):
                    j += 1
                out.append(self.table(lines[i:j]))
                i = j
            elif re.match(r"^(\s*)([-*]|\d+\.)\s+", ln):
                j = i
                while j < n and lines[j].strip() and (re.match(r"^(\s*)([-*]|\d+\.)\s+", lines[j]) or lines[j].startswith("  ")):
                    j += 1
                out.append(self.lists(lines[i:j]))
                i = j
            elif s.startswith(">"):
                j = i
                while j < n and lines[j].strip().startswith(">"):
                    j += 1
                out.append("<blockquote>" + self.render("\n".join(l.strip()[1:].lstrip() for l in lines[i:j])) + "</blockquote>")
                i = j
            elif re.match(r"^(-{3,}|\*{3,})$", s):
                out.append("<hr>")
                i += 1
            else:
                j = i
                while j < n and lines[j].strip() and not re.match(r"^(#{1,6}\s|\||```|:::|>|<!--|(\s*)([-*]|\d+\.)\s+)", lines[j]):
                    j += 1
                j = max(j, i + 1)
                out.append("<p>" + self.inline(" ".join(l.strip() for l in lines[i:j])) + "</p>")
                i = j
        return "\n".join(out)
