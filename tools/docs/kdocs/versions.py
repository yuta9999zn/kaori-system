# -*- coding: utf-8 -*-
"""Phiên bản từng tài liệu và nhật ký thay đổi chỉ-ghi-thêm có chuỗi băm."""
import datetime
import json
from .core import SRC, read_json, read_text, write_json, sha

VFILE = SRC / "doc_versions.json"
JFILE = SRC / "history" / "changes.jsonl"


def now():
    return datetime.datetime.now().astimezone().replace(microsecond=0).isoformat()


def load():
    return read_json(VFILE, {})


def save(v):
    write_json(VFILE, dict(sorted(v.items())))


def journal():
    if not JFILE.exists():
        return []
    return [json.loads(line) for line in read_text(JFILE).splitlines() if line.strip()]


def bump_version(ver, level):
    a, b, c = (int(x) for x in ver.split("."))
    return {"major": f"{a + 1}.0.0", "minor": f"{a}.{b + 1}.0", "patch": f"{a}.{b}.{c + 1}"}[level]


def _entry_hash(e):
    return sha({k: e[k] for k in ("id", "at", "by", "message", "docs", "prev")})


def chain_errors(entries):
    errs, prev = [], ""
    for i, e in enumerate(entries, 1):
        if e.get("id") != f"CHG-{i:04d}":
            errs.append(f"nhật ký: bản ghi thứ {i} mang mã {e.get('id')}, cần CHG-{i:04d}")
        if e.get("prev", "") != prev:
            errs.append(f"nhật ký: {e.get('id')} không nối với bản ghi trước (chuỗi băm đứt)")
        if e.get("hash") != _entry_hash(e):
            errs.append(f"nhật ký: {e.get('id')} đã bị sửa sau khi ghi (băm không khớp)")
        prev = e.get("hash", "")
    return errs


def record(entries, by, message, docs):
    e = {"id": f"CHG-{len(entries) + 1:04d}", "at": now(), "by": by, "message": message, "docs": docs,
         "prev": entries[-1]["hash"] if entries else ""}
    e["hash"] = _entry_hash(e)
    JFILE.parent.mkdir(parents=True, exist_ok=True)
    with open(JFILE, "a", encoding="utf-8", newline="\n") as f:
        f.write(json.dumps(e, ensure_ascii=False) + "\n")
    entries.append(e)
    return e


def touch(v, code, version, status, by, note, new_hash, change):
    d = v.setdefault(code, {"history": []})
    d.update({"version": version, "status": status, "updated": now()[:10], "hash": new_hash})
    d["history"].append({"version": version, "status": status, "date": now()[:10], "by": by, "note": note, "change": change})
