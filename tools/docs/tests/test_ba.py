# -*- coding: utf-8 -*-
"""Kiểm thử phần đối chiếu dữ liệu nghiệp vụ với repo. Chạy: python -m unittest discover -s tools/docs/tests"""
import sys
import types
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from kdocs import ba  # noqa: E402
from kdocs import macros_ba as M  # noqa: E402


def model(module, **over):
    """Mô hình tối thiểu: một phân hệ, một endpoint, một bảng, một trang."""
    m = types.SimpleNamespace()
    m.modules = [module]
    m.module_by = {module["code"]: module}
    m.apis = over.get("apis", [{"method": "GET", "path": "/pipelines/{run_id}", "tag": "Pipelines", "summary": "", "service_label": "x"}])
    m.entities = over.get("entities", {"pipeline_runs": {"name": "pipeline_runs", "rls": True, "columns": [], "pk": ["run_id"], "fks": []}})
    m.routes = over.get("routes", {"/p2/pipelines"})
    m.db = {name: [] for name in ba.DATABASES}
    return m


def good():
    return {
        "code": "DATA", "name": "Dữ liệu",
        "requirements": [{"code": "FR-DATA-001", "title": "Tải tệp", "status": "Đã có", "source": "API: GET /api/v1/pipelines/{id}"}],
        "rules": [{"code": "RULE-DATA-01", "rule": "Bronze chỉ ghi thêm", "source": "tools/docs/kdocs.py"}],
        "use_cases": [{"code": "UC-DATA-01", "name": "Tải tệp", "actor": "MANAGER", "goal": "đưa tệp lên", "main": ["chọn tệp", "bấm tải"],
                       "alt": ["AF-01: tệp trùng → dùng lại lần chạy cũ"], "exceptions": ["EX-01: tệp quá lớn → báo lỗi 400"],
                       "postconditions": "Có lần chạy mới", "requirements": ["FR-DATA-001"], "screens": ["/p2/pipelines"]}],
        "screens": [{"route": "/p2/pipelines", "name": "Danh sách", "state": "wired", "apis": ["GET /pipelines/{run_id}"], "code": "SRD-DATA-1"}],
        "tables": ["pipeline_runs"], "api_tags": ["Pipelines"],
    }


class DataErrors(unittest.TestCase):
    def errs(self, mutate):
        mod = good()
        mutate(mod)
        return ba.data_errors(model(mod))

    def test_consistent_data_has_no_errors(self):
        self.assertEqual(ba.data_errors(model(good())), [])

    def test_source_file_must_exist(self):
        e = self.errs(lambda m: m["rules"][0].update(source="services/khong/co.py"))
        self.assertTrue(any("nguồn không tồn tại" in x for x in e), e)

    def test_source_api_must_be_in_openapi(self):
        e = self.errs(lambda m: m["requirements"][0].update(source="API: POST /pipelines/khong-co"))
        self.assertTrue(any("không có trong OpenAPI" in x for x in e), e)

    def test_auth_service_endpoints_are_not_checked_against_openapi(self):
        e = self.errs(lambda m: m["requirements"][0].update(source="API: POST /auth/login"))
        self.assertEqual(e, [])

    def test_screen_route_must_be_a_real_page(self):
        e = self.errs(lambda m: m["screens"][0].update(route="/p2/khong-co"))
        self.assertTrue(any("không phải trang" in x for x in e), e)

    def test_use_case_screen_must_be_a_real_page(self):
        e = self.errs(lambda m: m["use_cases"][0].update(screens=["/p2/khong-co"]))
        self.assertTrue(any("UC-DATA-01" in x and "không phải trang" in x for x in e), e)

    def test_table_and_tag_must_exist(self):
        e = self.errs(lambda m: m.update(tables=["bang_ao"], api_tags=["Tag ảo"]))
        self.assertTrue(any("bang_ao" in x for x in e) and any("Tag ảo" in x for x in e), e)

    def test_use_case_can_only_cite_requirements_of_its_module(self):
        e = self.errs(lambda m: m["use_cases"][0].update(requirements=["FR-DATA-999"]))
        self.assertTrue(any("FR-DATA-999" in x for x in e), e)

    def test_codes_must_follow_the_module_pattern_and_be_unique(self):
        e = self.errs(lambda m: m["requirements"].append({"code": "FR-DATA-001", "status": "Đã có", "source": "tools/docs/kdocs.py"}))
        self.assertTrue(any("trùng" in x for x in e), e)
        e = self.errs(lambda m: m["requirements"][0].update(code="FR-OTHER-001"))
        self.assertTrue(any("sai khuôn" in x for x in e), e)

    def test_status_and_state_are_closed_lists(self):
        e = self.errs(lambda m: (m["requirements"][0].update(status="Xong"), m["screens"][0].update(state="done")))
        self.assertTrue(any("status" in x for x in e) and any("state" in x for x in e), e)


class NormApi(unittest.TestCase):
    def test_prefix_query_and_parameter_names_are_normalised(self):
        self.assertEqual(ba.norm_api("GET /api/v1/pipelines/{run_id}?limit=5"), ("GET", "/pipelines/{}"))
        self.assertEqual(ba.norm_api("POST /upload/"), ("POST", "/upload"))
        self.assertIsNone(ba.norm_api("pipelines"))


class Macros(unittest.TestCase):
    def setUp(self):
        self.ctx = types.SimpleNamespace(m=model(good()))

    def test_test_cases_come_from_use_case_flows(self):
        out = M.test_cases(self.ctx, {}, {"module": "DATA"})
        self.assertIn("TC-DATA-01-MAIN", out)
        self.assertIn("TC-DATA-01-AF01", out)
        self.assertIn("TC-DATA-01-EX01", out)
        self.assertIn("báo lỗi 400", out)            # kết quả mong đợi lấy từ vế sau dấu →

    def test_traceability_flags_a_requirement_without_use_case(self):
        mod = good()
        mod["requirements"].append({"code": "FR-DATA-002", "title": "Xuất tệp", "status": "Chưa có", "source": "tools/docs/kdocs.py"})
        out = M.traceability(types.SimpleNamespace(m=model(mod)), {}, {"module": "DATA"})
        self.assertIn("chưa có use case", out)
        self.assertIn("UC-DATA-01", out)

    def test_coverage_lists_what_no_module_claims(self):
        m = model(good(), routes={"/p2/pipelines", "/p2/orphan"})
        m.apis.append({"method": "GET", "path": "/x", "tag": "Orphan", "summary": "", "service_label": "x"})
        ctx = types.SimpleNamespace(m=m)
        self.assertIn("/p2/orphan", M.coverage(ctx, {}, {"kind": "routes"}))
        self.assertIn("Orphan", M.coverage(ctx, {}, {"kind": "tags"}))


if __name__ == "__main__":
    unittest.main()
