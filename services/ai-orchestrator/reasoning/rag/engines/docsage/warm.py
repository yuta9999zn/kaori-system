"""Lớp 1 — trích xuất TRƯỚC khi có câu hỏi.

Chi phí nặng nhất của DocSage là trích xuất từng tài liệu (mỗi doc ≥1 lần
gọi LLM). Nó đã được cache ở ``docsage_extractions`` theo
``(enterprise, schema_id, doc_id)`` — nhưng cache chỉ được điền vào ĐÚNG LÚC
người dùng hỏi, nên người hỏi đầu tiên phải trả toàn bộ giá.

Module này đảo thứ tự: quét các cặp (schema đã biết × tài liệu chưa trích)
rồi trích sẵn ở background. Người dùng hỏi thì chỉ còn 2 lần gọi LLM —
sinh SQL + diễn giải — thay vì tới 23.

Vì sao cache không bao giờ ôi: tài liệu là BẤT BIẾN (K-2, bronze append-only)
và ``doc_id`` = ``file_id`` không tái sử dụng; bản mới là file mới, doc_id mới.
Không có đường nào để nội dung đổi dưới chân một dòng cache đã ghi.

Có giới hạn cứng mỗi lần chạy (``KAORI_DOCSAGE_WARM_MAX``) — làm ấm là việc
nền, không được phép ăn hết ngân sách token của tenant trong một nhịp.
"""
from __future__ import annotations

import json
import os
from dataclasses import dataclass
from uuid import UUID

import structlog

from .types import SchemaDefinition

log = structlog.get_logger()


def _warm_max() -> int:
    return int(os.getenv("KAORI_DOCSAGE_WARM_MAX", "20"))


@dataclass
class WarmResult:
    scanned: int = 0
    extracted: int = 0
    failed: int = 0
    skipped_cap: bool = False

    def as_dict(self) -> dict:
        return {"scanned": self.scanned, "extracted": self.extracted,
                "failed": self.failed, "skipped_cap": self.skipped_cap}


_COLD_PAIRS_SQL = """
    SELECT s.schema_id, s.schema_json, b.file_id::text AS doc_id, b.metadata
    FROM docsage_schemas s
    CROSS JOIN bronze_files b
    WHERE s.enterprise_id = $1
      AND b.enterprise_id = $1
      AND b.metadata ? 'docsage_status'
      AND b.metadata->>'docsage_status' IN ('ok', 'partial')
      AND NOT EXISTS (
            SELECT 1 FROM docsage_extractions e
            WHERE e.enterprise_id = $1
              AND e.schema_id = s.schema_id
              AND e.doc_id = b.file_id::text)
    ORDER BY s.created_at DESC, b.created_at DESC
    LIMIT $2
"""


async def cold_pairs(conn, tenant_uuid: UUID, limit: int) -> list[dict]:
    """Các cặp (schema, tài liệu) chưa có dòng trích xuất nào."""
    rows = await conn.fetch(_COLD_PAIRS_SQL, tenant_uuid, limit + 1)
    return [dict(r) for r in rows]


def _doc_text(metadata) -> tuple[str, int]:
    md = metadata
    if isinstance(md, str):
        try:
            md = json.loads(md)
        except (ValueError, TypeError):
            md = {}
    md = md or {}
    return (md.get("docsage_text") or ""), int(md.get("docsage_page_count") or 1)


async def warm_tenant(*, tenant_uuid: UUID, extraction, db_acquire,
                      limit: int | None = None) -> WarmResult:
    """Trích sẵn cho tenant. Một cặp hỏng KHÔNG dừng cả mẻ (Tenet 13)."""
    limit = limit or _warm_max()
    res = WarmResult()

    async with db_acquire(tenant_uuid) as conn:
        pairs = await cold_pairs(conn, tenant_uuid, limit)

    if len(pairs) > limit:
        res.skipped_cap = True
        pairs = pairs[:limit]
    res.scanned = len(pairs)

    for p in pairs:
        text, pages = _doc_text(p["metadata"])
        if not text.strip():
            continue
        try:
            schema_json = p["schema_json"]
            if isinstance(schema_json, str):
                schema_json = json.loads(schema_json)
            schema = SchemaDefinition.model_validate(schema_json)
            out = await extraction.extract(
                enterprise_id=tenant_uuid, schema_id=p["schema_id"], schema=schema,
                doc_id=p["doc_id"], doc_text=text,
                page_from=1, page_to=max(pages, 1),
                consent_external=False,   # K-4: làm ấm luôn chạy local
            )
            if out.rows:
                res.extracted += 1
            else:
                res.failed += 1
        except Exception as e:
            res.failed += 1
            log.warning("docsage.warm.pair_failed", doc_id=p["doc_id"], error=str(e))

    log.info("docsage.warm.done", tenant=str(tenant_uuid), **res.as_dict())
    return res
