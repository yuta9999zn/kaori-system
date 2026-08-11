"""
Time-grounding — deterministic period vs citation-date consistency.

The failure this prevents: "Vì sao doanh thu Q1 tăng?" answered with a
July document as evidence. Retrieval is cosine-only; nothing compared
the ASKED period against the dates the evidence actually carries.

Three small pure functions, composed at the /rag/answer endpoint:
  * parse_period(query)      → explicit period (quý/tháng/năm + year) or None
  * extract_dates(snippet)   → dates found in a citation snippet
  * annotate_time_mismatch() → per-citation flag: dated evidence entirely
                               outside the asked period

Explicit periods only — relative refs ("quý này") resolve upstream via
the clarify pre-check, and a citation with no detectable date is given
the benefit of the doubt (flagging must not punish undated evidence).
"""
from __future__ import annotations

import calendar
import re
from dataclasses import dataclass
from datetime import date
from typing import Optional, Sequence

__all__ = ["Period", "parse_period", "extract_dates", "annotate_time_mismatch"]


@dataclass(frozen=True)
class Period:
    start: date
    end: date
    label: str          # human-readable, e.g. "quý 1/2026" — used in the note


_QUARTER_YEAR_RE = re.compile(
    r"(?:\bq\s*([1-4])|quý\s*([1-4]))\s*(?:[/\-]|năm\s+|\s+)(20\d{2})\b",
    re.IGNORECASE,
)
_MONTH_YEAR_RE = re.compile(
    r"(?:tháng|month)\s*(\d{1,2})\s*(?:[/\-]|năm\s+|\s+)(20\d{2})\b",
    re.IGNORECASE,
)
_YEAR_RE = re.compile(r"(?:năm|year)\s+(20\d{2})\b", re.IGNORECASE)

_DMY_RE = re.compile(r"\b(\d{1,2})[/\-](\d{1,2})[/\-](20\d{2})\b")
_ISO_RE = re.compile(r"\b(20\d{2})-(\d{2})-(\d{2})\b")


def _month_end(year: int, month: int) -> date:
    return date(year, month, calendar.monthrange(year, month)[1])


def parse_period(query_text: str) -> Optional[Period]:
    """Explicit period in the query, most specific match wins
    (quarter > month > bare year). Relative refs return None."""
    text = query_text.casefold()

    m = _QUARTER_YEAR_RE.search(text)
    if m:
        quarter = int(m.group(1) or m.group(2))
        year = int(m.group(3))
        start_month = 3 * (quarter - 1) + 1
        return Period(
            start=date(year, start_month, 1),
            end=_month_end(year, start_month + 2),
            label=f"quý {quarter}/{year}",
        )

    m = _MONTH_YEAR_RE.search(text)
    if m:
        month, year = int(m.group(1)), int(m.group(2))
        if 1 <= month <= 12:
            return Period(
                start=date(year, month, 1),
                end=_month_end(year, month),
                label=f"tháng {month}/{year}",
            )

    m = _YEAR_RE.search(text)
    if m:
        year = int(m.group(1))
        return Period(start=date(year, 1, 1), end=date(year, 12, 31),
                      label=f"năm {year}")

    return None


def extract_dates(text: str) -> list[date]:
    """Dates found in free text — dd/mm/yyyy (VN convention) + ISO.
    Invalid combinations are skipped silently."""
    found: list[date] = []
    for d, mth, y in _DMY_RE.findall(text or ""):
        try:
            found.append(date(int(y), int(mth), int(d)))
        except ValueError:
            continue
    for y, mth, d in _ISO_RE.findall(text or ""):
        try:
            found.append(date(int(y), int(mth), int(d)))
        except ValueError:
            continue
    return found


def annotate_time_mismatch(
    period: Optional[Period], citations: Sequence,
) -> list[bool]:
    """One flag per citation: True when the citation's snippet carries
    dates and EVERY one of them falls outside `period`. Undated snippets
    and straddling ranges are never flagged."""
    if period is None:
        return [False] * len(citations)
    flags: list[bool] = []
    for c in citations:
        dates = extract_dates(getattr(c, "snippet", None) or "")
        flags.append(
            bool(dates) and all(not (period.start <= d <= period.end) for d in dates)
        )
    return flags
