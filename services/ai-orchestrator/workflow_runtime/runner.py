"""
WorkflowRunner — in-process workflow execution.

Phase 1 implementation: synchronous topo-sort + sequential node
execution, persisting state in ``workflow_runs`` + ``workflow_run_nodes``
(mig 088). Closes the "templates are seed-only" gap from the 2026-05-19
workflow-gap audit.

The runner is intentionally Temporal-free for the simplest path: it
runs inside the ai-orchestrator process as a background task spawned
from POST /workflows/{id}/run. Phase 2 wraps the same NodeExecutor.execute
calls inside Temporal activities for crash-recovery + retries — the
executor contract doesn't change.

State machine
=============
  pending           — row created, ready to start
  running           — runner picked up + executing nodes
  awaiting_approval — paused at an approval_gate node (resume API
                      flips back to running)
  completed         — every reachable node done (success terminal)
  failed            — a node raised + retries exhausted (terminal)
  cancelled         — user cancelled before completion

Topological ordering
====================
Workflow edges form a DAG (mig 053 enforces no cycles at save). The
runner does Kahn's algorithm + executes in that order. Approval_gate
PAUSES the run by recording awaiting_approval status on the run + node;
later POST /workflow-runs/{run_id}/approve resumes from there.

K-1 / K-12: enterprise_id flows through every persistence call via
acquire_for_tenant. NodeContext carries it through to each executor.

K-13: workflow_runs.idempotency_key UNIQUE per tenant — same caller
POST /workflows/{id}/run with same Idempotency-Key returns the existing
run_id instead of starting a duplicate run.

K-17: every workflow_run_nodes row records the node's side_effect_class
for post-mortem.
"""
from __future__ import annotations

import asyncio
import json
from dataclasses import dataclass
from datetime import datetime, timezone
from typing import Any, Optional
from uuid import UUID

import structlog

from .node_executor import (
    NodeContext,
    NodeExecutor,
    NodeExecutorError,
    NodeResult,
    REGISTRY,
)
from .side_effect import SideEffectClass

# Force builtin executors to register at import.
from . import executors as _executors  # noqa: F401

log = structlog.get_logger()


@dataclass
class WorkflowSnapshot:
    """Workflow definition pulled from DB at run start."""
    workflow_id:    UUID
    enterprise_id:  UUID
    workspace_id:   Optional[UUID]
    nodes:          list[dict]   # node_id, node_type_catalog_key, config_json, sequence_order
    edges:          list[dict]   # source_node_id, target_node_id, condition_expr


class WorkflowRunError(Exception):
    """Runner-level failure that should fail the run + propagate."""


class WorkflowRunner:
    """In-process runner. Caller instantiates once per run and awaits
    ``run()``."""

    def __init__(self) -> None:
        self._registry = REGISTRY

    # ─── Topo sort ───────────────────────────────────────────────────

    @staticmethod
    def topological_order(snapshot: WorkflowSnapshot) -> list[dict]:
        """Kahn's algorithm. Returns nodes in execution order.
        Raises WorkflowRunError on cycle (mig 053 enforces no cycle at
        save time, so this is defensive)."""
        nodes_by_id = {n["node_id"]: n for n in snapshot.nodes}
        indegree: dict[str, int] = {nid: 0 for nid in nodes_by_id}
        adj: dict[str, list[str]] = {nid: [] for nid in nodes_by_id}
        for e in snapshot.edges:
            src = str(e["source_node_id"])
            tgt = str(e["target_node_id"])
            if src not in indegree or tgt not in indegree:
                continue
            adj[src].append(tgt)
            indegree[tgt] += 1

        # Stable seed: nodes with zero indegree, ordered by sequence_order.
        ready: list[str] = sorted(
            (nid for nid, d in indegree.items() if d == 0),
            key=lambda nid: (nodes_by_id[nid].get("sequence_order", 0), nid),
        )
        order: list[dict] = []
        while ready:
            nid = ready.pop(0)
            order.append(nodes_by_id[nid])
            for next_nid in sorted(adj[nid]):
                indegree[next_nid] -= 1
                if indegree[next_nid] == 0:
                    ready.append(next_nid)

        if len(order) != len(nodes_by_id):
            raise WorkflowRunError(
                f"Cycle detected in workflow — visited {len(order)}/{len(nodes_by_id)} nodes"
            )
        return order

    # ─── DB persistence ──────────────────────────────────────────────

    @staticmethod
    async def load_workflow(workflow_id: UUID, enterprise_id: UUID) -> WorkflowSnapshot:
        from shared.db import acquire_for_tenant

        async with acquire_for_tenant(enterprise_id) as conn:
            wf_row = await conn.fetchrow(
                "SELECT workflow_id, enterprise_id, workspace_id "
                "FROM workflows WHERE workflow_id = $1",
                workflow_id,
            )
            if wf_row is None:
                raise WorkflowRunError(f"Workflow {workflow_id} not found or not visible")
            node_rows = await conn.fetch(
                "SELECT node_id, node_type_catalog_key, config_json, sequence_order "
                "FROM workflow_nodes WHERE workflow_id = $1 "
                "ORDER BY sequence_order, node_id",
                workflow_id,
            )
            edge_rows = await conn.fetch(
                "SELECT source_node_id, target_node_id, condition_expr "
                "FROM workflow_edges WHERE workflow_id = $1",
                workflow_id,
            )
        return WorkflowSnapshot(
            workflow_id=wf_row["workflow_id"],
            enterprise_id=wf_row["enterprise_id"],
            workspace_id=wf_row["workspace_id"],
            nodes=[dict(r) for r in node_rows],
            edges=[dict(r) for r in edge_rows],
        )

    @staticmethod
    async def create_run(
        *,
        workflow_id:      UUID,
        enterprise_id:    UUID,
        workspace_id:     Optional[UUID],
        triggered_by:     Optional[UUID],
        trigger_source:   str,
        input_data:       dict[str, Any],
        idempotency_key:  Optional[str],
    ) -> UUID:
        """Insert workflow_runs row (or return existing on idempotency hit).
        Returns run_id."""
        from shared.db import acquire_for_tenant

        async with acquire_for_tenant(enterprise_id) as conn:
            if idempotency_key:
                existing = await conn.fetchrow(
                    "SELECT run_id FROM workflow_runs "
                    "WHERE enterprise_id = $1 AND idempotency_key = $2",
                    enterprise_id, idempotency_key,
                )
                if existing:
                    log.info("workflow_run.idempotency_hit",
                              run_id=str(existing["run_id"]),
                              idempotency_key=idempotency_key)
                    return existing["run_id"]
            row = await conn.fetchrow(
                """INSERT INTO workflow_runs
                       (workflow_id, enterprise_id, workspace_id, status,
                        triggered_by_user_id, trigger_source,
                        input_data, idempotency_key)
                   VALUES ($1, $2, $3, 'pending', $4, $5, $6, $7)
                   RETURNING run_id""",
                workflow_id, enterprise_id, workspace_id,
                triggered_by, trigger_source,
                json.dumps(input_data), idempotency_key,
            )
        return row["run_id"]

    @staticmethod
    async def _update_run_status(
        run_id:        UUID,
        enterprise_id: UUID,
        *,
        status:        str,
        output_data:   Optional[dict] = None,
        error_summary: Optional[str] = None,
        ended:         bool = False,
    ) -> None:
        from shared.db import acquire_for_tenant

        params: list[Any] = [status]
        set_clauses: list[str] = ["status = $1"]
        if output_data is not None:
            set_clauses.append(f"output_data = ${len(params) + 1}")
            params.append(json.dumps(output_data))
        if error_summary is not None:
            set_clauses.append(f"error_summary = ${len(params) + 1}")
            params.append(error_summary)
        if ended:
            set_clauses.append(f"ended_at = ${len(params) + 1}")
            params.append(datetime.now(timezone.utc))
        params.append(run_id)
        sql = (
            f"UPDATE workflow_runs SET {', '.join(set_clauses)} "
            f"WHERE run_id = ${len(params)}"
        )
        async with acquire_for_tenant(enterprise_id) as conn:
            await conn.execute(sql, *params)

    @staticmethod
    async def _record_node(
        *,
        run_id:           UUID,
        node:             dict,
        enterprise_id:    UUID,
        side_effect_class: str,
        status:           str,
        input_data:       dict,
        output_data:      Optional[dict] = None,
        error_message:    Optional[str] = None,
    ) -> None:
        """UPSERT a workflow_run_nodes row for this (run, node)."""
        from shared.db import acquire_for_tenant

        async with acquire_for_tenant(enterprise_id) as conn:
            await conn.execute(
                """INSERT INTO workflow_run_nodes
                       (run_id, node_id, enterprise_id, node_type_key,
                        side_effect_class, sequence_order, status,
                        input_data, output_data, error_message,
                        started_at, ended_at)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10,
                           NOW(),
                           CASE WHEN $7 IN ('completed','failed','skipped')
                                THEN NOW() ELSE NULL END)
                   ON CONFLICT (run_id, node_id) DO UPDATE
                   SET status = EXCLUDED.status,
                       output_data = EXCLUDED.output_data,
                       error_message = EXCLUDED.error_message,
                       ended_at = CASE WHEN EXCLUDED.status IN ('completed','failed','skipped')
                                       THEN NOW() ELSE workflow_run_nodes.ended_at END,
                       retry_count = workflow_run_nodes.retry_count + 1""",
                run_id, node["node_id"], enterprise_id,
                node["node_type_catalog_key"], side_effect_class,
                node.get("sequence_order", 0), status,
                json.dumps(input_data),
                json.dumps(output_data) if output_data is not None else None,
                error_message,
            )

    # ─── Run loop ────────────────────────────────────────────────────

    async def run(
        self,
        *,
        run_id:        UUID,
        enterprise_id: UUID,
        user_id:       Optional[UUID] = None,
    ) -> dict[str, Any]:
        """Execute the run end-to-end. Returns terminal state summary."""
        await self._update_run_status(run_id, enterprise_id, status="running")

        try:
            run_row = await self._load_run(run_id, enterprise_id)
            snapshot = await self.load_workflow(run_row["workflow_id"], enterprise_id)
            ordered = self.topological_order(snapshot)
        except WorkflowRunError as e:
            await self._update_run_status(
                run_id, enterprise_id,
                status="failed", error_summary=str(e), ended=True,
            )
            return {"status": "failed", "error": str(e)}

        prior_outputs: dict[str, dict[str, Any]] = {}
        initial_input = run_row.get("input_data") or {}
        if isinstance(initial_input, str):
            initial_input = json.loads(initial_input) if initial_input else {}

        for node in ordered:
            node_type_key = node["node_type_catalog_key"]
            if not self._registry.has(node_type_key):
                await self._record_node(
                    run_id=run_id, node=node, enterprise_id=enterprise_id,
                    side_effect_class="unknown",
                    status="failed",
                    input_data={"reason": "no executor registered"},
                    error_message=f"No executor for node_type_key={node_type_key!r}",
                )
                await self._update_run_status(
                    run_id, enterprise_id,
                    status="failed",
                    error_summary=f"No executor for {node_type_key!r}",
                    ended=True,
                )
                return {"status": "failed",
                         "error": f"No executor for {node_type_key!r}",
                         "stalled_node": str(node["node_id"])}

            executor: NodeExecutor = self._registry.get(node_type_key)
            ctx = NodeContext(
                enterprise_id=enterprise_id,
                workspace_id=snapshot.workspace_id,
                workflow_id=snapshot.workflow_id,
                run_id=run_id,
                node_id=node["node_id"],
                user_id=user_id,
                input_data=initial_input,
                prior_outputs=prior_outputs,
            )
            config = node.get("config_json") or {}
            if isinstance(config, str):
                config = json.loads(config) if config else {}

            try:
                result: NodeResult = await executor.execute(ctx, config)
            except NodeExecutorError as e:
                await self._record_node(
                    run_id=run_id, node=node, enterprise_id=enterprise_id,
                    side_effect_class=executor.side_effect_class.value,
                    status="failed",
                    input_data=config,
                    error_message=str(e),
                )
                await self._update_run_status(
                    run_id, enterprise_id,
                    status="failed", error_summary=str(e), ended=True,
                )
                return {"status": "failed", "error": str(e),
                         "stalled_node": str(node["node_id"])}
            except Exception as e:  # noqa: BLE001
                log.exception("workflow_run.node_exception",
                              run_id=str(run_id), node_id=str(node["node_id"]))
                await self._record_node(
                    run_id=run_id, node=node, enterprise_id=enterprise_id,
                    side_effect_class=executor.side_effect_class.value,
                    status="failed",
                    input_data=config,
                    error_message=f"{type(e).__name__}: {e}",
                )
                await self._update_run_status(
                    run_id, enterprise_id,
                    status="failed",
                    error_summary=f"{type(e).__name__}: {e}",
                    ended=True,
                )
                return {"status": "failed",
                         "error": f"{type(e).__name__}: {e}",
                         "stalled_node": str(node["node_id"])}

            await self._record_node(
                run_id=run_id, node=node, enterprise_id=enterprise_id,
                side_effect_class=executor.side_effect_class.value,
                status=result.status,
                input_data=config,
                output_data=result.output_data,
                error_message=result.error_message,
            )
            prior_outputs[str(node["node_id"])] = result.output_data

            if result.status == "awaiting_approval":
                await self._update_run_status(
                    run_id, enterprise_id,
                    status="awaiting_approval",
                )
                return {"status": "awaiting_approval",
                         "paused_at_node": str(node["node_id"])}
            if result.status == "failed":
                await self._update_run_status(
                    run_id, enterprise_id,
                    status="failed",
                    error_summary=result.error_message,
                    ended=True,
                )
                return {"status": "failed",
                         "error": result.error_message,
                         "stalled_node": str(node["node_id"])}

        await self._update_run_status(
            run_id, enterprise_id,
            status="completed",
            output_data=prior_outputs,
            ended=True,
        )
        return {"status": "completed", "nodes_executed": len(ordered)}

    @staticmethod
    async def _load_run(run_id: UUID, enterprise_id: UUID) -> dict[str, Any]:
        from shared.db import acquire_for_tenant

        async with acquire_for_tenant(enterprise_id) as conn:
            row = await conn.fetchrow(
                "SELECT run_id, workflow_id, input_data, status "
                "FROM workflow_runs WHERE run_id = $1",
                run_id,
            )
        if row is None:
            raise WorkflowRunError(f"Run {run_id} not found")
        return dict(row)


async def run_in_background(
    *,
    run_id:        UUID,
    enterprise_id: UUID,
    user_id:       Optional[UUID] = None,
) -> None:
    """Spawn-and-forget entry point for FastAPI BackgroundTasks.
    Catches all exceptions so a failed run never crashes the parent
    process — the failure already lives in workflow_runs.error_summary."""
    try:
        runner = WorkflowRunner()
        await runner.run(
            run_id=run_id,
            enterprise_id=enterprise_id,
            user_id=user_id,
        )
    except Exception:  # noqa: BLE001
        log.exception("workflow_run.background_crashed",
                       run_id=str(run_id),
                       enterprise_id=str(enterprise_id))
