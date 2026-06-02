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
import os
from typing import Any

from ..reasoning.knowledge.grounding import coverage_gate


def _env_float(name: str, default: float) -> float:
    try:
        return float(os.environ.get(name, default))
    except (TypeError, ValueError):
        return default


# Reuse ADR-0033's saturation rate so the agent gate speaks the same scale as
# the KB grounding layer.
_K = 0.6
_MEM_MASS = 0.2          # each recalled memory adds modest mass (capped)
_MEM_CAP = 3
# Per-citation relevance floor. top-K retrieval ALWAYS returns K docs, so an
# off-domain query still yields K weak (~0.25) cosine hits. Summing them let
# quantity masquerade as coverage (5×0.25 → ~54% "thận trọng"), so the decline
# branch never fired. Citations below the floor contribute NO mass — only
# genuinely relevant hits count toward "học 1 hiểu 10" (K-3). bge-m3 gives a
# ~0.23 same-language floor; 0.35 keeps moderate+ hits, drops noise. Tunable.
_SIM_FLOOR = _env_float("KAORI_KB_SIM_FLOOR", 0.35)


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

    # Only above-floor citations contribute mass (quantity ≠ coverage); all
    # citations with a numeric similarity still count toward evidence_count so
    # the transcript stays transparent about what was retrieved.
    relevant_mass = sum(s for s in sims if s >= _SIM_FLOOR)
    mass = relevant_mass + _MEM_MASS * min(memory_hits, _MEM_CAP)
    coverage = round(1.0 - math.exp(-k * mass), 4)
    gate = coverage_gate(coverage)
    return {**gate, "evidence_count": len(sims), "memory_hits": memory_hits}
