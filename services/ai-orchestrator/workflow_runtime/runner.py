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
from .items import as_items
from .event_store import EventType, append_event
from .state_machine import (
    StateTransitionDenied,
    transition_node_status,
    transition_workflow_status,
)
from . import state_store as _store
from .compensation import run_compensation_chain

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


# ─── Branch gating (if_else / switch) ────────────────────────────────────────
# A decision node emits which arm it took (if_else → output.branch 'true'/'false';
# switch → output.matched_case). The runner uses that to mark the NOT-taken
# branch's edges dead, so downstream nodes on the dead arm are skipped instead of
# all running unconditionally. Convention: an outgoing edge identifies its arm via
# condition_expr / label token, or is_default. Unrecognised token → edge stays
# live (never silently prune what we can't interpret — back-compat for edges that
# carry a raw expression rather than a branch token).

_TRUE_TOKENS = {"true", "yes", "có", "co", "t", "1", "pass", "passed"}
_FALSE_TOKENS = {"false", "no", "không", "khong", "else", "f", "0", "default", "fail"}


def _edge_branch_token(edge: dict[str, Any]) -> Optional[str]:
    # is_default wins: a default arm is identified by the flag, not by any
    # leftover raw condition text it may also carry.
    if edge.get("is_default"):
        return "default"
    for k in ("condition_expr", "label"):
        v = edge.get(k)
        if v:
            t = str(v).strip().lower()
            if t:
                return t
    return None


def _edge_is_live(edge: dict[str, Any], src_output: Optional[dict[str, Any]]) -> bool:
    """Is this outgoing edge taken, given its source node's output?

    src_output is None when the source was itself skipped (dead upstream) → the
    edge is dead, propagating the skip down the branch.

    When the source IS a decision (emits 'branch' / 'matched_case'), an arm
    fires ONLY if its token matches the chosen branch. An edge with no token or
    an unrecognised token is treated as DEAD — a decision picked a specific arm,
    so a mistagged/untagged edge must not become a silent catch-all that fires
    on every branch. (Non-decision sources keep every outgoing edge live.)
    """
    # None = source not in prior_outputs; {__skipped__} = source was skipped.
    # Both mean a dead upstream → edge dead (propagate the skip).
    if src_output is None:
        return False
    if isinstance(src_output, dict) and src_output.get("__skipped__") is True:
        return False
    branch = src_output.get("branch") if isinstance(src_output, dict) else None
    matched = src_output.get("matched_case") if isinstance(src_output, dict) else None
    token = _edge_branch_token(edge)

    if branch in ("true", "false"):
        if token in _TRUE_TOKENS:
            return branch == "true"
        if token in _FALSE_TOKENS:
            return branch == "false"
        return False  # decision took a specific arm; this edge isn't tagged for it
    if matched is not None:
        if token == "default":
            return str(matched).lower() == "default"
        if token is None:
            return False
        return token == str(matched).lower()
    return True  # non-decision source → always live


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
            # ADR-0035 B5: only 'main' edges are data flow → DAG ordering. ai_*
            # ports are side connections (agent tools/memory/model), not steps.
            if (e.get("port_type") or "main") != "main":
                continue
            # BPMN message flows are cross-pool async signals, NOT sequence
            # steps — they must not create a topological dependency.
            if e.get("flow_kind") == "message":
                continue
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

    @staticmethod
    def side_connections(edges: list[dict], node_id) -> dict[str, list[str]]:
        """ADR-0035 B5 — typed side connections feeding ``node_id``, grouped by
        port_type ({'ai_tool': [src,...], ...}). Only non-'main' edges; the
        agent executor reads this to find its tools/memory/model."""
        out: dict[str, list[str]] = {}
        tgt = str(node_id)
        for e in edges:
            port = e.get("port_type") or "main"
            if port == "main" or str(e["target_node_id"]) != tgt:
                continue
            out.setdefault(port, []).append(str(e["source_node_id"]))
        return out

    # ─── DB persistence ──────────────────────────────────────────────

    @staticmethod
    async def load_workflow(workflow_id: UUID, enterprise_id: UUID) -> WorkflowSnapshot:
        """P1.1 — delegates SQL to state_store; runner stays orchestration-only."""
        wf = await _store.load_workflow_definition(enterprise_id, workflow_id)
        if wf is None:
            raise WorkflowRunError(f"Workflow {workflow_id} not found or not visible")
        return WorkflowSnapshot(
            workflow_id=wf["workflow_id"],
            enterprise_id=wf["enterprise_id"],
            workspace_id=wf["workspace_id"],
            nodes=wf["nodes"],
            edges=wf["edges"],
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
        from ai_orchestrator.shared.db import acquire_for_tenant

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
        run_id = row["run_id"]
        # P0.1 event sourcing — emit workflow_created on creation. Errors
        # during event append are non-fatal at this stage (the run row
        # already exists; admin reconciliation can backfill).
        try:
            await append_event(
                enterprise_id=enterprise_id,
                run_id=run_id,
                event_type=EventType.WORKFLOW_CREATED,
                payload={
                    "workflow_id":     str(workflow_id),
                    "trigger_source":  trigger_source,
                    "idempotency_key": idempotency_key,
                    "input_keys":      sorted(input_data.keys()) if isinstance(input_data, dict) else [],
                },
                actor_user_id=triggered_by,
            )
        except Exception:  # noqa: BLE001
            log.exception("workflow_event.create_failed",
                           run_id=str(run_id), enterprise_id=str(enterprise_id))
        return run_id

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
        """Update workflow_runs row via the formal state machine (P0.2).

        Status changes go through transition_workflow_status() which
        validates the FROM→TO pair against ALLOWED_WORKFLOW. The side
        columns (output_data, error_summary, ended_at) are written
        unconditionally inside the same transaction.

        Gap 1: wrapped with retry + DbWriteExhausted absorber so a
        transient DB blip doesn't abort the run loop. After retries
        exhausted, the runner continues with a stale workflow_runs
        row + emits a metric so ops can spot the divergence.
        """
        async def _do():
            from ai_orchestrator.shared.db import acquire_for_tenant
            async with acquire_for_tenant(enterprise_id) as conn:
                async with conn.transaction():
                    try:
                        await transition_workflow_status(
                            conn, run_id=run_id, new_status=status,
                        )
                    except StateTransitionDenied as e:
                        log.warning("workflow_run.transition_denied",
                                      run_id=str(run_id),
                                      from_state=e.from_state,
                                      to_state=e.to_state)
                        return
                    side_params: list[Any] = []
                    side_clauses: list[str] = []
                    if output_data is not None:
                        side_clauses.append(f"output_data = ${len(side_params) + 1}")
                        side_params.append(json.dumps(output_data))
                    if error_summary is not None:
                        side_clauses.append(f"error_summary = ${len(side_params) + 1}")
                        side_params.append(error_summary)
                    if ended:
                        side_clauses.append(f"ended_at = ${len(side_params) + 1}")
                        side_params.append(datetime.now(timezone.utc))
                    if side_clauses:
                        side_params.append(run_id)
                        side_sql = (
                            f"UPDATE workflow_runs SET {', '.join(side_clauses)} "
                            f"WHERE run_id = ${len(side_params)}"
                        )
                        await conn.execute(side_sql, *side_params)

        try:
            await _store._retry_db_write("_update_run_status", _do)
        except _store.DbWriteExhausted:
            # Runner continues — state_store.exhausted log already
            # recorded the failure with full detail. The runner's view
            # of `current_status` is now in memory only; the DB row
            # stays at the prior status. Caller (admin / FE poller)
            # sees a stale row but the run still completes its loop.
            log.error(
                "workflow_run.state_write_unreachable",
                run_id=str(run_id),
                attempted_status=status,
            )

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
        """UPSERT a workflow_run_nodes row for this (run, node).

        P1.1 — delegates to state_store. Runner no longer owns the SQL.
        Gap 1 — absorbs DbWriteExhausted so runner loop survives the
        per-node write failing after retries.
        """
        try:
            await _store.upsert_run_node(
                run_id=run_id, node=node, enterprise_id=enterprise_id,
                side_effect_class=side_effect_class, status=status,
                input_data=input_data, output_data=output_data,
                error_message=error_message,
            )
        except _store.DbWriteExhausted:
            log.error(
                "workflow_run.node_write_unreachable",
                run_id=str(run_id),
                node_id=str(node.get("node_id")),
                node_type_key=node.get("node_type_catalog_key"),
                attempted_status=status,
            )

    # ─── Run loop ────────────────────────────────────────────────────

    async def run(
        self,
        *,
        run_id:        UUID,
        enterprise_id: UUID,
        user_id:       Optional[UUID] = None,
    ) -> dict[str, Any]:
        """Execute the run end-to-end. Returns terminal state summary.

        Resume-aware: on a second call (e.g. after approval resume), nodes
        already marked 'completed' in workflow_run_nodes are skipped + their
        outputs reloaded into prior_outputs. approval_gate nodes with a
        resolved workflow_approvals row are treated as 'completed' before
        the executor runs."""
        # Determine if this is a fresh start or a resume (for event tagging)
        current = await self._fetch_run_status(run_id, enterprise_id)
        is_resume = current in ("awaiting_approval", "running")

        await self._update_run_status(run_id, enterprise_id, status="running")
        await self._emit(
            run_id, enterprise_id,
            EventType.WORKFLOW_RESUMED if is_resume else EventType.WORKFLOW_STARTED,
            actor_user_id=user_id,
        )

        try:
            run_row = await self._load_run(run_id, enterprise_id)
            snapshot = await self.load_workflow(run_row["workflow_id"], enterprise_id)
            ordered = self.topological_order(snapshot)
        except WorkflowRunError as e:
            await self._update_run_status(
                run_id, enterprise_id,
                status="failed", error_summary=str(e), ended=True,
            )
            await self._emit(run_id, enterprise_id, EventType.WORKFLOW_FAILED,
                              payload={"error": str(e)})
            return {"status": "failed", "error": str(e)}

        # Preload completed nodes + resolved approvals for resume safety
        prior_completed = await self._load_completed_outputs(run_id, enterprise_id)
        resolved_approvals = await self._load_resolved_approvals(run_id, enterprise_id)

        prior_outputs: dict[str, dict[str, Any]] = dict(prior_completed)
        # ADR-0034: item-envelope view of completed outputs, rebuilt from the
        # persisted single dicts (each → a one-item envelope). Runs alongside
        # prior_outputs; nothing persisted changes. Lossless for today's
        # single-dict executors; multi-item persistence is a later PR.
        prior_items: dict[str, list] = {
            nid: as_items(od) for nid, od in prior_completed.items()
        }
        initial_input = run_row.get("input_data") or {}
        if isinstance(initial_input, str):
            initial_input = json.loads(initial_input) if initial_input else {}

        # Branch gating: incoming 'main' edges per node + the set of nodes
        # skipped because their branch wasn't taken. topo order guarantees a
        # node's predecessors are processed before it, so prior_outputs/skipped
        # are authoritative by the time we reach each node.
        incoming_main: dict[str, list[dict]] = {}
        for e in snapshot.edges:
            if (e.get("port_type") or "main") != "main":
                continue
            if e.get("flow_kind") == "message":   # async signal, not a gating arm
                continue
            incoming_main.setdefault(str(e["target_node_id"]), []).append(e)
        skipped: set[str] = set()

        for node in ordered:
            node_key = str(node["node_id"])

            # Skip nodes already completed in a prior run() invocation.
            if node_key in prior_completed:
                await self._emit(
                    run_id, enterprise_id, EventType.NODE_SKIPPED,
                    node_id=node["node_id"],
                    payload={"output_data": prior_completed[node_key]},
                )
                continue

            # Branch gating — a node with incoming 'main' edges runs only if at
            # least one of them is live (taken arm of an upstream decision, or a
            # plain edge from a completed node). All arms dead → skip the node
            # (and, transitively, everything only reachable through it).
            # A 'join' (parallel_join) must wait for ALL its incoming arms to be
            # live (its whole point is to converge the parallel branches); every
            # other node activates if ANY incoming arm is live (a decision merge).
            preds = incoming_main.get(node_key, [])
            _gate = all if node["node_type_catalog_key"] == "join" else any
            if preds and not _gate(
                _edge_is_live(e, prior_outputs.get(str(e["source_node_id"])))
                for e in preds
            ):
                skipped.add(node_key)
                # Mark the skip in prior_outputs so a downstream node that reads
                # $.thisNode.* gets the SKIPPED sentinel (fail loud) instead of a
                # silent None/[] — and so _edge_is_live keeps propagating the skip.
                prior_outputs[node_key] = {"__skipped__": True}
                await self._record_node(
                    run_id=run_id, node=node, enterprise_id=enterprise_id,
                    side_effect_class="skipped", status="skipped",
                    input_data={"reason": "branch_not_taken"},
                )
                await self._emit(
                    run_id, enterprise_id, EventType.NODE_SKIPPED,
                    node_id=node["node_id"],
                    payload={"reason": "branch_not_taken"},
                )
                continue

            # approval_gate: if workflow_approvals.status='approved',
            # convert to completed without re-invoking executor.
            if node["node_type_catalog_key"] == "approval_gate":
                resolved = resolved_approvals.get(node_key)
                if resolved and resolved["status"] == "approved":
                    output = {
                        "paused": False,
                        "auto_approved": False,
                        "approval_id": str(resolved["approval_id"]),
                        "resolved_by_user_id": (
                            str(resolved["resolved_by_user_id"])
                            if resolved["resolved_by_user_id"] else None
                        ),
                        "decision_note": resolved["decision_note"] or "",
                    }
                    await self._record_node(
                        run_id=run_id, node=node, enterprise_id=enterprise_id,
                        side_effect_class="write_idempotent",
                        status="completed",
                        input_data={},
                        output_data=output,
                    )
                    await self._emit(
                        run_id, enterprise_id, EventType.APPROVAL_RESOLVED,
                        node_id=node["node_id"],
                        payload={
                            "decision":     "approved",
                            "approval_id":  str(resolved["approval_id"]),
                            "decision_note": resolved["decision_note"] or "",
                        },
                        actor_user_id=resolved["resolved_by_user_id"],
                    )
                    await self._emit(
                        run_id, enterprise_id, EventType.NODE_COMPLETED,
                        node_id=node["node_id"],
                        payload={"output_data": output},
                    )
                    prior_outputs[node_key] = output
                    prior_items[node_key] = as_items(output)
                    continue
                if resolved and resolved["status"] == "rejected":
                    await self._emit(
                        run_id, enterprise_id, EventType.APPROVAL_RESOLVED,
                        node_id=node["node_id"],
                        payload={"decision": "rejected",
                                  "approval_id": str(resolved["approval_id"]),
                                  "decision_note": resolved["decision_note"] or ""},
                        actor_user_id=resolved["resolved_by_user_id"],
                    )
                    await self._update_run_status(
                        run_id, enterprise_id,
                        status="failed",
                        error_summary=f"Approval rejected at node {node_key}",
                        ended=True,
                    )
                    await self._emit(
                        run_id, enterprise_id, EventType.WORKFLOW_FAILED,
                        payload={"error": "approval_rejected",
                                  "stalled_node": node_key},
                    )
                    return {"status": "failed",
                             "error": "approval_rejected",
                             "stalled_node": node_key}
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
                await self._emit(
                    run_id, enterprise_id, EventType.NODE_FAILED,
                    node_id=node["node_id"],
                    payload={"error": f"No executor for {node_type_key!r}",
                              "node_type_key": node_type_key},
                )
                await self._emit(
                    run_id, enterprise_id, EventType.WORKFLOW_FAILED,
                    payload={"error": f"No executor for {node_type_key!r}",
                              "stalled_node": str(node["node_id"])},
                )
                return {"status": "failed",
                         "error": f"No executor for {node_type_key!r}",
                         "stalled_node": str(node["node_id"])}

            # ADR-0034 B3: pin the node-type version the node was built on
            # (snapshot in workflow_nodes.type_version), falling back to the
            # registered executor when only that version exists.
            node_type_version = int(node.get("type_version") or 1)
            executor: NodeExecutor = self._registry.get_versioned(
                node_type_key, node_type_version)
            ctx = NodeContext(
                enterprise_id=enterprise_id,
                workspace_id=snapshot.workspace_id,
                workflow_id=snapshot.workflow_id,
                run_id=run_id,
                node_id=node["node_id"],
                user_id=user_id,
                input_data=initial_input,
                prior_outputs=prior_outputs,
                prior_items=prior_items,
                connections=self.side_connections(snapshot.edges, node["node_id"]),
            )
            config = node.get("config_json") or {}
            if isinstance(config, str):
                config = json.loads(config) if config else {}

            await self._emit(
                run_id, enterprise_id, EventType.NODE_STARTED,
                node_id=node["node_id"],
                payload={"node_type_key": node_type_key,
                          "side_effect_class": executor.side_effect_class.value,
                          "type_version": node_type_version},
            )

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
                await self._emit(
                    run_id, enterprise_id, EventType.NODE_FAILED,
                    node_id=node["node_id"],
                    payload={"error": str(e),
                              "error_type": type(e).__name__},
                )
                await self._update_run_status(
                    run_id, enterprise_id,
                    status="failed", error_summary=str(e), ended=True,
                )
                await self._emit(
                    run_id, enterprise_id, EventType.WORKFLOW_FAILED,
                    payload={"error": str(e),
                              "stalled_node": str(node["node_id"])},
                )
                await self._compensate_safe(run_id, enterprise_id, node["node_id"])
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
                await self._emit(
                    run_id, enterprise_id, EventType.NODE_FAILED,
                    node_id=node["node_id"],
                    payload={"error": f"{type(e).__name__}: {e}",
                              "error_type": type(e).__name__},
                )
                await self._update_run_status(
                    run_id, enterprise_id,
                    status="failed",
                    error_summary=f"{type(e).__name__}: {e}",
                    ended=True,
                )
                await self._emit(
                    run_id, enterprise_id, EventType.WORKFLOW_FAILED,
                    payload={"error": f"{type(e).__name__}: {e}",
                              "stalled_node": str(node["node_id"])},
                )
                await self._compensate_safe(run_id, enterprise_id, node["node_id"])
                return {"status": "failed",
                         "error": f"{type(e).__name__}: {e}",
                         "stalled_node": str(node["node_id"])}

            # Decision contract guard: if_else/switch MUST emit the branch signal
            # the gating relies on. If a (mis)modified executor omits it, fail
            # loud instead of letting _edge_is_live treat the node as non-decision
            # and fire EVERY arm.
            if result.status == "completed" and node_type_key in ("if_else", "switch"):
                _need = "branch" if node_type_key == "if_else" else "matched_case"
                if not (isinstance(result.output_data, dict)
                        and _need in result.output_data):
                    msg = (f"decision node {node_type_key!r} did not emit "
                           f"{_need!r} — cannot route branches")
                    await self._record_node(
                        run_id=run_id, node=node, enterprise_id=enterprise_id,
                        side_effect_class=executor.side_effect_class.value,
                        status="failed", input_data=config, error_message=msg,
                    )
                    await self._emit(
                        run_id, enterprise_id, EventType.NODE_FAILED,
                        node_id=node["node_id"],
                        payload={"error": msg, "error_type": "DecisionContractError"})
                    await self._update_run_status(
                        run_id, enterprise_id, status="failed",
                        error_summary=msg, ended=True)
                    await self._emit(
                        run_id, enterprise_id, EventType.WORKFLOW_FAILED,
                        payload={"error": msg, "stalled_node": str(node["node_id"])})
                    return {"status": "failed", "error": msg,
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
            prior_items[str(node["node_id"])] = as_items(result.output_data)

            if result.status == "awaiting_approval":
                await self._emit(
                    run_id, enterprise_id, EventType.NODE_PAUSED,
                    node_id=node["node_id"],
                    payload={"output_data": result.output_data},
                )
                await self._update_run_status(
                    run_id, enterprise_id,
                    status="awaiting_approval",
                )
                await self._emit(
                    run_id, enterprise_id, EventType.WORKFLOW_PAUSED,
                    payload={"paused_at_node": str(node["node_id"])},
                )
                return {"status": "awaiting_approval",
                         "paused_at_node": str(node["node_id"])}
            if result.status == "failed":
                await self._emit(
                    run_id, enterprise_id, EventType.NODE_FAILED,
                    node_id=node["node_id"],
                    payload={"error": result.error_message},
                )
                await self._update_run_status(
                    run_id, enterprise_id,
                    status="failed",
                    error_summary=result.error_message,
                    ended=True,
                )
                await self._emit(
                    run_id, enterprise_id, EventType.WORKFLOW_FAILED,
                    payload={"error": result.error_message,
                              "stalled_node": str(node["node_id"])},
                )
                await self._compensate_safe(run_id, enterprise_id, node["node_id"])
                return {"status": "failed",
                         "error": result.error_message,
                         "stalled_node": str(node["node_id"])}

            # Success path
            await self._emit(
                run_id, enterprise_id, EventType.NODE_COMPLETED,
                node_id=node["node_id"],
                payload={"output_data": result.output_data},
            )

        await self._update_run_status(
            run_id, enterprise_id,
            status="completed",
            output_data=prior_outputs,
            ended=True,
        )
        executed = len(ordered) - len(skipped)
        await self._emit(
            run_id, enterprise_id, EventType.WORKFLOW_COMPLETED,
            payload={"nodes_executed": executed,
                      "nodes_skipped":  len(skipped),
                      "output_data":   prior_outputs},
        )
        return {"status": "completed", "nodes_executed": executed,
                 "nodes_skipped": len(skipped)}

    # ─── Compensation hook (P1.4) ───────────────────────────────────

    @staticmethod
    async def _compensate_safe(
        run_id:         UUID,
        enterprise_id:  UUID,
        failed_node_id: UUID,
    ) -> None:
        """Best-effort compensation chain — never raises. The runner
        already in a failure return path; compensation is bonus.
        """
        try:
            await run_compensation_chain(
                enterprise_id=enterprise_id,
                run_id=run_id,
                failed_node_id=failed_node_id,
            )
        except Exception:  # noqa: BLE001
            log.exception("compensation.chain_top_level_error",
                            run_id=str(run_id))

    # ─── Event store integration (P0.1) ─────────────────────────────

    @staticmethod
    async def _emit(
        run_id:         UUID,
        enterprise_id:  UUID,
        event_type:     EventType,
        *,
        node_id:        Optional[UUID] = None,
        payload:        Optional[dict[str, Any]] = None,
        actor_user_id:  Optional[UUID] = None,
    ) -> None:
        """Best-effort event emission. Failures logged but don't block
        the runner — workflow_runs.status remains the immediate view of
        truth; events provide the audit + replay trail."""
        try:
            await append_event(
                enterprise_id=enterprise_id,
                run_id=run_id,
                event_type=event_type,
                node_id=node_id,
                payload=payload or {},
                actor_user_id=actor_user_id,
            )
        except Exception:  # noqa: BLE001
            log.exception("workflow_event.emit_failed",
                           run_id=str(run_id),
                           event_type=event_type.value)

    # P1.1 — these methods now thin-wrap state_store so callers + tests
    # keep their import surface unchanged.
    @staticmethod
    async def _fetch_run_status(run_id: UUID, enterprise_id: UUID) -> Optional[str]:
        return await _store.fetch_run_status(enterprise_id, run_id)

    @staticmethod
    async def _load_run(run_id: UUID, enterprise_id: UUID) -> dict[str, Any]:
        row = await _store.load_run(enterprise_id, run_id)
        if row is None:
            raise WorkflowRunError(f"Run {run_id} not found")
        return row

    @staticmethod
    async def _load_completed_outputs(
        run_id:        UUID,
        enterprise_id: UUID,
    ) -> dict[str, dict[str, Any]]:
        return await _store.load_completed_node_outputs(enterprise_id, run_id)

    @staticmethod
    async def _load_resolved_approvals(
        run_id:        UUID,
        enterprise_id: UUID,
    ) -> dict[str, dict[str, Any]]:
        return await _store.load_resolved_approvals(enterprise_id, run_id)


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


async def resume_after_approval(
    *,
    run_id:         UUID,
    enterprise_id:  UUID,
    user_id:        Optional[UUID] = None,
) -> dict[str, Any]:
    """Resume an awaiting_approval run by re-walking from where it paused.

    The runner's topological loop will re-encounter the approval_gate
    node (now resolved to status='approved' in workflow_approvals) and
    convert it to 'completed' via _replay_approval, then proceed to
    downstream nodes.
    """
    from ai_orchestrator.shared.db import acquire_for_tenant

    # Sanity check: run actually in awaiting_approval state
    async with acquire_for_tenant(enterprise_id) as conn:
        row = await conn.fetchrow(
            "SELECT status FROM workflow_runs WHERE run_id = $1",
            run_id,
        )
    if row is None:
        raise WorkflowRunError(f"Run {run_id} not found")
    if row["status"] != "awaiting_approval":
        raise WorkflowRunError(
            f"Run {run_id} status={row['status']!r}, cannot resume"
        )

    runner = WorkflowRunner()
    return await runner.run(
        run_id=run_id,
        enterprise_id=enterprise_id,
        user_id=user_id,
    )
