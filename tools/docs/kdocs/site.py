# -*- coding: utf-8 -*-
"""Ghi docs/site: bản HTML cho người đọc. Sinh hoàn toàn từ nguồn; không sửa tay.

Khung trang, CSS và JS lấy từ kdocs của dự án Social Learning (assets/kaori.css,
assets/kaori.js). Phần thêm cho Kaori: chú giải thuật ngữ khi rê chuột (EXTRA_*).
"""
import json
import re
import shutil
from html import escape
from pathlib import Path
from .core import SITE, SECTIONS, DOC_TYPES, STATUS_VI, STATUS_COLOR, read_text, write_text, write_json, natural
from .mdhtml import Renderer
from .glossary import Glossary
from .registry import term_id

ASSETS = Path(__file__).resolve().parent / "assets"
MERMAID = "https://cdn.jsdelivr.net/npm/mermaid@11.4.1/dist/mermaid.min.js"
FONTS = ("https://fonts.googleapis.com/css2?family=Manrope:wght@400;500;600;700&family=Instrument+Serif:ital@0;1"
         "&family=Lora:ital@1&family=IBM+Plex+Mono:wght@400;500&display=swap")

EXTRA_CSS = r"""
/* ---- Kaori: chú giải thuật ngữ ---- */
.term{border-bottom:1px dotted #8a9a7e;cursor:help;outline:none}
.term:hover,.term:focus{background:#e6edcf;border-bottom-color:var(--green)}
#termtip{position:absolute;z-index:80;max-width:340px;background:var(--dark);color:#eef0e4;border-radius:7px;padding:10px 13px;
font:13px/1.5 var(--sans);box-shadow:0 10px 30px #17201955;pointer-events:none;opacity:0;transform:translateY(4px);transition:opacity .12s,transform .12s}
#termtip.on{opacity:1;transform:none}
#termtip b{display:block;font:600 13px var(--mono);color:var(--lime);letter-spacing:.02em}
#termtip i{display:block;font:italic 12.5px 'Lora',Georgia,serif;color:#c3cbb8;margin:1px 0 5px}
#termtip a{color:var(--lime)}
.banner{margin:0 0 18px;padding:10px 14px;border-radius:6px;font-size:13px}
.banner.changed{background:#fbf1d0;border:1px solid #e3cf8a;color:#5d4b10}
.banner.archive{background:#ecebe2;border:1px solid var(--line);color:#4b5046}
@media print{.term{border:0}#termtip{display:none}}
"""

EXTRA_JS = r"""
(function(){
const G=window.KAORI_GLOSSARY||{};const tip=document.createElement('div');tip.id='termtip';document.body.appendChild(tip);
function show(el){const k=el.dataset.term,g=G[k];if(!g)return;
 tip.innerHTML='';const b=document.createElement('b');b.textContent=k;tip.appendChild(b);
 if(g.en&&g.en!==k){const i=document.createElement('i');i.textContent=g.en;tip.appendChild(i)}
 const s=document.createElement('span');s.textContent=g.vi||'';tip.appendChild(s);
 const r=el.getBoundingClientRect();tip.style.left='0px';tip.style.top='0px';tip.classList.add('on');
 const w=tip.offsetWidth,h=tip.offsetHeight;let x=r.left+window.scrollX,y=r.bottom+window.scrollY+7;
 if(x+w>window.scrollX+document.documentElement.clientWidth-12)x=window.scrollX+document.documentElement.clientWidth-w-12;
 if(r.bottom+h+16>window.innerHeight)y=r.top+window.scrollY-h-7;
 tip.style.left=Math.max(8,x)+'px';tip.style.top=y+'px'}
function hide(){tip.classList.remove('on')}
document.addEventListener('mouseover',e=>{const t=e.target.closest&&e.target.closest('.term');if(t)show(t)});
document.addEventListener('mouseout',e=>{if(e.target.closest&&e.target.closest('.term'))hide()});
document.addEventListener('focusin',e=>{const t=e.target.closest&&e.target.closest('.term');if(t)show(t)});
document.addEventListener('focusout',hide);
})();
"""


def href(p):
    return "index.html" if p["code"] == "HOME" else f"{p['code']}.html"


def nav_html(ctx, cur):
    out, kids = [], {}
    for p in ctx.m.pages:
        kids.setdefault(p["parent"] if p["parent"] in ctx.m.page_by else "", []).append(p)

    def item(p):
        cls = ' class="cur"' if p["code"] == cur else ""
        a = f'<a href="{href(p)}"{cls} title="{escape(p["code"])}">{escape(p["title"])}</a>'
        ch = sorted(kids.get(p["code"], []), key=lambda q: (q["order"], natural(q["code"])))
        if not ch:
            return f'<div class="leaf">{a}</div>'
        return f'<details><summary>{a}</summary><div class="kids">' + "".join(item(c) for c in ch) + "</div></details>"

    for sid, sname in SECTIONS:
        top = [p for p in kids.get("", []) if p["section"] == sid]
        if top:
            out.append(f"<h4>{escape(sname)}</h4>" + "".join(item(p) for p in top))
    return "".join(out)


def page_html(ctx, p, body, toc, prev, nxt):
    v = ctx.ver(p["code"])
    sec = dict(SECTIONS).get(p["section"], "")
    crumbs = [sec] + ([ctx.m.page_by[p["parent"]]["title"]] if p["parent"] in ctx.m.page_by else [])
    chips = [f'<span class="chip"><b>{escape(p["code"])}</b></span>',
             f'<span class="chip">{escape(DOC_TYPES.get(p["doc_type"], p["doc_type"]))}</span>',
             f'<span class="chip">Phiên bản <b>{v["version"]}</b></span>',
             f'<span class="loz loz-{STATUS_COLOR.get(v["status"], "grey")}">{STATUS_VI.get(v["status"], v["status"])}</span>',
             f'<span class="chip">Cập nhật {v["updated"]}</span>']
    last = next((h["change"] for h in reversed(v.get("history", [])) if h.get("change")), "")
    if last:
        chips.append(f'<a class="chip act" href="HISTORY.html#{last}" title="Thay đổi gần nhất của tài liệu này">Thay đổi gần nhất <b>{last}</b></a>')
    chips.append(f'<a class="chip act" href="../document-base/pages/{p["code"]}.md" title="Bản Markdown cho agent">Bản cho agent (.md)</a>')
    chips.append('<a class="chip act" href="javascript:window.print()">In</a>')
    banner = ""
    if ctx.changed.get(p["code"]):
        banner = (f'<div class="banner changed">Nội dung tài liệu này đã thay đổi so với phiên bản {v["version"]} đang ghi. '
                  'Chạy <code>kdocs sync</code> để tăng phiên bản.</div>')
    if p["origin"]:
        banner += f'<div class="banner archive">Chuyển từ <code>{escape(p["origin"])}</code>.</div>'
    toc_html = "".join(f'<a class="l{lvl}" href="#{hid}">{escape(text[:58])}</a>' for lvl, hid, text in toc)
    title = p["title"] if p["title"].startswith(p["code"]) else f"{p['code']} · {p['title']}"
    pager = (f'<span>{"← <a href=%s>%s</a>" % (chr(34) + href(prev) + chr(34), escape(prev["title"])) if prev else ""}</span>'
             f'<span>{"<a href=%s>%s</a> →" % (chr(34) + href(nxt) + chr(34), escape(nxt["title"])) if nxt else ""}</span>')
    return f"""<!doctype html>
<html lang="vi"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{escape(title)} — Kaori</title>
<link rel="preconnect" href="https://fonts.googleapis.com"><link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="{FONTS}" rel="stylesheet"><link rel="stylesheet" href="assets/kaori.css">
</head><body data-release="hiện tại" data-archived="0">
<header class="top"><button class="menu" aria-label="Mở cây tài liệu">☰</button>
<a class="brand" href="index.html">KA<span>O</span>RI<small>Bộ tài liệu</small></a>
<div class="search"><input id="q" type="search" placeholder="Tìm theo mã hoặc tên: K-13, ADR-0013, MIG-151, RLS…  (phím /)" autocomplete="off"><div id="results"></div></div>
<div class="rel"><span>Bộ tài liệu</span><select id="ver" aria-label="Chọn bản phát hành"></select></div></header>
<div class="layout"><nav class="side" aria-label="Cây tài liệu">{nav_html(ctx, p['code'])}</nav>
<main><div class="crumbs">{escape(' / '.join(c for c in crumbs if c))}</div><h1>{escape(p['title'])}</h1><div class="docmeta">{''.join(chips)}</div>{banner}
<article>{body}</article>
<div class="pager">{pager}</div>
<div class="src">Nguồn: {escape(p['source'])} · băm nội dung sha256:{ctx.hashes[p['code']][:16]}… · trang này sinh tự động cùng lúc với bản Markdown cho agent; sửa ở nguồn rồi chạy sync · <a href="HISTORY.html">nhật ký thay đổi</a></div></main>
<aside class="toc">{'<h4>Trong tài liệu này</h4>' + toc_html if toc_html else ''}</aside></div>
<script src="assets/glossary.js"></script><script src="assets/search-index.js"></script><script src="assets/versions.js"></script><script src="{MERMAID}"></script><script src="assets/kaori.js"></script>
</body></html>
"""


def write(ctx):
    from .build import write_stamp
    m = ctx.m
    if SITE.exists():
        shutil.rmtree(SITE)
    reg = dict(ctx.registry)
    gl = Glossary(m.glossary)
    for i, p in enumerate(m.pages):
        r = Renderer(reg, p["code"])
        body = r.render(ctx.expanded(p))
        if p["code"] == "GLOSSARY":       # hàng của bảng thuật ngữ mang id để tìm kiếm trỏ tới
            body = re.sub(r"<tr><td><strong>([^<]+)</strong>",
                          lambda t: f'<tr id="{term_id(t.group(1))}"><td><strong>{t.group(1)}</strong>', body)
        else:
            body = gl.wrap(body)
        if p["code"] == "HISTORY":
            body = re.sub(r"<tr><td>(CHG-\d+)</td>", r'<tr id="\1"><td>\1</td>', body)
        prev = m.pages[i - 1] if i else None
        nxt = m.pages[i + 1] if i + 1 < len(m.pages) else None
        write_text(SITE / href(p), page_html(ctx, p, body, r.toc, prev, nxt))
    index = [{"c": p["code"], "t": p["title"][:110], "k": DOC_TYPES.get(p["doc_type"], "Tài liệu"), "h": href(p)} for p in m.pages]
    index += [{"c": k["code"], "t": k["title"][:110], "k": "Bất biến", "h": f"INV.html#{k['code']}"} for k in m.invariants]
    index += [{"c": g["code"], "t": g["title"][:110], "k": "Khoảng trống", "h": f"GAPS.html#{g['code']}"} for g in m.db["gaps"]]
    for mod in m.modules:
        c = mod["code"]
        index += [{"c": r["code"], "t": r.get("title", "")[:110], "k": "Yêu cầu", "h": f"FDD-{c}.html#{r['code']}"} for r in mod.get("requirements", [])]
        index += [{"c": u["code"], "t": u.get("name", "")[:110], "k": "Use case", "h": f"PRD-{c}.html#{u['code']}"} for u in mod.get("use_cases", [])]
        index += [{"c": s["code"], "t": s.get("name", "")[:110], "k": "Màn hình", "h": f"SRD-{c}.html#{s['code']}"} for s in mod.get("screens", [])]
    index += [{"c": g["term"], "t": (g.get("en") or g.get("vi", ""))[:110], "k": "Thuật ngữ", "h": f"GLOSSARY.html#{term_id(g['term'])}"} for g in m.glossary]
    index += [{"c": x["code"], "t": x["name"][:110], "k": "Migration", "h": f"MIG.html#{x['code']}"} for x in m.migrations]
    index += [{"c": k["name"], "t": ", ".join(k["services"]), "k": "Knob", "h": "KNOB.html"} for k in m.knobs]
    index += [{"c": f"{x['method']} {x['path']}", "t": x["summary"][:110], "k": "API", "h": f"API-{x['service']}.html"} for x in m.apis]
    js = lambda name, obj: f"window.{name}=" + json.dumps(obj, ensure_ascii=False, separators=(",", ":")) + ";\n"
    write_text(SITE / "assets" / "search-index.js", js("KAORI_INDEX", index))
    write_text(SITE / "assets" / "versions.js", js("KAORI_VERSIONS", [{"version": "hiện tại", "title": "bản đang soạn", "archived": False}]))
    write_text(SITE / "assets" / "glossary.js", js("KAORI_GLOSSARY", gl.data()))
    write_text(SITE / "assets" / "kaori.css", read_text(ASSETS / "kaori.css").strip() + "\n" + EXTRA_CSS)
    write_text(SITE / "assets" / "kaori.js", read_text(ASSETS / "kaori.js").strip() + "\n" + EXTRA_JS)
    write_stamp(ctx, SITE, "Bản HTML dựng từ nguồn; lệnh check so băm này với nguồn hiện tại.")
