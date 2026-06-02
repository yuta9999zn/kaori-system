"""|OR| grounding gate for the agent critic (RAG×harness step 2).

Turns the evidence the agent actually gathered (retrieve_evidence citations +
recall_memory hits in the transcript) into a coverage score, then runs it
through the ADR-0033 coverage_gate ("học 1 hiểu 10"): enough overlap (IF∩MF)
→ allow conclusions; too little (DE dominates) → the critic forces another
retrieval round or, when it can't improve, declines — no hallucination (K-3).

Pure + deterministic: no LLM, no DB. The critic composes this with its LLM
judgement; for workflows that opt in (`Workflow.requires_grounding`) an
ungrounded "accept" is overridden to "replan".
"""
from __future__ import annotations

import math
from typing import Any

from ..reasoning.knowledge.grounding import coverage_gate

# Reuse ADR-0033's saturation rate so the agent gate speaks the same scale as
# the KB grounding layer.
_K = 0.6
_MEM_MASS = 0.2          # each recalled memory adds modest mass (capped)
_MEM_CAP = 3


def _result_dict(entry: Any) -> dict:
    r = getattr(entry, "tool_result", None)
    return r if isinstance(r, dict) else {}


def assess_grounding(transcripts: list, *, k: float = _K) -> dict:
    """Coverage of the session's conclusion by gathered evidence, gated.

    Returns the coverage_gate dict (can_generalize / band / coverage / note)
    plus evidence_count + memory_hits for transparency.
    """
    sims: list[float] = []
    memory_hits = 0
    for entry in transcripts:
        if getattr(entry, "role", None) != "executor":
            continue
        name = getattr(entry, "tool_name", None)
        res = _result_dict(entry)
        if name == "retrieve_evidence":
            for c in (res.get("citations") or []):
                s = c.get("similarity") if isinstance(c, dict) else None
                if isinstance(s, (int, float)):
                    sims.append(max(0.0, float(s)))
        elif name == "recall_memory":
            memory_hits += int(res.get("recalled") or 0)

    mass = sum(sims) + _MEM_MASS * min(memory_hits, _MEM_CAP)
    coverage = round(1.0 - math.exp(-k * mass), 4)
    gate = coverage_gate(coverage)
    return {**gate, "evidence_count": len(sims), "memory_hits": memory_hits}
