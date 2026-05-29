"""
Pure-compute executors — no I/O, no DB, no LLM.

K-17 side_effect_class = pure. Retry freely, no idempotency dedup,
no compensation needed. Deterministic over (input_data, config).

Executors:
  IfElseExecutor      — 2-way branch by condition
  SwitchExecutor      — N-way branch by case match
  AggregateExecutor   — group-by + sum/count/avg/min/max over a list
"""
from __future__ import annotations

import operator
from typing import Any

import structlog

from ..node_executor import NodeContext, NodeExecutor, NodeExecutorError, NodeResult
from ..side_effect import SideEffectClass

log = structlog.get_logger()


def _resolve(value: Any, ctx: NodeContext) -> Any:
    """Resolve a value reference. ``$.nodeId.field`` pulls from a prior node's
    output; ``$.input.field`` pulls from the run input (so a gateway condition
    lifted from BPMN, e.g. left='$.input.score', resolves against the trigger
    payload). Non-'$.' values are returned as-is. Empty/None → None."""
    if not isinstance(value, str) or not value.startswith("$."):
        return value
    path = value[2:].split(".")
    if not path:
        return None
    node_id = path[0]
    # 'input' is a reserved root → run input_data; otherwise a prior node id.
    cur: Any = ctx.input_data if node_id == "input" else ctx.prior_outputs.get(node_id)
    for part in path[1:]:
        if cur is None:
            return None
        if isinstance(cur, dict):
            cur = cur.get(part)
        else:
            return None
    return cur


_OPS = {
    "==":   operator.eq,
    "!=":   operator.ne,
    ">":    operator.gt,
    ">=":   operator.ge,
    "<":    operator.lt,
    "<=":   operator.le,
    "in":   lambda a, b: a in b if b is not None else False,
    "notin": lambda a, b: a not in b if b is not None else True,
}


def _eval_condition(condition: dict[str, Any], ctx: NodeContext) -> bool:
    """Evaluate a leaf condition {left, op, right}. Compound expressions
    {and: [...], or: [...]} recurse.

    Raises NodeExecutorError on unknown op."""
    if "and" in condition:
        return all(_eval_condition(c, ctx) for c in condition["and"])
    if "or" in condition:
        return any(_eval_condition(c, ctx) for c in condition["or"])

    op = condition.get("op")
    if op not in _OPS:
        raise NodeExecutorError(f"Unknown op in condition: {op!r}")
    left = _resolve(condition.get("left"), ctx)
    right = _resolve(condition.get("right"), ctx)
    try:
        return bool(_OPS[op](left, right))
    except TypeError as e:
        # E.g. comparing None with int — return False, log for debugging.
        log.warning("condition.type_mismatch",
                    op=op, left_type=type(left).__name__,
                    right_type=type(right).__name__, error=str(e))
        return False


class IfElseExecutor(NodeExecutor):
    """if_else — 2-way branch.

    Config:
      condition: {left, op, right} or compound {and: [...]} / {or: [...]}
      true_value:  (optional) value to emit when condition truthy
      false_value: (optional) value to emit when condition falsy
    Output:
      {branch: 'true' | 'false', value: <emitted>}
    """
    node_type_key = "if_else"
    side_effect_class = SideEffectClass.PURE

    async def execute(self, ctx: NodeContext, config: dict[str, Any]) -> NodeResult:
        condition = config.get("condition")
        if not isinstance(condition, dict):
            raise NodeExecutorError("if_else.config.condition required (dict)")
        passed = _eval_condition(condition, ctx)
        branch = "true" if passed else "false"
        value = config.get("true_value") if passed else config.get("false_value")
        return NodeResult(
            status="completed",
            output_data={"branch": branch, "value": _resolve(value, ctx),
                          "passed": passed},
        )


class SwitchExecutor(NodeExecutor):
    """switch — N-way branch by case-value match.

    Config:
      input:  $.refOrLiteral  (value to switch on)
      cases:  [{when: <literal>, then: <value>}, ...]
      default: <value>        (optional — used when no case matches)
    Output:
      {matched_case: <when or 'default'>, value: <then>, matched: bool}
    """
    node_type_key = "switch"
    side_effect_class = SideEffectClass.PURE

    async def execute(self, ctx: NodeContext, config: dict[str, Any]) -> NodeResult:
        switch_on = _resolve(config.get("input"), ctx)
        cases = config.get("cases") or []
        if not isinstance(cases, list):
            raise NodeExecutorError("switch.config.cases must be a list")
        for case in cases:
            if not isinstance(case, dict):
                continue
            when = _resolve(case.get("when"), ctx)
            if when == switch_on:
                return NodeResult(
                    status="completed",
                    output_data={
                        "matched_case": when,
                        "value": _resolve(case.get("then"), ctx),
                        "matched": True,
                    },
                )
        return NodeResult(
            status="completed",
            output_data={
                "matched_case": "default",
                "value": _resolve(config.get("default"), ctx),
                "matched": False,
            },
        )


_AGG_FNS = {
    "sum":   sum,
    "count": len,
    "avg":   lambda xs: (sum(xs) / len(xs)) if xs else 0,
    "min":   lambda xs: min(xs) if xs else None,
    "max":   lambda xs: max(xs) if xs else None,
}


class AggregateExecutor(NodeExecutor):
    """aggregate — group-by + sum/count/avg/min/max.

    Config:
      rows:    $.upstreamNode.rows  (list of dicts to aggregate)
      group_by: 'column_name'       (optional — None = whole list)
      metric:   'column_name'        (column to aggregate; required unless fn=count)
      fn:       'sum'|'count'|'avg'|'min'|'max'
    Output:
      {groups: [{key: <group_value>, value: <agg>}, ...],
       total_rows: int}
    """
    node_type_key = "aggregate"
    side_effect_class = SideEffectClass.PURE

    async def execute(self, ctx: NodeContext, config: dict[str, Any]) -> NodeResult:
        rows = _resolve(config.get("rows"), ctx)
        if rows is None:
            rows = []
        if not isinstance(rows, list):
            raise NodeExecutorError("aggregate.config.rows must resolve to a list")
        fn_name = config.get("fn", "count")
        if fn_name not in _AGG_FNS:
            raise NodeExecutorError(
                f"aggregate.config.fn={fn_name!r} not in {sorted(_AGG_FNS.keys())}"
            )
        metric = config.get("metric")
        group_by = config.get("group_by")
        fn = _AGG_FNS[fn_name]

        if group_by is None:
            values = self._extract_values(rows, metric, fn_name)
            return NodeResult(
                status="completed",
                output_data={
                    "groups": [{"key": None, "value": fn(values)}],
                    "total_rows": len(rows),
                    "fn": fn_name,
                },
            )

        buckets: dict[Any, list[Any]] = {}
        for row in rows:
            if not isinstance(row, dict):
                continue
            key = row.get(group_by)
            buckets.setdefault(key, []).append(row)
        groups = []
        for key, group_rows in buckets.items():
            values = self._extract_values(group_rows, metric, fn_name)
            groups.append({"key": key, "value": fn(values)})
        return NodeResult(
            status="completed",
            output_data={
                "groups": sorted(groups, key=lambda g: (g["key"] is None, str(g["key"]))),
                "total_rows": len(rows),
                "fn": fn_name,
            },
        )

    @staticmethod
    def _extract_values(rows: list[Any], metric: Any, fn_name: str) -> list[Any]:
        if fn_name == "count":
            return list(rows)
        if not metric:
            raise NodeExecutorError(f"aggregate.config.metric required for fn={fn_name}")
        out = []
        for row in rows:
            if isinstance(row, dict):
                v = row.get(metric)
                if isinstance(v, (int, float)):
                    out.append(v)
        return out


class NoopExecutor(NodeExecutor):
    """noop — pure pass-through for BPMN flow markers (start/end/intermediate/
    boundary events) that carry no Kaori action. Lets a BPMN-authored workflow
    run end-to-end instead of failing 'No executor for None' on its start event.

    Output: {noop: True} (+ echoes config 'value' if provided).
    """
    node_type_key = "noop"
    side_effect_class = SideEffectClass.PURE

    async def execute(self, ctx: NodeContext, config: dict[str, Any]) -> NodeResult:
        return NodeResult(
            status="completed",
            output_data={"noop": True, "value": _resolve(config.get("value"), ctx)},
        )
