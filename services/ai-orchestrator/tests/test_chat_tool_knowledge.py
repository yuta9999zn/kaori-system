"""GĐ1d — chat phải CÓ ĐƯỜNG đọc kho tri thức, nếu không thì dù ghi KB
chat vẫn không trích dẫn được (trước GĐ1d, enterprise chỉ có 3 tool:
decisions / at-risk / quota).

Tool trả về trích dẫn (title + source + link) để câu trả lời dẫn được
nguồn — K-16: tenant lấy từ ToolContext, KHÔNG nhận từ arguments.
"""
from __future__ import annotations

from unittest.mock import AsyncMock
from uuid import UUID, uuid4

import pytest

from ai_orchestrator.chat.registry import get_default_registry
from ai_orchestrator.chat.tools import knowledge as kb_tool
from ai_orchestrator.chat.tools.base import ToolContext

ENT = "11111111-1111-1111-1111-111111111111"


def _ctx(scope="enterprise") -> ToolContext:
    return ToolContext(enterprise_id=ENT, user_id=str(uuid4()),
                       role="ANALYST", scope=scope)


class _Doc:
    def __init__(self, title, content, source, source_url, distance):
        self.title, self.content = title, content
        self.source, self.source_url = source, source_url
        self.distance = distance
        self.document_id = uuid4()
        self.tier, self.category = 4, "doanh_thu"


def test_tool_is_registered_for_enterprise_scope():
    names = [t["function"]["name"]
             for t in get_default_registry().openai_tools_for_scope("enterprise")]
    assert "search_business_knowledge" in names


def test_tool_schema_has_no_tenant_argument():
    """K-16: tenant/user/workspace không bao giờ là tham số của tool."""
    spec = next(t for t in get_default_registry().openai_tools_for_scope("enterprise")
                if t["function"]["name"] == "search_business_knowledge")
    props = spec["function"]["parameters"].get("properties", {})
    assert "query" in props
    assert not {"tenant_id", "user_id", "enterprise_id", "workspace_id"} & set(props)


@pytest.mark.asyncio
async def test_returns_citations_from_semantic_search(monkeypatch):
    docs = [_Doc("Xu hướng doanh thu — kết quả phân tích 2026-08-11",
                 "Kỳ gần nhất giảm 25%…", "Phân tích dữ liệu ngày 2026-08-11",
                 "/p2/analysis/runs/abc", 0.12)]

    class _Store:
        async def semantic_search(self, tenant, vec, top_k=5, **kw):
            assert str(tenant) == ENT      # K-1/K-16: đúng tenant của ctx
            return docs

    monkeypatch.setattr(kb_tool, "KnowledgeStore", lambda **kw: _Store())
    monkeypatch.setattr(kb_tool, "embed_text", AsyncMock(return_value=[0.1] * 8))

    out = await kb_tool.SearchBusinessKnowledgeTool().execute(
        {"query": "doanh thu tháng gần nhất"}, _ctx())

    assert out["count"] == 1
    hit = out["results"][0]
    assert hit["source"] == "Phân tích dữ liệu ngày 2026-08-11"
    assert hit["link"] == "/p2/analysis/runs/abc"
    assert "giảm 25%" in hit["content"]


@pytest.mark.asyncio
async def test_declines_clearly_when_nothing_found(monkeypatch):
    class _Store:
        async def semantic_search(self, tenant, vec, top_k=5, **kw):
            return []

    monkeypatch.setattr(kb_tool, "KnowledgeStore", lambda **kw: _Store())
    monkeypatch.setattr(kb_tool, "embed_text", AsyncMock(return_value=[0.1] * 8))

    out = await kb_tool.SearchBusinessKnowledgeTool().execute(
        {"query": "biên lợi nhuận quý 4"}, _ctx())

    assert out["count"] == 0
    assert out["note"], "phải nói rõ là không tìm thấy, để model không bịa"


@pytest.mark.asyncio
async def test_embedding_outage_returns_explanation_not_crash(monkeypatch):
    monkeypatch.setattr(kb_tool, "embed_text",
                        AsyncMock(side_effect=RuntimeError("gateway down")))
    out = await kb_tool.SearchBusinessKnowledgeTool().execute(
        {"query": "doanh thu"}, _ctx())
    assert out["count"] == 0 and out["note"]
