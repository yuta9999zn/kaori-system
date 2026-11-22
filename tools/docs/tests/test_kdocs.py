# -*- coding: utf-8 -*-
"""Kiểm thử công cụ kdocs. Chạy: python -m unittest discover -s tools/docs/tests"""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from kdocs import versions as V  # noqa: E402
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


if __name__ == "__main__":
    unittest.main()
