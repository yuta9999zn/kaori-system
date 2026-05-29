"""BPMN 2.0 XML ↔ Kaori workflow_nodes/edges mapper.

Builder pivot 2026-05-29 (WORKFLOW_BUILDER_REDESIGN.md §11):
  Tầng 1  BPMN (bpmn-js)        = diagram source-of-truth (BPMN 2.0 XML)
  Tầng 2  engine Kaori (runner) = executes workflow_nodes/edges

The bpmn-js editor stores BPMN XML on `workflows.bpmn_xml` (mig 115). The
runner only understands nodes + edges, so this module is the two-way bridge:

  parse_bpmn_xml(xml)  → MappedDiagram(nodes, edges, warnings)
  build_bpmn_xml(...)  → BPMN 2.0 XML (inverse, for round-trip / export)

It is a **pure** transform — no DB, no I/O — so it stays trivially testable
and safe to call inside a request. The structural maps below MIRROR the FE
catalog `frontend/lib/bpmn/bpmn-elements.ts` (Approach A, anh chốt 2026-05-29):
keep the two in sync. The 45 executable action keys are NOT hardcoded here —
node_type_catalog (DB) stays the source of truth; callers pass the live key
set via ``known_node_types`` so this module never drifts from the registry.

bpmn-js / Camunda-moddle name element types as ``bpmn:PascalCase`` (e.g.
``bpmn:ServiceTask``) while the XML element local-name is camelCase
(``serviceTask``). We normalise XML local-names back to the ``bpmn:`` form so
the maps match the FE catalog exactly.
"""
from __future__ import annotations

import re
import xml.etree.ElementTree as ET
from dataclasses import dataclass, field
from typing import Optional

# BPMN 2.0 namespaces.
BPMN_NS = "http://www.omg.org/spec/BPMN/20100524/MODEL"
BPMNDI_NS = "http://www.omg.org/spec/BPMN/20100524/DI"
DI_NS = "http://www.omg.org/spec/DD/20100524/DI"
DC_NS = "http://www.omg.org/spec/DD/20100524/DC"
# Kaori extension namespace — carries kaori:nodeType on task carriers.
KAORI_NS = "http://kaori.ai/bpmn"

_NS = {"bpmn": BPMN_NS, "bpmndi": BPMNDI_NS, "di": DI_NS, "dc": DC_NS, "kaori": KAORI_NS}

# ── Structural maps — MIRROR frontend/lib/bpmn/bpmn-elements.ts ──────────────
# Structural BPMN elements (gateways) → node_type when no kaori:nodeType is set.
# Task carriers always read kaori:nodeType; gateways/events map directly.
BPMN_TO_NODETYPE: dict[str, str] = {
    "bpmn:ExclusiveGateway": "if_else",
    "bpmn:InclusiveGateway": "switch",
    "bpmn:ParallelGateway": "split",  # refined to 'join' by in/out degree below
}

# BPMN element types Kaori can execute (outside this set = design-only).
EXECUTABLE_BPMN_TYPES: frozenset[str] = frozenset({
    "bpmn:Task", "bpmn:ServiceTask", "bpmn:SendTask", "bpmn:ReceiveTask",
    "bpmn:UserTask", "bpmn:BusinessRuleTask", "bpmn:ScriptTask", "bpmn:ManualTask",
    "bpmn:ExclusiveGateway", "bpmn:InclusiveGateway", "bpmn:ParallelGateway",
    "bpmn:StartEvent", "bpmn:EndEvent", "bpmn:IntermediateCatchEvent",
    "bpmn:CallActivity", "bpmn:SubProcess",
})

# Element local-names we treat as nodes (everything else under a process that
# is not a sequenceFlow is ignored). Maps XML local-name → bpmn:PascalCase.
_TASK_LOCALS = {
    "task", "serviceTask", "sendTask", "receiveTask", "userTask",
    "businessRuleTask", "scriptTask", "manualTask", "callActivity", "subProcess",
}
_EVENT_LOCALS = {"startEvent", "endEvent", "intermediateCatchEvent", "intermediateThrowEvent",
                 "boundaryEvent"}
_GATEWAY_LOCALS = {"exclusiveGateway", "inclusiveGateway", "parallelGateway",
                   "complexGateway", "eventBasedGateway"}
_NODE_LOCALS = _TASK_LOCALS | _EVENT_LOCALS | _GATEWAY_LOCALS


class BpmnParseError(ValueError):
    """Raised when the supplied string is not parseable BPMN 2.0 XML."""


@dataclass
class MappedNode:
    """A BPMN flow element mapped onto the Kaori node shape.

    ``node_type`` is the node_type_catalog_key (executor key) when known,
    else the structural fallback from BPMN_TO_NODETYPE, else None (design-only).
    ``client_id`` mirrors the workflow_template definition convention so the
    output can feed clone_from_template-style persistence later.
    """
    client_id: str
    bpmn_type: str
    title: str
    node_type: Optional[str]
    executable: bool
    kaori_node_type: Optional[str] = None
    marker: Optional[str] = None          # message | timer | signal | conditional
    is_trigger: bool = False
    position_x: float = 0.0
    position_y: float = 0.0


@dataclass
class MappedEdge:
    """A BPMN sequenceFlow mapped onto the Kaori edge shape."""
    client_id: str
    source_client_id: str
    target_client_id: str
    condition: Optional[str] = None
    label: Optional[str] = None
    port_type: str = "main"               # ADR-0035 — sequenceFlow is always 'main'


@dataclass
class MappedDiagram:
    nodes: list[MappedNode] = field(default_factory=list)
    edges: list[MappedEdge] = field(default_factory=list)
    # Human-readable VN warnings for elements Kaori can't execute yet
    # (badge "⚙ Thiết kế — chưa thực thi") + structural problems.
    warnings: list[str] = field(default_factory=list)


# ── Type helpers ─────────────────────────────────────────────────────────────

def _to_bpmn_type(local_name: str) -> str:
    """serviceTask → bpmn:ServiceTask (bpmn-js / moddle naming)."""
    if not local_name:
        return ""
    return "bpmn:" + local_name[0].upper() + local_name[1:]


def _local(tag: str) -> str:
    """Strip the {namespace} prefix ET puts on tags."""
    return tag.rsplit("}", 1)[-1] if "}" in tag else tag


def resolve_node_type(
    bpmn_type: str,
    kaori_node_type: Optional[str] = None,
    known_node_types: Optional[set[str]] = None,
) -> Optional[str]:
    """node_type_catalog_key for a BPMN element (kaori:nodeType wins).

    When ``known_node_types`` is given (the live node_type_catalog keys), a
    kaori:nodeType outside it is ignored and we fall back to the structural
    map — so a stale/typo'd extension never produces a phantom executor key.
    """
    if kaori_node_type and (known_node_types is None or kaori_node_type in known_node_types):
        return kaori_node_type
    return BPMN_TO_NODETYPE.get(bpmn_type)


def is_executable(
    bpmn_type: str,
    kaori_node_type: Optional[str] = None,
    known_node_types: Optional[set[str]] = None,
) -> bool:
    """Can Kaori run this element (vs. design-only)? Mirrors FE isExecutable()."""
    if bpmn_type not in EXECUTABLE_BPMN_TYPES:
        return False
    is_task_carrier = (
        bpmn_type.endswith("Task")
        or bpmn_type in ("bpmn:CallActivity", "bpmn:SubProcess")
    )
    if is_task_carrier:
        return bool(
            kaori_node_type
            and (known_node_types is None or kaori_node_type in known_node_types)
        )
    return True  # gateway / start / end map directly


# ── Parse ─────────────────────────────────────────────────────────────────────

def parse_bpmn_xml(
    xml: str,
    known_node_types: Optional[set[str]] = None,
) -> MappedDiagram:
    """Parse BPMN 2.0 XML → MappedDiagram(nodes, edges, warnings).

    Pulls flow elements from every ``bpmn:process`` (pools/collaboration are
    flattened — pool/lane assignment is a later concern). Each non-flow element
    becomes a node; each ``sequenceFlow`` becomes a 'main' edge. Elements Kaori
    can't execute add a warning instead of being dropped.

    Raises BpmnParseError on malformed XML.
    """
    if not xml or not xml.strip():
        raise BpmnParseError("empty BPMN XML")
    # Cheap hardening against XML-entity expansion (billion-laughs) — the
    # builder never emits a DOCTYPE, so refuse one rather than pull in a dep.
    if re.search(r"<!(DOCTYPE|ENTITY)", xml, re.IGNORECASE):
        raise BpmnParseError("DOCTYPE/ENTITY declarations not allowed in BPMN XML")
    try:
        root = ET.fromstring(xml)
    except ET.ParseError as exc:  # noqa: PERF203
        raise BpmnParseError(f"invalid BPMN XML: {exc}") from exc

    diagram = MappedDiagram()
    raw_edges: list[MappedEdge] = []
    # in/out degree for gateway split-vs-join refinement.
    out_degree: dict[str, int] = {}
    in_degree: dict[str, int] = {}
    node_locals_by_id: dict[str, str] = {}

    # Collect DI bounds (bpmnElement → (x, y)) so positions round-trip.
    bounds: dict[str, tuple[float, float]] = {}
    for shape in root.iter(f"{{{BPMNDI_NS}}}BPMNShape"):
        ref = shape.get("bpmnElement")
        b = shape.find(f"{{{DC_NS}}}Bounds")
        if ref and b is not None:
            try:
                bounds[ref] = (float(b.get("x", 0)), float(b.get("y", 0)))
            except (TypeError, ValueError):
                pass

    # Walk every process. iter() reaches nested subprocess children too, but we
    # only descend one structural level here (flatten); good enough for v0.
    for proc in root.iter(f"{{{BPMN_NS}}}process"):
        for el in list(proc):
            local = _local(el.tag)
            el_id = el.get("id")
            if not el_id:
                continue
            if local == "sequenceFlow":
                src = el.get("sourceRef")
                tgt = el.get("targetRef")
                if not src or not tgt:
                    diagram.warnings.append(
                        f"Bỏ qua luồng '{el_id}' thiếu source/target."
                    )
                    continue
                cond_el = el.find(f"{{{BPMN_NS}}}conditionExpression")
                condition = (cond_el.text or "").strip() if cond_el is not None else None
                raw_edges.append(MappedEdge(
                    client_id=el_id,
                    source_client_id=src,
                    target_client_id=tgt,
                    condition=condition or None,
                    label=(el.get("name") or "").strip() or None,
                ))
                out_degree[src] = out_degree.get(src, 0) + 1
                in_degree[tgt] = in_degree.get(tgt, 0) + 1
            elif local in _NODE_LOCALS:
                node_locals_by_id[el_id] = local
                bpmn_type = _to_bpmn_type(local)
                kaori_nt = el.get(f"{{{KAORI_NS}}}nodeType")
                marker = _event_marker(el)
                node_type = resolve_node_type(bpmn_type, kaori_nt, known_node_types)
                px, py = bounds.get(el_id, (0.0, 0.0))
                diagram.nodes.append(MappedNode(
                    client_id=el_id,
                    bpmn_type=bpmn_type,
                    title=(el.get("name") or "").strip() or el_id,
                    node_type=node_type,
                    executable=is_executable(bpmn_type, kaori_nt, known_node_types),
                    kaori_node_type=kaori_nt,
                    marker=marker,
                    is_trigger=(local == "startEvent"),
                    position_x=px,
                    position_y=py,
                ))
            # else: dataObject / textAnnotation / association etc. — ignore.

    # Refine parallel gateways: more-in-than-out ⇒ a join, not a split.
    for n in diagram.nodes:
        if n.bpmn_type == "bpmn:ParallelGateway":
            outs = out_degree.get(n.client_id, 0)
            ins = in_degree.get(n.client_id, 0)
            if ins > 1 and outs <= 1:
                n.node_type = "join"
        if not n.executable:
            diagram.warnings.append(
                f"'{n.title}' ({n.bpmn_type}) chưa gán hành động Kaori — "
                "⚙ Thiết kế, chưa thực thi."
            )

    # Drop edges whose endpoints aren't real nodes (e.g. point at a textAnnotation).
    valid_ids = set(node_locals_by_id)
    for e in raw_edges:
        if e.source_client_id in valid_ids and e.target_client_id in valid_ids:
            diagram.edges.append(e)
        else:
            diagram.warnings.append(
                f"Bỏ qua luồng '{e.client_id}' nối tới phần tử không phải node."
            )

    if not any(n.is_trigger for n in diagram.nodes):
        diagram.warnings.append("Quy trình chưa có điểm bắt đầu (Start Event / trigger).")

    return diagram


def _event_marker(el: ET.Element) -> Optional[str]:
    """Detect timer/message/signal/conditional event-definition child."""
    for child in el:
        local = _local(child.tag)
        if local == "timerEventDefinition":
            return "timer"
        if local == "messageEventDefinition":
            return "message"
        if local == "signalEventDefinition":
            return "signal"
        if local == "conditionalEventDefinition":
            return "conditional"
    return None


# ── Build (inverse) ────────────────────────────────────────────────────────────

def build_bpmn_xml(
    nodes: list[MappedNode],
    edges: list[MappedEdge],
    *,
    process_id: str = "Process_kaori",
    process_name: str = "",
) -> str:
    """Generate BPMN 2.0 XML from mapped nodes + edges (inverse of parse).

    Emits a self-contained ``definitions`` with one ``process`` plus a minimal
    ``BPMNDiagram`` (shapes with bounds, edges with two waypoints) so bpmn-js
    can import it. Round-trips the semantic content parse_bpmn_xml produced.
    """
    ET.register_namespace("bpmn", BPMN_NS)
    ET.register_namespace("bpmndi", BPMNDI_NS)
    ET.register_namespace("di", DI_NS)
    ET.register_namespace("dc", DC_NS)
    ET.register_namespace("kaori", KAORI_NS)

    defs = ET.Element(f"{{{BPMN_NS}}}definitions", {
        "id": "Definitions_kaori",
        "targetNamespace": KAORI_NS,
    })
    proc = ET.SubElement(defs, f"{{{BPMN_NS}}}process",
                         {"id": process_id, "isExecutable": "true"})
    if process_name:
        proc.set("name", process_name)

    # incoming/outgoing refs per node (BPMN well-formedness).
    incoming: dict[str, list[str]] = {}
    outgoing: dict[str, list[str]] = {}
    for e in edges:
        outgoing.setdefault(e.source_client_id, []).append(e.client_id)
        incoming.setdefault(e.target_client_id, []).append(e.client_id)

    for n in nodes:
        local = n.bpmn_type.split(":", 1)[-1]
        local = local[0].lower() + local[1:] if local else "task"
        attrs = {"id": n.client_id}
        if n.title and n.title != n.client_id:
            attrs["name"] = n.title
        if n.kaori_node_type:
            attrs[f"{{{KAORI_NS}}}nodeType"] = n.kaori_node_type
        el = ET.SubElement(proc, f"{{{BPMN_NS}}}{local}", attrs)
        if n.marker:
            ET.SubElement(el, f"{{{BPMN_NS}}}{n.marker}EventDefinition")
        for fid in incoming.get(n.client_id, []):
            ET.SubElement(el, f"{{{BPMN_NS}}}incoming").text = fid
        for fid in outgoing.get(n.client_id, []):
            ET.SubElement(el, f"{{{BPMN_NS}}}outgoing").text = fid

    for e in edges:
        attrs = {
            "id": e.client_id,
            "sourceRef": e.source_client_id,
            "targetRef": e.target_client_id,
        }
        if e.label:
            attrs["name"] = e.label
        flow = ET.SubElement(proc, f"{{{BPMN_NS}}}sequenceFlow", attrs)
        if e.condition:
            cond = ET.SubElement(flow, f"{{{BPMN_NS}}}conditionExpression")
            cond.text = e.condition

    # Minimal DI so bpmn-js renders without auto-layout surprises.
    diag = ET.SubElement(defs, f"{{{BPMNDI_NS}}}BPMNDiagram", {"id": "Diagram_kaori"})
    plane = ET.SubElement(diag, f"{{{BPMNDI_NS}}}BPMNPlane",
                          {"id": "Plane_kaori", "bpmnElement": process_id})
    pos = {n.client_id: (n.position_x, n.position_y) for n in nodes}
    for n in nodes:
        x, y = pos[n.client_id]
        shape = ET.SubElement(plane, f"{{{BPMNDI_NS}}}BPMNShape",
                              {"id": f"{n.client_id}_di", "bpmnElement": n.client_id})
        ET.SubElement(shape, f"{{{DC_NS}}}Bounds",
                      {"x": str(int(x)), "y": str(int(y)),
                       "width": "100", "height": "80"})
    for e in edges:
        sx, sy = pos.get(e.source_client_id, (0.0, 0.0))
        tx, ty = pos.get(e.target_client_id, (0.0, 0.0))
        edge_el = ET.SubElement(plane, f"{{{BPMNDI_NS}}}BPMNEdge",
                                {"id": f"{e.client_id}_di", "bpmnElement": e.client_id})
        ET.SubElement(edge_el, f"{{{DI_NS}}}waypoint",
                      {"x": str(int(sx)), "y": str(int(sy))})
        ET.SubElement(edge_el, f"{{{DI_NS}}}waypoint",
                      {"x": str(int(tx)), "y": str(int(ty))})

    return ET.tostring(defs, encoding="unicode", xml_declaration=True)


def summarize(diagram: MappedDiagram) -> dict:
    """Compact design summary for the PUT /bpmn response + builder badge."""
    executable = [n for n in diagram.nodes if n.executable]
    return {
        "node_count": len(diagram.nodes),
        "edge_count": len(diagram.edges),
        "executable_count": len(executable),
        "trigger_count": sum(1 for n in diagram.nodes if n.is_trigger),
        "warnings": diagram.warnings,
    }
