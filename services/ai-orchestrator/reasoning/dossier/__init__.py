"""Bộ hồ sơ gọi vốn — đọc CẢ BỘ tài liệu và bắt mâu thuẫn chéo.

Lõi sản phẩm sau lần re-core 2026-08-03 (chân dung: founder startup gọi vốn).
Xem :mod:`kinds` cho hợp đồng đầu vào đã khoá, :mod:`contradictions` cho phần
đối chiếu, :mod:`report` cho báo cáo A-F.
"""
from .kinds import CLAIM_KEYS, DOC_KINDS, DOC_KIND_BY_KEY, REQUIRED_KINDS
from .claims import Claim, extract_claims, parse_vn_number
from .contradictions import analyse, cross_document, derived_checks
from .report import assemble, build_report

__all__ = [
    "CLAIM_KEYS", "DOC_KINDS", "DOC_KIND_BY_KEY", "REQUIRED_KINDS",
    "Claim", "extract_claims", "parse_vn_number",
    "analyse", "cross_document", "derived_checks",
    "assemble", "build_report",
]
