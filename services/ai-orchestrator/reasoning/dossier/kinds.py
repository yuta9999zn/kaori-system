"""Bộ hồ sơ gọi vốn — the locked input contract (re-core 2026-08-03).

Đầu vào KHOÁ ở đúng 6 loại tài liệu tĩnh. "Tĩnh" nghĩa là: dùng một lần,
có bản mới thì thay hẳn bản cũ, hệ thống không dựng chuỗi thời gian và
không so tháng này với tháng trước. Thêm loại mới = sửa file này + CHECK
constraint ở mig 145, có chủ đích — không nhận bừa.

Claim keys là các con số/ngày mà một bộ hồ sơ gọi vốn hay mâu thuẫn với
chính nó. Chỉ những key nào ≥2 loại tài liệu cùng nói tới mới đáng trích:
key nào chỉ một tài liệu nắm thì không bao giờ đối chiếu chéo được.
"""
from __future__ import annotations

from dataclasses import dataclass, field


@dataclass(frozen=True)
class DocKind:
    key: str
    label_vi: str
    required: bool
    # Mục bắt buộc phải có bên trong tài liệu — dùng cho bản đồ hồ sơ (phần A).
    expected_sections: tuple[str, ...] = ()


DOC_KINDS: tuple[DocKind, ...] = (
    DocKind("pitch_deck", "Pitch deck", True,
            ("Vấn đề", "Giải pháp", "Thị trường", "Mô hình doanh thu",
             "Đội ngũ", "Số liệu hiện tại", "Kêu gọi đầu tư")),
    DocKind("business_plan", "Business plan / One-pager", True,
            ("Sản phẩm", "Khách hàng mục tiêu", "Cạnh tranh",
             "Kế hoạch tăng trưởng")),
    DocKind("financial_model", "Financial model / Bảng dự phóng", True,
            ("Doanh thu dự phóng", "Chi phí", "Dòng tiền", "Giả định")),
    DocKind("charter_license", "Điều lệ công ty + GPKD", True,
            ("Vốn điều lệ", "Ngành nghề kinh doanh", "Người đại diện")),
    DocKind("cap_table", "Cap table", True,
            ("Danh sách cổ đông", "Tỷ lệ sở hữu")),
    DocKind("term_sheet", "Term sheet / Hợp đồng cổ đông", False,
            ("Định giá", "Tỷ lệ chào bán", "Quyền ưu đãi")),
)

DOC_KIND_BY_KEY: dict[str, DocKind] = {k.key: k for k in DOC_KINDS}
REQUIRED_KINDS: tuple[str, ...] = tuple(k.key for k in DOC_KINDS if k.required)


@dataclass(frozen=True)
class ClaimKey:
    key: str
    label_vi: str
    # money = VND, number = đếm, percent = 0..100, date = ISO, text = chuỗi.
    kind: str
    # Sai lệch tương đối coi là "vẫn khớp" (số liệu làm tròn giữa các bản).
    tolerance: float = 0.05
    # Tài liệu nào thường nắm con số này (chỉ để gợi ý cho prompt).
    seen_in: tuple[str, ...] = field(default_factory=tuple)


CLAIM_KEYS: tuple[ClaimKey, ...] = (
    ClaimKey("revenue_last_year", "Doanh thu năm gần nhất", "money", 0.02,
             ("pitch_deck", "business_plan", "financial_model")),
    ClaimKey("revenue_run_rate", "Doanh thu chạy theo năm (ARR/run-rate)", "money", 0.02,
             ("pitch_deck", "financial_model")),
    ClaimKey("monthly_revenue", "Doanh thu tháng gần nhất", "money", 0.02,
             ("pitch_deck", "financial_model")),
    ClaimKey("customer_count", "Số khách hàng", "number", 0.0,
             ("pitch_deck", "business_plan")),
    ClaimKey("team_size", "Quy mô đội ngũ", "number", 0.0,
             ("pitch_deck", "business_plan", "charter_license")),
    ClaimKey("funding_ask", "Số tiền kêu gọi", "money", 0.02,
             ("pitch_deck", "business_plan", "term_sheet")),
    ClaimKey("pre_money_valuation", "Định giá trước đầu tư", "money", 0.02,
             ("pitch_deck", "term_sheet")),
    ClaimKey("equity_offered_pct", "Tỷ lệ cổ phần chào bán", "percent", 0.01,
             ("pitch_deck", "term_sheet", "cap_table")),
    ClaimKey("charter_capital", "Vốn điều lệ", "money", 0.0,
             ("charter_license", "cap_table")),
    ClaimKey("founder_equity_pct", "Tỷ lệ sở hữu của founder", "percent", 0.01,
             ("cap_table", "term_sheet")),
    ClaimKey("cap_table_total_pct", "Tổng tỷ lệ sở hữu trong cap table", "percent", 0.01,
             ("cap_table",)),
    ClaimKey("burn_rate_monthly", "Chi phí đốt mỗi tháng", "money", 0.05,
             ("financial_model", "pitch_deck")),
    ClaimKey("cash_on_hand", "Tiền mặt hiện có", "money", 0.05,
             ("financial_model",)),
    ClaimKey("runway_months", "Số tháng còn sống được", "number", 0.10,
             ("pitch_deck", "financial_model")),
    ClaimKey("market_size", "Quy mô thị trường", "money", 0.05,
             ("pitch_deck", "business_plan")),
    ClaimKey("founded_date", "Ngày thành lập", "date", 0.0,
             ("charter_license", "pitch_deck")),
    ClaimKey("company_name", "Tên công ty", "text", 0.0,
             ("charter_license", "pitch_deck", "cap_table")),
)

CLAIM_KEY_BY_KEY: dict[str, ClaimKey] = {c.key: c for c in CLAIM_KEYS}
