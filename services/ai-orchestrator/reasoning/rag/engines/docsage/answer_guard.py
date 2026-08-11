"""Lớp D — cổng kiểm câu trả lời trước khi nó tới tay người dùng.

Quan sát thật 2026-08-03: SQL đúng, rowset đúng, nhưng câu chữ sai —
``SUM(quantity_kg)`` = 48.500 kg bị viết thành "tổng doanh thu 48.500 VND".
Số đúng, đơn vị bịa. Với founder mang hồ sơ đi gọi vốn thì sai một đơn vị
trong phòng đầu tư là mất khách.

Nguyên tắc: ràng buộc nào kiểm được bằng code thì đừng giao cho model.
Ở đây kiểm được cả hai thứ quan trọng nhất:

* **Số** — mọi con số trong câu trả lời phải CÓ THẬT trong rowset.
* **Đơn vị** — đơn vị đứng cạnh một con số phải khớp đơn vị của chính cột
  đã sinh ra con số đó.

Vi phạm thì KHÔNG sửa câu của LLM (sửa văn bản tự do là tự rước lỗi mới) —
vứt hẳn, dùng bản render tất định từ rowset. Xấu hơn nhưng không bao giờ sai.

Thiên lệch có chủ đích: thà chặn nhầm còn hơn cho lọt. Chặn nhầm thì người
dùng nhận câu khô khan; cho lọt thì người dùng nhận con số sai mà tin là đúng.
"""
from __future__ import annotations

import re
from dataclasses import dataclass, field
from datetime import date, datetime
from decimal import Decimal

import structlog

log = structlog.get_logger()

# Hậu tố tên cột → đơn vị hiển thị. Quy tắc số 2 của prompt Schema Discovery
# đã bắt cột tiền phải mang hậu tố đơn vị, nên đây là suy luận có căn cứ.
_UNIT_SUFFIXES: tuple[tuple[str, str], ...] = (
    ("_vnd", "VND"), ("_dong", "VND"), ("_usd", "USD"), ("_eur", "EUR"),
    ("_kg", "kg"), ("_gram", "g"), ("_tan", "tấn"), ("_ton", "tấn"),
    ("_pct", "%"), ("_percent", "%"), ("_ty_le", "%"),
    ("_cai", "cái"), ("_chiec", "chiếc"), ("_thung", "thùng"),
    ("_ngay", "ngày"), ("_thang", "tháng"), ("_nam", "năm"),
)

# Chữ đơn vị xuất hiện trong câu trả lời → dạng chuẩn.
_UNIT_TOKENS: dict[str, str] = {
    "vnd": "VND", "vnđ": "VND", "đ": "VND", "₫": "VND", "đồng": "VND",
    "usd": "USD", "$": "USD", "eur": "EUR",
    "kg": "kg", "ký": "kg", "g": "g", "gram": "g", "tấn": "tấn",
    "%": "%", "phần trăm": "%",
    "cái": "cái", "chiếc": "chiếc", "thùng": "thùng",
    "ngày": "ngày", "tháng": "tháng", "năm": "năm",
}

_CITATION_RE = re.compile(r"\[[^\]]*\]")          # [trang 3-4] — số trong này không tính
_NUMBER_RE = re.compile(r"\d[\d.,]*")
# Đơn vị bám ngay sau số: "48.500 kg", "82.750₫", "12,5 %"
_UNIT_AFTER_RE = re.compile(
    r"^\s*(vnđ|vnd|usd|eur|đồng|₫|đ|\$|kg|ký|gram|g|tấn|%|phần trăm|cái|chiếc|thùng|ngày|tháng|năm)\b",
    re.IGNORECASE)


def unit_of_column(name: str) -> str:
    """Đơn vị suy từ tên cột. Không có hậu tố quen thuộc → chuỗi rỗng."""
    low = (name or "").lower()
    for suffix, unit in _UNIT_SUFFIXES:
        if low.endswith(suffix) or f"{suffix}_" in low:
            return unit
    return ""


def normalise_number(text: str) -> Decimal | None:
    """``"1.200.000,50"`` / ``"1,200,000.50"`` / ``"48500"`` → Decimal."""
    s = (text or "").strip()
    if not s:
        return None
    last_dot, last_comma = s.rfind("."), s.rfind(",")
    dec = max(last_dot, last_comma)
    if dec >= 0 and len(s) - dec - 1 in (1, 2) and last_dot != last_comma:
        s = s[:dec].replace(".", "").replace(",", "") + "." + s[dec + 1:]
    else:
        s = s.replace(".", "").replace(",", "")
    try:
        return Decimal(s)
    except (ValueError, ArithmeticError):
        return None


def _value_to_decimal(v) -> Decimal | None:
    if isinstance(v, bool) or v is None:
        return None
    if isinstance(v, Decimal):
        return v
    if isinstance(v, (int, float)):
        return Decimal(str(v))
    if isinstance(v, (date, datetime)):
        return None
    return normalise_number(str(v))


@dataclass
class NumberUse:
    """Một con số xuất hiện trong câu trả lời + đơn vị đi kèm (nếu có)."""
    value: Decimal
    unit: str
    raw: str


@dataclass
class GuardResult:
    ok: bool
    violations: list[dict] = field(default_factory=list)
    checked: int = 0

    def as_dict(self) -> dict:
        return {"ok": self.ok, "checked": self.checked, "violations": self.violations}


def extract_numbers(text: str) -> list[NumberUse]:
    """Bóc các con số trong câu trả lời, bỏ qua phần trong ngoặc vuông.

    Trích dẫn ``[trang 3-4]`` chứa số nhưng là số TRANG, không phải số liệu —
    tính vào là báo động giả hàng loạt.
    """
    stripped = _CITATION_RE.sub(" ", text or "")
    out: list[NumberUse] = []
    for m in _NUMBER_RE.finditer(stripped):
        raw = m.group(0).rstrip(".,")
        value = normalise_number(raw)
        if value is None:
            continue
        tail = stripped[m.start() + len(raw):]
        um = _UNIT_AFTER_RE.match(tail)
        unit = _UNIT_TOKENS.get(um.group(1).lower(), "") if um else ""
        out.append(NumberUse(value=value, unit=unit, raw=raw))
    return out


def _rowset_index(rowset: list[dict]) -> dict[Decimal, set[str]]:
    """Giá trị số → tập đơn vị của các cột từng mang giá trị đó."""
    index: dict[Decimal, set[str]] = {}
    for row in rowset or []:
        for col, val in (row or {}).items():
            dec = _value_to_decimal(val)
            if dec is None:
                continue
            index.setdefault(dec, set()).add(unit_of_column(col))
    return index


def _norm_label(s: str) -> str:
    import unicodedata
    s = unicodedata.normalize("NFKD", str(s or "").casefold())
    s = "".join(c for c in s if not unicodedata.combining(c)).replace("đ", "d")
    return re.sub(r"[^a-z0-9]+", " ", s).strip()


def check_label_proximity(text: str, rowset: list[dict]) -> list[dict]:
    """Bắt ca gán số ĐÚNG cho chủ thể SAI khi hai cột cùng đơn vị.

    Kiểm đơn vị không phân biệt được ``gia_mua_vnd`` với ``gia_ban_vnd`` — cả
    hai đều VND. Nên thêm phép kiểm theo VỊ TRÍ: nhắc tên cột nào thì con số
    ngay sau đó phải là giá trị của chính cột ấy.

    So khớp sau khi bỏ dấu, nên ``gia_mua_vnd`` khớp được với "giá mua" trong
    câu tiếng Việt. Cột đặt tên tiếng Anh thì phép kiểm này im lặng — nó chỉ
    bổ sung, không thay thế phép kiểm số + đơn vị.
    """
    if not rowset:
        return []
    row = rowset[0] or {}
    norm_text = _norm_label(_CITATION_RE.sub(" ", text or ""))
    values = {col: _value_to_decimal(val) for col, val in row.items()}

    violations: list[dict] = []
    for col, own in values.items():
        if own is None:
            continue
        label = _norm_label(humanise_column(col))
        if len(label) < 4:          # nhãn quá ngắn → dễ khớp bừa
            continue
        pos = norm_text.find(label)
        if pos < 0:
            continue
        window = norm_text[pos + len(label): pos + len(label) + 40]
        m = _NUMBER_RE.search(window)
        if not m:
            continue
        found = normalise_number(m.group(0))
        if found is None or found == own:
            continue
        # Chỉ báo khi con số đó là giá trị của MỘT CỘT KHÁC — số lạ đã bị
        # phép kiểm "number_not_in_rowset" bắt rồi, không báo trùng.
        owner = next((c for c, v in values.items() if v == found and c != col), None)
        if owner:
            violations.append({
                "kind": "label_value_swap",
                "value": str(found),
                "detail": (f"Câu trả lời gắn {m.group(0)} cho '{humanise_column(col)}', "
                           f"nhưng đó là giá trị của '{humanise_column(owner)}' "
                           f"(giá trị đúng: {own})."),
            })
    return violations


def verify_answer(text: str, rowset: list[dict], *, question: str = "") -> GuardResult:
    """Đối chiếu từng con số trong câu trả lời với rowset."""
    index = _rowset_index(rowset)
    question_numbers = {n.value for n in extract_numbers(question or "")}
    uses = extract_numbers(text or "")
    violations: list[dict] = []

    for use in uses:
        if use.value in question_numbers and use.value not in index:
            # Số do chính người dùng nêu trong câu hỏi — nhắc lại là hợp lệ.
            continue
        if use.value not in index:
            violations.append({
                "kind": "number_not_in_rowset",
                "value": str(use.value),
                "detail": f"Con số {use.raw} không có trong kết quả truy vấn.",
            })
            continue
        units = index[use.value]
        if use.unit and use.unit not in units:
            known = sorted(u for u in units if u)
            violations.append({
                "kind": "unit_mismatch",
                "value": str(use.value),
                "said": use.unit,
                "expected": known,
                "detail": (f"{use.raw} được gắn đơn vị '{use.unit}' nhưng cột nguồn "
                           f"mang đơn vị {known or ['(không có đơn vị)']}."),
            })

    violations.extend(check_label_proximity(text, rowset))
    return GuardResult(ok=not violations, violations=violations, checked=len(uses))


# ─────────────────────── bản render tất định ────────────────────────────
def _fmt_number(value) -> str:
    dec = _value_to_decimal(value)
    if dec is None:
        return str(value)
    if dec == dec.to_integral_value():
        return f"{int(dec):,}".replace(",", ".")
    return f"{dec:,.2f}".replace(",", "@").replace(".", ",").replace("@", ".")


def humanise_column(name: str) -> str:
    """``tong_quantity_kg`` → ``Tong quantity`` (bỏ hậu tố đơn vị, thay _)."""
    low = (name or "").lower()
    for suffix, _unit in _UNIT_SUFFIXES:
        if low.endswith(suffix):
            low = low[: -len(suffix)]
            break
    return low.replace("_", " ").strip().capitalize() or name


def render_facts(rowset: list[dict], *, max_rows: int = 5) -> str:
    """Bảng dữ kiện có nhãn + đơn vị — dùng cho CẢ prompt lẫn câu trả lời dự phòng."""
    if not rowset:
        return "Không có dữ liệu."
    lines: list[str] = []
    for row in rowset[:max_rows]:
        parts = []
        for col, val in (row or {}).items():
            unit = unit_of_column(col)
            shown = _fmt_number(val) if _value_to_decimal(val) is not None else str(val)
            label = humanise_column(col)
            parts.append(f"{label}: {shown}{(' ' + unit) if unit else ''}")
        lines.append(" · ".join(parts))
    if len(rowset) > max_rows:
        lines.append(f"(còn {len(rowset) - max_rows} dòng nữa)")
    return "\n".join(lines)


def fallback_answer(rowset: list[dict], *, citation_suffix: str = "") -> str:
    """Câu trả lời tất định khi câu của LLM không qua cổng kiểm."""
    if not rowset:
        return "Không có dữ liệu để trả lời câu hỏi."
    body = render_facts(rowset)
    return f"Kết quả truy vấn:\n{body}{citation_suffix}"


def strip_llm_citations(text: str) -> str:
    """Xoá mọi trích dẫn do LLM tự viết.

    Trích dẫn cũng là dữ kiện, nên code gắn chứ không để model viết. Quan sát
    thật 2026-08-03: model chép nguyên chữ mẫu ``[trang X-Y]`` ra màn hình.
    """
    return re.sub(r"\s*" + _CITATION_RE.pattern, "", text or "").strip()


def guard_answer(text: str, rowset: list[dict], *, question: str = "",
                 citation_suffix: str = "") -> tuple[str, GuardResult]:
    """Trả ``(câu trả lời an toàn, kết quả kiểm)``.

    Không qua cổng thì thay bằng bản tất định — không cố vá câu của LLM.
    """
    # Rowset rỗng = KHÔNG có căn cứ nào. Câu định tính ("doanh thu tăng
    # mạnh") không chứa số nên lọt qua phép kiểm số — phải chặn bằng luật
    # riêng, nếu không thì đúng ca nguy hiểm nhất lại là ca duy nhất lọt.
    if not rowset:
        result = GuardResult(ok=False, checked=0, violations=[{
            "kind": "no_data",
            "detail": "Truy vấn không trả về dòng nào — mọi khẳng định đều thiếu căn cứ.",
        }])
        log.warning("docsage.answer_guard.blocked", violations=result.violations)
        return fallback_answer(rowset, citation_suffix=citation_suffix), result

    text = strip_llm_citations(text)
    result = verify_answer(text, rowset, question=question)
    if result.ok:
        return (text + citation_suffix) if citation_suffix else text, result
    log.warning("docsage.answer_guard.blocked",
                violations=result.violations, checked=result.checked)
    return fallback_answer(rowset, citation_suffix=citation_suffix), result
