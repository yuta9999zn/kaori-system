"""
Built-in node executors. Importing this package registers all bundled
executors with workflow_runtime.node_executor.REGISTRY.

To add a new executor:
  1. Add file in this package.
  2. Subclass NodeExecutor with node_type_key + side_effect_class +
     async execute().
  3. Append to register_builtin_executors() below.
"""
from __future__ import annotations

from ..node_executor import REGISTRY
from .pure import AggregateExecutor, IfElseExecutor, SwitchExecutor
from .data import ReadTableExecutor, UpdateRecordExecutor
from .external import SendEmailExecutor
from .approval import ApprovalGateExecutor, ReadFormSubmissionExecutor


def register_builtin_executors() -> None:
    """Idempotent — safe to call twice (REGISTRY.register logs a warning
    on duplicate but doesn't raise)."""
    for executor in (
        IfElseExecutor(),
        SwitchExecutor(),
        AggregateExecutor(),
        ReadTableExecutor(),
        UpdateRecordExecutor(),
        SendEmailExecutor(),
        ApprovalGateExecutor(),
        ReadFormSubmissionExecutor(),
    ):
        REGISTRY.register(executor)


register_builtin_executors()

__all__ = [
    "register_builtin_executors",
    "IfElseExecutor",
    "SwitchExecutor",
    "AggregateExecutor",
    "ReadTableExecutor",
    "UpdateRecordExecutor",
    "SendEmailExecutor",
    "ApprovalGateExecutor",
    "ReadFormSubmissionExecutor",
]
