"""
Rule Catalog — general-purpose data cleaning rules.

Categories:
  UNIVERSAL: Applied to all data (trim, normalize, empty row removal)
  BY_TYPE: Applied based on detected data type (date, phone, currency, text)
  BY_PURPOSE: Applied based on sheet purpose (transaction_list, customer_master, etc.)
  AI_DETECTED: Suggested by LLM analysis (outliers, fuzzy duplicates, etc.)

K-2: Rules applied non-destructively to Silver layer. Bronze unchanged.
"""
import re
import unicodedata
from typing import Any, Optional

import pandas as pd
import structlog

log = structlog.get_logger()


# ============================================================
# UNIVERSAL RULES (always safe, always applied)
# ============================================================

def rule_trim_whitespace(df: pd.DataFrame, col: str, **_) -> tuple[pd.DataFrame, int]:
    """Remove leading/trailing whitespace from string columns. Preserves None/NaN.

    Bug history: the previous implementation used ``.astype(str).str.strip()``
    which forced None/NaN through Python ``str()`` and stringified them to the
    literal ``'None'`` (caught by test_none_values_preserved). The replace-back
    line only normalised the legacy ``'nan'`` literal — ``'None'`` slipped past
    and showed up in silver. We now strip element-wise so non-strings pass
    through untouched.
    """
    if df[col].dtype == object:
        before = df[col].notna().sum()
        df = df.copy()

        def _strip_or_keep(v):
            if isinstance(v, str):
                stripped = v.strip()
                # Empty string + the legacy ``'nan'`` literal collapse to NaN so
                # downstream notna()/quality_score reflects the cleanup.
                if stripped == "" or stripped == "nan":
                    return None
                return stripped
            return v  # None / NaN / non-string objects preserved

        df[col] = df[col].apply(_strip_or_keep)
        after = df[col].notna().sum()
        return df, int(before - after)  # rows changed
    return df, 0


def rule_normalize_unicode(df: pd.DataFrame, col: str, **_) -> tuple[pd.DataFrame, int]:
    """NFC normalization + NBSP removal."""
    if df[col].dtype == object:
        df = df.copy()
        df[col] = df[col].apply(
            lambda v: unicodedata.normalize("NFC", str(v)).replace(" ", " ").strip()
            if pd.notna(v) else v
        )
        return df, 0
    return df, 0


def rule_remove_empty_rows(df: pd.DataFrame, **_) -> tuple[pd.DataFrame, int]:
    """Remove rows where all canonical columns are null."""
    before = len(df)
    df = df.dropna(how="all").reset_index(drop=True)
    return df, before - len(df)


def rule_remove_header_duplicates(df: pd.DataFrame, **_) -> tuple[pd.DataFrame, int]:
    """Remove rows that are exact copies of the header (common in poorly exported files)."""
    if df.empty:
        return df, 0
    header_values = set(str(c).lower().strip() for c in df.columns)
    mask = df.apply(
        lambda row: set(str(v).lower().strip() for v in row.values) == header_values,
        axis=1
    )
    removed = mask.sum()
    return df[~mask].reset_index(drop=True), int(removed)


# ============================================================
# BY_TYPE RULES
# ============================================================

def rule_parse_date(df: pd.DataFrame, col: str, **_) -> tuple[pd.DataFrame, int]:
    """Parse date strings to ISO format. Handles VI/JP/EN date formats."""
    df = df.copy()
    parsed = 0
    formats = [
        "%d/%m/%Y", "%d-%m-%Y", "%Y-%m-%d", "%m/%d/%Y",
        "%d.%m.%Y", "%Y/%m/%d", "%d/%m/%y",
    ]
    def try_parse(v):
        nonlocal parsed
        if pd.isna(v):
            return v
        s = str(v).strip()
        for fmt in formats:
            try:
                result = pd.to_datetime(s, format=fmt).strftime("%Y-%m-%d")
                parsed += 1
                return result
            except (ValueError, TypeError):
                continue
        # Try pandas auto-detect as fallback
        try:
            result = pd.to_datetime(s, dayfirst=True).strftime("%Y-%m-%d")
            parsed += 1
            return result
        except Exception:
            return v

    df[col] = df[col].apply(try_parse)
    return df, parsed


def rule_parse_currency(df: pd.DataFrame, col: str, **_) -> tuple[pd.DataFrame, int]:
    """Parse VND/USD currency strings to numeric (NUMERIC(14,4) compatible)."""
    df = df.copy()
    parsed = 0
    def clean_currency(v):
        nonlocal parsed
        if pd.isna(v):
            return v
        s = str(v).strip()
        # Remove currency symbols and thousand separators
        s = re.sub(r"[₫đVND$€¥£,\s]", "", s, flags=re.IGNORECASE)
        # Vietnamese uses . as thousand sep and , as decimal sep
        s = s.replace(".", "").replace(",", ".")
        try:
            result = float(s)
            parsed += 1
            return result
        except ValueError:
            return v
    df[col] = df[col].apply(clean_currency)
    return df, parsed


def rule_normalize_phone_vn(df: pd.DataFrame, col: str, **_) -> tuple[pd.DataFrame, int]:
    """Normalize Vietnamese phone numbers to 10-digit format (09xx, 03xx, etc.)."""
    df = df.copy()
    normalized = 0
    def normalize(v):
        nonlocal normalized
        if pd.isna(v):
            return v
        s = re.sub(r"[^\d+]", "", str(v))
        # +84xxxxxxxxx → 0xxxxxxxxx
        if s.startswith("+84"):
            s = "0" + s[3:]
        elif s.startswith("84") and len(s) == 11:
            s = "0" + s[2:]
        if re.match(r"^0[3-9]\d{8}$", s):
            normalized += 1
            return s
        return v
    df[col] = df[col].apply(normalize)
    return df, normalized


def rule_normalize_fullwidth(df: pd.DataFrame, col: str, **_) -> tuple[pd.DataFrame, int]:
    """Convert Japanese/Korean fullwidth characters to ASCII where appropriate."""
    if df[col].dtype != object:
        return df, 0
    df = df.copy()
    df[col] = df[col].apply(
        lambda v: unicodedata.normalize("NFKC", str(v)) if pd.notna(v) else v
    )
    return df, 0


# ============================================================
# BY_PURPOSE RULES
# ============================================================

def rule_dedup_by_phone(df: pd.DataFrame, phone_col: str = "phone", **_) -> tuple[pd.DataFrame, int]:
    """Deduplicate customer rows by phone number, keeping most recent."""
    if phone_col not in df.columns:
        return df, 0
    before = len(df)
    df = df.sort_index(ascending=False).drop_duplicates(
        subset=[phone_col], keep="first"
    ).sort_index().reset_index(drop=True)
    return df, before - len(df)


def rule_fill_forward_date(df: pd.DataFrame, col: str = "date", **_) -> tuple[pd.DataFrame, int]:
    """Fill forward missing dates (common in merged cell Excel exports)."""
    if col not in df.columns:
        return df, 0
    df = df.copy()
    missing_before = df[col].isna().sum()
    df[col] = df[col].ffill()
    filled = missing_before - df[col].isna().sum()
    return df, int(filled)


def rule_dedup_transactions(df: pd.DataFrame, **_) -> tuple[pd.DataFrame, int]:
    """Remove exact duplicate transaction rows (same date + amount + description)."""
    key_cols = [c for c in ["date", "amount", "description", "reference"]
                if c in df.columns]
    if not key_cols:
        return df, 0
    before = len(df)
    df = df.drop_duplicates(subset=key_cols).reset_index(drop=True)
    return df, before - len(df)


# ============================================================
# RULE CATALOG REGISTRY
# ============================================================

RULE_CATALOG = {
    "UNIVERSAL": [
        {
            "rule_id": "TRIM_WHITESPACE",
            "name": "Trim whitespace",
            "description": "Remove leading/trailing whitespace from text columns",
            "category": "UNIVERSAL",
            "applies_to_col": True,
            "fn": rule_trim_whitespace,
            "safe": True,
        },
        {
            "rule_id": "NORMALIZE_UNICODE",
            "name": "Normalize Unicode",
            "description": "NFC normalization, remove non-breaking spaces",
            "category": "UNIVERSAL",
            "applies_to_col": True,
            "fn": rule_normalize_unicode,
            "safe": True,
        },
        {
            "rule_id": "REMOVE_EMPTY_ROWS",
            "name": "Remove empty rows",
            "description": "Remove rows where all columns are null",
            "category": "UNIVERSAL",
            "applies_to_col": False,
            "fn": rule_remove_empty_rows,
            "safe": True,
        },
        {
            "rule_id": "REMOVE_HEADER_DUPES",
            "name": "Remove repeated header rows",
            "description": "Remove rows that duplicate the header (Excel export artifact)",
            "category": "UNIVERSAL",
            "applies_to_col": False,
            "fn": rule_remove_header_duplicates,
            "safe": True,
        },
    ],
    "BY_TYPE": {
        "date": [
            {
                "rule_id": "PARSE_DATE",
                "name": "Parse dates to ISO format",
                "description": "Convert DD/MM/YYYY and other formats to YYYY-MM-DD",
                "category": "BY_TYPE",
                "applies_to_col": True,
                "fn": rule_parse_date,
                "safe": True,
            },
            {
                "rule_id": "FILL_FORWARD_DATE",
                "name": "Fill forward missing dates",
                "description": "Propagate date values through merged-cell gaps",
                "category": "BY_TYPE",
                "applies_to_col": True,
                "fn": rule_fill_forward_date,
                "safe": True,
            },
        ],
        "currency": [
            {
                "rule_id": "PARSE_CURRENCY",
                "name": "Parse currency to numeric",
                "description": "Remove ₫/VND/$ symbols and parse to float",
                "category": "BY_TYPE",
                "applies_to_col": True,
                "fn": rule_parse_currency,
                "safe": True,
            },
        ],
        "phone": [
            {
                "rule_id": "NORMALIZE_PHONE_VN",
                "name": "Normalize Vietnamese phone numbers",
                "description": "Standardize to 10-digit 0xxx format",
                "category": "BY_TYPE",
                "applies_to_col": True,
                "fn": rule_normalize_phone_vn,
                "safe": True,
            },
        ],
        "text": [
            {
                "rule_id": "NORMALIZE_FULLWIDTH",
                "name": "Normalize fullwidth characters",
                "description": "Convert JP/KO fullwidth chars to ASCII equivalents",
                "category": "BY_TYPE",
                "applies_to_col": True,
                "fn": rule_normalize_fullwidth,
                "safe": True,
            },
        ],
    },
    "BY_PURPOSE": {
        "customer_master": [
            {
                "rule_id": "DEDUP_BY_PHONE",
                "name": "Deduplicate customers by phone",
                "description": "Keep most recent row when phone number is duplicated",
                "category": "BY_PURPOSE",
                "fn": rule_dedup_by_phone,
                "safe": False,  # Destructive — requires user approval
            },
        ],
        "transaction_list": [
            {
                "rule_id": "DEDUP_TRANSACTIONS",
                "name": "Remove duplicate transactions",
                "description": "Remove rows with identical date + amount + description",
                "category": "BY_PURPOSE",
                "fn": rule_dedup_transactions,
                "safe": False,
            },
            {
                "rule_id": "FILL_DATE_TRANSACTION",
                "name": "Fill forward date column",
                "description": "Fill empty date cells from previous non-empty value",
                "category": "BY_PURPOSE",
                "fn": rule_fill_forward_date,
                "safe": True,
            },
        ],
    },
}


def _build_rule_by_id() -> dict[str, dict]:
    """Flat {rule_id → rule_dict} lookup including the fn reference."""
    index: dict[str, dict] = {}
    for rule in RULE_CATALOG["UNIVERSAL"]:
        index[rule["rule_id"]] = rule
    for rules in RULE_CATALOG["BY_TYPE"].values():
        for rule in rules:
            index[rule["rule_id"]] = rule
    for rules in RULE_CATALOG["BY_PURPOSE"].values():
        for rule in rules:
            index[rule["rule_id"]] = rule
    return index


RULE_BY_ID: dict[str, dict] = _build_rule_by_id()


def apply_rules_to_df(
    df: pd.DataFrame,
    rule_ids: list[str],
    data_types: dict[str, str],
) -> tuple[pd.DataFrame, list[tuple[str, str | None, int]]]:
    """
    Apply a list of rules (by rule_id) to a DataFrame.
    Returns (cleaned_df, [(rule_id, col_or_None, rows_changed), ...]).
    """
    audit: list[tuple[str, str | None, int]] = []
    for rule_id in rule_ids:
        rule = RULE_BY_ID.get(rule_id)
        if not rule or rule.get("fn") is None:
            continue
        fn = rule["fn"]
        applies_to_col = rule.get("applies_to_col", False)
        if applies_to_col:
            # Determine target columns based on category
            if rule["category"] == "UNIVERSAL":
                target_cols = [c for c in df.columns if df[c].dtype == object]
            else:
                # BY_TYPE: apply to columns whose type matches
                col_type_needed = None
                for dtype, rules_for_type in RULE_CATALOG["BY_TYPE"].items():
                    if any(r["rule_id"] == rule_id for r in rules_for_type):
                        col_type_needed = dtype
                        break
                target_cols = [
                    c for c, t in data_types.items() if t == col_type_needed and c in df.columns
                ] if col_type_needed else []
            for col in target_cols:
                try:
                    df, changed = fn(df, col=col)
                    audit.append((rule_id, col, changed))
                except Exception as exc:
                    log.warning("rule_apply_error", rule_id=rule_id, col=col, error=str(exc))
        else:
            # Row-level rule (no col argument)
            try:
                df, changed = fn(df)
                audit.append((rule_id, None, changed))
            except Exception as exc:
                log.warning("rule_apply_error", rule_id=rule_id, error=str(exc))
    return df, audit


def get_applicable_rules(data_types: dict[str, str], purpose: Optional[str]) -> list[dict]:
    """
    Build list of applicable rules for a given schema.

    Args:
        data_types: {canonical_name: data_type} mapping
        purpose: detected sheet purpose

    Returns: list of rule dicts with metadata (no fn — for UI display)
    """
    rules = []

    # Always add universal rules
    for rule in RULE_CATALOG["UNIVERSAL"]:
        rules.append({**rule, "fn": None})

    # Add type-specific rules for each detected type
    seen_types = set(data_types.values())
    for dtype in seen_types:
        for rule in RULE_CATALOG["BY_TYPE"].get(dtype, []):
            rules.append({**rule, "fn": None, "target_columns": [
                c for c, t in data_types.items() if t == dtype
            ]})

    # Add purpose-specific rules
    if purpose and purpose in RULE_CATALOG["BY_PURPOSE"]:
        for rule in RULE_CATALOG["BY_PURPOSE"][purpose]:
            rules.append({**rule, "fn": None})

    return rules
