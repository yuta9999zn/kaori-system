"""DocSage engine — structured-SQL multi-entity RAG (P15-S11 D3-D6).

Composed of 4 collaborating modules:

  schema_discovery.py — LLM call → `SchemaDefinition` (D3)
  extraction.py       — per-doc LLM → list[Row] (D4, lands next)
  sql_reasoning.py    — compose + execute SQL → answer (D5, lands next)
  __init__.py         — glue: `DocSageEngine.answer()` orchestrates the 3 steps (D6, lands next)

Public API (lands in full at D6):
  from ai_orchestrator.reasoning.rag.engines.docsage import DocSageEngine

D3 contract: `SchemaDiscovery.discover(question, corpus_sample)` is
usable on its own; cached row lands in `docsage_schemas` (mig 066).
"""
from .types import (
    Citation,
    Column,
    JoinKey,
    Row,
    SchemaDefinition,
    Table,
)
from .schema_discovery import SchemaDiscovery
from .extraction import ExtractionResult, StructuredExtraction

__all__ = [
    "Citation",
    "Column",
    "ExtractionResult",
    "JoinKey",
    "Row",
    "SchemaDefinition",
    "SchemaDiscovery",
    "StructuredExtraction",
    "Table",
]
