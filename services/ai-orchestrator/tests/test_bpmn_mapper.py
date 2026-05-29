"""Unit tests for workflow_runtime/bpmn_mapper.py.

Builder pivot 2026-05-29 (WORKFLOW_BUILDER_REDESIGN.md §11 / #9):
BPMN 2.0 XML ↔ Kaori workflow_nodes/edges. Pure transform — no DB, no app.

Covers: type resolution, executability vs design-only, sequenceFlow→edge,
gateway split/join refinement, conditions/labels, known_node_types filter,
DOCTYPE/malformed rejection, and a full parse→build→parse round-trip.
"""
from __future__ import annotations

import pytest

from ai_orchestrator.workflow_runtime.bpmn_mapper import (
    BpmnParseError,
    build_bpmn_xml,
    is_executable,
    parse_bpmn_xml,
    resolve_node_type,
    summarize,
)


def _wrap(process_body: str, *, di: str = "") -> str:
    return f"""<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL"
                  xmlns:kaori="http://kaori.ai/bpmn"
                  xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI"
                  xmlns:dc="http://www.omg.org/spec/DD/20100524/DC"
                  id="Definitions_1" targetNamespace="http://kaori.ai/bpmn">
  <bpmn:process id="Process_1" isExecutable="true">
    {process_body}
  </bpmn:process>
  {di}
</bpmn:definitions>"""


# ── Pure type helpers ────────────────────────────────────────────────────────

class TestResolveAndExecutable:

    def test_kaori_nodetype_wins(self):
        assert resolve_node_type("bpmn:ServiceTask", "classify_text") == "classify_text"

    def test_gateway_structural_fallback(self):
        assert resolve_node_type("bpmn:ExclusiveGateway", None) == "if_else"
        assert resolve_node_type("bpmn:ParallelGateway", None) == "split"

    def test_task_without_nodetype_unresolved(self):
        assert resolve_node_type("bpmn:ServiceTask", None) is None

    def test_known_set_filters_typo_key(self):
        # Stale/typo kaori:nodeType outside the live catalog → ignored.
        known = {"classify_text", "send_email"}
        assert resolve_node_type("bpmn:ServiceTask", "clasify_txt", known) is None
        assert resolve_node_type("bpmn:ServiceTask", "classify_text", known) == "classify_text"

    def test_executable_task_needs_action(self):
        assert is_executable("bpmn:ServiceTask", "classify_text") is True
        assert is_executable("bpmn:ServiceTask", None) is False

    def test_gateways_and_events_executable_directly(self):
        assert is_executable("bpmn:ExclusiveGateway", None) is True
        assert is_executable("bpmn:StartEvent", None) is True

    def test_unknown_bpmn_type_not_executable(self):
        assert is_executable("bpmn:TextAnnotation", None) is False


# ── Parse ────────────────────────────────────────────────────────────────────

class TestParse:

    def test_linear_flow(self):
        xml = _wrap("""
          <bpmn:startEvent id="Start_1" name="Nhận lead">
            <bpmn:messageEventDefinition/>
            <bpmn:outgoing>Flow_1</bpmn:outgoing>
          </bpmn:startEvent>
          <bpmn:serviceTask id="Task_1" name="Phân loại" kaori:nodeType="classify_text">
            <bpmn:incoming>Flow_1</bpmn:incoming>
            <bpmn:outgoing>Flow_2</bpmn:outgoing>
          </bpmn:serviceTask>
          <bpmn:endEvent id="End_1" name="Xong">
            <bpmn:incoming>Flow_2</bpmn:incoming>
          </bpmn:endEvent>
          <bpmn:sequenceFlow id="Flow_1" sourceRef="Start_1" targetRef="Task_1"/>
          <bpmn:sequenceFlow id="Flow_2" sourceRef="Task_1" targetRef="End_1"/>
        """)
        d = parse_bpmn_xml(xml)
        assert len(d.nodes) == 3
        assert len(d.edges) == 2
        by_id = {n.client_id: n for n in d.nodes}
        assert by_id["Start_1"].is_trigger is True
        assert by_id["Start_1"].marker == "message"
        assert by_id["Task_1"].node_type == "classify_text"
        assert by_id["Task_1"].executable is True
        assert all(e.port_type == "main" for e in d.edges)
        # every node executable + has a trigger → no warnings
        assert d.warnings == []

    def test_exclusive_gateway_with_conditions(self):
        xml = _wrap("""
          <bpmn:exclusiveGateway id="Gw_1" name="Đủ điều kiện?">
            <bpmn:incoming>F0</bpmn:incoming>
            <bpmn:outgoing>F_yes</bpmn:outgoing>
            <bpmn:outgoing>F_no</bpmn:outgoing>
          </bpmn:exclusiveGateway>
          <bpmn:task id="A" name="A" kaori:nodeType="send_email"/>
          <bpmn:task id="B" name="B" kaori:nodeType="send_email"/>
          <bpmn:startEvent id="S" name="S"><bpmn:outgoing>F0</bpmn:outgoing></bpmn:startEvent>
          <bpmn:sequenceFlow id="F0" sourceRef="S" targetRef="Gw_1"/>
          <bpmn:sequenceFlow id="F_yes" name="Có" sourceRef="Gw_1" targetRef="A">
            <bpmn:conditionExpression>${score &gt;= 80}</bpmn:conditionExpression>
          </bpmn:sequenceFlow>
          <bpmn:sequenceFlow id="F_no" name="Không" sourceRef="Gw_1" targetRef="B"/>
        """)
        d = parse_bpmn_xml(xml, known_node_types={"send_email"})
        gw = next(n for n in d.nodes if n.client_id == "Gw_1")
        assert gw.node_type == "if_else"
        yes = next(e for e in d.edges if e.client_id == "F_yes")
        assert yes.label == "Có"
        assert "score" in yes.condition

    def test_parallel_gateway_join_by_degree(self):
        # Gw_split: 1 in / 2 out → split; Gw_join: 2 in / 1 out → join.
        xml = _wrap("""
          <bpmn:startEvent id="S"><bpmn:outgoing>f0</bpmn:outgoing></bpmn:startEvent>
          <bpmn:parallelGateway id="Gw_split"/>
          <bpmn:task id="A" kaori:nodeType="send_email"/>
          <bpmn:task id="B" kaori:nodeType="send_email"/>
          <bpmn:parallelGateway id="Gw_join"/>
          <bpmn:endEvent id="E"/>
          <bpmn:sequenceFlow id="f0" sourceRef="S" targetRef="Gw_split"/>
          <bpmn:sequenceFlow id="f1" sourceRef="Gw_split" targetRef="A"/>
          <bpmn:sequenceFlow id="f2" sourceRef="Gw_split" targetRef="B"/>
          <bpmn:sequenceFlow id="f3" sourceRef="A" targetRef="Gw_join"/>
          <bpmn:sequenceFlow id="f4" sourceRef="B" targetRef="Gw_join"/>
          <bpmn:sequenceFlow id="f5" sourceRef="Gw_join" targetRef="E"/>
        """)
        d = parse_bpmn_xml(xml, known_node_types={"send_email"})
        by_id = {n.client_id: n for n in d.nodes}
        assert by_id["Gw_split"].node_type == "split"
        assert by_id["Gw_join"].node_type == "join"

    def test_non_executable_task_warns(self):
        xml = _wrap("""
          <bpmn:startEvent id="S"><bpmn:outgoing>f</bpmn:outgoing></bpmn:startEvent>
          <bpmn:serviceTask id="T" name="Chưa gán"/>
          <bpmn:sequenceFlow id="f" sourceRef="S" targetRef="T"/>
        """)
        d = parse_bpmn_xml(xml)
        t = next(n for n in d.nodes if n.client_id == "T")
        assert t.executable is False
        assert any("Chưa gán" in w for w in d.warnings)

    def test_missing_start_event_warns(self):
        xml = _wrap("""
          <bpmn:task id="T" kaori:nodeType="send_email"/>
        """)
        d = parse_bpmn_xml(xml, known_node_types={"send_email"})
        assert any("điểm bắt đầu" in w for w in d.warnings)

    def test_reads_di_bounds(self):
        di = """
        <bpmndi:BPMNDiagram id="D"><bpmndi:BPMNPlane id="P" bpmnElement="Process_1">
          <bpmndi:BPMNShape id="T_di" bpmnElement="T">
            <dc:Bounds x="320" y="140" width="100" height="80"/>
          </bpmndi:BPMNShape>
        </bpmndi:BPMNPlane></bpmndi:BPMNDiagram>"""
        xml = _wrap("""<bpmn:task id="T" kaori:nodeType="send_email"/>""", di=di)
        d = parse_bpmn_xml(xml, known_node_types={"send_email"})
        t = next(n for n in d.nodes if n.client_id == "T")
        assert (t.position_x, t.position_y) == (320.0, 140.0)


class TestParseErrors:

    def test_empty_raises(self):
        with pytest.raises(BpmnParseError):
            parse_bpmn_xml("   ")

    def test_malformed_raises(self):
        with pytest.raises(BpmnParseError):
            parse_bpmn_xml("<bpmn:definitions><unclosed>")

    def test_doctype_rejected(self):
        bomb = ('<?xml version="1.0"?><!DOCTYPE lolz [<!ENTITY a "x">]>'
                '<bpmn:definitions/>')
        with pytest.raises(BpmnParseError):
            parse_bpmn_xml(bomb)


# ── Round-trip ───────────────────────────────────────────────────────────────

class TestRoundTrip:

    def test_parse_build_parse_preserves_semantics(self):
        xml = _wrap("""
          <bpmn:startEvent id="S" name="Bắt đầu"><bpmn:outgoing>F0</bpmn:outgoing></bpmn:startEvent>
          <bpmn:serviceTask id="T" name="Phân loại" kaori:nodeType="classify_text">
            <bpmn:incoming>F0</bpmn:incoming><bpmn:outgoing>F1</bpmn:outgoing>
          </bpmn:serviceTask>
          <bpmn:exclusiveGateway id="G" name="OK?">
            <bpmn:incoming>F1</bpmn:incoming>
            <bpmn:outgoing>F_y</bpmn:outgoing><bpmn:outgoing>F_n</bpmn:outgoing>
          </bpmn:exclusiveGateway>
          <bpmn:sendTask id="M" name="Gửi mail" kaori:nodeType="send_email"/>
          <bpmn:endEvent id="E"/>
          <bpmn:sequenceFlow id="F0" sourceRef="S" targetRef="T"/>
          <bpmn:sequenceFlow id="F1" sourceRef="T" targetRef="G"/>
          <bpmn:sequenceFlow id="F_y" name="Có" sourceRef="G" targetRef="M">
            <bpmn:conditionExpression>${ok}</bpmn:conditionExpression>
          </bpmn:sequenceFlow>
          <bpmn:sequenceFlow id="F_n" name="Không" sourceRef="G" targetRef="E"/>
        """)
        known = {"classify_text", "send_email"}
        d1 = parse_bpmn_xml(xml, known_node_types=known)
        rebuilt = build_bpmn_xml(d1.nodes, d1.edges, process_name="Demo")
        d2 = parse_bpmn_xml(rebuilt, known_node_types=known)

        def norm(d):
            nodes = sorted(
                (n.client_id, n.bpmn_type, n.title, n.node_type, n.kaori_node_type)
                for n in d.nodes
            )
            edges = sorted(
                (e.source_client_id, e.target_client_id, e.label, e.condition, e.port_type)
                for e in d.edges
            )
            return nodes, edges

        assert norm(d1) == norm(d2)

    def test_summarize_counts(self):
        xml = _wrap("""
          <bpmn:startEvent id="S"><bpmn:outgoing>f</bpmn:outgoing></bpmn:startEvent>
          <bpmn:serviceTask id="T1" kaori:nodeType="classify_text"/>
          <bpmn:serviceTask id="T2" name="design only"/>
          <bpmn:sequenceFlow id="f" sourceRef="S" targetRef="T1"/>
        """)
        s = summarize(parse_bpmn_xml(xml, known_node_types={"classify_text"}))
        assert s["node_count"] == 3
        assert s["edge_count"] == 1
        assert s["executable_count"] == 2   # start + T1 (T2 design-only)
        assert s["trigger_count"] == 1
        assert any("design only" in w for w in s["warnings"])
