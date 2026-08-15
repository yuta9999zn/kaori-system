"""GĐ1b — narrative: LLM CHỈ viết nhận định từ số đã tính (K-3, bài học
dossier: LLM trích nguyên văn, Python đọc số). Suggestions do Python
sinh — không để LLM bịa gợi ý."""
import asyncio
from unittest.mock import AsyncMock, patch

import pytest

from ai_orchestrator.reasoning.maturity import narrative

AXES = [
    {"axis": "revenue", "score": 80.0, "insufficient": False,
     "evidence": {"growth_pct": 12.0}, "how_to_fill": None},
    {"axis": "customer", "score": 30.0, "insufficient": False,
     "evidence": {"pct_high": 0.4}, "how_to_fill": None},
    {"axis": "knowledge", "score": None, "insufficient": True,
     "evidence": {}, "how_to_fill": "Đưa tài liệu vào Kho tri thức."},
]


def test_suggestions_prioritize_insufficient_then_weakest():
    out = narrative.build_suggestions(AXES)
    assert len(out) <= 3
    assert out[0]["axis"] == "knowledge" and "Kho tri thức" in out[0]["text"]
    assert out[1]["axis"] == "customer"
    # GĐ1f thêm 'impact' để UI xếp thứ tự ưu tiên (thiết kế 11/08).
    assert all(set(s) == {"axis", "text", "impact"} for s in out)


@pytest.mark.asyncio
async def test_narrative_prompt_carries_numbers_and_stage():
    fake = AsyncMock(return_value="Doanh nghiệp đang tăng trưởng ổn.")
    with patch.object(narrative.llm_router, "complete", fake):
        text = await narrative.write_narrative(AXES, "tang_truong", "ent-1")
    assert text.startswith("Doanh nghiệp")
    call = fake.await_args
    prompt = call.args[0] if call.args else call.kwargs["prompt"]
    assert "80.0" in prompt and "tang_truong" in prompt


@pytest.mark.asyncio
async def test_narrative_none_on_timeout(monkeypatch):
    async def hang(*a, **k):
        await asyncio.sleep(3600)
    monkeypatch.setattr(narrative.llm_router, "complete", hang)
    monkeypatch.setattr(narrative, "_TIMEOUT_S", 0.1)
    assert await narrative.write_narrative(AXES, "van_hanh", "ent-1") is None
