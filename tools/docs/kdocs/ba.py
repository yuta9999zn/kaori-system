# -*- coding: utf-8 -*-
"""Dữ liệu nghiệp vụ (BA) của bộ tài liệu: phân hệ, yêu cầu, quy tắc, use case, màn hình.

Mỗi phân hệ là một tệp `docs/source/data/modules/<MÃ>.json`. Từ một tệp đó công cụ
sinh sáu tài liệu (FDD, PRD, SRD, ENT, API, TC). Dữ liệu viết tay nên dễ sai; hàm
`data_errors` đối chiếu từng chỗ dẫn chiếu với repo thật:

- `source` phải là tệp có thật, hoặc một endpoint có trong đặc tả OpenAPI;
- `route` của màn hình phải là trang có thật của frontend;
- `tables` phải có trong ảnh chụp schema; `api_tags` phải có trong OpenAPI.

Nhờ vậy tài liệu nghiệp vụ không thể nói về thứ không tồn tại trong mã.
"""
import functools
import re
import subprocess
from .core import ROOT, SRC, read_json, read_text


@functools.lru_cache(maxsize=None)
def git_files(commit):
    """Tệp có ở một commit (cho nguồn `GIT:<commit>:<đường dẫn>`: mã đã gỡ khỏi repo)."""
    try:
        out = subprocess.run(["git", "-c", f"safe.directory={ROOT.as_posix()}", "ls-tree", "-r", "--name-only", commit],
                             cwd=ROOT, capture_output=True, text=True, encoding="utf-8", check=True).stdout
    except (OSError, subprocess.CalledProcessError):
        return None
    return frozenset(out.splitlines())

SNAPSHOT = ROOT / "infrastructure" / "postgres" / "schema_snapshot.txt"
FE_APP = ROOT / "frontend" / "app"

# Endpoint của các service chưa xuất OpenAPI (auth-service, llm-gateway): không đối chiếu được.
UNLISTED_API_PREFIXES = ("/auth/", "/auth", "/platform", "/enterprises", "/users", "/workspaces", "/settings", "/v1/")
DATABASES = ("principles", "stakeholders", "raid", "requirements", "changes", "acceptance", "messages", "validation_rules", "gaps")
REQ_STATUS = ("Đã có", "Một phần", "Chưa có", "Hoãn")
SCREEN_STATE = {"wired": "Đã nối API", "partial": "Nối một phần", "mock": "Bản dựng tĩnh"}


def load_entities():
    """Bảng, cột, khoá từ ảnh chụp schema (tệp do scripts/schema-drift.py sinh, CI giữ khớp)."""
    tables, section = {}, ""
    if not SNAPSHOT.exists():
        return tables
    for line in read_text(SNAPSHOT).splitlines():
        if line.startswith("## "):
            section = line[3:].split(" ")[0]
            continue
        if not line or line.startswith("#"):
            continue
        p = line.split("|")
        if section == "TABLES" and len(p) >= 4:
            tables[p[0]] = {"name": p[0], "kind": p[1], "rls": p[2] == "True", "columns": [], "pk": [], "fks": []}
        elif section == "COLUMNS" and len(p) >= 9 and p[0] in tables:
            typ = p[3] + (f"({p[4]})" if p[4] else f"({p[5]},{p[6]})" if p[5] and p[3] == "numeric" else "")
            tables[p[0]]["columns"].append({"name": p[1], "pos": int(p[2] or 0), "type": typ, "nullable": p[7] == "YES",
                                             "default": "|".join(p[8:])})
        elif section == "CONSTRAINTS" and len(p) >= 4 and p[1] in tables:
            d = "|".join(p[3:])
            if p[2] == "p":
                m = re.search(r"PRIMARY KEY \(([^)]*)\)", d)
                tables[p[1]]["pk"] = [c.strip() for c in m.group(1).split(",")] if m else []
            elif p[2] == "f":
                m = re.search(r"FOREIGN KEY \(([^)]*)\) REFERENCES (\w+)", d)
                if m:
                    tables[p[1]]["fks"].append({"cols": m.group(1).replace(" ", ""), "ref": m.group(2)})
    for t in tables.values():
        t["columns"].sort(key=lambda c: c["pos"])
    return tables


def load_routes():
    """Mọi trang của frontend, dạng đường dẫn Next.js (`/p2/pipelines/[id]`)."""
    routes = set()
    if not FE_APP.exists():
        return routes
    for f in FE_APP.rglob("page.tsx"):
        parts = [s for s in f.relative_to(FE_APP).parts[:-1] if not (s.startswith("(") and s.endswith(")"))]
        r = "/" + "/".join(parts)
        routes.add(r)
    return routes


def load_modules(order):
    mods = []
    d = SRC / "data" / "modules"
    for f in sorted(d.glob("*.json")) if d.exists() else []:
        if f.name.startswith("_"):
            continue
        m = read_json(f)
        m["_file"] = f.relative_to(ROOT).as_posix()
        for i, s in enumerate(m.get("screens", []), 1):
            s["code"] = f"SRD-{m['code']}-{i}"
        mods.append(m)
    rank = {c: i for i, c in enumerate(order)}
    mods.sort(key=lambda m: (rank.get(m["code"], 999), m["code"]))
    return mods


def load_databases():
    return {name: read_json(SRC / "data" / f"{name}.json", []) for name in DATABASES}


def norm_api(text):
    """'GET /api/v1/pipelines/{run_id}' → ('GET', '/pipelines/{}')."""
    m = re.match(r"^\s*(GET|POST|PUT|PATCH|DELETE)\s+(\S+)", text or "")
    if not m:
        return None
    path = re.sub(r"^/api/v1(?=/)", "", m.group(2).split("?")[0])
    return m.group(1), re.sub(r"\{[^}]*\}", "{}", path).rstrip("/") or "/"


def data_errors(model):
    """Dẫn chiếu sai trong dữ liệu nghiệp vụ. Danh sách rỗng nghĩa là mọi thứ có thật."""
    errs, seen = [], {}
    apis = {(a["method"], re.sub(r"\{[^}]*\}", "{}", a["path"]).rstrip("/") or "/") for a in model.apis}
    tags = {a["tag"] for a in model.apis}

    def code(c, where, pattern):
        if not re.match(pattern, c or ""):
            errs.append(f"{where}: mã `{c}` sai khuôn")
        if c in seen:
            errs.append(f"{where}: mã `{c}` trùng với {seen[c]}")
        seen[c] = where

    def source(s, where):
        s = (s or "").strip()
        if not s:
            errs.append(f"{where}: thiếu `source`")
        elif s.startswith("API:"):
            api(s[4:], where)
        elif s.startswith("GIT:"):
            commit, _, path = s[4:].partition(":")
            files = git_files(commit)
            if files is None:
                errs.append(f"{where}: không đọc được commit `{commit}` (cần lịch sử git đầy đủ)")
            elif path not in files:
                errs.append(f"{where}: `{path}` không có ở commit `{commit}`")
        elif not (ROOT / s).exists():
            errs.append(f"{where}: nguồn không tồn tại `{s}`")

    def api(text, where):
        a = norm_api(text)
        if not a:
            errs.append(f"{where}: API viết sai dạng `{text.strip()}` (cần 'METHOD /path')")
        elif a not in apis and not a[1].startswith(UNLISTED_API_PREFIXES):
            errs.append(f"{where}: API không có trong OpenAPI `{a[0]} {a[1]}`")

    for m in model.modules:
        mc = m.get("code", "?")
        reqs = {r.get("code") for r in m.get("requirements", [])}
        for r in m.get("requirements", []):
            w = f"{mc}/{r.get('code')}"
            code(r.get("code"), w, rf"^FR-{mc}-\d{{3}}$")
            source(r.get("source"), w)
            if r.get("status") not in REQ_STATUS:
                errs.append(f"{w}: `status` phải là một trong {', '.join(REQ_STATUS)}")
        for r in m.get("rules", []):
            w = f"{mc}/{r.get('code')}"
            code(r.get("code"), w, rf"^RULE-{mc}-\d{{2}}$")
            source(r.get("source"), w)
        for u in m.get("use_cases", []):
            w = f"{mc}/{u.get('code')}"
            code(u.get("code"), w, rf"^UC-{mc}-\d{{2}}$")
            for rc in u.get("requirements", []):
                if rc not in reqs:
                    errs.append(f"{w}: yêu cầu `{rc}` không có trong phân hệ")
            for rt in u.get("screens", []):
                if rt not in model.routes:
                    errs.append(f"{w}: màn hình `{rt}` không phải trang của frontend")
        for s in m.get("screens", []):
            w = f"{mc}/màn hình {s.get('route')}"
            if s.get("route") not in model.routes:
                errs.append(f"{w}: không phải trang của frontend")
            if s.get("state") not in SCREEN_STATE:
                errs.append(f"{w}: `state` phải là wired, partial hoặc mock")
            for a in s.get("apis", []):
                api(a, w)
        for t in m.get("tables", []):
            if t not in model.entities:
                errs.append(f"{mc}: bảng `{t}` không có trong schema")
        for t in m.get("api_tags", []):
            if t not in tags:
                errs.append(f"{mc}: tag API `{t}` không có trong OpenAPI")
    areas = {m.get("code") for m in model.modules} | {"CHUNG"}
    for g in model.db["gaps"]:
        if g.get("area") not in areas:
            errs.append(f"gaps/{g.get('code')}: `area` phải là mã một phân hệ hoặc CHUNG")
        for field in ("title", "current", "verified", "impact", "solution", "where", "status"):
            if not str(g.get(field, "")).strip():
                errs.append(f"gaps/{g.get('code')}: thiếu `{field}` — khoảng trống nào cũng phải có hiện trạng và giải pháp")
    for name, pattern in (("gaps", r"^GAP-\d{3}$"), ("principles", r"^PRN-\d{2}$"), ("stakeholders", r"^STK-\d{3}$"), ("raid", r"^[RADQI]-\d{2}$"),
                          ("requirements", r"^(BR|NFR|CON)-\d{3}$"), ("changes", r"^CR-\d{3}$"), ("acceptance", r"^AC-\d{3}$"),
                          ("validation_rules", r"^VR-\d{3}$"), ("messages", r"^(SYS-ERR|USR-ERR|BIZ-ERR|CFM|SUC|INF|WRN|HLP)-?\d+$")):
        for item in model.db[name]:
            code(item.get("code"), f"{name}/{item.get('code')}", pattern)
    return errs
