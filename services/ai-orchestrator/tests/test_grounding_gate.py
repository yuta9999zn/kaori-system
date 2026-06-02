"""Tests for the |OR| grounding gate in the agent critic (RAG×harness step 2)."""
from __future__ import annotations

from types import SimpleNamespace

import pytest

from ai_orchestrator.agents.grounding_gate import assess_grounding


def _ev(citations=None, recalled=None, tool=None):
    """Fake executor TranscriptEntry-like object."""
    if citations is not None:
        return SimpleNamespace(role="executor", tool_name="retrieve_evidence",
                               tool_result={"citations": citations})
    if recalled is not None:
        return SimpleNamespace(role="executor", tool_name="recall_memory",
                               tool_result={"recalled": recalled, "memories": []})
    return SimpleNamespace(role=tool or "planner", tool_name=None, tool_result=None)


# ─── assess_grounding (pure) ─────────────────────────────────────────────

def test_no_evidence_is_insufficient():
    g = assess_grounding([_ev(tool="planner")])
    assert g["coverage"] == 0.0
    assert g["can_generalize"] is False
    assert g["band"] == "chưa đủ"
    assert g["evidence_count"] == 0


def test_strong_evidence_generalises():
    cites = [{"similarity": 0.7}, {"similarity": 0.65}, {"similarity": 0.6}]
    g = assess_grounding([_ev(citations=cites)])
    assert g["evidence_count"] == 3
    assert g["can_generalize"] is True        # Σsim≈1.95 → coverage > 0.6
    assert g["band"] == "đủ"


def test_thin_evidence_is_cautious_or_insufficient():
    g = assess_grounding([_ev(citations=[{"similarity": 0.25}])])
    assert g["coverage"] < 0.6
    assert g["evidence_count"] == 1


def test_memory_hits_add_modest_mass():
    g0 = assess_grounding([_ev(tool="planner")])
    g1 = assess_grounding([_ev(recalled=3)])
    assert g1["coverage"] > g0["coverage"]
    assert g1["memory_hits"] == 3


def test_citations_without_similarity_ignored():
    g = assess_grounding([_ev(citations=[{"snippet": "x"}, {"similarity": None}])])
    assert g["evidence_count"] == 0
    assert g["coverage"] == 0.0


# ─── critic override (mocked LLM) ────────────────────────────────────────

@pytest.mark.asyncio
async def test_critic_overrides_ungrounded_accept(monkeypatch):
    from ai_orchestrator.agents import critic as critic_mod
    from ai_orchestrator.agents.schemas import Plan, PlanStep

    async def _fake_llm(**kw):
        return {"action": "accept", "reason": "looks fine", "issues": []}
    monkeypatch.setattr(critic_mod.llm_router, "complete_structured", _fake_llm)

    wf = SimpleNamespace(
        workflow_id="grounded-test",
        requires_grounding=True,
        critic_prompt=lambda p, t, i: "review please",
    )
    plan = Plan(rationale="r", steps=[PlanStep(tool_name="recall_memory", args={})])
    verdict = await critic_mod.review_session(
        workflow=wf, input={}, plan=plan, transcripts=[], enterprise_id="e")
    # ungrounded (no evidence) + requires_grounding → accept downgraded to replan
    assert verdict.action == "replan"
    assert "|OR|" in verdict.reason or "cơ sở" in verdict.reason


@pytest.mark.asyncio
async def test_critic_keeps_accept_when_grounding_not_required(monkeypatch):
    from ai_orchestrator.agents import critic as critic_mod
    from ai_orchestrator.agents.schemas import Plan, PlanStep

    async def _fake_llm(**kw):
        return {"action": "accept", "reason": "fine", "issues": []}
    monkeypatch.setattr(critic_mod.llm_router, "complete_structured", _fake_llm)

    wf = SimpleNamespace(
        workflow_id="plain", requires_grounding=False,
        critic_prompt=lambda p, t, i: "review",
    )
    verdict = await critic_mod.review_session(
        workflow=wf, input={}, plan=Plan(rationale="r", steps=[PlanStep(tool_name="recall_memory", args={})]),
        transcripts=[], enterprise_id="e")
    assert verdict.action == "accept"   # no gate → unchanged
