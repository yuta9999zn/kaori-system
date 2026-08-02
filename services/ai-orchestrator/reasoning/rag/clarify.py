"""
Clarify pre-check — detect under-specified time references BEFORE any
engine/LLM cost is paid, so /rag/answer asks back instead of guessing.

Why: "Vì sao doanh thu Q1 tăng?" was answered by rationalising over a
July (Q3) document — the period was ambiguous (which year?) and the
pipeline guessed. The cheapest correct behaviour is a deterministic
detector (tenet: dumb baseline first): a quarter or month mentioned
with NO year and NO self-anchoring relative word ("này", "trước",
"vừa rồi"…) cannot be resolved — return the clarifying question.

Deliberately NOT an LLM call: the check runs on every query, must cost
~0 and be fully testable. Multi-hypothesis LLM clarification (ambiguous
metric/dimension, not just time) can layer on top later.
"""
from __future__ import annotations

import re
from dataclasses import dataclass
from datetime import date
from typing import Optional

__all__ = ["ClarifyResult", "detect_time_ambiguity"]


@dataclass(frozen=True)
class ClarifyResult:
    """What to ask back. `options` are ready-made answers the FE can
    render as quick-pick chips; `missing` names the absent parameter(s)
    machine-readably (currently only 'year')."""

    question: str
    options: list[str]
    missing: list[str]


_YEAR_RE = re.compile(r"\b20\d{2}\b")
# Digit required: "quý này"/"quý khách"/"tháng trước" never match these.
_QUARTER_RE = re.compile(r"(?:\bq\s*([1-4])\b|quý\s*([1-4])\b)", re.IGNORECASE)
_MONTH_RE = re.compile(r"(?:tháng|month)\s*(\d{1,2})\b", re.IGNORECASE)

# Words that anchor a period against "today" — no year needed.
_RELATIVE_ANCHORS = (
    "này", "trước", "vừa rồi", "vừa qua", "gần đây", "hiện tại",
    "năm nay", "năm ngoái",
    "this", "last", "previous", "current", "recent",
)


def _ask_year(unit_vi: str, unit_en: str, n: int | str,
              today: date, locale: str) -> ClarifyResult:
    y, y_prev = today.year, today.year - 1
    if locale == "en":
        question = f"Which year do you mean for {unit_en} {n} — {y} or {y_prev}?"
        options = [f"{unit_en.capitalize()} {n}, {y}", f"{unit_en.capitalize()} {n}, {y_prev}"]
    else:
        question = f"Anh/chị muốn hỏi {unit_vi} {n} năm nào — {y} hay {y_prev}?"
        options = [f"{unit_vi.capitalize()} {n} năm {y}", f"{unit_vi.capitalize()} {n} năm {y_prev}"]
    return ClarifyResult(question=question, options=options, missing=["year"])


def detect_time_ambiguity(
    query_text: str, *, today: Optional[date] = None, locale: str = "vi",
) -> Optional[ClarifyResult]:
    """Return a ClarifyResult when the query names a quarter/month with
    no resolvable year; None when the period is explicit, relative, or
    absent."""
    today = today or date.today()
    text = query_text.casefold()

    if _YEAR_RE.search(text):
        return None
    if any(anchor in text for anchor in _RELATIVE_ANCHORS):
        return None

    qm = _QUARTER_RE.search(text)
    if qm:
        quarter = qm.group(1) or qm.group(2)
        return _ask_year("quý", "quarter", quarter, today, locale)

    mm = _MONTH_RE.search(text)
    if mm and 1 <= int(mm.group(1)) <= 12:
        return _ask_year("tháng", "month", int(mm.group(1)), today, locale)

    return None
