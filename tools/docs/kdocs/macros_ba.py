# -*- coding: utf-8 -*-
"""Macro cho tài liệu nghiệp vụ: phân hệ, yêu cầu, quy tắc, use case, màn hình, thực thể, truy vết."""
import re
from collections import Counter
from .core import table, cell
from .ba import SCREEN_STATE, REQ_STATUS


def _mod(ctx, a):
    code = a.get("module", "")
    m = ctx.m.module_by.get(code)
    if not m:
        raise SystemExit(f"macro: không có phân hệ `{code}`")
    return m


def _mods(ctx, a):
    return [_mod(ctx, a)] if a.get("module") else ctx.m.modules


def _bullets(items, empty="_Chưa có._"):
    return "\n".join(f"- {cell(i)}" for i in items) if items else empty


def _api_cell(apis):
    return "<br>".join(f"`{cell(x)}`" for x in apis) if apis else "—"


def modules(ctx, page, a):
    rows = []
    for m in ctx.m.modules:
        c = m["code"]
        rows.append([f"**{c}**", m.get("name", ""), m.get("description", ""), len(m.get("requirements", [])),
                     len(m.get("use_cases", [])), len(m.get("screens", [])),
                     f"[[page:FDD-{c}]] · [[page:PRD-{c}]] · [[page:SRD-{c}]] · [[page:ENT-{c}]] · [[page:API-{c}]] · [[page:TC-{c}]]"])
    return table(["Mã", "Phân hệ", "Phân hệ làm gì", "Yêu cầu", "Use case", "Màn hình", "Tài liệu"], rows)


def module_process(ctx, page, a):
    steps = _mod(ctx, a).get("process", [])
    if not steps:
        return "_Chưa mô tả quy trình._"
    rows = [[i, s.get("actor", ""), s.get("step", ""), f"`{s['ref']}`" if s.get("ref", "").startswith("/") else s.get("ref", "")]
            for i, s in enumerate(steps, 1)]
    label = lambda s: re.sub(r'["\[\]{}()<>|#;`]', " ", f"{s.get('actor', '')}: {s.get('step', '')}")[:70]
    lines = ["```mermaid", "flowchart TB"]
    lines += [f'    s{i}["{i}. {label(s)}"]' for i, s in enumerate(steps, 1)]
    lines += [f"    s{i} --> s{i + 1}" for i in range(1, len(steps))]
    lines.append("```")
    return table(["#", "Tác nhân", "Bước", "Tham chiếu"], rows) + "\n\n" + "\n".join(lines)


def actors(ctx, page, a):
    return table(["Vai trò", "Làm được gì trong phân hệ"], [[f"`{x.get('role', '')}`", x.get("can", "")] for x in _mod(ctx, a).get("actors", [])])


def scope(ctx, page, a):
    m = _mod(ctx, a)
    return "**Trong phạm vi**\n\n" + _bullets(m.get("scope_in", [])) + "\n\n**Ngoài phạm vi**\n\n" + _bullets(m.get("scope_out", []))


def _src(s):
    s = s or ""
    if s.startswith("GIT:"):
        commit, _, path = s[4:].partition(":")
        return f"`{path}` (đã gỡ, xem commit `{commit}`)"
    return f"`{s[4:].strip()}`" if s.startswith("API:") else f"`{s}`"


def features(ctx, page, a):
    rows = [[r["code"], f"**{r.get('title', '')}**", r.get("description", ""), r.get("priority", ""), r.get("status", ""), _src(r.get("source"))]
            for r in _mod(ctx, a).get("requirements", [])]
    return table(["Mã", "Tính năng", "Yêu cầu", "Ưu tiên", "Hiện trạng", "Nguồn"], rows)


def rules(ctx, page, a):
    rows = []
    for m in _mods(ctx, a):
        for r in m.get("rules", []):
            rows.append([r["code"], r.get("rule", ""), _src(r.get("source"))] + ([] if a.get("module") else [m["code"]]))
    return table(["Mã", "Quy tắc", "Nguồn"] + ([] if a.get("module") else ["Phân hệ"]), rows)


def use_cases(ctx, page, a):
    rows = []
    for m in _mods(ctx, a):
        for u in m.get("use_cases", []):
            rows.append([u["code"], u.get("name", ""), u.get("actor", ""), u.get("goal", ""), ", ".join(u.get("requirements", []))])
    return table(["Mã", "Use case", "Tác nhân", "Mục tiêu", "Yêu cầu"], rows)


def user_stories(ctx, page, a):
    rows = [[f"US-{u['code'][3:]}", f"Là **{u.get('actor', '')}**, tôi muốn {u.get('goal', '').rstrip('.')}.", u["code"]]
            for u in _mod(ctx, a).get("use_cases", [])]
    return table(["Mã", "User story", "Use case"], rows)


def uc_flows(ctx, page, a):
    out = []
    for u in _mod(ctx, a).get("use_cases", []):
        out.append(f"### {u['code']} · {u.get('name', '')}\n")
        out.append(table(["Mục", "Nội dung"], [
            ["Tác nhân", u.get("actor", "")], ["Mục tiêu", u.get("goal", "")], ["Kích hoạt", u.get("trigger", "")],
            ["Điều kiện trước", u.get("preconditions", "")], ["Kết quả sau", u.get("postconditions", "")],
            ["Yêu cầu", ", ".join(u.get("requirements", []))],
            ["Màn hình", ", ".join(f"`{s}`" for s in u.get("screens", []))]]) + "\n")
        out.append("**Luồng chính**\n\n" + "\n".join(f"{i}. {cell(s)}" for i, s in enumerate(u.get("main", []), 1)) + "\n")
        if u.get("alt"):
            out.append("**Luồng phụ**\n\n" + _bullets(u["alt"]) + "\n")
        if u.get("exceptions"):
            out.append("**Luồng ngoại lệ**\n\n" + _bullets(u["exceptions"]) + "\n")
    return "\n".join(out) or "_Chưa có use case._"


def screens(ctx, page, a):
    rows = []
    for m in _mods(ctx, a):
        for s in m.get("screens", []):
            rows.append([s["code"], f"`{s.get('route', '')}`", s.get("name", ""), s.get("actor", ""),
                         SCREEN_STATE.get(s.get("state"), s.get("state", "")), len(s.get("apis", []))])
    return table(["Mã", "Địa chỉ", "Màn hình", "Tác nhân", "Hiện trạng", "Số API"], rows)


def screen_specs(ctx, page, a):
    m, out = _mod(ctx, a), []
    for s in m.get("screens", []):
        ucs = [u["code"] for u in m.get("use_cases", []) if s.get("route") in u.get("screens", [])]
        out.append(f"### {s['code']} · {s.get('name', '')}\n")
        out.append(table(["Mục", "Nội dung"], [
            ["Địa chỉ", f"`{s.get('route', '')}`"], ["Tác nhân", s.get("actor", "")], ["Mục tiêu", s.get("goal", "")],
            ["Hiện trạng", SCREEN_STATE.get(s.get("state"), s.get("state", ""))], ["API dùng", _api_cell(s.get("apis", []))],
            ["Use case", ", ".join(ucs) or "_chưa gắn use case_"], ["Ghi chú", s.get("notes", "") or "—"]]) + "\n")
    return "\n".join(out) or "_Chưa có màn hình._"


def nav_map(ctx, page, a):
    scr = _mod(ctx, a).get("screens", [])
    if not scr:
        return "_Chưa có màn hình._"
    lines, ids = ["```mermaid", "flowchart LR"], {}
    for i, s in enumerate(sorted(scr, key=lambda s: s.get("route", ""))):
        ids[s["route"]] = f"n{i}"
        lines.append(f'    n{i}["{re.sub(chr(34), "", s.get("name", ""))[:40]}"]')
    for r, nid in ids.items():
        parent = r.rsplit("/", 1)[0]
        while parent and parent not in ids:
            parent = parent.rsplit("/", 1)[0]
        if parent in ids:
            lines.append(f"    {ids[parent]} --> {nid}")
    return "\n".join(lines + ["```"])


def entities(ctx, page, a):
    rows = []
    for t in _mod(ctx, a).get("tables", []):
        e = ctx.m.entities.get(t)
        if e:
            refs = sorted({f["ref"] for f in e["fks"] if f["ref"] != t})
            rows.append([f"`{t}`", len(e["columns"]), "Có" if e["rls"] else "Không", ", ".join(e["pk"]), ", ".join(f"`{r}`" for r in refs) or "—"])
    return table(["Bảng", "Số cột", "RLS", "Khoá chính", "Tham chiếu tới"], rows)


def entity_specs(ctx, page, a):
    out = []
    for t in _mod(ctx, a).get("tables", []):
        e = ctx.m.entities.get(t)
        if not e:
            continue
        out.append(f"### {t}\n")
        fk = {c: f["ref"] for f in e["fks"] for c in f["cols"].split(",")}
        rows = [[f"`{c['name']}`" + (" (PK)" if c["name"] in e["pk"] else ""), c["type"], "Không" if not c["nullable"] else "Có",
                 f"`{c['default'][:60]}`" if c["default"] else "—", f"→ `{fk[c['name']]}`" if c["name"] in fk else ""] for c in e["columns"]]
        out.append(table(["Cột", "Kiểu", "Cho phép rỗng", "Mặc định", "Tham chiếu"], rows) + "\n")
    return "\n".join(out) or "_Phân hệ chưa khai bảng nào._"


def erd(ctx, page, a):
    mine = [t for t in _mod(ctx, a).get("tables", []) if t in ctx.m.entities]
    edges = sorted({(t, f["ref"]) for t in mine for f in ctx.m.entities[t]["fks"] if f["ref"] != t})
    if not edges:
        return ""
    lines = ["```mermaid", "erDiagram"] + [f"    {ref} ||--o{{ {t} : \"\"" for t, ref in edges]
    return "\n".join(lines + ["```"])


def apis(ctx, page, a):
    tags = _mod(ctx, a).get("api_tags", [])
    items = [x for x in ctx.m.apis if x["tag"] in tags]
    if not items:
        return "_Phân hệ chưa có endpoint nào trong đặc tả OpenAPI (endpoint của auth-service và llm-gateway chưa xuất đặc tả)._"
    out = [f"Có **{len(items)}** endpoint trong {len(tags)} nhóm.\n"]
    for tag in tags:
        rows = [[f"`{x['method']}`", f"`{x['path']}`", x["summary"], x["service_label"]] for x in items if x["tag"] == tag]
        if rows:
            out.append(f"### {tag}\n\n" + table(["Method", "Path", "Tóm tắt", "Service hiện tại"], rows) + "\n")
    return "\n".join(out)


def open_questions(ctx, page, a):
    out = []
    for m in _mods(ctx, a):
        qs = m.get("open_questions", [])
        if qs:
            out.append(("" if a.get("module") else f"**{m['code']} · {m.get('name', '')}**\n\n") + _bullets(qs) + "\n")
    return "\n".join(out) or "_Không có câu hỏi mở._"


def _tc_rows(u):
    rows = [[f"TC-{u['code'][3:]}-MAIN", "Luồng chính", " → ".join(u.get("main", [])), u.get("postconditions", "")]]
    for kind, label, key in (("AF", "Luồng phụ", "alt"), ("EX", "Ngoại lệ", "exceptions")):
        for i, t in enumerate(u.get(key, []), 1):
            body = re.sub(r"^(AF|EX)-\d+\s*[:.]\s*", "", t)
            cond, _, exp = body.partition("→")
            rows.append([f"TC-{u['code'][3:]}-{kind}{i:02d}", label, cond.strip(), exp.strip() or "Theo mô tả của nhánh"])
    return rows


def test_cases(ctx, page, a):
    out = []
    for u in _mod(ctx, a).get("use_cases", []):
        out.append(f"### {u['code']} · {u.get('name', '')}\n\nĐiều kiện trước: {cell(u.get('preconditions', '')) or '—'}\n")
        out.append(table(["Mã ca", "Loại", "Bước hoặc điều kiện", "Kết quả mong đợi"], _tc_rows(u)) + "\n")
    return "\n".join(out) or "_Chưa có use case nên chưa sinh được ca kiểm thử._"


def traceability(ctx, page, a):
    out = []
    for m in _mods(ctx, a):
        rows = []
        for r in m.get("requirements", []):
            ucs = [u for u in m.get("use_cases", []) if r["code"] in u.get("requirements", [])]
            scr = sorted({s for u in ucs for s in u.get("screens", [])})
            rows.append([r["code"], r.get("title", ""), r.get("status", ""), ", ".join(u["code"] for u in ucs) or "**chưa có use case**",
                         "<br>".join(f"`{s}`" for s in scr) or "—", sum(len(_tc_rows(u)) for u in ucs) or "—"])
        if rows:
            out.append(("" if a.get("module") else f"### {m['code']} · {m.get('name', '')}\n\n")
                       + table(["Yêu cầu", "Tính năng", "Hiện trạng", "Use case", "Màn hình", "Số ca kiểm thử"], rows) + "\n")
    return "\n".join(out)


def status_summary(ctx, page, a):
    rows = []
    for m in ctx.m.modules:
        rc = Counter(r.get("status") for r in m.get("requirements", []))
        sc = Counter(s.get("state") for s in m.get("screens", []))
        rows.append([f"[[page:FDD-{m['code']}]]", m.get("name", "")] + [rc.get(s, 0) for s in REQ_STATUS]
                    + [sc.get("wired", 0), sc.get("partial", 0), sc.get("mock", 0)])
    tot = ["**Tổng**", ""] + [sum(r[i] for r in rows) for i in range(2, 9)]
    return table(["Phân hệ", "Tên"] + [f"Yêu cầu: {s}" for s in REQ_STATUS] + ["Màn hình: đã nối API", "Nối một phần", "Bản dựng tĩnh"], rows + [tot])


def coverage(ctx, page, a):
    kind = a.get("kind", "tags")
    if kind == "tags":
        used = {t for m in ctx.m.modules for t in m.get("api_tags", [])}
        c = Counter(x["tag"] for x in ctx.m.apis if x["tag"] not in used)
        return table(["Nhóm API chưa gán phân hệ", "Số endpoint"], [[f"`{t or '(không tag)'}`", n] for t, n in sorted(c.items())],
                     empty="_Mọi nhóm API đã thuộc một phân hệ._")
    if kind == "tables":
        used = {t for m in ctx.m.modules for t in m.get("tables", [])}
        rest = sorted(t for t in ctx.m.entities if t not in used)
        return (f"Còn **{len(rest)}** bảng chưa gán phân hệ:\n\n" + ", ".join(f"`{t}`" for t in rest)) if rest else "_Mọi bảng đã thuộc một phân hệ._"
    used = {s.get("route") for m in ctx.m.modules for s in m.get("screens", [])}
    rest = sorted(r for r in ctx.m.routes if r not in used and (r.startswith(("/p2", "/platform")) or r in ("/login", "/register")))
    return (f"Còn **{len(rest)}** trang chưa có trong đặc tả màn hình:\n\n" + ", ".join(f"`{r}`" for r in rest)) if rest else "_Mọi trang đã có đặc tả._"


# ------------------------------------------------------------ sổ dùng chung
def requirements(ctx, page, a):
    t = a.get("type", "")
    rows = [[r["code"], f"**{r.get('title', '')}**", r.get("description", ""), r.get("priority", ""), r.get("source", ""),
             r.get("realized_by", "") or "**chưa có nơi thực hiện**"]
            for r in ctx.m.db["requirements"] if not t or r.get("type") == t]
    return table(["Mã", "Yêu cầu", "Mô tả", "Ưu tiên", "Nguồn", "Thực hiện ở"], rows)


def principles(ctx, page, a):
    out = []
    for p in ctx.m.db["principles"]:
        out.append(f"### {p['code']} · {p.get('title', '')}\n\n> {cell(p.get('statement', ''))}\n\n**Vì sao.** {cell(p.get('why', ''))}\n\n**Hệ quả với sản phẩm**\n\n{_bullets(p.get('implications', []))}\n")
    return "\n".join(out)


def stakeholders(ctx, page, a):
    rows = [[s["code"], f"**{s.get('name', '')}**", s.get("category", ""), s.get("interest", ""), s.get("influence", ""), s.get("needs", "")]
            for s in ctx.m.db["stakeholders"]]
    return table(["Mã", "Bên liên quan", "Nhóm", "Mức quan tâm", "Mức ảnh hưởng", "Cần gì ở Kaori"], rows)


def raid(ctx, page, a):
    t = a.get("type", "")
    rows = [[r["code"], f"**{r.get('title', '')}**", r.get("description", ""), r.get("impact", ""), r.get("response", ""), r.get("owner", "")]
            for r in ctx.m.db["raid"] if not t or r.get("type") == t]
    return table(["Mã", "Nội dung", "Mô tả", "Tác động", "Cách xử lý", "Chủ trì"], rows)


def changes(ctx, page, a):
    rows = [[c["code"], c.get("date", ""), f"**{c.get('title', '')}**", c.get("description", ""), c.get("decided_by", ""), c.get("status", "")]
            for c in ctx.m.db["changes"]]
    return table(["Mã", "Ngày", "Thay đổi", "Nội dung và lý do", "Người quyết định", "Trạng thái"], rows)


def acceptance(ctx, page, a):
    out = []
    for c in ctx.m.db["acceptance"]:
        out.append(f"**{c['code']} · {c.get('title', '')}**\n\n{_bullets(c.get('criteria', []))}\n")
    return "\n".join(out) or "_Chưa có tiêu chí chấp nhận._"


def messages(ctx, page, a):
    t = a.get("type", "")
    rows = [[m["code"], m.get("message", ""), m.get("description", ""), m.get("action", ""), f"`{m['backend_code']}`" if m.get("backend_code") else "",
             m.get("http_status", "")] for m in ctx.m.db["messages"] if not t or m.get("type") == t]
    return table(["Mã", "Thông báo", "Xuất hiện khi", "Hiển thị", "Mã lỗi backend", "HTTP"], rows)


def validation_rules(ctx, page, a):
    rows = [[v["code"], f"**{v.get('name', '')}**", v.get("data_type", ""), v.get("length", ""), v.get("structure", ""), v.get("business_rule", ""),
             v.get("invalid_conditions", ""), v.get("error_message", "")] for v in ctx.m.db["validation_rules"]]
    return table(["Mã", "Trường", "Kiểu", "Độ dài", "Cấu trúc", "Quy tắc", "Không hợp lệ khi", "Thông báo"], rows)


def gaps(ctx, page, a):
    """Khoảng trống và giải pháp. `module=X`: của một phân hệ; `area=CHUNG`: phần dùng chung; `summary=1`: bảng đếm."""
    items = ctx.m.db["gaps"]
    if a.get("summary"):
        areas = ["CHUNG"] + [m["code"] for m in ctx.m.modules]
        rows = []
        for ar in areas:
            mine = [g for g in items if g["area"] == ar]
            if mine:
                rows.append([ar, len(mine)] + [sum(1 for g in mine if g["impact"] == lv) for lv in ("Cao", "Trung bình", "Thấp")]
                            + [sum(1 for g in mine if "trên nhánh chính" in g["status"])])
        rows.append(["**Tổng**"] + [sum(r[i] for r in rows) for i in range(1, 6)])
        return table(["Phạm vi", "Số khoảng trống", "Tác động cao", "Trung bình", "Thấp", "Đã chạy trên nhánh chính"], rows)
    area = a.get("module") or a.get("area")
    mine = [g for g in items if not area or g["area"] == area]
    rows = [[g["code"], f"**{g['title']}**<br>{g['current']}", g["impact"], g["solution"], g["where"], g["status"], g["verified"]] for g in mine]
    return table(["Mã", "Khoảng trống và hiện trạng", "Tác động", "Giải pháp", "Làm ở", "Trạng thái", "Căn cứ"], rows,
                 empty="_Chưa ghi nhận khoảng trống nào cho phạm vi này._")


MACROS = {
    "gaps": gaps,
    "modules": modules, "module-process": module_process, "actors": actors, "scope": scope, "features": features, "rules": rules,
    "use-cases": use_cases, "user-stories": user_stories, "uc-flows": uc_flows, "screens": screens, "screen-specs": screen_specs,
    "nav-map": nav_map, "entities": entities, "entity-specs": entity_specs, "erd": erd, "module-apis": apis,
    "open-questions": open_questions, "test-cases": test_cases, "traceability": traceability, "status-summary": status_summary,
    "coverage": coverage, "requirements": requirements, "principles": principles, "stakeholders": stakeholders, "raid": raid,
    "changes": changes, "acceptance": acceptance, "messages": messages, "validation-rules": validation_rules,
}
