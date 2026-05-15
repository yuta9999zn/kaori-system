"""
CDFL — Convergent Dual-Field Learning

Port của thuật toán exploration từ luận văn NNL-NTHT
(Nhất Nguyên Luận, Nhị Trường Hội Tụ — Nguyễn Trường An).

CDFL agent tối đa hoá |OR| = vùng giao thoa IF (Internal Field)
∩ MF (Manifest Field), thay vì max reward kiểu RL. Ba component
được benchmark validate qua 8 phase (xem `Dual Field Convergence
Theory - Nguyen Truong An.pdf` + `report CDFL v8.zip` trong
luận văn):

1. Learned transition model P(s'|s,a)         — CRITICAL (-31.6pp khi gỡ)
2. H-step Monte Carlo lookahead               — ~+4pp combined
3. Information gain (novelty × uncertainty)   — <2pp đơn lẻ, combined matters

Trong Kaori, 3 component map vào:
- transition_model ↔ Process Mining (direct-follow learning)
- lookahead        ↔ Workflow planner (top-K action sequences)
- information_gain ↔ RAG re-ranking + insight prioritisation

Public API:
    from reasoning.cdfl import CDFLAgent, TransitionModel, IGScorer, LookaheadPlanner

Sources:
    D:\\Luận văn nhất nguyên 2 trường luận giao thoa\\
        - Thuật toán tương ứng.docx  (15-step canonical algorithm)
        - _cdfl_extract\\v8\\REPORT_V8.md  (math formalisation)
        - _cdfl_extract\\v8\\ablation_study.py  (CDFLv3 interface)
"""
from __future__ import annotations

from .agent import CDFLAgent
from .information_gain import IGScorer
from .lookahead import LookaheadPlanner
from .transition_model import TransitionModel
from .types import Action, ActionScore, RolloutResult, State, Transition

__all__ = [
    "Action",
    "ActionScore",
    "CDFLAgent",
    "IGScorer",
    "LookaheadPlanner",
    "RolloutResult",
    "State",
    "Transition",
    "TransitionModel",
]
