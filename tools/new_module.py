#!/usr/bin/env python3
"""Sinh một module nghiệp vụ mới từ module mẫu (BASE mục 10, B5b).

    python tools/new_module.py <tên> [--entity <số ít>] [--plural <số nhiều>]
                                     [--title "<tên tiếng Việt>"] [--code <MÃ>] [--dry-run]

Ví dụ: `python tools/new_module.py crm --entity contact --title "Quản lý khách hàng"`
sinh crate `kaori-mod-crm` với bảng `crm_contacts`, route `/crm/contacts`, quyền
`crm.read`/`crm.write`, đăng ký vào `kaori-server`, và khung tài liệu
`docs/source/data/modules/CRM.json`.

Lệnh CHÉP chính module mẫu `backend/modules/sample` rồi đổi tên, nên module mới
có ngay mọi thứ module mẫu có và đã được kiểm (cách ly tenant, chống gửi trùng,
nhật ký kiểm toán, lỗi RFC 7807, đặc tả OpenAPI, kiểm thử N3). Phần nghiệp vụ
viết tiếp vào `src/routes.rs`, `src/repo.rs` và migration.

Lệnh từ chối khi tên sai quy ước của sổ đăng ký, trùng tên dành cho nền, hay
module đã có; không ghi gì khi có lỗi. Trang frontend chưa sinh: khuôn trang
module thêm vào ở B6, khi giao diện đã gọi `kaori-server`.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BACKEND = ROOT / "backend"
SAMPLE = BACKEND / "modules" / "sample"
REGISTRY_RS = BACKEND / "crates" / "kaori-server" / "src" / "modules.rs"
SERVER_TOML = BACKEND / "crates" / "kaori-server" / "Cargo.toml"
KIT_RS = BACKEND / "crates" / "kaori-module" / "src" / "lib.rs"
DOCS_MODULES = ROOT / "docs" / "source" / "data" / "modules"

NAME_RE = re.compile(r"^[a-z][a-z0-9]{1,30}$")
REGISTER_MARK = "// new-module: thêm module ở đây"
TOML_MARK = "# Module nghiệp vụ đã đăng ký (src/modules.rs)."

# Câu riêng của module mẫu, thay bằng câu của module mới (chuỗi phải khớp nguyên văn:
# module mẫu đổi thì kiểm thử của lệnh này đỏ, nhắc sửa cả hai).
SAMPLE_HEADER = (
    "//! Module mẫu `sample` (BASE B5): danh sách mục có tên, ghi chú, trạng thái.\n"
    "//!\n"
    "//! Đây là khuôn của `tools/new-module`: lệnh đó chép crate này và đổi tên.\n"
    "//! Mọi thứ ở đây là việc module mới nào cũng có; phần nghiệp vụ viết thêm vào\n"
    "//! `routes.rs` và `repo.rs`.\n"
)
SAMPLE_TITLE = '"Module mẫu của bộ dựng module"'
SAMPLE_DESCRIPTION = (
    'description = "Module mẫu của bộ dựng module (BASE B5): danh sách mục có tên, ghi chú, trạng thái. '
    'Là khuôn cho `tools/new-module`."'
)


class Fail(Exception):
    pass


def pascal(s: str) -> str:
    return s[:1].upper() + s[1:]


def reserved() -> set[str]:
    """Tên dành cho nền, đọc thẳng từ `kaori-module` để chỉ có một nguồn."""
    text = KIT_RS.read_text(encoding="utf-8")
    m = re.search(r"const RESERVED: \[&str; \d+\] = \[(.*?)\];", text, re.S)
    if not m:
        raise Fail("không đọc được danh sách RESERVED trong kaori-module/src/lib.rs")
    return set(re.findall(r'"([a-z0-9]+)"', m.group(1)))


def module_versions() -> set[int]:
    out = set()
    for f in (BACKEND / "modules").glob("*/migrations/*.sql"):
        m = re.match(r"^(\d+)_", f.name)
        if m:
            out.add(int(m.group(1)))
    return out


def timestamp(taken: set[int], now: dt.datetime) -> int:
    v = int(now.strftime("%Y%m%d%H%M%S"))
    while v in taken:
        v += 1
    return v


def rename(text: str, name: str, entity: str, plural: str) -> str:
    # Thứ tự quan trọng: chuỗi dài trước, rồi tên module, rồi tên thực thể.
    pairs = [
        ("kaori-mod-sample", f"kaori-mod-{name}"),
        ("kaori_mod_sample", f"kaori_mod_{name}"),
        ("Module mẫu", "Module"),
        ("mục mẫu", "mục"),
        ("SAMPLE", name.upper()),
        ("Sample", pascal(name)),
        ("sample", name),
        ("ITEM", entity.upper()),
        ("Items", pascal(plural)),
        ("items", plural),
        ("Item", pascal(entity)),
        ("item", entity),
    ]
    for a, b in pairs:
        text = text.replace(a, b)
    return text


def plan(name: str, entity: str, plural: str, title: str, code: str, now: dt.datetime) -> dict[Path, str]:
    """Mọi tệp sẽ ghi (đường dẫn → nội dung). Không ghi gì cả."""
    if not NAME_RE.match(name):
        raise Fail(f"tên `{name}` phải dạng [a-z][a-z0-9]{{1,30}}")
    if name in reserved():
        raise Fail(f"tên `{name}` dành cho nền")
    for label, v in (("--entity", entity), ("--plural", plural)):
        if not NAME_RE.match(v):
            raise Fail(f"{label} `{v}` phải dạng [a-z][a-z0-9]{{1,30}}")
    if entity == plural:
        raise Fail("--entity và --plural phải khác nhau")
    if not re.match(r"^[A-Z][A-Z0-9]{1,20}$", code):
        raise Fail(f"mã tài liệu `{code}` phải dạng [A-Z][A-Z0-9]{{1,20}}")
    target = BACKEND / "modules" / name
    if target.exists():
        raise Fail(f"đã có {target.relative_to(ROOT).as_posix()}")
    doc = DOCS_MODULES / f"{code}.json"
    if doc.exists():
        raise Fail(f"đã có tài liệu {doc.relative_to(ROOT).as_posix()}")

    out: dict[Path, str] = {}
    version = timestamp(module_versions(), now)
    for src in sorted(SAMPLE.rglob("*")):
        rel = src.relative_to(SAMPLE)
        if src.is_dir() or rel.parts[0] == "target":
            continue
        text = src.read_text(encoding="utf-8")
        if rel.as_posix() == "src/lib.rs":
            if SAMPLE_HEADER not in text or SAMPLE_TITLE not in text:
                raise Fail("phần đầu src/lib.rs của module mẫu đã đổi: sửa SAMPLE_HEADER/SAMPLE_TITLE trong lệnh này")
            text = text.replace(
                SAMPLE_HEADER,
                f"//! Module `{name}` ({title}). Sinh bằng `tools/new-module` từ module mẫu;\n"
                "//! phần nghiệp vụ viết tiếp vào `routes.rs`, `repo.rs` và migration.\n",
            )
            text = text.replace(SAMPLE_TITLE, json.dumps(title, ensure_ascii=False))
        if rel.as_posix() == "Cargo.toml":
            if SAMPLE_DESCRIPTION not in text:
                raise Fail("mô tả trong Cargo.toml của module mẫu đã đổi: sửa SAMPLE_DESCRIPTION trong lệnh này")
            text = text.replace(SAMPLE_DESCRIPTION, f"description = {json.dumps(title, ensure_ascii=False)}")
        text = rename(text, name, entity, plural)
        if rel.parts[0] == "migrations":
            rel = Path("migrations") / f"{version}_{name}_{plural}.sql"
        else:
            rel = Path(rename(rel.as_posix(), name, entity, plural))
        out[target / rel] = text

    reg = REGISTRY_RS.read_text(encoding="utf-8")
    if REGISTER_MARK not in reg:
        raise Fail(f"không thấy dấu `{REGISTER_MARK}` trong {REGISTRY_RS.relative_to(ROOT).as_posix()}")
    line = next(l for l in reg.splitlines() if REGISTER_MARK in l)
    indent = line[: len(line) - len(line.lstrip())]
    out[REGISTRY_RS] = reg.replace(line, f"{line}\n{indent}Box::new(kaori_mod_{name}::{pascal(name)}),", 1)

    toml = SERVER_TOML.read_text(encoding="utf-8")
    if TOML_MARK not in toml:
        raise Fail(f"không thấy dấu `{TOML_MARK}` trong {SERVER_TOML.relative_to(ROOT).as_posix()}")
    out[SERVER_TOML] = toml.replace(
        TOML_MARK, f'{TOML_MARK}\nkaori-mod-{name} = {{ path = "../../modules/{name}" }}', 1
    )

    rs = f"backend/modules/{name}/src/routes.rs"
    out[doc] = json.dumps(
        {
            "code": code,
            "name": title,
            "name_en": "",
            "description": f"Module `{name}` sinh từ module mẫu. Viết mô tả nghiệp vụ ở đây.",
            "purpose": "",
            "scope_in": [],
            "scope_out": [],
            "actors": [
                {"role": "MANAGER, OPERATOR", "can": f"Tạo, sửa, xoá {plural} (`{name}.write`)"},
                {"role": "ANALYST, VIEWER", "can": f"Xem {plural} (`{name}.read`)"},
            ],
            "process": [],
            "requirements": [
                {
                    "code": f"FR-{code}-001",
                    "title": f"Danh sách và chi tiết {plural}",
                    "description": f"Hệ thống phải trả danh sách {plural} của pháp nhân đang làm việc, mới nhất trước, "
                    f"phân trang theo con trỏ, qua GET /api/v1/{name}/{plural} và GET /api/v1/{name}/{plural}/{{id}}.",
                    "priority": "Must",
                    "status": "Đã có",
                    "source": rs,
                },
                {
                    "code": f"FR-{code}-002",
                    "title": f"Tạo, sửa, xoá {entity}",
                    "description": f"Hệ thống phải cho MANAGER, OPERATOR tạo, sửa, xoá {entity}; mỗi thao tác ghi "
                    "nhật ký kiểm toán trong cùng giao dịch và chống gửi trùng.",
                    "priority": "Must",
                    "status": "Đã có",
                    "source": rs,
                },
            ],
            "rules": [
                {
                    "code": f"RULE-{code}-01",
                    "rule": f"Người dùng chỉ thấy và sửa {plural} của pháp nhân đang làm việc; {entity} của khách khác trả 404.",
                    "source": f"backend/modules/{name}/src/repo.rs",
                },
            ],
            "use_cases": [],
            "screens": [],
            "api_tags": [],
            "tables": [],
            "open_questions": ["Phần nghiệp vụ của module chưa viết: thay danh sách mục mẫu bằng dữ liệu thật."],
        },
        ensure_ascii=False,
        indent=2,
    ) + "\n"
    return out


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description="Sinh module nghiệp vụ mới từ module mẫu (BASE mục 10).")
    ap.add_argument("name")
    ap.add_argument("--entity", default="item", help="tên thực thể số ít, mặc định item")
    ap.add_argument("--plural", help="số nhiều, mặc định <entity>s")
    ap.add_argument("--title", help="tên tiếng Việt của module")
    ap.add_argument("--code", help="mã tài liệu, mặc định tên viết hoa")
    ap.add_argument("--dry-run", action="store_true", help="chỉ in danh sách tệp sẽ ghi")
    a = ap.parse_args(argv)
    try:
        files = plan(
            a.name,
            a.entity,
            a.plural or f"{a.entity}s",
            a.title or f"Module {a.name}",
            a.code or a.name.upper(),
            dt.datetime.now(dt.timezone.utc),
        )
    except Fail as e:
        print(f"new-module: {e}", file=sys.stderr)
        return 1
    for p in files:
        print(("sẽ ghi " if a.dry_run else "ghi ") + p.relative_to(ROOT).as_posix())
    if a.dry_run:
        return 0
    for p, text in files.items():
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8", newline="\n")
    print(
        "\nXong. Bước tiếp theo:\n"
        f"  cd backend && cargo test -p kaori-mod-{a.name} -- --include-ignored   (cần biến KAORI_TEST_*)\n"
        "  cargo run -q -p kaori-server -- openapi --out ../docs/api-specs/kaori.openapi.json\n"
        "  cd ../frontend && npm run gen:api\n"
        '  cd .. && python tools/docs/kdocs.py sync -m "Thêm module ..." --by "<tên>"'
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
