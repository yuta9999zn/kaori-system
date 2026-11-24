"""Kiểm thử lệnh sinh module (tools/new_module.py). Chỉ dựng kế hoạch, không ghi tệp.

Chạy: python -m unittest discover -s tools/tests -p "test_*.py"
CI còn sinh thật một module và chạy kiểm thử của nó (.github/workflows/backend.yml).
"""

import datetime as dt
import json
import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import new_module as nm  # noqa: E402

NOW = dt.datetime(2026, 11, 24, 1, 2, 3, tzinfo=dt.timezone.utc)


def plan(**kw):
    args = {"name": "crm", "entity": "contact", "plural": "contacts", "title": "Quản lý khách hàng", "code": "CRM"}
    args.update(kw)
    return nm.plan(args["name"], args["entity"], args["plural"], args["title"], args["code"], NOW)


def rel(p):
    return p.relative_to(nm.ROOT).as_posix()


class NewModuleTest(unittest.TestCase):
    def test_refuses_names_the_registry_would_refuse(self):
        for kw, why in [
            ({"name": "Crm"}, "phải dạng"),
            ({"name": "c"}, "phải dạng"),
            ({"name": "crm_x"}, "phải dạng"),
            ({"name": "user"}, "dành cho nền"),
            ({"name": "audit"}, "dành cho nền"),
            ({"name": "sample"}, "đã có"),
            ({"entity": "Contact"}, "--entity"),
            ({"plural": "contact"}, "phải khác nhau"),
            ({"code": "crm"}, "mã tài liệu"),
        ]:
            with self.subTest(kw=kw):
                with self.assertRaises(nm.Fail) as e:
                    plan(**kw)
                self.assertIn(why, str(e.exception))

    def test_the_module_is_the_sample_renamed_with_nothing_of_the_sample_left(self):
        files = plan()
        mod = {rel(p): t for p, t in files.items() if rel(p).startswith("backend/modules/crm/")}
        self.assertEqual(
            sorted(mod),
            [
                "backend/modules/crm/Cargo.toml",
                "backend/modules/crm/migrations/20261124010203_crm_contacts.sql",
                "backend/modules/crm/src/lib.rs",
                "backend/modules/crm/src/repo.rs",
                "backend/modules/crm/src/routes.rs",
                "backend/modules/crm/tests/crm.rs",
            ],
        )
        for path, text in mod.items():
            with self.subTest(path=path):
                self.assertIsNone(
                    re.search(r"(?i)sample|\bitems?\b|module mẫu |mục mẫu", text), "còn sót chữ của module mẫu"
                )
        self.assertIn('name = "kaori-mod-crm"', mod["backend/modules/crm/Cargo.toml"])
        self.assertIn('description = "Quản lý khách hàng"', mod["backend/modules/crm/Cargo.toml"])
        lib = mod["backend/modules/crm/src/lib.rs"]
        self.assertIn('"Quản lý khách hàng"', lib)
        self.assertIn('"crm.read"', lib)
        self.assertIn("pub struct Crm;", lib)
        routes = mod["backend/modules/crm/src/routes.rs"]
        self.assertIn('path = "/crm/contacts/{id}"', routes)
        self.assertIn('operation_id = "crm_create_contact"', routes)
        self.assertIn('"CRM.CONTACT_NOT_FOUND"', routes)
        self.assertIn("#[schema(as = CrmStatus)]", mod["backend/modules/crm/src/repo.rs"])
        self.assertIn("CREATE TABLE crm_contacts", mod["backend/modules/crm/migrations/20261124010203_crm_contacts.sql"])

    def test_the_module_is_registered_in_the_server(self):
        files = plan()
        reg = files[nm.REGISTRY_RS]
        self.assertIn(f"{nm.REGISTER_MARK}\n        Box::new(kaori_mod_crm::Crm),", reg)
        self.assertIn("Box::new(kaori_mod_sample::Sample)", reg, "module cũ còn nguyên")
        self.assertIn('kaori-mod-crm = { path = "../../modules/crm" }', files[nm.SERVER_TOML])

    def test_the_doc_skeleton_follows_the_codes_kdocs_checks(self):
        doc = json.loads(plan()[nm.DOCS_MODULES / "CRM.json"])
        self.assertEqual((doc["code"], doc["name"]), ("CRM", "Quản lý khách hàng"))
        for r in doc["requirements"]:
            self.assertRegex(r["code"], r"^FR-CRM-\d{3}$")
            self.assertIn(r["status"], ("Đã có", "Một phần", "Chưa có", "Hoãn"))
        for r in doc["rules"]:
            self.assertRegex(r["code"], r"^RULE-CRM-\d{2}$")
        self.assertEqual((doc["screens"], doc["tables"], doc["api_tags"]), ([], [], []))

    def test_a_taken_migration_timestamp_moves_to_the_next_second(self):
        self.assertEqual(nm.timestamp({20261124010203}, NOW), 20261124010204)
        self.assertEqual(nm.timestamp(set(), NOW), 20261124010203)


if __name__ == "__main__":
    unittest.main()
