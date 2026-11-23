# -*- coding: utf-8 -*-
"""Kiểm thử công cụ kdocs. Chạy: python -m unittest discover -s tools/docs/tests"""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from kdocs import versions as V  # noqa: E402
from kdocs import inventory as INV  # noqa: E402
from kdocs.core import front_matter, natural, table  # noqa: E402
from kdocs.glossary import Glossary  # noqa: E402
from kdocs.mdhtml import Renderer  # noqa: E402

ITEMS = [
    {"term": "RLS", "en": "Row-Level Security", "vi": "lọc từng dòng"},
    {"term": "tenant", "en": "tenant", "vi": "khách hàng doanh nghiệp", "ci": True},
    {"term": "API gateway", "en": "API gateway", "vi": "cửa vào", "ci": True, "aliases": ["gateway"]},
    {"term": "API", "en": "Application Programming Interface", "vi": "giao diện lập trình"},
]


class GlossaryWrap(unittest.TestCase):
    def setUp(self):
        self.g = Glossary(ITEMS)

    def test_wraps_term_in_plain_text(self):
        out = self.g.wrap("<p>Bảng có RLS.</p>")
        self.assertIn('<span class="term" tabindex="0" data-term="RLS">RLS</span>', out)

    def test_capitalised_form_maps_to_the_same_entry(self):
        self.assertIn('data-term="tenant">Tenant</span>', self.g.wrap("<p>Tenant nào cũng vậy.</p>"))

    def test_longest_form_wins(self):
        out = self.g.wrap("<p>Qua API gateway rồi tới API.</p>")
        self.assertIn('data-term="API gateway">API gateway</span>', out)
        self.assertEqual(out.count('data-term="API"'), 1)

    def test_alias_points_at_the_main_term(self):
        self.assertIn('data-term="API gateway">gateway</span>', self.g.wrap("<p>gateway chặn.</p>"))

    def test_code_links_headings_and_diagrams_are_left_alone(self):
        html = ('<h2>RLS</h2><p><code>RLS</code> <a href="x">RLS</a></p>'
                '<div class="diagram"><pre class="mermaid">RLS</pre></div>')
        self.assertEqual(self.g.wrap(html), html)

    def test_no_match_inside_longer_words_or_paths(self):
        html = "<p>multi-tenant, RLS-x, /api/RLS, tenants</p>"
        self.assertEqual(self.g.wrap(html), html)

    def test_tag_attributes_are_never_touched(self):
        html = '<td title="RLS tenant">x</td>'
        self.assertEqual(self.g.wrap(html), html)

    def test_data_carries_english_and_vietnamese(self):
        self.assertEqual(self.g.data()["RLS"], {"en": "Row-Level Security", "vi": "lọc từng dòng"})


class Versions(unittest.TestCase):
    def test_bump(self):
        self.assertEqual(V.bump_version("0.1.0", "patch"), "0.1.1")
        self.assertEqual(V.bump_version("0.1.4", "minor"), "0.2.0")
        self.assertEqual(V.bump_version("1.2.3", "major"), "2.0.0")

    def _chain(self, n):
        entries = []
        for i in range(n):
            e = {"id": f"CHG-{i + 1:04d}", "at": "2026-11-22T10:00:00+07:00", "by": "t", "message": f"m{i}",
                 "docs": [], "prev": entries[-1]["hash"] if entries else ""}
            e["hash"] = V._entry_hash(e)
            entries.append(e)
        return entries

    def test_intact_chain_has_no_errors(self):
        self.assertEqual(V.chain_errors(self._chain(3)), [])

    def test_edited_entry_is_detected(self):
        c = self._chain(3)
        c[1]["message"] = "đã sửa"
        self.assertTrue(any("CHG-0002" in e for e in V.chain_errors(c)))

    def test_deleted_entry_is_detected(self):
        c = self._chain(3)
        del c[1]
        self.assertTrue(V.chain_errors(c))


class Core(unittest.TestCase):
    def test_front_matter(self):
        fm, body = front_matter('---\ncode: X-1\ntitle: "A: b"\n---\nThân\n')
        self.assertEqual(fm, {"code": "X-1", "title": "A: b"})
        self.assertEqual(body, "Thân\n")

    def test_natural_sort(self):
        self.assertEqual(sorted(["K-10", "K-2", "K-1"], key=natural), ["K-1", "K-2", "K-10"])

    def test_table_escapes_pipes(self):
        self.assertNotIn("a|b", table(["x"], [["a|b"]]))


class Refs(unittest.TestCase):
    def test_known_code_autolinks_and_unknown_stays_text(self):
        reg = {"k:K-13": {"kind": "k", "title": "Idempotency", "href": "INV.html#K-13"}}
        out = Renderer(reg, "X").render("Theo K-13 và K-99.")
        self.assertIn('href="INV.html#K-13"', out)
        self.assertNotIn("K-99</a>", out)

    def test_explicit_ref_to_missing_target_is_marked_broken(self):
        self.assertIn("ref broken", Renderer({}, "X").render("Xem [[page:NOPE]]."))


class Inventory(unittest.TestCase):
    """Sổ phiên bản: mức ghim đọc đúng, và mọi thay đổi so với mốc đều bị thấy."""

    def test_image_pin_levels(self):
        self.assertEqual(INV.image_pin("redis:7.2.4-alpine")[2], "exact")
        self.assertEqual(INV.image_pin("python:3.11-slim")[2], "partial")
        self.assertEqual(INV.image_pin("grafana/grafana:latest")[2], "none")
        self.assertEqual(INV.image_pin("swaggerapi/swagger-ui")[2], "none")
        self.assertEqual(INV.image_pin("localhost:5000/kaori")[2], "none", "cổng của registry không phải tag")
        self.assertEqual(INV.image_pin("node@sha256:" + "a" * 64)[2], "exact")

    def test_action_pin_levels(self):
        self.assertEqual(INV.action_pin("v6"), "partial")
        self.assertEqual(INV.action_pin("v4.2.1"), "exact")
        self.assertEqual(INV.action_pin("0" * 40), "exact")

    def test_requirement_lines(self):
        self.assertEqual(INV.parse_requirement("fastapi==0.115.5"), ("fastapi", "==0.115.5", "0.115.5", "exact"))
        self.assertEqual(INV.parse_requirement("uvicorn[standard]==0.32.1  # máy chủ")[3], "exact")
        self.assertEqual(INV.parse_requirement("pandas>=2.0,<3")[3], "partial")
        self.assertEqual(INV.parse_requirement("Requests")[0:1], ("requests",))
        self.assertEqual(INV.parse_requirement("Requests")[3], "none")
        self.assertIsNone(INV.parse_requirement("-r base.txt"))
        self.assertIsNone(INV.parse_requirement("# chỉ chú thích"))

    def test_diff_reports_bumps_additions_and_removals(self):
        old = {"rust|backend/Cargo.toml|axum": "0.8.4", "pip|a/requirements.txt|x": "1.0"}
        new = {"rust|backend/Cargo.toml|axum": "0.8.5", "npm|frontend/package.json|y": "2.0.0"}
        got = {c["key"]: (c["from"], c["to"]) for c in INV.diff(old, new)}
        self.assertEqual(got, {"rust|backend/Cargo.toml|axum": ("0.8.4", "0.8.5"),
                               "pip|a/requirements.txt|x": ("1.0", None),
                               "npm|frontend/package.json|y": (None, "2.0.0")})
        self.assertEqual(INV.describe(INV.diff(old, new)[1]), "x (a/requirements.txt): gỡ")
        self.assertEqual(INV.diff(old, dict(old)), [])
        self.assertEqual(INV.diff(None, new)[0]["key"], "*", "chưa có mốc: một dòng mốc đầu tiên")

    def test_the_repository_scan_finds_every_ecosystem(self):
        ecos = {i["ecosystem"] for i in INV.scan()}
        self.assertTrue({"rust", "npm", "pip", "docker", "github"} <= ecos, ecos)
        self.assertNotIn("maven", ecos, "dự án không dùng Java (BASE D11)")


if __name__ == "__main__":
    unittest.main()
