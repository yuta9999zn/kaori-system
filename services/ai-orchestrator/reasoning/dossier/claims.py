"""Trích "claim" (con số có nguồn) ra khỏi từng tài liệu trong bộ hồ sơ.

Phân vai rõ ràng — LLM chỉ TÌM và TRÍCH NGUYÊN VĂN, Python mới ĐỌC SỐ:
Qwen trả về đúng chuỗi như trong tài liệu ("1,2 tỷ", "20%"), còn việc quy
ra số để so sánh do :func:`parse_vn_number` làm. Không giao phép tính cho
LLM — sai số học của LLM là nguồn "mâu thuẫn" giả kinh điển, mà mâu thuẫn
giả thì giết niềm tin nhanh hơn cả bỏ sót.

Claim nào không parse ra số (với key kiểu money/number/percent) thì bị bỏ:
thà thiếu còn hơn đối chiếu trên số rác (K-3).
"""
from __future__ import annotations

import json
import re
from dataclasses import dataclass, asdict

import structlog

from .kinds import CLAIM_KEY_BY_KEY, CLAIM_KEYS, DOC_KIND_BY_KEY

log = structlog.get_logger()

_MAX_CHARS = 8000   # cap text fed to the LLM (bounded request)
_MAX_CLAIMS = 40    # cap claims per doc — hồ sơ gọi vốn không dài hơn thế


@dataclass
class Claim:
    key: str
    doc_id: str
    doc_kind: str
    value_num: float | None = None
    value_text: str = ""
    unit: str = ""
    quote: str = ""

    def as_dict(self) -> dict:
        return asdict(self)


# --------------------------------------------------------------------------
# Đọc số kiểu Việt Nam
# --------------------------------------------------------------------------
_MULTIPLIERS: tuple[tuple[str, float], ...] = (
    ("tỷ", 1e9), ("tỉ", 1e9), (" ty", 1e9), ("billion", 1e9), ("bn", 1e9),
    ("triệu", 1e6), ("trieu", 1e6), ("million", 1e6), ("tr", 1e6),
    ("nghìn", 1e3), ("nghin", 1e3), ("ngàn", 1e3), ("ngan", 1e3), ("k", 1e3),
)

# Bội số viết bằng tiếng Việt → tài liệu đang nói tiền đồng (xem parse_vn_number).
# "billion"/"million"/"k" KHÔNG nằm đây: tài liệu viết tiếng Anh có thể là USD.
_VN_MAGNITUDE_WORDS: frozenset[str] = frozenset(
    {"tỷ", "tỉ", " ty", "triệu", "trieu", "nghìn", "nghin", "ngàn", "ngan"})

_CURRENCIES: tuple[tuple[str, str], ...] = (
    ("vnd", "VND"), ("đ", "VND"), ("₫", "VND"), ("vnđ", "VND"),
    ("usd", "USD"), ("$", "USD"),
)


def _digits_to_float(raw: str) -> float | None:
    """Đọc phần chữ số, tự đoán dấu nào là thập phân.

    VN viết ``1.200.000,5`` còn EN viết ``1,200,000.5`` — quy tắc chung: dấu
    XUẤT HIỆN SAU CÙNG mà theo sau chỉ 1-2 chữ số thì đó là dấu thập phân,
    còn lại đều là dấu phân nhóm nghìn.
    """
    s = raw.strip()
    if not s:
        return None
    last_dot, last_comma = s.rfind("."), s.rfind(",")
    dec_pos = max(last_dot, last_comma)
    if dec_pos >= 0 and len(s) - dec_pos - 1 in (1, 2) and last_dot != last_comma:
        s = s[:dec_pos].replace(".", "").replace(",", "") + "." + s[dec_pos + 1:]
    else:
        s = s.replace(".", "").replace(",", "")
    try:
        return float(s)
    except ValueError:
        return None


def parse_vn_number(raw: str) -> tuple[float | None, str]:
    """``"1,2 tỷ đồng"`` → ``(1_200_000_000.0, "VND")``. Trả ``(None, "")`` nếu không đọc được.

    Chỉ đọc thứ CÓ TRONG chuỗi: không có ký hiệu tiền thì đơn vị rỗng. Suy ra
    tiền đồng từ bội số tiếng Việt là việc của :func:`normalise`, nơi biết
    claim này thuộc loại nào (xem giải thích ở đó).
    """
    value, unit, _ = _parse(raw)
    return value, unit


def _parse(raw: str) -> tuple[float | None, str, str]:
    """Như :func:`parse_vn_number` nhưng trả thêm bội số đã khớp."""
    if not raw:
        return None, "", ""
    low = str(raw).strip().lower()

    unit = ""
    for token, cur in _CURRENCIES:
        if token in low:
            unit = cur
            break
    if "%" in low:
        unit = "%"

    m = re.search(r"-?\d[\d.,]*", low)
    if not m:
        return None, unit, ""
    value = _digits_to_float(m.group(0))
    if value is None:
        return None, unit, ""

    # Bội số chỉ tính ở phần đứng SAU con số ("1,2 tỷ"), tránh nuốt nhầm chữ
    # trong phần đứng trước ("triệu USD đã gọi được: 1,2").
    tail = low[m.end():]
    matched_token = ""
    for token, mult in _MULTIPLIERS:
        if token in tail:
            value *= mult
            matched_token = token
            break
    return value, unit, matched_token


# --------------------------------------------------------------------------
# Trích claim bằng LLM (chỉ tìm + trích nguyên văn)
# --------------------------------------------------------------------------
_PROMPT = """Dưới đây là nội dung một tài liệu trong bộ hồ sơ gọi vốn của startup \
(loại tài liệu: {kind_label}).

Nhiệm vụ: tìm trong tài liệu các thông tin theo DANH SÁCH KHOÁ bên dưới. \
CHỈ lấy thông tin CÓ THẬT trong tài liệu — tuyệt đối không suy diễn, không tính toán, \
không bịa. Không tìm thấy khoá nào thì BỎ QUA khoá đó.

DANH SÁCH KHOÁ:
{keys}

Trả về DUY NHẤT một JSON array (không thêm chữ nào ngoài JSON):
[{{"key": "<khoá>", "value": "<ghi ĐÚNG NGUYÊN VĂN như trong tài liệu, ví dụ '1,2 tỷ' hoặc '20%'>", \
"quote": "<câu chứa thông tin đó, chép nguyên văn, tối đa 200 ký tự>"}}]

NỘI DUNG:
{text}
"""


def _extract_json_array(raw: str) -> list:
    if not raw:
        return []
    s, e = raw.find("["), raw.rfind("]")
    if s < 0 or e <= s:
        return []
    try:
        out = json.loads(raw[s:e + 1])
        return out if isinstance(out, list) else []
    except (ValueError, TypeError):
        return []


def _keys_for(doc_kind: str) -> list:
    """Khoá gợi ý cho loại tài liệu này; loại lạ thì hỏi tất cả."""
    picked = [c for c in CLAIM_KEYS if doc_kind in c.seen_in]
    return picked or list(CLAIM_KEYS)


def build_prompt(text: str, doc_kind: str) -> str:
    kind = DOC_KIND_BY_KEY.get(doc_kind)
    keys = "\n".join(
        f"- {c.key}: {c.label_vi}" + (" (đơn vị %)" if c.kind == "percent" else "")
        for c in _keys_for(doc_kind)
    )
    return _PROMPT.format(
        kind_label=kind.label_vi if kind else doc_kind,
        keys=keys,
        text=text[:_MAX_CHARS],
    )


def normalise(rows: list, *, doc_id: str, doc_kind: str) -> list[Claim]:
    """LLM output thô → Claim đã đọc được số. Bỏ mọi dòng không dùng được."""
    out: list[Claim] = []
    seen: set[str] = set()
    for row in rows[:_MAX_CLAIMS]:
        if not isinstance(row, dict):
            continue
        key = str(row.get("key", "")).strip()
        spec = CLAIM_KEY_BY_KEY.get(key)
        if spec is None or key in seen:
            continue
        value_text = str(row.get("value", "")).strip()
        if not value_text:
            continue

        value_num, unit = (None, "")
        if spec.kind in ("money", "number", "percent"):
            value_num, unit, magnitude = _parse(value_text)
            if value_num is None:
                # Số rác thì bỏ hẳn — đối chiếu trên nó chỉ sinh mâu thuẫn giả.
                continue
            if spec.kind == "percent":
                unit = "%"
            elif spec.kind == "money" and not unit and magnitude in _VN_MAGNITUDE_WORDS:
                # "8,5 tỷ" không ghi chữ "đồng", nhưng bội số là TỪ TIẾNG VIỆT
                # nên trong hồ sơ tiếng Việt nó là đồng. Suy ở đây chứ không
                # suy trong parse_vn_number, vì chỗ này mới biết claim thuộc
                # loại nào: "1,2 nghìn khách hàng" cũng có bội số tiếng Việt
                # mà gắn VND vào là sai nhãn, và nhãn sai chảy thẳng ra bảng
                # số liệu người dùng đọc.
                #
                # Để đơn vị rỗng thì lớp đối chiếu coi "8,5 tỷ" cùng đơn vị
                # với "USD 500,000" rồi báo lệch 99,99% — mâu thuẫn giả, đúng
                # thứ cả module này sinh ra để tránh.
                unit = "VND"

        seen.add(key)
        out.append(Claim(
            key=key,
            doc_id=str(doc_id),
            doc_kind=doc_kind,
            value_num=value_num,
            value_text=value_text,
            unit=unit,
            quote=str(row.get("quote", ""))[:200].strip(),
        ))
    return out


async def extract_claims(*, text: str, doc_id: str, doc_kind: str,
                         enterprise_id: str) -> list[Claim]:
    """Trích claim từ một tài liệu. LLM hỏng → trả rỗng (degrade, Tenet 13)."""
    text = (text or "").strip()
    if not text:
        return []

    try:
        from ...engine.llm_router import llm_router
    except Exception:  # pragma: no cover - import guard
        return []

    try:
        raw = await llm_router.complete(
            prompt=build_prompt(text, doc_kind),
            task="dossier_claims",
            consent_external=False,   # K-4: hồ sơ gọi vốn không rời máy
            enterprise_id=enterprise_id,
            run_id=None,
            max_tokens=1200,
        )
    except Exception as e:  # pragma: no cover - LLM degrade
        log.warning("dossier.claims.llm_failed", doc_id=doc_id, error=str(e))
        return []

    return normalise(_extract_json_array(raw or ""), doc_id=doc_id, doc_kind=doc_kind)
