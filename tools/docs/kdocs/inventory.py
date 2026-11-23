# -*- coding: utf-8 -*-
"""Sổ phiên bản: ngôn ngữ, công cụ, thư viện, ảnh container, GitHub Actions.

Đọc thẳng từ các tệp khai báo trong repo (Cargo.toml/Cargo.lock, package.json/
package-lock.json, requirements.txt, pom.xml, Dockerfile, docker-compose, workflow),
nên sổ không thể lệch mã. Hai thứ được lưu trong nguồn:

- `docs/source/history/versions.json`: MỐC, phiên bản của từng mục ở lần `sync` gần nhất.
- `docs/source/history/version_changes.jsonl`: NHẬT KÝ, mỗi lần `sync` mà có phiên bản
  đổi thì thêm một dòng: lúc nào, ai, vì sao (lời nhắn của `sync`), mục nào từ bản nào sang bản nào.

`kdocs check` báo lỗi khi phiên bản trong repo khác mốc: không bản nâng nào lọt
qua mà không được ghi nhật ký.

Mức ghim của một mục:
- `exact`: ghim đúng một bản (`==1.2.3`, ảnh `x:1.2.3`, action theo SHA).
- `lock`: khai một khoảng, tệp khoá (Cargo.lock, package-lock.json) giữ bản chính xác.
- `partial`: chỉ ghim phần đầu (`python:3.11-slim`, `@v6`, `node 20`): bản vá đổi mà repo không đổi.
- `none`: không ghim (`latest`, không có tag, `stable`, không ghi phiên bản).
"""
import json
import re
import tomllib
import xml.etree.ElementTree as ET
from datetime import datetime, timezone, timedelta

from .core import ROOT, SRC, read_json, read_text

SNAPSHOT = SRC / "history" / "versions.json"
LOG = SRC / "history" / "version_changes.jsonl"
TZ = timezone(timedelta(hours=7))

PIN_VI = {"exact": "Ghim đúng bản", "lock": "Tệp khoá giữ", "partial": "Ghim một phần", "none": "Không ghim"}
KIND_VI = {"runtime": "Ngôn ngữ, nền chạy", "image": "Ảnh container", "ci": "GitHub Actions", "library": "Thư viện"}
ECO_VI = {"rust": "Rust (Cargo)", "npm": "JavaScript/TypeScript (npm)", "pip": "Python (pip)", "maven": "Java (Maven)",
          "docker": "Docker", "github": "GitHub Actions"}

SKIP_DIRS = ("node_modules", ".venv", "target", ".claude", "docs/archive", "experiments", ".git")


def _rel(p):
    return p.relative_to(ROOT).as_posix()


def _files(pattern):
    out = []
    for f in sorted(ROOT.rglob(pattern)):
        rel = _rel(f)
        if any(f"/{d}/" in f"/{rel}" for d in SKIP_DIRS):
            continue
        out.append(f)
    return out


def item(kind, eco, file, name, spec, version, pin, dev=False, note=""):
    return {"kind": kind, "ecosystem": eco, "file": file, "component": file.rsplit("/", 1)[0] if "/" in file else ".",
            "name": name, "spec": spec, "version": version, "pin": pin, "dev": dev, "note": note}


# ------------------------------------------------------------------ mức ghim

SEMVER3 = re.compile(r"^v?\d+\.\d+\.\d+")


def image_pin(ref):
    """(tên, tag, mức ghim) của một tham chiếu ảnh `tên[:tag][@digest]`."""
    if "@sha256:" in ref:
        name, digest = ref.split("@", 1)
        return name.split(":")[0], digest[:19], "exact"
    last = ref.rsplit("/", 1)[-1]
    if ":" in last:
        name, tag = ref.rsplit(":", 1)
    else:
        name, tag = ref, ""
    if not tag or tag == "latest":
        return name, tag or "(không ghi)", "none"
    return name, tag, "exact" if SEMVER3.match(tag) else "partial"


def action_pin(ref):
    if re.fullmatch(r"[0-9a-f]{40}", ref):
        return "exact"
    return "exact" if SEMVER3.match(ref) else "partial"


REQ = re.compile(r"^\s*([A-Za-z0-9][A-Za-z0-9._-]*)(\[[^\]]*\])?\s*(?:(==|===|~=|>=|<=|!=|>|<)\s*([^\s;,#]+))?([^;#]*)")


def parse_requirement(line):
    """(tên, khai báo, phiên bản, mức ghim) của một dòng requirements.txt, hoặc None."""
    line = line.split("#", 1)[0].strip()
    if not line or line.startswith(("-", "http:", "https:", "git+")):
        return None
    m = REQ.match(line)
    if not m:
        return None
    name, op, ver, rest = m.group(1), m.group(3), m.group(4), (m.group(5) or "").strip()
    spec = line.split(";", 1)[0].strip()[len(name) + len(m.group(2) or ""):].strip()
    if op in ("==", "===") and not rest and "*" not in (ver or ""):
        return name.lower(), spec, ver, "exact"
    return name.lower(), spec or "(không ghi)", ver or "", "partial" if op else "none"


# ------------------------------------------------------------------ từng hệ

def _rust():
    out = []
    manifest = ROOT / "backend" / "Cargo.toml"
    if not manifest.exists():
        return out
    ws = tomllib.loads(read_text(manifest))
    lock = {}
    lockfile = ROOT / "backend" / "Cargo.lock"
    if lockfile.exists():
        for p in tomllib.loads(read_text(lockfile)).get("package", []):
            lock.setdefault(p["name"], []).append(p["version"])
    msrv = ws.get("workspace", {}).get("package", {}).get("rust-version")
    if msrv:
        out.append(item("runtime", "rust", "backend/Cargo.toml", "Rust (phiên bản tối thiểu, rust-version)",
                        msrv, msrv, "exact", note="Bản thấp nhất mã phải biên dịch được"))
    deps = dict(ws.get("workspace", {}).get("dependencies", {}))
    for crate in sorted((ROOT / "backend" / "crates").glob("*/Cargo.toml")):
        c = tomllib.loads(read_text(crate))
        for sect in ("dependencies", "dev-dependencies"):
            for n, d in c.get(sect, {}).items():
                if isinstance(d, dict) and (d.get("workspace") or d.get("path")):
                    continue
                deps.setdefault(n, d)
    for n, d in sorted(deps.items()):
        if isinstance(d, dict) and d.get("path"):
            continue
        spec = d if isinstance(d, str) else d.get("version", "")
        got = sorted(lock.get(n, []), key=lambda v: [int(x) if x.isdigit() else 0 for x in re.split(r"[.+-]", v)])
        version = got[-1] if got else ""
        note = f"{len(got)} bản trong Cargo.lock: {', '.join(got)}" if len(got) > 1 else ""
        out.append(item("library", "rust", "backend/Cargo.toml", n, spec, version, "lock" if version else "partial", note=note))
    if lock:
        members = {tomllib.loads(read_text(f)).get("package", {}).get("name") for f in (ROOT / "backend" / "crates").glob("*/Cargo.toml")}
        out.append(item("lockcount", "rust", "backend/Cargo.lock", "Cargo.lock", "",
                        str(sum(len(v) for k, v in lock.items() if k not in members)), "lock"))
    return out


def _npm():
    out = []
    for pj in _files("package.json"):
        rel = _rel(pj)
        if rel.count("/") > 2:
            continue
        data = read_json(pj, {})
        lockf = pj.with_name("package-lock.json")
        lock = read_json(lockf, {}).get("packages", {}) if lockf.exists() else {}
        for sect, dev in (("dependencies", False), ("devDependencies", True)):
            for n, spec in sorted(data.get(sect, {}).items()):
                version = lock.get(f"node_modules/{n}", {}).get("version", "")
                exact = re.fullmatch(r"\d+\.\d+\.\d+(-[\w.]+)?", spec or "")
                pin = "exact" if exact else ("lock" if version else ("none" if spec in ("", "*", "latest") else "partial"))
                out.append(item("library", "npm", rel, n, spec, version or spec, pin, dev=dev))
        engines = data.get("engines", {})
        for n, spec in engines.items():
            out.append(item("runtime", "npm", rel, f"{n} (engines)", spec, spec, "partial"))
        if lock:
            out.append(item("lockcount", "npm", _rel(lockf), "package-lock.json", "",
                            str(sum(1 for k in lock if k.startswith("node_modules/"))), "lock"))
    return out


def _pip():
    out = []
    for f in _files("requirements*.txt"):
        rel = _rel(f)
        for line in read_text(f).splitlines():
            r = parse_requirement(line)
            if r:
                n, spec, ver, pin = r
                out.append(item("library", "pip", rel, n, spec, ver or spec, pin, dev="dev" in f.name))
    return out


def _maven():
    out = []
    ns = {"m": "http://maven.apache.org/POM/4.0.0"}
    for f in _files("pom.xml"):
        rel = _rel(f)
        root = ET.fromstring(read_text(f))
        props = {}
        pr = root.find("m:properties", ns)
        if pr is not None:
            for p in pr:
                props[p.tag.split("}")[1]] = (p.text or "").strip()

        def val(t):
            return re.sub(r"\$\{([^}]+)\}", lambda m: props.get(m.group(1), m.group(0)), (t or "").strip())

        parent = root.find("m:parent", ns)
        bom = ""
        if parent is not None:
            a, v = parent.findtext("m:artifactId", "", ns), val(parent.findtext("m:version", "", ns))
            bom = f"{a} {v}"
            out.append(item("library", "maven", rel, f"{parent.findtext('m:groupId', '', ns)}:{a} (parent)", v, v,
                            "exact" if SEMVER3.match(v) else "partial", note="Quản phiên bản của các thư viện không ghi bản riêng"))
        if props.get("java.version"):
            out.append(item("runtime", "maven", rel, "Java (java.version)", props["java.version"], props["java.version"], "partial"))
        for d in root.findall("m:dependencies/m:dependency", ns):
            g, a = d.findtext("m:groupId", "", ns), d.findtext("m:artifactId", "", ns)
            v = val(d.findtext("m:version", "", ns))
            scope = d.findtext("m:scope", "", ns)
            if v:
                pin = "exact" if SEMVER3.match(v) or re.fullmatch(r"\d+(\.\d+)*", v) else "partial"
                out.append(item("library", "maven", rel, f"{g}:{a}", v, v, pin, dev=scope == "test"))
            else:
                out.append(item("library", "maven", rel, f"{g}:{a}", f"theo {bom}" if bom else "(không ghi)", bom.split(" ")[-1] if bom else "",
                                "lock" if bom else "none", dev=scope == "test"))
    return out


FROM = re.compile(r"^\s*FROM\s+(?:--platform=\S+\s+)?(\S+)(?:\s+AS\s+(\S+))?", re.I | re.M)
IMAGE = re.compile(r"^\s*image:\s*['\"]?([^\s'\"#]+)", re.M)


def _images():
    out = []
    for f in _files("Dockerfile*"):
        rel = _rel(f)
        text = read_text(f)
        stages = {m.group(2).lower() for m in FROM.finditer(text) if m.group(2)}
        for m in FROM.finditer(text):
            ref = m.group(1)
            if ref.lower() in stages or "$" in ref:
                continue
            name, tag, pin = image_pin(ref)
            out.append(item("image", "docker", rel, name, tag, tag, pin))
    for f in _files("docker-compose*.yml") + _files("docker-compose*.yaml"):
        rel = _rel(f)
        for m in IMAGE.finditer(read_text(f)):
            ref = m.group(1)
            if "$" in ref:
                continue
            name, tag, pin = image_pin(ref)
            out.append(item("image", "docker", rel, name, tag, tag, pin))
    return out


USES = re.compile(r"^\s*-?\s*uses:\s*([\w.-]+/[\w./-]+)@([\w.-]+)", re.M)
SETUP = re.compile(r"^\s*(python-version|node-version|java-version)\s*:\s*['\"]?([\w.]+)", re.M)
SETUP_NAME = {"python-version": "Python (CI)", "node-version": "Node.js (CI)", "java-version": "Java (CI)"}
TOOLCHAIN = re.compile(r"rustup toolchain install\s+(\S+)")


def _ci():
    out = []
    for f in _files("*.yml"):
        rel = _rel(f)
        if not rel.startswith(".github/workflows/"):
            continue
        text = read_text(f)
        for m in USES.finditer(text):
            out.append(item("ci", "github", rel, m.group(1), m.group(2), m.group(2), action_pin(m.group(2))))
        for m in SETUP.finditer(text):
            out.append(item("runtime", "github", rel, SETUP_NAME[m.group(1)], m.group(2), m.group(2), "partial"))
        for m in TOOLCHAIN.finditer(text):
            v = m.group(1)
            out.append(item("runtime", "github", rel, "Rust (CI)", v, v,
                            "none" if v in ("stable", "beta", "nightly") else ("exact" if SEMVER3.match(v) else "partial")))
    return out


def scan():
    items = _rust() + _npm() + _pip() + _maven() + _images() + _ci()
    seen, out = set(), []
    for i in items:
        k = key(i)
        if k in seen:
            continue
        seen.add(k)
        out.append(i)
    return out


# ------------------------------------------------------------------ mốc và nhật ký

def key(i):
    return f"{i['ecosystem']}|{i['file']}|{i['name']}"


def snapshot(items):
    return {key(i): i["version"] for i in sorted(items, key=key) if i["kind"] != "lockcount"}


def load_snapshot():
    return read_json(SNAPSHOT, None)


def load_log():
    if not LOG.exists():
        return []
    return [json.loads(line) for line in read_text(LOG).splitlines() if line.strip()]


def diff(old, new):
    """Danh sách thay đổi {key, from, to}. `old` là None khi chưa có mốc."""
    if old is None:
        return [{"key": "*", "from": None, "to": f"mốc đầu tiên: {len(new)} mục"}]
    out = []
    for k in sorted(set(old) | set(new)):
        a, b = old.get(k), new.get(k)
        if a != b:
            out.append({"key": k, "from": a, "to": b})
    return out


def describe(change):
    if change["key"] == "*":
        return change["to"]
    eco, file, name = change["key"].split("|", 2)
    a, b = change["from"], change["to"]
    what = "thêm" if a is None else "gỡ" if b is None else f"{a} → {b}"
    return f"{name} ({file}): {what}"


def record(changes, current, by, message, chg_id):
    """Ghi một dòng nhật ký và cập nhật mốc."""
    entry = {"at": datetime.now(TZ).isoformat(timespec="seconds"), "by": by, "message": message, "change": chg_id or "",
             "items": changes}
    LOG.parent.mkdir(parents=True, exist_ok=True)
    with open(LOG, "a", encoding="utf-8", newline="\n") as fh:
        fh.write(json.dumps(entry, ensure_ascii=False) + "\n")
    SNAPSHOT.write_text(json.dumps(current, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    return entry
