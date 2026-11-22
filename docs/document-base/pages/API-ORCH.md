---
code: API-ORCH
title: "API của AI Orchestrator"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/contracts/API-ORCH.md
hash: sha256:053d517dce5843132f96520f4e09ae1e3bfd54100ad70fd1070b8e0ac1680249
---

# API của AI Orchestrator

Có **294** endpoint, đọc từ đặc tả OpenAPI của service.

### AI Preferences

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/ai-preferences` | Get Preferences |
| `PUT` | `/ai-preferences` | Put Preferences |
| `DELETE` | `/ai-preferences/keys/{provider_key}` | Delete Key |
| `POST` | `/ai-preferences/keys/{provider_key}` | Put Key |
| `POST` | `/ai-preferences/test` | Probe |

### Admin

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/admin/reconcile/sweep` | Admin Reconcile Sweep |
| `POST` | `/admin/workflow-runs/{run_id}/reconcile` | Admin Reconcile Run |

### Adoption

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/adoption/interventions/trigger` | Trigger Intervention |

### Agent Studio Builder

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/shared/agents/studio/builder/palette` | Get Agent Builder Palette |

### Agents

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/shared/agents/sessions` | Start Session |
| `POST` | `/shared/agents/workflows/{workflow_id}/invoke` | Invoke Workflow |

### Analytics

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/analytics/runs` | List Runs |
| `POST` | `/analytics/runs` | Create Analysis Run |
| `GET` | `/analytics/runs/{analysis_run_id}` | Get Run |
| `GET` | `/analytics/templates` | List Templates |

### Approval Chains & RBAC (Tier-3)

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/approval-chains` | List Chains |
| `POST` | `/approval-chains` | Create Chain |
| `GET` | `/approval-chains/{chain_id}` | Get Chain |
| `POST` | `/approval-chains/{chain_id}/levels` | Add Level |
| `GET` | `/approval-delegations` | List Delegations |
| `POST` | `/approval-delegations` | Create Delegation |
| `DELETE` | `/approval-delegations/{delegation_id}` | Revoke Delegation |
| `GET` | `/approval-inbox` | Approval Inbox |
| `GET` | `/user-department-roles` | List Dept Roles |
| `POST` | `/user-department-roles` | Grant Dept Role |
| `DELETE` | `/user-department-roles/{role_id}` | Revoke Dept Role |

### Auth Security

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/p2/auth/field-key/reencrypt` | Trigger Reencrypt |
| `GET` | `/p2/auth/field-key/reencrypt/status` | Get Reencrypt Status |
| `POST` | `/p2/auth/field-key/rotate` | Rotate Field Key |
| `GET` | `/p2/auth/field-key/status` | Field Key Status |
| `DELETE` | `/p2/auth/mfa` | Disable Mfa |
| `POST` | `/p2/auth/mfa/enroll` | Enroll Mfa |
| `GET` | `/p2/auth/mfa/status` | Get Mfa Status |
| `POST` | `/p2/auth/mfa/verify` | Verify Mfa |

### Bộ hồ sơ gọi vốn (re-core 2026-08-03)

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/dossier-kinds` | List Kinds |
| `GET` | `/dossiers` | List Dossiers |
| `POST` | `/dossiers` | Create Dossier |
| `GET` | `/dossiers/{dossier_id}` | Get Dossier |
| `POST` | `/dossiers/{dossier_id}/analyze` | Analyze Dossier |
| `POST` | `/dossiers/{dossier_id}/members` | Add Member |
| `DELETE` | `/dossiers/{dossier_id}/members/{doc_kind}` | Remove Member |
| `GET` | `/dossiers/{dossier_id}/report` | Get Report |

### CDFL Planner

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/cdfl/plan-next-action` | Plan Next Action |

### Chat

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/chat/enterprise/stream` | Chat Enterprise |
| `POST` | `/chat/platform/stream` | Chat Platform |

### Compliance (EU AI Act, ADR-0041)

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/compliance/ai-uses` | Get Latest For Workflow |
| `POST` | `/compliance/ai-uses` | Classify Ai Use |
| `GET` | `/compliance/ai-uses/register` | List Risk Register |
| `POST` | `/compliance/model-cards` | Author Model Card |
| `GET` | `/compliance/model-cards/lookup` | Latest For Model Version |
| `GET` | `/compliance/model-cards/register` | List Model Cards |

### Contracts (Tier-3)

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/contracts` | List Contracts |
| `POST` | `/contracts` | Create Contract |
| `GET` | `/contracts/{contract_id}` | Get Contract |
| `POST` | `/contracts/{contract_id}/reject` | Reject Contract |
| `POST` | `/contracts/{contract_id}/send` | Send For Signing |
| `POST` | `/contracts/{contract_id}/sign` | Sign Contract |

### Corporate Tree

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/business-divisions` | Create Business Division |
| `DELETE` | `/business-divisions/{division_id}` | Delete Business Division |
| `PUT` | `/business-divisions/{division_id}` | Update Business Division |
| `POST` | `/corporate-groups` | Create Corporate Group |
| `DELETE` | `/corporate-groups/{group_id}` | Archive Corporate Group |
| `GET` | `/corporate-groups/{group_id}` | Get Corporate Group |
| `PUT` | `/corporate-groups/{group_id}` | Update Corporate Group |
| `GET` | `/corporate-tree` | List Tree |
| `GET` | `/corporate-tree/nested` | Get Nested Tree |
| `GET` | `/enterprises/{enterprise_id}/org-detail` | Get Enterprise Org Detail |
| `PUT` | `/enterprises/{enterprise_id}/parent` | Move Enterprise |

### Customers & Vendors

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/customer-contracts` | List Customer Contracts |
| `GET` | `/customers` | List Customers |
| `GET` | `/customers/{customer_id}` | Get Customer |
| `GET` | `/vendor-contracts` | List Vendor Contracts |
| `GET` | `/vendors` | List Vendors |
| `GET` | `/vendors/{vendor_id}` | Get Vendor |

### DLQ Console

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/admin/dlq` | Dlq Overview |
| `POST` | `/admin/dlq/chat/{outbox_id}/retry` | Retry Chat |
| `POST` | `/admin/dlq/intake/{kind}/{intake_id}/requeue` | Requeue Intake |
| `POST` | `/admin/dlq/notification/{outbox_id}/discard` | Discard Notification |
| `POST` | `/admin/dlq/notification/{outbox_id}/retry` | Retry Notification |
| `POST` | `/admin/dlq/run/{run_id}/replay` | Replay Workflow Run |
| `GET` | `/admin/dlq/{source}` | List Dlq Items |

### Dashboard & Insights

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/billing/summary` | Billing Summary |
| `GET` | `/dashboard/state` | Dashboard State |
| `GET` | `/insights/feed` | Insights Feed |

### Dashboard widgets (NEXUS 2026-08-04)

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/dashboard/widgets` | Dashboard Widgets |

### Decisions

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/decisions` | List Decisions |
| `GET` | `/decisions/export.csv` | Export Decisions Csv |
| `GET` | `/decisions/{decision_id}` | Get Decision Detail |
| `POST` | `/decisions/{decision_id}/action` | Upsert Decision Action |
| `POST` | `/decisions/{decision_id}/override` | Create Override |
| `POST` | `/decisions/{decision_id}/override/{override_id}/revoke` | Revoke Override |

### Document Repository / DMS (ADR-0039)

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/document-folders` | List Folders |
| `POST` | `/document-folders` | Create Folder |
| `DELETE` | `/document-folders/{folder_id}` | Delete Folder |
| `PATCH` | `/document-folders/{folder_id}` | Patch Folder |
| `GET` | `/document-folders/{folder_id}/breadcrumb` | Folder Breadcrumb |
| `GET` | `/document-folders/{folder_id}/files` | List Files |
| `GET` | `/document-repository/files/{file_id}/download` | Download Repo File |
| `GET` | `/document-repository/search` | Search Repository |
| `GET` | `/document-repository/timeline` | Repository Timeline |
| `PATCH` | `/document-repository/{doc_id}` | Patch File Metadata |
| `POST` | `/document-repository/{doc_id}/cleanliness` | Check Repo Document Cleanliness |
| `GET` | `/document-repository/{doc_id}/download` | Download Repo Document |

### Document Templates & Pages (ADR-0042)

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/document-folders/{folder_id}/page` | Get Folder Page |
| `PATCH` | `/document-folders/{folder_id}/page` | Patch Folder Page |
| `POST` | `/document-folders/{folder_id}/page/restore` | Restore Page Version |
| `GET` | `/document-folders/{folder_id}/page/versions` | List Page Versions |
| `POST` | `/document-repository/authored` | Create Authored Document |
| `GET` | `/document-repository/index` | Documents Index |
| `GET` | `/document-repository/insights` | List Insights |
| `POST` | `/document-repository/insights` | Create Insight |
| `GET` | `/document-repository/insights/{insight_id}` | Get Insight |
| `GET` | `/document-repository/{doc_id}/content` | Get Document Content |
| `PATCH` | `/document-repository/{doc_id}/content` | Patch Document Content |
| `GET` | `/document-repository/{doc_id}/history` | Get Document History |
| `PATCH` | `/document-repository/{doc_id}/metadata` | Patch Doc Metadata |
| `GET` | `/document-repository/{doc_id}/notes` | List Notes |
| `POST` | `/document-repository/{doc_id}/notes` | Create Note |
| `DELETE` | `/document-repository/{doc_id}/notes/{note_id}` | Delete Note |
| `POST` | `/document-repository/{doc_id}/regenerate` | Regenerate Document |
| `GET` | `/document-templates` | List Templates |
| `POST` | `/document-templates` | Create Template |
| `POST` | `/document-templates/from-file` | Create Template From File |
| `GET` | `/document-templates/{template_id}` | Get Template |
| `PATCH` | `/document-templates/{template_id}` | Patch Template |

### Enterprise Users

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/enterprise-users/onboard-from-csv` | Onboard From Csv |
| `PATCH` | `/enterprise-users/{user_id}/role` | Assign Role |

### Explainability

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/explainability/explain` | Explain Endpoint |

### Frameworks

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/frameworks` | List Runs |
| `POST` | `/frameworks/generate` | Generate |
| `GET` | `/frameworks/templates` | List Templates Endpoint |
| `GET` | `/frameworks/{run_id}` | Get Run |

### Health

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/health/temporal` | Temporal Health |

### Incidents (EU AI Act, ADR-0041)

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/admin/incidents` | List Incidents |
| `POST` | `/admin/incidents` | Create Incident |
| `GET` | `/admin/incidents/summary` | Incidents Summary |
| `PATCH` | `/admin/incidents/{incident_id}` | Update Incident |

### Industry Compare (RAG)

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/insights/industry-compare` | Industry Compare |

### Industry Template

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/enterprises/{enterprise_id}/bootstrap-from-industry` | Bootstrap Enterprise From Industry |
| `GET` | `/enterprises/{enterprise_id}/bootstrap-status` | Get Bootstrap Status |
| `GET` | `/enterprises/{enterprise_id}/workflow-mode` | Get Workflow Mode |
| `PATCH` | `/enterprises/{enterprise_id}/workflow-mode` | Update Workflow Mode |
| `GET` | `/industries` | List Industries |
| `GET` | `/industries/{industry_id}` | Get Industry Detail |
| `GET` | `/industries/{industry_id}/departments` | List Industry Departments |
| `GET` | `/industries/{industry_id}/workflows` | List Industry Workflows |
| `POST` | `/workflows/{workflow_id}/customize` | Record Customization |
| `GET` | `/workflows/{workflow_id}/versions` | List Workflow Versions |

### Khác

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/health` | Health |
| `GET` | `/health/ready` | Readiness |
| `GET` | `/metrics` | Metrics |

### Knowledge Base

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/knowledge-base/documents` | List Documents |
| `POST` | `/knowledge-base/documents` | Ingest Document |
| `POST` | `/knowledge-base/search` | Search Knowledge |

### LLM Operations

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/platform/llm/api-keys` | List Tenant Keys |
| `DELETE` | `/platform/llm/api-keys/{provider_key}` | Disable Tenant Key |
| `POST` | `/platform/llm/api-keys/{provider_key}/new` | Add Tenant Key |
| `GET` | `/platform/llm/catalog/providers` | List Providers |
| `GET` | `/platform/llm/config` | List Ai Config |
| `PATCH` | `/platform/llm/config/{config_key}` | Update Ai Config |
| `GET` | `/platform/llm/tokens/breakdown` | Token Breakdown |
| `GET` | `/platform/llm/versions/upgrade-test` | List Upgrade Tests |
| `POST` | `/platform/llm/versions/upgrade-test` | Start Upgrade Test |
| `POST` | `/platform/llm/versions/upgrade-test/{test_id}/promote` | Promote Upgrade Test |
| `POST` | `/platform/llm/versions/upgrade-test/{test_id}/reject` | Reject Upgrade Test |

### Lineage

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/lineage/{kind}/{object_id}/downstream` | Get Downstream Lineage |
| `GET` | `/lineage/{kind}/{object_id}/upstream` | Get Upstream Lineage |

### Maturity (GĐ1b)

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/maturity/assess` | Create Assessment |
| `GET` | `/maturity/history` | History |
| `GET` | `/maturity/latest` | Latest |

### Multi-tier Analysis

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/analysis/cross-workspaces` | List Cross Workspaces |
| `GET` | `/analysis/quota/external-ai` | Get External Quota |
| `GET` | `/analysis/runs` | List Runs |
| `POST` | `/analysis/runs` | Create Run |
| `GET` | `/analysis/runs/{run_id}` | Get Run |
| `POST` | `/analysis/runs/{run_id}/approve` | Approve Run Endpoint |
| `GET` | `/analysis/sources` | List Sources |
| `GET` | `/analysis/templates` | List Analysis Templates |

### North Star

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/customers/at-risk` | List At Risk Customers |
| `POST` | `/customers/{customer_external_id}/action` | Upsert Customer Action |
| `GET` | `/dashboard/north-star` | North Star Tile |

### OKR

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/p2/strategy/okr` | List Okrs |
| `POST` | `/p2/strategy/okr` | Create Okr |
| `DELETE` | `/p2/strategy/okr/{okr_id}` | Delete Okr |
| `GET` | `/p2/strategy/okr/{okr_id}` | Get Okr |
| `PATCH` | `/p2/strategy/okr/{okr_id}` | Update Okr |
| `POST` | `/p2/strategy/okr/{okr_id}/key-results` | Add Key Result |
| `DELETE` | `/p2/strategy/okr/{okr_id}/key-results/{kr_id}` | Delete Key Result |
| `PATCH` | `/p2/strategy/okr/{okr_id}/key-results/{kr_id}` | Update Key Result |
| `POST` | `/p2/strategy/okr/{okr_id}/link-workflow` | Link Workflow |
| `DELETE` | `/p2/strategy/okr/{okr_id}/link-workflow/{workflow_id}` | Unlink Workflow |

### Observability

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/platform/observability/capacity` | Capacity Forecast |
| `GET` | `/platform/observability/metric-anomalies` | Detect Metric Anomalies |
| `GET` | `/platform/observability/sessions/consent` | Get Consent |
| `POST` | `/platform/observability/sessions/consent` | Set Consent |
| `POST` | `/platform/observability/sessions/{session_id}/record` | Submit Recording |
| `GET` | `/platform/observability/sessions/{session_id}/replay` | Get Replay |

### Operational Economics

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/economics/cost/compute` | Compute Cost |
| `GET` | `/economics/nov/current` | Get Current Nov |
| `GET` | `/economics/nov/trend` | Get Nov Trend |
| `GET` | `/economics/reports/manager-digest` | Manager Digest |
| `GET` | `/economics/reports/manager-digest/recommendations` | Manager Digest Recommendations |
| `POST` | `/economics/reports/manager-digest/simulate` | Manager Digest Simulate |
| `POST` | `/economics/revenue/estimate` | Estimate Revenue |

### Process Mining

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/adoption/health/cohort-compare` | Cohort Compare |
| `POST` | `/process-mining/mine` | Mine Workflow |
| `POST` | `/process-mining/sessions/{session_id}/anomalies` | Get Anomalies |
| `POST` | `/process-mining/sessions/{session_id}/run-algorithm` | Run Algorithm |

### RAG

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/rag/answer` | Answer Query |
| `POST` | `/rag/warm` | Warm Corpus |

### ROI Billing

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/economics/roi/billing-lines` | List Billing Lines |
| `GET` | `/economics/roi/billing-lines/{billing_month}` | Get Billing Line |
| `POST` | `/economics/roi/cron/compute` | Cron Compute One |
| `POST` | `/economics/roi/opt-in` | Opt In Roi |
| `POST` | `/economics/roi/opt-out` | Opt Out Roi |
| `POST` | `/economics/roi/preview` | Preview Month |
| `GET` | `/economics/roi/subscription` | Get Subscription |

### Reports

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/reports` | List Reports |
| `POST` | `/reports/generate` | Generate |
| `GET` | `/reports/{report_id}` | Get Report |
| `POST` | `/reports/{report_id}/distribute` | Distribute |
| `GET` | `/reports/{report_id}/distributions` | List Distributions |
| `GET` | `/reports/{report_id}/export.pdf` | Export Report Pdf |

### Role Templates

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/departments/{department_id}/role-template` | Resolve Role Template |
| `GET` | `/role-templates` | List Role Templates |

### SSO

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/p2/auth/sso/exchange-info` | Sso Exchange Info |
| `GET` | `/p2/auth/sso/{provider}/callback` | Sso Callback |
| `GET` | `/p2/auth/sso/{provider}/start` | Sso Start |

### Strategy & AI

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/ai/query` | Ai Query |
| `GET` | `/ai/recommendations` | Recommendations |
| `POST` | `/strategy/ask` | Strategy Ask |

### Workflow

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/workflow/from-cdfl-plan` | Workflow From Cdfl Plan |

### Workflow Advisor (ADR-0040)

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/workflows/{workflow_id}/advisor` | Get Advisor |
| `POST` | `/workflows/{workflow_id}/advisor/run` | Run Advisor |

### Workflow Builder

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/departments` | List Departments |
| `POST` | `/departments` | Create Department |
| `GET` | `/departments/{department_id}` | Get Department |
| `GET` | `/workflow-cross-links` | List Cross Links |
| `POST` | `/workflow-cross-links` | Create Cross Link |
| `DELETE` | `/workflow-cross-links/{link_id}` | Delete Cross Link |
| `POST` | `/workflow-form-submissions` | Create Form Submission |
| `GET` | `/workflow-node-types` | List Node Types |
| `GET` | `/workflow-runs/{run_id}` | Get Workflow Run |
| `GET` | `/workflow-runs/{run_id}/approvals` | List Workflow Approvals |
| `POST` | `/workflow-runs/{run_id}/approve` | Approve Workflow Run |
| `GET` | `/workflow-runs/{run_id}/nodes` | List Workflow Run Nodes |
| `POST` | `/workflow-runs/{run_id}/stop` | Stop Workflow Run |
| `POST` | `/workflow-step-folders` | Create Folder |
| `DELETE` | `/workflow-step-folders/{folder_id}` | Archive Folder |
| `GET` | `/workflow-templates` | List Workflow Templates |
| `GET` | `/workflows` | List Workflows |
| `POST` | `/workflows` | Create Workflow |
| `POST` | `/workflows/from-template` | Clone From Template |
| `DELETE` | `/workflows/{workflow_id}` | Delete Workflow |
| `GET` | `/workflows/{workflow_id}` | Get Workflow |
| `PUT` | `/workflows/{workflow_id}` | Update Workflow |
| `GET` | `/workflows/{workflow_id}/bpmn` | Get Workflow Bpmn |
| `PUT` | `/workflows/{workflow_id}/bpmn` | Put Workflow Bpmn |
| `POST` | `/workflows/{workflow_id}/bpmn/from-steps` | Project Steps To Bpmn |
| `POST` | `/workflows/{workflow_id}/bpmn/sync` | Sync Workflow Bpmn |
| `POST` | `/workflows/{workflow_id}/dry-run` | Dry Run Workflow |
| `POST` | `/workflows/{workflow_id}/edges` | Create Edge |
| `DELETE` | `/workflows/{workflow_id}/edges/{edge_id}` | Delete Edge |
| `POST` | `/workflows/{workflow_id}/nodes` | Create Node |
| `DELETE` | `/workflows/{workflow_id}/nodes/{node_id}` | Delete Node |
| `PUT` | `/workflows/{workflow_id}/nodes/{node_id}` | Update Node |
| `POST` | `/workflows/{workflow_id}/run` | Start Workflow Run |
| `GET` | `/workflows/{workflow_id}/runs` | List Workflow Runs |
| `GET` | `/workflows/{workflow_id}/stats` | Get Workflow Stats |
| `GET` | `/workflows/{workflow_id}/tree` | Get Workflow Tree |

### Workflow Collaboration

| Method | Path | Tóm tắt |
|---|---|---|
| `GET` | `/workflows/{workflow_id}/comments` | List Comments |
| `POST` | `/workflows/{workflow_id}/comments` | Post Comment |
| `PATCH` | `/workflows/{workflow_id}/comments/{comment_id}` | Update Comment |
| `GET` | `/workflows/{workflow_id}/editors` | List Editors |
| `POST` | `/workflows/{workflow_id}/editors` | Add Editor |
| `DELETE` | `/workflows/{workflow_id}/editors/{user_id}` | Remove Editor |
| `PATCH` | `/workflows/{workflow_id}/editors/{user_id}` | Update Editor Role |
| `DELETE` | `/workflows/{workflow_id}/lock` | Release Lock |
| `GET` | `/workflows/{workflow_id}/lock` | Check Lock |
| `POST` | `/workflows/{workflow_id}/lock` | Acquire Lock |

### Workflow Documents (Tier-3)

| Method | Path | Tóm tắt |
|---|---|---|
| `DELETE` | `/doc-requirements/{requirement_id}` | Delete Doc Requirement |
| `PUT` | `/doc-requirements/{requirement_id}` | Update Doc Requirement |
| `GET` | `/workflow-documents/{attachment_id}/analysis` | Get Workflow Document Analysis |
| `POST` | `/workflow-documents/{attachment_id}/analyze` | Analyze Workflow Document |
| `PATCH` | `/workflow-documents/{attachment_id}/classify` | Classify Document |
| `POST` | `/workflow-documents/{attachment_id}/cleanliness` | Check Document Cleanliness |
| `GET` | `/workflow-documents/{attachment_id}/download` | Download Document |
| `POST` | `/workflow-documents/{attachment_id}/new-version` | New Document Version |
| `POST` | `/workflow-documents/{attachment_id}/transition` | Transition Document |
| `GET` | `/workflows/{workflow_id}/document-tree` | Get Document Tree |
| `GET` | `/workflows/{workflow_id}/nodes/{node_id}/doc-requirements` | List Doc Requirements |
| `POST` | `/workflows/{workflow_id}/nodes/{node_id}/doc-requirements` | Create Doc Requirement |

### Workflow YAML

| Method | Path | Tóm tắt |
|---|---|---|
| `POST` | `/workflows/import` | Import Workflow Yaml |
| `GET` | `/workflows/{workflow_id}/export.yaml` | Export Workflow Yaml |
