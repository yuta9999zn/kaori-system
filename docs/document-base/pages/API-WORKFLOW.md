---
code: API-WORKFLOW
title: "API: Quy trình"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/api.md + docs/source/data/modules/WORKFLOW.json
hash: sha256:f334b406af38678bca76539a2c724bd6ecaec4dfa78095d98fddfa3c07c47873
---

# API: Quy trình

| Mục | Nội dung |
|---|---|
| Phân hệ | Quy trình (WORKFLOW) |
| Tài liệu liên quan | [API](API.md) · [FDD-WORKFLOW](FDD-WORKFLOW.md) · [ERR-LOG](ERR-LOG.md) |

Có **67** endpoint trong 6 nhóm.

### Workflow Builder

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/departments` | List Departments | AI Orchestrator |
| `POST` | `/departments` | Create Department | AI Orchestrator |
| `GET` | `/departments/{department_id}` | Get Department | AI Orchestrator |
| `GET` | `/workflow-cross-links` | List Cross Links | AI Orchestrator |
| `POST` | `/workflow-cross-links` | Create Cross Link | AI Orchestrator |
| `DELETE` | `/workflow-cross-links/{link_id}` | Delete Cross Link | AI Orchestrator |
| `POST` | `/workflow-form-submissions` | Create Form Submission | AI Orchestrator |
| `GET` | `/workflow-node-types` | List Node Types | AI Orchestrator |
| `GET` | `/workflow-runs/{run_id}` | Get Workflow Run | AI Orchestrator |
| `GET` | `/workflow-runs/{run_id}/approvals` | List Workflow Approvals | AI Orchestrator |
| `POST` | `/workflow-runs/{run_id}/approve` | Approve Workflow Run | AI Orchestrator |
| `GET` | `/workflow-runs/{run_id}/nodes` | List Workflow Run Nodes | AI Orchestrator |
| `POST` | `/workflow-runs/{run_id}/stop` | Stop Workflow Run | AI Orchestrator |
| `POST` | `/workflow-step-folders` | Create Folder | AI Orchestrator |
| `DELETE` | `/workflow-step-folders/{folder_id}` | Archive Folder | AI Orchestrator |
| `GET` | `/workflow-templates` | List Workflow Templates | AI Orchestrator |
| `GET` | `/workflows` | List Workflows | AI Orchestrator |
| `POST` | `/workflows` | Create Workflow | AI Orchestrator |
| `POST` | `/workflows/from-template` | Clone From Template | AI Orchestrator |
| `DELETE` | `/workflows/{workflow_id}` | Delete Workflow | AI Orchestrator |
| `GET` | `/workflows/{workflow_id}` | Get Workflow | AI Orchestrator |
| `PUT` | `/workflows/{workflow_id}` | Update Workflow | AI Orchestrator |
| `GET` | `/workflows/{workflow_id}/bpmn` | Get Workflow Bpmn | AI Orchestrator |
| `PUT` | `/workflows/{workflow_id}/bpmn` | Put Workflow Bpmn | AI Orchestrator |
| `POST` | `/workflows/{workflow_id}/bpmn/from-steps` | Project Steps To Bpmn | AI Orchestrator |
| `POST` | `/workflows/{workflow_id}/bpmn/sync` | Sync Workflow Bpmn | AI Orchestrator |
| `POST` | `/workflows/{workflow_id}/dry-run` | Dry Run Workflow | AI Orchestrator |
| `POST` | `/workflows/{workflow_id}/edges` | Create Edge | AI Orchestrator |
| `DELETE` | `/workflows/{workflow_id}/edges/{edge_id}` | Delete Edge | AI Orchestrator |
| `POST` | `/workflows/{workflow_id}/nodes` | Create Node | AI Orchestrator |
| `DELETE` | `/workflows/{workflow_id}/nodes/{node_id}` | Delete Node | AI Orchestrator |
| `PUT` | `/workflows/{workflow_id}/nodes/{node_id}` | Update Node | AI Orchestrator |
| `POST` | `/workflows/{workflow_id}/run` | Start Workflow Run | AI Orchestrator |
| `GET` | `/workflows/{workflow_id}/runs` | List Workflow Runs | AI Orchestrator |
| `GET` | `/workflows/{workflow_id}/stats` | Get Workflow Stats | AI Orchestrator |
| `GET` | `/workflows/{workflow_id}/tree` | Get Workflow Tree | AI Orchestrator |

### Workflow Collaboration

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/workflows/{workflow_id}/comments` | List Comments | AI Orchestrator |
| `POST` | `/workflows/{workflow_id}/comments` | Post Comment | AI Orchestrator |
| `PATCH` | `/workflows/{workflow_id}/comments/{comment_id}` | Update Comment | AI Orchestrator |
| `GET` | `/workflows/{workflow_id}/editors` | List Editors | AI Orchestrator |
| `POST` | `/workflows/{workflow_id}/editors` | Add Editor | AI Orchestrator |
| `DELETE` | `/workflows/{workflow_id}/editors/{user_id}` | Remove Editor | AI Orchestrator |
| `PATCH` | `/workflows/{workflow_id}/editors/{user_id}` | Update Editor Role | AI Orchestrator |
| `DELETE` | `/workflows/{workflow_id}/lock` | Release Lock | AI Orchestrator |
| `GET` | `/workflows/{workflow_id}/lock` | Check Lock | AI Orchestrator |
| `POST` | `/workflows/{workflow_id}/lock` | Acquire Lock | AI Orchestrator |

### Workflow YAML

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/workflows/import` | Import Workflow Yaml | AI Orchestrator |
| `GET` | `/workflows/{workflow_id}/export.yaml` | Export Workflow Yaml | AI Orchestrator |

### Workflow Advisor (ADR-0040)

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/workflows/{workflow_id}/advisor` | Get Advisor | AI Orchestrator |
| `POST` | `/workflows/{workflow_id}/advisor/run` | Run Advisor | AI Orchestrator |

### Industry Template

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `POST` | `/enterprises/{enterprise_id}/bootstrap-from-industry` | Bootstrap Enterprise From Industry | AI Orchestrator |
| `GET` | `/enterprises/{enterprise_id}/bootstrap-status` | Get Bootstrap Status | AI Orchestrator |
| `GET` | `/enterprises/{enterprise_id}/workflow-mode` | Get Workflow Mode | AI Orchestrator |
| `PATCH` | `/enterprises/{enterprise_id}/workflow-mode` | Update Workflow Mode | AI Orchestrator |
| `GET` | `/industries` | List Industries | AI Orchestrator |
| `GET` | `/industries/{industry_id}` | Get Industry Detail | AI Orchestrator |
| `GET` | `/industries/{industry_id}/departments` | List Industry Departments | AI Orchestrator |
| `GET` | `/industries/{industry_id}/workflows` | List Industry Workflows | AI Orchestrator |
| `POST` | `/workflows/{workflow_id}/customize` | Record Customization | AI Orchestrator |
| `GET` | `/workflows/{workflow_id}/versions` | List Workflow Versions | AI Orchestrator |

### DLQ Console

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/admin/dlq` | Dlq Overview | AI Orchestrator |
| `POST` | `/admin/dlq/chat/{outbox_id}/retry` | Retry Chat | AI Orchestrator |
| `POST` | `/admin/dlq/intake/{kind}/{intake_id}/requeue` | Requeue Intake | AI Orchestrator |
| `POST` | `/admin/dlq/notification/{outbox_id}/discard` | Discard Notification | AI Orchestrator |
| `POST` | `/admin/dlq/notification/{outbox_id}/retry` | Retry Notification | AI Orchestrator |
| `POST` | `/admin/dlq/run/{run_id}/replay` | Replay Workflow Run | AI Orchestrator |
| `GET` | `/admin/dlq/{source}` | List Dlq Items | AI Orchestrator |
