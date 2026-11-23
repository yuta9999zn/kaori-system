#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""kdocs — dựng và quản lý phiên bản bộ tài liệu Kaori. Chỉ dùng thư viện chuẩn Python 3.11+.

Một nguồn (`docs/source/`), hai bản đọc sinh cùng lúc:
  docs/document-base/  Markdown + JSON cho agent (điểm vào: AGENT.md)
  docs/site/           HTML cho người (mở index.html, hoặc `kdocs.py serve`)

Lệnh thường dùng:
  python tools/docs/kdocs.py sync -m "<lý do thay đổi>" --by "<tên người hoặc agent>" [--level patch|minor|major] [--dry-run]
        kiểm tra, tăng phiên bản các tài liệu có nội dung đổi, dựng lại Markdown và HTML, ghi một bản ghi CHG
  python tools/docs/kdocs.py check            tham chiếu, tài liệu đổi mà chưa tăng phiên bản, bản sinh ra có khớp nguồn, chuỗi băm nhật ký
  python tools/docs/kdocs.py status           phiên bản và trạng thái từng tài liệu
  python tools/docs/kdocs.py history [MÃ]     nhật ký thay đổi (kèm mã: chỉ các thay đổi chạm tài liệu đó)
  python tools/docs/kdocs.py approve <MÃ|--all> --by "<tên>" [-m "ghi chú"]     việc của con người
  python tools/docs/kdocs.py build            dựng lại, không tăng phiên bản
  python tools/docs/kdocs.py serve [--port 8771]
  python tools/docs/kdocs.py import <tệp.md> --code MÃ --type loại --section N [--parent MÃ] [--status trạng_thái]
  python tools/docs/kdocs.py import-dir <thư mục> --prefix ADR --type adr --section 3 [--parent ADR] [--pattern "^(\\d{4})-"]
"""
import argparse
import io
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
for _s in ("stdout", "stderr"):
    if hasattr(getattr(sys, _s), "buffer"):
        setattr(sys, _s, io.TextIOWrapper(getattr(sys, _s).buffer, encoding="utf-8"))

from kdocs import build as B, versions as V, inventory as INV  # noqa: E402
from kdocs.core import ROOT, SRC, SITE, STATUS_VI, read_text, write_text, front_matter  # noqa: E402

SYNC_HINT = 'python tools/docs/kdocs.py sync -m "<lý do thay đổi>" --by "<tên>"'


def problems(ctx):
    errs = ctx.broken_refs() + ctx.data_errors() + V.chain_errors(ctx.journal)
    for code in ctx.changed:
        errs.append(f"{code}: " + ("tài liệu mới, chưa ghi phiên bản" if code not in ctx.versions
                                   else f"nội dung đã đổi so với phiên bản {ctx.ver(code)['version']} đang ghi"))
    gone = [c for c in ctx.versions if c not in ctx.m.page_by]
    errs += [f"{c}: còn trong doc_versions.json nhưng không còn tài liệu nguồn" for c in gone]
    errs += [f"sổ phiên bản: {INV.describe(c)} — chưa ghi nhật ký cập nhật" for c in ctx.version_changes]
    return errs


def cmd_check(a):
    ctx = B.Ctx()
    errs = problems(ctx) + B.stale(ctx)
    if errs:
        print(f"KHÔNG ĐẠT — {len(errs)} vấn đề:")
        for e in errs[:60]:
            print("  -", e)
        if len(errs) > 60:
            print(f"  … và {len(errs) - 60} vấn đề nữa")
        print("Sửa rồi chạy:", SYNC_HINT)
        return 1
    print(f"ĐẠT — {len(ctx.m.pages)} tài liệu; MD, HTML và nhật ký khớp nguồn.")
    return 0


def cmd_sync(a):
    ctx = B.Ctx()
    errs = ctx.broken_refs() + ctx.data_errors() + V.chain_errors(ctx.journal)
    if errs:
        print(f"Không ghi gì — {len(errs)} lỗi phải sửa trước:")
        for e in errs[:60]:
            print("  -", e)
        return 1
    plan = []
    for code, h in sorted(ctx.changed.items()):
        cur = ctx.versions.get(code)
        if not cur:
            plan.append((code, None, "0.1.0", ctx.m.page_by[code].get("status") or "in_review", h))
        else:
            status = cur["status"] if a.level == "patch" or cur["status"] != "approved" else "in_review"
            plan.append((code, cur["version"], V.bump_version(cur["version"], a.level), status, h))
    removed = [c for c in ctx.versions if c not in ctx.m.page_by]
    if a.dry_run:
        print(f"[xem trước] {len(plan)} tài liệu đổi phiên bản, {len(removed)} tài liệu bị gỡ:")
        for code, old, new, status, _ in plan[:80]:
            print(f"  {code}: {old or '∅'} → {new} ({STATUS_VI.get(status, status)})")
        return 0
    if plan or removed:
        docs = [{"code": c, "from": o, "to": n} for c, o, n, _, _ in plan] + [{"code": c, "from": ctx.versions[c]["version"], "to": "gỡ"} for c in removed]
        e = V.record(ctx.journal, a.by, a.message, docs)
        for code, old, new, status, h in plan:
            V.touch(ctx.versions, code, new, status, a.by, a.message, h, e["id"])
        for c in removed:
            del ctx.versions[c]
        V.save(ctx.versions)
        print(f"{e['id']}: {len(plan)} tài liệu đổi phiên bản" + (f", {len(removed)} tài liệu gỡ" if removed else "") + ".")
    else:
        e = None
        print("Nguồn không đổi so với phiên bản đang ghi; chỉ dựng lại.")
    if ctx.version_changes:
        INV.record(ctx.version_changes, ctx.version_now, a.by, a.message, e["id"] if e else "")
        print(f"Sổ phiên bản: ghi {len(ctx.version_changes)} thay đổi vào nhật ký cập nhật.")
    B.build()
    return 0


def cmd_build(a):
    B.build()
    return 0


def cmd_status(a):
    ctx = B.Ctx()
    for p in ctx.m.pages:
        v = ctx.ver(p["code"])
        flag = " *đã đổi*" if p["code"] in ctx.changed else ""
        print(f"{p['code']:<28} {v['version']:<8} {STATUS_VI.get(v['status'], v['status']):<12} {p['title'][:60]}{flag}")
    print(f"\n{len(ctx.m.pages)} tài liệu; {sum(1 for p in ctx.m.pages if ctx.ver(p['code'])['status'] == 'approved')} đã duyệt; "
          f"{len(ctx.changed)} đã đổi mà chưa ghi phiên bản.")
    return 0


def cmd_history(a):
    for c in V.journal()[-a.n:] if not a.code else [c for c in V.journal() if any(d["code"] == a.code for d in c["docs"])]:
        print(f"{c['id']}  {c['at'][:16]}  {c['by']}: {c['message']}")
        for d in c["docs"][: (40 if a.code else 6)]:
            if not a.code or d["code"] == a.code:
                print(f"    {d['code']}: {d['from'] or '∅'} → {d['to']}")
    return 0


def cmd_approve(a):
    ctx = B.Ctx()
    if ctx.changed:
        print("Còn tài liệu đã đổi mà chưa ghi phiên bản. Chạy sync trước:", SYNC_HINT)
        return 1
    codes = [p["code"] for p in ctx.m.pages if ctx.ver(p["code"])["status"] in ("in_review", "draft")] if a.all else [a.code]
    docs = []
    for code in codes:
        if code not in ctx.versions:
            print(f"Không có tài liệu {code}")
            return 1
        cur = ctx.versions[code]
        new = cur["version"] if int(cur["version"].split(".")[0]) >= 1 else "1.0.0"
        docs.append({"code": code, "from": cur["version"], "to": new})
    if not docs:
        print("Không có tài liệu nào chờ duyệt.")
        return 0
    e = V.record(ctx.journal, a.by, "Duyệt: " + (a.message or ", ".join(codes[:6])), docs)
    for d in docs:
        V.touch(ctx.versions, d["code"], d["to"], "approved", a.by, a.message or "Duyệt", ctx.hashes[d["code"]], e["id"])
    V.save(ctx.versions)
    print(f"{e['id']}: đã duyệt {len(docs)} tài liệu.")
    B.build()
    return 0


def _import_one(path, code, typ, section, parent, status, order):
    path = Path(path)
    text = read_text(path)
    fm, body = front_matter(text)
    m = re.search(r"^#\s+(.+?)\s*$", body, re.M)
    title = (m.group(1) if m else path.stem).strip()
    if m:
        body = body[:m.start()] + body[m.end():]
    title = re.sub(r"^" + re.escape(code) + r"\s*[—:–-]\s*", "", title).replace('"', "'")
    dest = SRC / "pages" / typ / f"{code}.md"
    if dest.exists():
        raise SystemExit(f"Đã có {dest.relative_to(ROOT)}")
    head = [f"code: {code}", f'title: "{title}"', f"doc_type: {typ}", f"section: {section}"]
    if parent:
        head.append(f"parent: {parent}")
    if order:
        head.append(f"order: {order}")
    if status:
        head.append(f"status: {status}")
    head.append(f"origin: {path.resolve().relative_to(ROOT).as_posix()}")
    dest.parent.mkdir(parents=True, exist_ok=True)
    tracked = subprocess.run(["git", "ls-files", "--error-unmatch", str(path)], cwd=ROOT, capture_output=True).returncode == 0
    if tracked:
        subprocess.run(["git", "mv", str(path), str(dest)], cwd=ROOT, check=True)
    else:
        path.rename(dest)
    write_text(dest, "---\n" + "\n".join(head) + "\n---\n" + body.lstrip("\n"))
    return dest


def cmd_import(a):
    d = _import_one(a.path, a.code, a.type, a.section, a.parent, a.status, a.order)
    print("→", d.relative_to(ROOT).as_posix())
    return 0


def cmd_import_dir(a):
    n = 0
    for f in sorted(Path(a.dir).glob("*.md")):
        if f.name.startswith("_") or f.name.lower() == "readme.md":
            continue
        m = re.search(a.pattern, f.name) if a.pattern else None
        tail = m.group(1) if m else re.sub(r"[^A-Za-z0-9]+", "-", f.stem).strip("-").upper()
        _import_one(f, f"{a.prefix}-{tail}", a.type, a.section, a.parent, a.status, None)
        n += 1
    print(f"Đã chuyển {n} tệp từ {a.dir}")
    return 0


def cmd_serve(a):
    import functools
    import http.server
    h = functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(SITE.parent))
    print(f"http://localhost:{a.port}/site/index.html   (Ctrl+C để dừng)")
    http.server.ThreadingHTTPServer(("127.0.0.1", a.port), h).serve_forever()


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("sync"); s.add_argument("-m", "--message", required=True); s.add_argument("--by", required=True)
    s.add_argument("--level", choices=["patch", "minor", "major"], default="minor"); s.add_argument("--dry-run", action="store_true")
    s.set_defaults(fn=cmd_sync)
    sub.add_parser("check").set_defaults(fn=cmd_check)
    sub.add_parser("build").set_defaults(fn=cmd_build)
    sub.add_parser("status").set_defaults(fn=cmd_status)
    s = sub.add_parser("history"); s.add_argument("code", nargs="?"); s.add_argument("-n", type=int, default=20); s.set_defaults(fn=cmd_history)
    s = sub.add_parser("approve"); s.add_argument("code", nargs="?"); s.add_argument("--all", action="store_true")
    s.add_argument("--by", required=True); s.add_argument("-m", "--message", default=""); s.set_defaults(fn=cmd_approve)
    s = sub.add_parser("import"); s.add_argument("path"); s.add_argument("--code", required=True); s.add_argument("--type", required=True)
    s.add_argument("--section", required=True); s.add_argument("--parent", default=""); s.add_argument("--status", default="")
    s.add_argument("--order", default=""); s.set_defaults(fn=cmd_import)
    s = sub.add_parser("import-dir"); s.add_argument("dir"); s.add_argument("--prefix", required=True); s.add_argument("--type", required=True)
    s.add_argument("--section", required=True); s.add_argument("--parent", default=""); s.add_argument("--status", default="")
    s.add_argument("--pattern", default=""); s.set_defaults(fn=cmd_import_dir)
    s = sub.add_parser("serve"); s.add_argument("--port", type=int, default=8771); s.set_defaults(fn=cmd_serve)
    a = ap.parse_args()
    if a.cmd == "approve" and not a.all and not a.code:
        ap.error("approve cần MÃ hoặc --all")
    sys.exit(a.fn(a) or 0)


if __name__ == "__main__":
    main()
