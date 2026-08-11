"""Chat tool — tra kho tri thức doanh nghiệp (GĐ1d).

Trước GĐ1d chat chỉ có 3 tool (quyết định / khách rủi ro / hạn mức):
kết quả phân tích có ghi vào KB thì chat cũng không có đường nào đọc.
Tool này là cây cầu — và trả về TRÍCH DẪN (nguồn + link) để câu trả lời
dẫn được nguồn thay vì nói vo.

K-16: tenant lấy từ ``ToolContext`` (JWT), không bao giờ từ arguments.
K-1: đọc qua ``KnowledgeStore`` → ``acquire_for_tenant`` (RLS).
"""
from __future__ import annotations

import structlog

from ...reasoning.knowledge.embed import embed_text
from ...reasoning.knowledge.store import KnowledgeStore
from ...shared.db import acquire_for_tenant
from .base import BaseTool, ToolContext

log = structlog.get_logger()

_MAX_CONTENT_CHARS = 600


class SearchBusinessKnowledgeTool(BaseTool):
    name = "search_business_knowledge"
    description = (
        "Tra kho tri thức của doanh nghiệp: kết quả phân tích dữ liệu đã "
        "chạy (xu hướng doanh thu, nhóm khách nguy cơ, bất thường), tài "
        "liệu quy trình nội bộ và kiến thức nền ngành. Dùng khi user hỏi "
        "về TÌNH HÌNH/SỐ LIỆU doanh nghiệp hoặc quy định nội bộ. Kết quả "
        "kèm nguồn — hãy trích dẫn nguồn khi trả lời, không nói vo."
    )
    scope = "enterprise"
    parameters = {
        "type": "object",
        "properties": {
            "query": {
                "type": "string",
                "description": "Câu hỏi hoặc chủ đề cần tra, viết bằng tiếng Việt.",
            },
            "top_k": {
                "type": "integer",
                "description": "Số trích dẫn tối đa, mặc định 5.",
                "minimum": 1, "maximum": 10, "default": 5,
            },
        },
        "required": ["query"],
    }

    async def execute(self, args: dict, ctx: ToolContext) -> dict:
        query = (args.get("query") or "").strip()
        if not query:
            raise ValueError("query is required")
        if not ctx.enterprise_id:
            raise ValueError("enterprise_id missing in ToolContext")
        top_k = max(1, min(int(args.get("top_k", 5)), 10))

        # Embedding hỏng → nói rõ, đừng để model tưởng "không có dữ liệu"
        # rồi tự bịa (K-3).
        try:
            vector = await embed_text(query, enterprise_id=ctx.enterprise_id)
        except Exception as exc:  # noqa: BLE001
            log.warning("chat.kb_search.embed_failed",
                        error=str(exc) or type(exc).__name__)
            return {
                "count": 0, "results": [],
                "note": ("Không tra được kho tri thức lúc này (dịch vụ tìm "
                         "kiếm ngữ nghĩa đang bận). Hãy nói rõ với người "
                         "dùng là chưa tra được, đừng suy đoán số liệu."),
            }

        store = KnowledgeStore(acquire_for_tenant=acquire_for_tenant)
        docs = await store.semantic_search(ctx.enterprise_id, vector, top_k=top_k)
        if not docs:
            return {
                "count": 0, "results": [],
                "note": ("Kho tri thức chưa có nội dung khớp câu hỏi này. "
                         "Hãy nói rõ là chưa có dữ liệu, KHÔNG được suy "
                         "đoán con số."),
            }

        results = [{
            "title": d.title,
            "content": (d.content or "")[:_MAX_CONTENT_CHARS],
            "source": d.source,
            "link": d.source_url,
            "relevance": (None if d.distance is None
                          else round(1 - float(d.distance), 3)),
        } for d in docs]
        return {"count": len(results), "results": results}
