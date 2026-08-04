"""Tests cho bộ hồ sơ gọi vốn (mig 145) — phần thuần tính toán.

Trích claim bằng LLM và SWOT không test ở đây (cần Qwen sống); mọi thứ quyết
định nội dung báo cáo — đọc số, đối chiếu chéo, kiểm tra số học, chấm điểm —
đều thuần tuý nên test offline được hết.
"""
from __future__ import annotations

from ai_orchestrator.reasoning.dossier import contradictions as ct
from ai_orchestrator.reasoning.dossier import report as rp
from ai_orchestrator.reasoning.dossier.claims import Claim, normalise, parse_vn_number


def _claim(key, doc_kind, value_num=None, value_text="", unit="", doc_id=None):
    return Claim(key=key, doc_id=doc_id or f"doc-{doc_kind}", doc_kind=doc_kind,
                 value_num=value_num, value_text=value_text or str(value_num), unit=unit)


# ─────────────────────────── đọc số ─────────────────────────────────────
def test_parse_vn_number_multipliers():
    assert parse_vn_number("1,2 tỷ")[0] == 1_200_000_000
    assert parse_vn_number("500 triệu đồng") == (500_000_000, "VND")
    assert parse_vn_number("1.200.000.000đ") == (1_200_000_000, "VND")


def test_parse_vn_number_percent_and_usd():
    assert parse_vn_number("20%") == (20.0, "%")
    assert parse_vn_number("$250,000")[1] == "USD"


def test_parse_vn_number_decimal_separator_disambiguation():
    # VN: dấu phẩy là thập phân — 1.200.000,50 = một triệu hai trăm nghìn rưỡi.
    assert parse_vn_number("1.200.000,50")[0] == 1_200_000.50
    # EN: dấu chấm là thập phân.
    assert parse_vn_number("1,200,000.50")[0] == 1_200_000.50


def test_parse_vn_number_rejects_garbage():
    assert parse_vn_number("chưa cập nhật")[0] is None
    assert parse_vn_number("")[0] is None


def test_normalise_drops_unparseable_and_unknown_keys():
    rows = [
        {"key": "funding_ask", "value": "5 tỷ", "quote": "Kêu gọi 5 tỷ"},
        {"key": "funding_ask", "value": "6 tỷ"},          # trùng khoá → bỏ
        {"key": "revenue_last_year", "value": "chưa có"},  # không ra số → bỏ
        {"key": "khoa_la", "value": "123"},                # khoá lạ → bỏ
    ]
    out = normalise(rows, doc_id="d1", doc_kind="pitch_deck")
    assert [c.key for c in out] == ["funding_ask"]
    assert out[0].value_num == 5_000_000_000


# ─────────────────────────── đối chiếu chéo ─────────────────────────────
def test_cross_document_flags_revenue_mismatch():
    claims = [
        _claim("revenue_last_year", "pitch_deck", 5e9, "5 tỷ", "VND"),
        _claim("revenue_last_year", "financial_model", 3.2e9, "3,2 tỷ", "VND"),
    ]
    found = ct.cross_document(claims)
    assert len(found) == 1
    assert found[0]["type"] == "contradiction"
    assert found[0]["severity"] == "medium"   # lệch 36%
    assert "Pitch deck" in found[0]["message"]
    assert len(found[0]["sources"]) == 2


def test_cross_document_within_tolerance_is_silent():
    claims = [
        _claim("revenue_last_year", "pitch_deck", 5_000_000_000, "5 tỷ", "VND"),
        _claim("revenue_last_year", "financial_model", 5_050_000_000, "5,05 tỷ", "VND"),
    ]
    assert ct.cross_document(claims) == []


def test_cross_document_same_doc_not_compared():
    claims = [
        _claim("revenue_last_year", "pitch_deck", 5e9, doc_id="same"),
        _claim("revenue_last_year", "pitch_deck", 1e9, doc_id="same"),
    ]
    assert ct.cross_document(claims) == []


def test_currency_mismatch_is_unverifiable_not_contradiction():
    claims = [
        _claim("funding_ask", "pitch_deck", 250_000, "$250,000", "USD"),
        _claim("funding_ask", "term_sheet", 6e9, "6 tỷ", "VND"),
    ]
    found = ct.cross_document(claims)
    assert found[0]["type"] == "unverifiable"


def test_text_claim_mismatch_ignores_case_and_accents():
    same = [
        _claim("company_name", "charter_license", value_text="Công ty ABC"),
        _claim("company_name", "pitch_deck", value_text="cong ty abc"),
    ]
    assert ct.cross_document(same) == []
    diff = [
        _claim("company_name", "charter_license", value_text="Công ty ABC"),
        _claim("company_name", "pitch_deck", value_text="Công ty XYZ"),
    ]
    assert ct.cross_document(diff)[0]["type"] == "contradiction"


def test_legal_form_abbreviation_is_not_a_contradiction():
    """Điều lệ ghi "Cổ phần", deck ghi "CP" — vẫn một pháp nhân.

    Báo mâu thuẫn ở đây là mâu thuẫn GIẢ, thứ đắt hơn bỏ sót: founder đọc
    một lần thấy sai là không tin phần còn lại của báo cáo nữa.
    """
    for a, b in (
        ("Công ty Cổ phần Đồng Xanh", "Công ty CP Đồng Xanh"),
        ("Công ty TNHH Đồng Xanh", "Đồng Xanh Co., Ltd"),
        ("Công ty Cổ phần Đồng Xanh", "Đồng Xanh JSC"),
    ):
        claims = [
            _claim("company_name", "charter_license", value_text=a),
            _claim("company_name", "pitch_deck", value_text=b),
        ]
        assert ct.cross_document(claims) == [], f"{a!r} vs {b!r} không phải mâu thuẫn"

    # Tên riêng khác thật thì vẫn phải bắt — chuẩn hoá loại hình không được
    # nuốt luôn phần phân biệt.
    real_diff = [
        _claim("company_name", "charter_license", value_text="Công ty CP Đồng Xanh"),
        _claim("company_name", "cap_table", value_text="Công ty CP Đồng Xanh Holdings"),
    ]
    assert ct.cross_document(real_diff)[0]["type"] == "contradiction"


def test_date_claim_does_not_compare_as_token_set():
    """Ngày so theo THỨ TỰ, không theo tập — 05/07 và 07/05 phải khác nhau.

    Chốt lại ranh giới của nới lỏng ở test trên: tên công ty so theo tập từ,
    nhưng lẫn ngày/tháng đúng là thứ bộ hồ sơ hay sai và phải bắt được.
    """
    claims = [
        _claim("founded_date", "charter_license", value_text="05/07/2020"),
        _claim("founded_date", "pitch_deck", value_text="07/05/2020"),
    ]
    assert ct.cross_document(claims)[0]["type"] == "contradiction"


def test_vn_magnitude_implies_vnd_only_for_money_claims():
    """"8,5 tỷ" không kèm chữ "đồng" vẫn là tiền đồng — nhưng CHỈ với khoá tiền.

    Để đơn vị rỗng thì lớp đối chiếu coi nó CÙNG đơn vị với "USD 500,000" và
    báo lệch ~99,99% — mâu thuẫn giả kinh điển.

    Suy ở tầng normalise chứ không ở parse_vn_number: parser không biết claim
    thuộc loại gì, nên "1,2 nghìn khách hàng" cũng dính bội số tiếng Việt và
    bị gắn VND — nhãn sai đó chảy thẳng ra bảng số liệu người dùng đọc.
    """
    # Parser giữ nguyên tính thô: không có ký hiệu tiền thì không tự thêm.
    assert parse_vn_number("8,5 tỷ") == (8_500_000_000, "")
    assert parse_vn_number("500 triệu đồng") == (500_000_000, "VND")

    money = normalise([{"key": "charter_capital", "value": "2 tỷ"}],
                      doc_id="d1", doc_kind="charter_license")
    assert money[0].unit == "VND"

    # Khoá đếm cũng dùng bội số tiếng Việt — KHÔNG được gắn đơn vị tiền.
    count = normalise([{"key": "customer_count", "value": "1,2 nghìn"}],
                      doc_id="d1", doc_kind="pitch_deck")
    assert count[0].value_num == 1200
    assert count[0].unit == ""

    # Bội số tiếng Anh KHÔNG suy ra VND — tài liệu tiếng Anh có thể là USD.
    en = normalise([{"key": "funding_ask", "value": "2 million"}],
                   doc_id="d1", doc_kind="pitch_deck")
    assert en[0].unit == ""

    claims = [
        _claim("charter_capital", "charter_license", 2e9, "2 tỷ", "VND"),
        _claim("charter_capital", "cap_table", 500_000, "USD 500,000", "USD"),
    ]
    found = ct.cross_document(claims)
    assert found and found[0]["type"] == "unverifiable"


# ─────────────────────────── số học nội bộ ──────────────────────────────
def test_derived_equity_math_mismatch():
    claims = [
        _claim("funding_ask", "pitch_deck", 5e9, "5 tỷ", "VND"),
        _claim("pre_money_valuation", "pitch_deck", 20e9, "20 tỷ", "VND"),
        _claim("equity_offered_pct", "pitch_deck", 10, "10%", "%"),
    ]
    found = ct.derived_checks(claims)
    # 5/(20+5) = 20%, hồ sơ ghi 10% → mâu thuẫn nặng.
    assert len(found) == 1 and found[0]["severity"] == "high"
    assert "20.0%" in found[0]["message"]


def test_derived_equity_math_consistent_is_silent():
    claims = [
        _claim("funding_ask", "pitch_deck", 5e9, "5 tỷ", "VND"),
        _claim("pre_money_valuation", "pitch_deck", 20e9, "20 tỷ", "VND"),
        _claim("equity_offered_pct", "pitch_deck", 20, "20%", "%"),
    ]
    assert ct.derived_checks(claims) == []


def test_derived_cap_table_must_total_100():
    found = ct.derived_checks([_claim("cap_table_total_pct", "cap_table", 96, "96%", "%")])
    assert len(found) == 1 and found[0]["severity"] == "high"


def test_derived_runway_vs_cash_over_burn():
    claims = [
        _claim("cash_on_hand", "financial_model", 1.2e9, "1,2 tỷ", "VND"),
        _claim("burn_rate_monthly", "financial_model", 200e6, "200 triệu", "VND"),
        _claim("runway_months", "pitch_deck", 18, "18 tháng"),
    ]
    found = ct.derived_checks(claims)   # thực tế 6 tháng, hồ sơ ghi 18
    assert len(found) == 1 and found[0]["severity"] == "medium"


def test_derived_runrate_vs_monthly_revenue():
    claims = [
        _claim("monthly_revenue", "financial_model", 100e6, "100 triệu", "VND"),
        _claim("revenue_run_rate", "pitch_deck", 5e9, "5 tỷ", "VND"),
    ]
    assert len(ct.derived_checks(claims)) == 1   # 100tr × 12 = 1,2 tỷ ≠ 5 tỷ


def test_analyse_sorts_high_severity_first():
    claims = [
        _claim("cap_table_total_pct", "cap_table", 96, "96%", "%"),          # high
        _claim("company_name", "charter_license", value_text="Công ty ABC"),  # low
        _claim("company_name", "pitch_deck", value_text="Công ty XYZ"),
    ]
    found, _ = ct.analyse(claims)
    assert [f["severity"] for f in found] == ["high", "low"]


# ─────────────────────────── ráp báo cáo ────────────────────────────────
def _members(*kinds):
    return [{"doc_kind": k, "doc_id": f"doc-{k}"} for k in kinds]


def test_assemble_coverage_marks_missing_required():
    rep = rp.assemble(members=_members("pitch_deck", "cap_table"), claims=[], risks=[])
    assert rep["coverage"]["present_count"] == 2
    assert set(rep["coverage"]["missing_required"]) == {
        "business_plan", "financial_model", "charter_license"}
    # term_sheet không bắt buộc → không nằm trong missing_required
    assert "term_sheet" not in rep["coverage"]["missing_required"]


def test_assemble_gaps_named_for_each_missing_required_doc():
    rep = rp.assemble(members=_members("pitch_deck"), claims=[], risks=[])
    kinds = [g["kind"] for g in rep["gaps"]]
    assert kinds.count("missing_document") == 4
    # Không trích được claim nào → nói thẳng chứ không kết luận bừa (K-3).
    assert "no_claims" in kinds


def test_assemble_readiness_drops_with_gaps_and_contradictions():
    full = _members(*[k for k in ("pitch_deck", "business_plan", "financial_model",
                                  "charter_license", "cap_table")])
    clean = rp.assemble(members=full, claims=[_claim("team_size", "pitch_deck", 8, "8")],
                        risks=[])
    conflicted = rp.assemble(members=full, claims=[
        _claim("revenue_last_year", "pitch_deck", 5e9, "5 tỷ", "VND"),
        _claim("revenue_last_year", "financial_model", 1e9, "1 tỷ", "VND"),
    ], risks=[])
    assert clean["readiness"] == 1.0
    assert conflicted["readiness"] < clean["readiness"]
    assert 0.0 <= conflicted["readiness"] <= 1.0


def test_assemble_next_steps_lead_with_high_severity():
    rep = rp.assemble(members=_members("pitch_deck"), claims=[
        _claim("cap_table_total_pct", "cap_table", 90, "90%", "%"),
    ], risks=[])
    assert rep["next_steps"][0]["fixes"] == "contradiction"
    assert rep["next_steps"][0]["priority"] == 1
    # Việc bổ sung tài liệu thiếu vẫn có mặt, chỉ xếp sau.
    assert any(s["fixes"] == "coverage" for s in rep["next_steps"])


def test_assemble_reports_risks_high_first_and_caps_them():
    risks = [{"keyword": f"kw{i}", "severity": "medium", "snippet": ""} for i in range(40)]
    risks.append({"keyword": "trọng tài", "severity": "high", "snippet": ""})
    rep = rp.assemble(members=_members("pitch_deck"), claims=[], risks=risks)
    assert len(rep["risks"]) == 25
    assert rep["risks"][0]["severity"] == "high"
