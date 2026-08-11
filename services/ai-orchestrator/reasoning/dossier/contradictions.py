"""Đối chiếu chéo cả bộ hồ sơ — điểm khác biệt của sản phẩm.

Hai lớp kiểm tra, cả hai đều THUẦN TÍNH TOÁN (không LLM) nên kết quả tái lập
được và không bịa:

1. ``cross_document`` — cùng một khoá nhưng hai tài liệu ghi hai con số khác
   nhau (deck ghi doanh thu 5 tỷ, financial model ghi 3,2 tỷ).
2. ``derived_checks`` — số trong cùng bộ hồ sơ tự mâu thuẫn về mặt số học
   (gọi 5 tỷ cho 10% nhưng định giá pre-money lại ghi 20 tỷ; cap table cộng
   không ra 100%; runway không khớp tiền mặt chia burn).

Lớp 2 mới là thứ nhà đầu tư soi ra trong 10 phút, và là thứ công cụ đọc
từng-file-một không bao giờ thấy.

Khi hai con số khác ĐƠN VỊ (VND vs USD) thì KHÔNG kết luận mâu thuẫn — trả
về ``unverifiable`` để báo cáo xếp vào phần "chưa đủ căn cứ" (K-3).
"""
from __future__ import annotations

import re
import unicodedata

from .kinds import CLAIM_KEY_BY_KEY, DOC_KIND_BY_KEY

# Ngưỡng phân mức cho sai lệch tương đối.
_HIGH, _MEDIUM = 0.50, 0.20


def _label(key: str) -> str:
    spec = CLAIM_KEY_BY_KEY.get(key)
    return spec.label_vi if spec else key


def _kind_label(doc_kind: str) -> str:
    k = DOC_KIND_BY_KEY.get(doc_kind)
    return k.label_vi if k else doc_kind


def _source(claim) -> dict:
    return {
        "doc_id": claim.doc_id,
        "doc_kind": claim.doc_kind,
        "doc_kind_label": _kind_label(claim.doc_kind),
        "value_text": claim.value_text,
        "quote": claim.quote,
    }


def _severity(rel: float) -> str:
    if rel > _HIGH:
        return "high"
    if rel > _MEDIUM:
        return "medium"
    return "low"


# Loại hình doanh nghiệp viết được nhiều kiểu mà vẫn là MỘT pháp nhân:
# "Công ty CP Đồng Xanh" và "Công ty Cổ phần Đồng Xanh" khác nhau từng chữ
# nhưng giống nhau về nghĩa. So thô là báo mâu thuẫn — mâu thuẫn giả kiểu này
# đắt hơn bỏ sót, vì founder mất niềm tin ngay lần đọc đầu. Quy về một dạng
# rồi mới so; tên riêng phía sau khác thật thì vẫn bắt được.
_LEGAL_FORM_ALIASES: tuple[tuple[str, str], ...] = (
    (r"\bcong ty co phan\b", "cp"), (r"\bcty co phan\b", "cp"),
    (r"\bco phan\b", "cp"), (r"\bjsc\b", "cp"),
    (r"\bjoint stock company\b", "cp"),
    (r"\bcong ty tnhh\b", "tnhh"), (r"\bcty tnhh\b", "tnhh"),
    (r"\btrach nhiem huu han\b", "tnhh"), (r"\bco ltd\b", "tnhh"),
    (r"\bltd\b", "tnhh"), (r"\bllc\b", "tnhh"),
    (r"\bmot thanh vien\b", "mtv"),
    # Chữ chung không mang thông tin phân biệt — bỏ hẳn.
    (r"\bcong ty\b", ""), (r"\bcty\b", ""), (r"\bcompany\b", ""),
    (r"\bcorporation\b", ""), (r"\bcorp\b", ""), (r"\binc\b", ""),
)


def _norm_text(s: str) -> str:
    """Bỏ dấu + gộp ký tự lạ. Giữ NGUYÊN thứ tự chữ — dùng cho claim kiểu ngày."""
    s = unicodedata.normalize("NFKD", str(s or "").casefold())
    s = "".join(c for c in s if not unicodedata.combining(c))
    return re.sub(r"[^a-z0-9]+", " ", s).strip()


def _norm_entity(s: str) -> frozenset[str]:
    """Chuẩn hoá tên pháp nhân → TẬP từ, để so bằng nhau bất kể thứ tự.

    Cần tập chứ không phải chuỗi vì tiếng Việt đặt loại hình trước tên
    ("Công ty TNHH Đồng Xanh") còn tiếng Anh đặt sau ("Đồng Xanh Co., Ltd").
    Chỉ dùng cho claim kiểu ``text``; claim kiểu ``date`` KHÔNG được so kiểu
    này vì "05/07/2026" và "07/05/2026" cùng tập số nhưng là hai ngày.
    """
    s = _norm_text(s)
    for pattern, repl in _LEGAL_FORM_ALIASES:
        s = re.sub(pattern, repl, s)
    return frozenset(s.split())


def _fmt(value: float, unit: str) -> str:
    if unit == "%":
        return f"{value:g}%"
    if value >= 1e9:
        return f"{value / 1e9:g} tỷ"
    if value >= 1e6:
        return f"{value / 1e6:g} triệu"
    return f"{value:g}"


# --------------------------------------------------------------------------
# 1 — cùng khoá, khác tài liệu
# --------------------------------------------------------------------------
def cross_document(claims: list) -> list[dict]:
    """So từng cặp claim cùng khoá đến từ HAI tài liệu khác nhau."""
    by_key: dict[str, list] = {}
    for c in claims:
        by_key.setdefault(c.key, []).append(c)

    findings: list[dict] = []
    for key, group in by_key.items():
        spec = CLAIM_KEY_BY_KEY.get(key)
        if spec is None or len(group) < 2:
            continue
        for i in range(len(group)):
            for j in range(i + 1, len(group)):
                a, b = group[i], group[j]
                if a.doc_id == b.doc_id:
                    continue
                found = _compare_pair(spec, a, b)
                if found:
                    findings.append(found)
    return findings


def _compare_pair(spec, a, b) -> dict | None:
    base = {
        "claim_key": spec.key,
        "label_vi": spec.label_vi,
        "sources": [_source(a), _source(b)],
    }

    if spec.kind in ("money", "number", "percent"):
        if a.value_num is None or b.value_num is None:
            return None
        # Khác đơn vị tiền tệ → không quy đổi bừa, đánh dấu chưa kiểm chứng được.
        if spec.kind == "money" and a.unit and b.unit and a.unit != b.unit:
            return {**base, "type": "unverifiable", "kind": "cross_document",
                    "severity": "medium",
                    "message": (f"{spec.label_vi}: hai tài liệu ghi hai đơn vị tiền khác nhau "
                                f"({a.unit} và {b.unit}) — chưa đủ căn cứ để kết luận có lệch hay không.")}

        if spec.kind == "percent":
            diff = abs(a.value_num - b.value_num)
            if diff <= spec.tolerance * 100:
                return None
            rel = diff / 100.0
        else:
            biggest = max(abs(a.value_num), abs(b.value_num))
            if biggest == 0:
                return None
            rel = abs(a.value_num - b.value_num) / biggest
            if rel <= spec.tolerance:
                return None

        return {**base, "type": "contradiction", "kind": "cross_document",
                "severity": _severity(rel),
                "gap_pct": round(rel * 100, 1),
                "message": (f"{spec.label_vi}: {_kind_label(a.doc_kind)} ghi "
                            f"{_fmt(a.value_num, a.unit)}, còn {_kind_label(b.doc_kind)} ghi "
                            f"{_fmt(b.value_num, b.unit)} — lệch {round(rel * 100, 1)}%.")}

    # text = tên pháp nhân → so theo tập từ đã quy đổi loại hình.
    # date  = so nguyên thứ tự, khác là khác (xem _norm_entity).
    if spec.kind == "text":
        if _norm_entity(a.value_text) == _norm_entity(b.value_text):
            return None
    elif _norm_text(a.value_text) == _norm_text(b.value_text):
        return None
    return {**base, "type": "contradiction", "kind": "cross_document",
            "severity": "medium" if spec.kind == "date" else "low",
            "message": (f"{spec.label_vi}: {_kind_label(a.doc_kind)} ghi \"{a.value_text}\", "
                        f"còn {_kind_label(b.doc_kind)} ghi \"{b.value_text}\".")}


# --------------------------------------------------------------------------
# 2 — số học nội bộ bộ hồ sơ
# --------------------------------------------------------------------------
def derived_checks(claims: list) -> list[dict]:
    """Các phép kiểm tra suy ra được từ nhiều khoá cùng lúc."""
    # Một khoá có thể xuất hiện ở nhiều tài liệu; lấy bản của tài liệu "thẩm
    # quyền" nhất theo thứ tự ưu tiên đã khai trong CLAIM_KEYS.seen_in.
    best: dict[str, object] = {}
    for c in claims:
        spec = CLAIM_KEY_BY_KEY.get(c.key)
        if spec is None or c.value_num is None:
            continue
        cur = best.get(c.key)
        if cur is None:
            best[c.key] = c
            continue
        order = spec.seen_in or ()
        rank_new = order.index(c.doc_kind) if c.doc_kind in order else len(order)
        rank_cur = order.index(cur.doc_kind) if cur.doc_kind in order else len(order)
        if rank_new < rank_cur:
            best[c.key] = c

    out: list[dict] = []

    def _add(claim_keys: list[str], severity: str, message: str, expected: str) -> None:
        srcs = [_source(best[k]) for k in claim_keys if k in best]
        out.append({"type": "contradiction", "kind": "derived", "severity": severity,
                    "claim_key": "+".join(claim_keys), "label_vi": expected,
                    "message": message, "sources": srcs})

    ask = best.get("funding_ask")
    pre = best.get("pre_money_valuation")
    eq = best.get("equity_offered_pct")
    if ask and pre and eq and (pre.value_num + ask.value_num) > 0:
        implied = ask.value_num / (pre.value_num + ask.value_num) * 100
        if abs(implied - eq.value_num) > 1.0:
            _add(["funding_ask", "pre_money_valuation", "equity_offered_pct"], "high",
                 (f"Gọi {_fmt(ask.value_num, ask.unit)} trên định giá pre-money "
                  f"{_fmt(pre.value_num, pre.unit)} thì tỷ lệ chào bán phải khoảng "
                  f"{implied:.1f}%, nhưng hồ sơ ghi {eq.value_num:g}%."),
                 "Định giá ↔ tỷ lệ chào bán")

    total = best.get("cap_table_total_pct")
    if total and abs(total.value_num - 100.0) > 0.5:
        _add(["cap_table_total_pct"], "high",
             f"Tổng tỷ lệ sở hữu trong cap table là {total.value_num:g}%, không cộng ra 100%.",
             "Cap table cộng tròn 100%")

    cash = best.get("cash_on_hand")
    burn = best.get("burn_rate_monthly")
    runway = best.get("runway_months")
    if cash and burn and runway and burn.value_num > 0:
        implied_m = cash.value_num / burn.value_num
        if abs(implied_m - runway.value_num) > max(1.0, 0.2 * runway.value_num):
            _add(["cash_on_hand", "burn_rate_monthly", "runway_months"], "medium",
                 (f"Tiền mặt {_fmt(cash.value_num, cash.unit)} chia cho burn "
                  f"{_fmt(burn.value_num, burn.unit)}/tháng ra khoảng {implied_m:.1f} tháng, "
                  f"nhưng hồ sơ ghi runway {runway.value_num:g} tháng."),
                 "Tiền mặt ↔ burn ↔ runway")

    monthly = best.get("monthly_revenue")
    rr = best.get("revenue_run_rate")
    if monthly and rr and monthly.value_num > 0:
        implied_rr = monthly.value_num * 12
        rel = abs(implied_rr - rr.value_num) / max(implied_rr, rr.value_num)
        if rel > 0.15:
            _add(["monthly_revenue", "revenue_run_rate"], "medium",
                 (f"Doanh thu tháng {_fmt(monthly.value_num, monthly.unit)} nhân 12 ra "
                  f"{_fmt(implied_rr, monthly.unit)}, nhưng hồ sơ ghi run-rate "
                  f"{_fmt(rr.value_num, rr.unit)} — lệch {rel * 100:.0f}%."),
                 "Doanh thu tháng ↔ run-rate")

    return out


def analyse(claims: list) -> tuple[list[dict], list[dict]]:
    """Chạy cả hai lớp → ``(contradictions, unverifiable)`` đã xếp theo mức độ."""
    findings = cross_document(claims) + derived_checks(claims)
    rank = {"high": 0, "medium": 1, "low": 2}
    contradictions = sorted([f for f in findings if f["type"] == "contradiction"],
                            key=lambda f: rank.get(f["severity"], 9))
    unverifiable = [f for f in findings if f["type"] == "unverifiable"]
    return contradictions, unverifiable
