"""DocSage SQL Reasoning — D5 step 3.

Compose SQL from (SchemaDefinition, rows_by_doc, question) → execute
against ephemeral Postgres TEMP TABLES → format result into a
Vietnamese answer with citations.

Why TEMP TABLES (per plan §3 D5):
  * Session-private; auto-dropped at txn commit — no schema drift.
  * EXPLAIN ANALYZE-friendly for ops.
  * Cannot leak to other tenants — temp namespace is per-session.

Defence-in-depth on the LLM-emitted SQL:
  * Whitelist parser: only SELECT, only references to declared TEMP
    table names, no DDL / DML keywords beyond SELECT.
  * Connection runs WITHOUT the app.enterprise_id GUC so even if the
    LLM tried to reach a non-temp tenant table, RLS would deny.
"""
from __future__ import annotations

import re
from dataclasses import dataclass, field
from datetime import date, datetime
from decimal import Decimal
from typing import Optional
from uuid import UUID

import structlog

from .answer_guard import guard_answer, render_facts
from .prompts import (
    SQL_COMPOSER_SYSTEM,
    SQL_FORMATTER_SYSTEM,
)
from .types import Citation, Row, SchemaDefinition

log = structlog.get_logger()


# ─── Result shape ───────────────────────────────────────────────────


@dataclass(frozen=True)
class SQLAnswer:
    text:        str
    sql_query:   str
    rowset:      list[dict]
    citations:   list[Citation]
    table_names: list[str] = field(default_factory=list)
    error:       Optional[str] = None


# ─── SQL whitelist parser ───────────────────────────────────────────


_DML_KEYWORDS = re.compile(
    r"\b(INSERT|UPDATE|DELETE|DROP|ALTER|TRUNCATE|GRANT|REVOKE|CREATE|MERGE|CALL|COPY)\b",
    re.IGNORECASE,
)
_COMMENT_RE  = re.compile(r"(--.*?$)|(/\*.*?\*/)", re.MULTILINE | re.DOTALL)
_TABLE_REF   = re.compile(r"\b(FROM|JOIN)\s+([A-Za-z_][A-Za-z0-9_]*)", re.IGNORECASE)


def is_sql_safe(sql: str, *, allowed_tables: set[str]) -> tuple[bool, Optional[str]]:
    """Reject any SQL that's not a plain SELECT against the whitelist.

    Returns (ok, reason). On reject the caller surfaces 'sql rejected'
    to the FE — DocSageEngine falls back gracefully.

    Rules:
      1. SQL must start with SELECT (after stripping leading whitespace).
      2. No DML keywords anywhere (INSERT, UPDATE, DELETE, DROP, etc).
      3. No SQL comments (-- or /* */).
      4. Every FROM / JOIN reference must hit `allowed_tables`.
      5. No semicolons except the optional trailing one (no multi-statement).
    """
    if not sql or not sql.strip():
        return False, "empty sql"

    stripped = sql.strip().rstrip(";").strip()
    if not stripped.upper().startswith("SELECT"):
        return False, "not a SELECT"

    if _COMMENT_RE.search(stripped):
        return False, "comments not allowed"

    if _DML_KEYWORDS.search(stripped):
        return False, "DML/DDL keyword found"

    # No multi-statement (one trailing semicolon is fine, multiple isn't).
    if stripped.count(";") > 0:
        return False, "multi-statement not allowed"

    refs = {m.group(2).lower() for m in _TABLE_REF.finditer(stripped)}
    bad = refs - {t.lower() for t in allowed_tables}
    if bad:
        return False, f"references table(s) outside schema: {sorted(bad)}"

    return True, None


# ─── JSON Schema for the SQL composer LLM output ────────────────────


def _sql_composer_output_schema() -> dict:
    return {
        "type":     "object",
        "required": ["sql", "explanation_vi"],
        "additionalProperties": False,
        "properties": {
            "sql":            {"type": "string", "minLength": 8, "maxLength": 4000},
            "explanation_vi": {"type": "string", "maxLength": 500},
        },
    }


# ─── DDL helpers ────────────────────────────────────────────────────


# ─── Lớp A: alias cho biểu thức tổng hợp ────────────────────────────
#
# `SELECT SUM(quantity_kg)` trả về cột tên đúng nghĩa đen là "sum" — đơn vị
# "kg" bốc hơi ngay tại đây, và bước diễn giải buộc phải đoán. Prompt đã dạy
# đặt alias (quy tắc 6), nhưng dạy prompt là xác suất; đây là chốt chặn tất
# định. Tự đặt alias RẺ HƠN bắt LLM sinh lại: không tốn thêm lần gọi nào.

_AGG_PREFIX = {"sum": "tong", "avg": "tb", "min": "min", "max": "max",
               "count": "so_luong"}
_AGG_CALL_RE = re.compile(
    r"^(sum|avg|min|max|count)\s*\(\s*(distinct\s+)?([a-z_][a-z0-9_]*|\*)\s*\)$",
    re.IGNORECASE)


def _split_top_level(text: str, sep: str = ",") -> list[str]:
    """Tách theo dấu phân cách ở ĐỘ SÂU NGOẶC 0 — không cắt nhầm trong f(a, b)."""
    parts, depth, buf = [], 0, []
    for ch in text:
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
        if ch == sep and depth == 0:
            parts.append("".join(buf))
            buf = []
        else:
            buf.append(ch)
    parts.append("".join(buf))
    return parts


def _select_list_span(sql: str) -> tuple[int, int] | None:
    """Vị trí (đầu, cuối) của danh sách SELECT — tới FROM ở độ sâu ngoặc 0."""
    m = re.match(r"(?is)\s*select\s+(distinct\s+)?", sql)
    if not m:
        return None
    start = m.end()
    depth = 0
    for i in range(start, len(sql)):
        ch = sql[i]
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
        elif depth == 0 and re.match(r"(?i)\bfrom\b", sql[i:i + 4]) and \
                (i == 0 or not sql[i - 1].isalnum()):
            return start, i
    return start, len(sql)


def alias_bare_aggregates(sql: str) -> tuple[str, list[str]]:
    """Thêm alias giữ đơn vị cho các hàm tổng hợp CHƯA có alias.

    Chỉ đụng vào danh sách SELECT. Trong HAVING/ORDER BY mà chèn ``AS`` là
    SQL sai cú pháp, nên tuyệt đối không chạm tới.
    """
    span = _select_list_span(sql)
    if span is None:
        return sql, []
    start, end = span
    items = _split_top_level(sql[start:end])

    added: list[str] = []
    out_items: list[str] = []
    for item in items:
        stripped = item.strip()
        if re.search(r"(?is)\s+as\s+[a-z_\"]", stripped):
            out_items.append(item)
            continue
        m = _AGG_CALL_RE.match(stripped)
        if not m:
            out_items.append(item)
            continue
        func, _distinct, col = m.group(1).lower(), m.group(2), m.group(3)
        alias = "so_dong" if col == "*" else f"{_AGG_PREFIX[func]}_{col.lower()}"
        added.append(alias)
        out_items.append(f"{item.rstrip()} AS {alias}")

    if not added:
        return sql, []
    return sql[:start] + ",".join(out_items) + sql[end:], added


def _citation_suffix(citations: list) -> str:
    """`" [trang 3-4, 7]"` — dựng từ source_segment thật, không phải LLM viết."""
    spans: list[str] = []
    for c in citations:
        seg = getattr(c, "source_segment", None)
        if not seg:
            continue
        a, b = seg
        label = f"{a}" if a == b else f"{a}-{b}"
        if label not in spans:
            spans.append(label)
    return f" [trang {', '.join(spans[:5])}]" if spans else ""


def anonymous_columns(rowset: list[dict]) -> list[str]:
    """Cột vô danh còn sót trong rowset — đơn vị đã mất, chỉ để cảnh báo."""
    if not rowset:
        return []
    bad = {"sum", "avg", "min", "max", "count", "?column?", "coalesce"}
    return [k for k in (rowset[0] or {}) if str(k).lower() in bad]


def build_temp_table_ddl(schema: SchemaDefinition) -> list[str]:
    """Produce CREATE TEMPORARY TABLE statements for every table in
    `schema`. SQL identifiers are validated by the Pydantic model so
    this is safe to interpolate."""
    out = []
    for tbl in schema.tables:
        cols_sql = []
        for c in tbl.columns:
            nullable = "" if c.nullable else " NOT NULL"
            cols_sql.append(f"{c.name} {c.sql_type}{nullable}")
        ddl = f"CREATE TEMPORARY TABLE {tbl.name} ({', '.join(cols_sql)})"
        out.append(ddl)
    return out


def coerce_value(value, sql_type: str):
    """Ép giá trị LLM trích ra về đúng kiểu Python mà asyncpg cần.

    Trích xuất trả về CHUỖI cho mọi thứ ("2026-07-05", "12000"), còn asyncpg
    bind theo kiểu cột: DATE đòi ``datetime.date``, NUMERIC đòi ``Decimal``.
    Không ép thì INSERT ném ``'str' object has no attribute 'toordinal'`` và
    cả câu hỏi chết ở bước cuối — sau khi đã trả tiền cho toàn bộ LLM phía
    trước, tức là kiểu hỏng đắt nhất.

    Ép không được thì trả None: mất một ô còn hơn mất cả câu trả lời (Tenet
    13). K-9 giữ nguyên — tiền/tỷ lệ về Decimal, không bao giờ float.
    """
    if value is None:
        return None
    t = (sql_type or "TEXT").upper()

    if t == "TEXT":
        return str(value)

    if isinstance(value, str):
        value = value.strip()
        if not value:
            return None

    try:
        if t == "INTEGER":
            return int(str(value).replace(",", "").replace(".", "").strip()
                       if isinstance(value, str) else value)
        if t == "NUMERIC":
            if isinstance(value, Decimal):
                return value
            return Decimal(_normalise_number_text(str(value)))
        if t == "DATE":
            return _parse_date(value)
        if t == "TIMESTAMP":
            if isinstance(value, datetime):
                return value
            d = _parse_date(value)
            return datetime(d.year, d.month, d.day) if d else None
        if t == "BOOLEAN":
            if isinstance(value, bool):
                return value
            return str(value).strip().lower() in {"true", "1", "yes", "có", "co", "x"}
    except (ValueError, TypeError, ArithmeticError):
        log.info("docsage.sql_reasoning.coerce_failed", sql_type=t, value=str(value)[:40])
        return None
    return value


def _normalise_number_text(s: str) -> str:
    """``"1.200.000,50"`` / ``"1,200,000.50"`` → ``"1200000.50"``."""
    s = s.strip().replace(" ", "")
    last_dot, last_comma = s.rfind("."), s.rfind(",")
    dec = max(last_dot, last_comma)
    if dec >= 0 and len(s) - dec - 1 in (1, 2) and last_dot != last_comma:
        return s[:dec].replace(".", "").replace(",", "") + "." + s[dec + 1:]
    return s.replace(".", "").replace(",", "")


_DATE_FORMATS = ("%Y-%m-%d", "%d/%m/%Y", "%d-%m-%Y", "%Y/%m/%d", "%d.%m.%Y")


def _parse_date(value):
    if isinstance(value, datetime):
        return value.date()
    if isinstance(value, date):
        return value
    text = str(value).strip()[:10]
    for fmt in _DATE_FORMATS:
        try:
            return datetime.strptime(text, fmt).date()
        except ValueError:
            continue
    return None


def build_insert_statements(
    schema: SchemaDefinition, rows: list[Row],
) -> list[tuple[str, list]]:
    """Returns (sql, values_list) tuples for asyncpg.execute_many style
    inserts. Values flow through asyncpg's parameter binding — no
    interpolation, no injection."""
    cols_by_table = {t.name: [c.name for c in t.columns] for t in schema.tables}
    types_by_table = {t.name: {c.name: c.sql_type for c in t.columns}
                      for t in schema.tables}
    grouped: dict[str, list[Row]] = {}
    for r in rows:
        grouped.setdefault(r.table, []).append(r)

    out = []
    for tbl, tbl_rows in grouped.items():
        if tbl not in cols_by_table:
            continue
        cols = cols_by_table[tbl]
        types = types_by_table[tbl]
        placeholders = ", ".join(f"${i + 1}" for i in range(len(cols)))
        sql = f"INSERT INTO {tbl} ({', '.join(cols)}) VALUES ({placeholders})"
        for r in tbl_rows:
            values = [coerce_value(r.values.get(c), types[c]) for c in cols]
            out.append((sql, values))
    return out


# ─── Module class ───────────────────────────────────────────────────


class SQLReasoning:
    """Step 3. Composes + executes SQL; formats result in Vietnamese.

    Caller provides:
      * llm_router — for SQL composer + result formatter LLM calls
      * sql_executor — an async callable (sql, params) → list[dict]
        that runs the CREATE TEMP TABLE + INSERT + SELECT against a
        new asyncpg connection. The default executor wires this; tests
        pass a mock.
    """

    def __init__(
        self, *,
        llm_router,
        sql_executor=None,    # async callable: (ddls, inserts, query) -> list[dict]
    ):
        self.llm_router   = llm_router
        self.sql_executor = sql_executor

    async def query(
        self,
        *,
        enterprise_id: UUID,
        schema:        SchemaDefinition,
        rows_by_doc:   dict[str, list[Row]],
        question:      str,
        consent_external: bool = False,
    ) -> SQLAnswer:
        # Flatten rows.
        flat_rows: list[Row] = []
        for doc_rows in rows_by_doc.values():
            flat_rows.extend(doc_rows)

        if not flat_rows:
            return SQLAnswer(
                text="Không có dữ liệu để trả lời câu hỏi.",
                sql_query="", rowset=[], citations=[],
                error="empty rowset (extraction produced 0 rows across the corpus)",
            )

        allowed_tables = {t.name for t in schema.tables}

        # Step 1 — LLM composes the SQL.
        composer_prompt = (
            f"{SQL_COMPOSER_SYSTEM}\n\n---\n\n"
            f"Schema:\n{schema.model_dump_json()}\n\n"
            f"Câu hỏi: {question}\n\n"
            "Trả JSON { sql, explanation_vi }."
        )
        composer_out = await self.llm_router.complete_structured(
            prompt=composer_prompt,
            task="docsage.sql_compose",
            output_schema=_sql_composer_output_schema(),
            consent_external=consent_external,
            enterprise_id=str(enterprise_id),
            max_tokens=800,
        )
        sql = (composer_out.get("sql") or "").strip().rstrip(";").strip()

        # Lớp A — vá alias TRƯỚC khi kiểm an toàn, để kiểm chạy trên đúng
        # câu SQL sẽ được thực thi (không bao giờ kiểm một câu rồi chạy câu khác).
        sql, aliased = alias_bare_aggregates(sql)
        if aliased:
            log.info("docsage.sql_reasoning.aliased_aggregates", added=aliased)

        ok, reason = is_sql_safe(sql, allowed_tables=allowed_tables)
        if not ok:
            log.warning("docsage.sql_reasoning.rejected",
                        sql=sql[:200], reason=reason)
            return SQLAnswer(
                text=(
                    "Không thể tạo SQL an toàn cho câu hỏi này. "
                    "Vui lòng hỏi lại với phạm vi cụ thể hơn."
                ),
                sql_query=sql,
                rowset=[],
                citations=[],
                error=f"SQL rejected: {reason}",
                table_names=sorted(allowed_tables),
            )

        # Step 2 — execute against TEMP tables.
        ddls    = build_temp_table_ddl(schema)
        inserts = build_insert_statements(schema, flat_rows)

        if self.sql_executor is None:
            return SQLAnswer(
                text="(no executor wired — provide sql_executor at construction.)",
                sql_query=sql, rowset=[], citations=[],
                error="no executor",
                table_names=sorted(allowed_tables),
            )

        try:
            rowset = await self.sql_executor(ddls, inserts, sql)
        except Exception as e:
            log.warning("docsage.sql_reasoning.execute_failed",
                        sql=sql[:200], error=str(e))
            return SQLAnswer(
                text="Không chạy được truy vấn — vui lòng thử lại.",
                sql_query=sql, rowset=[], citations=[],
                error=f"execution error: {type(e).__name__}: {e}",
                table_names=sorted(allowed_tables),
            )

        # Step 3 — LLM formats the result as Vietnamese prose.
        # Đưa BẢNG DỮ KIỆN đã gắn nhãn + đơn vị, KHÔNG đưa rowset trần: rowset
        # trần có cột tên "sum" thì model buộc phải đoán đơn vị, và nó đoán sai.
        leftover = anonymous_columns(rowset)
        if leftover:
            log.warning("docsage.sql_reasoning.anonymous_columns", columns=leftover)

        facts = render_facts(rowset)
        formatter_prompt = (
            f"{SQL_FORMATTER_SYSTEM}\n\n---\n\n"
            f"Câu hỏi: {question}\n\n"
            f"Bảng dữ kiện:\n{facts}\n\n"
            "Trả lời 1-3 câu tiếng Việt."
        )
        text = await self.llm_router.complete(
            prompt=formatter_prompt,
            task="docsage.sql_format",
            consent_external=consent_external,
            enterprise_id=str(enterprise_id),
            max_tokens=400,
        )

        # Build citations from rows' source_segments — dựng TRƯỚC cổng kiểm để
        # code tự gắn số trang thật vào câu trả lời (cả câu của LLM lẫn câu dự
        # phòng). Model từng chép nguyên chữ mẫu "[trang X-Y]" ra màn hình.
        citations: list[Citation] = []
        for doc_id, doc_rows in rows_by_doc.items():
            for r in doc_rows:
                if r.source_segment:
                    citations.append(Citation(
                        engine="docsage", doc_id=doc_id,
                        source_segment=r.source_segment,
                        sql_query=sql,
                        table_names=sorted(allowed_tables),
                    ))

        # Step 3b — Lớp D: cổng kiểm. Số phải có thật trong rowset, đơn vị phải
        # khớp cột nguồn. Không qua thì thay bằng bản render tất định.
        text, guard = guard_answer(text or "", rowset, question=question,
                                   citation_suffix=_citation_suffix(citations))
        if not guard.ok:
            log.warning("docsage.sql_reasoning.answer_guarded",
                        violations=guard.violations, sql=sql[:120])

        return SQLAnswer(
            text=text.strip(),
            sql_query=sql,
            rowset=rowset,
            citations=citations,
            table_names=sorted(allowed_tables),
        )
