---
code: API-DOCS
title: "API: Tài liệu, hợp đồng và phê duyệt"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/api.md + docs/source/data/modules/DOCS.json
hash: sha256:13a3c1981f72769ba3c4d51660727e447073a112652ca6980c261a92945136b6
---

# API: Tài liệu, hợp đồng và phê duyệt

| Mục | Nội dung |
|---|---|
| Phân hệ | Tài liệu, hợp đồng và phê duyệt (DOCS) |
| Tài liệu liên quan | [API](API.md) · [FDD-DOCS](FDD-DOCS.md) · [ERR-LOG](ERR-LOG.md) |

Có **71** endpoint trong 6 nhóm.

### Document Repository / DMS (ADR-0039)

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/document-folders` | List Folders | AI Orchestrator |
| `POST` | `/document-folders` | Create Folder | AI Orchestrator |
| `DELETE` | `/document-folders/{folder_id}` | Delete Folder | AI Orchestrator |
| `PATCH` | `/document-folders/{folder_id}` | Patch Folder | AI Orchestrator |
| `GET` | `/document-folders/{folder_id}/breadcrumb` | Folder Breadcrumb | AI Orchestrator |
| `GET` | `/document-folders/{folder_id}/files` | List Files | AI Orchestrator |
| `GET` | `/document-repository/files/{file_id}/download` | Download Repo File | AI Orchestrator |
| `GET` | `/document-repository/search` | Search Repository | AI Orchestrator |
| `GET` | `/document-repository/timeline` | Repository Timeline | AI Orchestrator |
| `PATCH` | `/document-repository/{doc_id}` | Patch File Metadata | AI Orchestrator |
| `POST` | `/document-repository/{doc_id}/cleanliness` | Check Repo Document Cleanliness | AI Orchestrator |
| `GET` | `/document-repository/{doc_id}/download` | Download Repo Document | AI Orchestrator |

### Document Templates & Pages (ADR-0042)

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/document-folders/{folder_id}/page` | Get Folder Page | AI Orchestrator |
| `PATCH` | `/document-folders/{folder_id}/page` | Patch Folder Page | AI Orchestrator |
| `POST` | `/document-folders/{folder_id}/page/restore` | Restore Page Version | AI Orchestrator |
| `GET` | `/document-folders/{folder_id}/page/versions` | List Page Versions | AI Orchestrator |
| `POST` | `/document-repository/authored` | Create Authored Document | AI Orchestrator |
| `GET` | `/document-repository/index` | Documents Index | AI Orchestrator |
| `GET` | `/document-repository/insights` | List Insights | AI Orchestrator |
| `POST` | `/document-repository/insights` | Create Insight | AI Orchestrator |
| `GET` | `/document-repository/insights/{insight_id}` | Get Insight | AI Orchestrator |
| `GET` | `/document-repository/{doc_id}/content` | Get Document Content | AI Orchestrator |
| `PATCH` | `/document-repository/{doc_id}/content` | Patch Document Content | AI Orchestrator |
| `GET` | `/document-repository/{doc_id}/history` | Get Document History | AI Orchestrator |
| `PATCH` | `/document-repository/{doc_id}/metadata` | Patch Doc Metadata | AI Orchestrator |
| `GET` | `/document-repository/{doc_id}/notes` | List Notes | AI Orchestrator |
| `POST` | `/document-repository/{doc_id}/notes` | Create Note | AI Orchestrator |
| `DELETE` | `/document-repository/{doc_id}/notes/{note_id}` | Delete Note | AI Orchestrator |
| `POST` | `/document-repository/{doc_id}/regenerate` | Regenerate Document | AI Orchestrator |
| `GET` | `/document-templates` | List Templates | AI Orchestrator |
| `POST` | `/document-templates` | Create Template | AI Orchestrator |
| `POST` | `/document-templates/from-file` | Create Template From File | AI Orchestrator |
| `GET` | `/document-templates/{template_id}` | Get Template | AI Orchestrator |
| `PATCH` | `/document-templates/{template_id}` | Patch Template | AI Orchestrator |

### Workflow Documents (Tier-3)

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `DELETE` | `/doc-requirements/{requirement_id}` | Delete Doc Requirement | AI Orchestrator |
| `PUT` | `/doc-requirements/{requirement_id}` | Update Doc Requirement | AI Orchestrator |
| `GET` | `/workflow-documents/{attachment_id}/analysis` | Get Workflow Document Analysis | AI Orchestrator |
| `POST` | `/workflow-documents/{attachment_id}/analyze` | Analyze Workflow Document | AI Orchestrator |
| `PATCH` | `/workflow-documents/{attachment_id}/classify` | Classify Document | AI Orchestrator |
| `POST` | `/workflow-documents/{attachment_id}/cleanliness` | Check Document Cleanliness | AI Orchestrator |
| `GET` | `/workflow-documents/{attachment_id}/download` | Download Document | AI Orchestrator |
| `POST` | `/workflow-documents/{attachment_id}/new-version` | New Document Version | AI Orchestrator |
| `POST` | `/workflow-documents/{attachment_id}/transition` | Transition Document | AI Orchestrator |
| `GET` | `/workflows/{workflow_id}/document-tree` | Get Document Tree | AI Orchestrator |
| `GET` | `/workflows/{workflow_id}/nodes/{node_id}/doc-requirements` | List Doc Requirements | AI Orchestrator |
| `POST` | `/workflows/{workflow_id}/nodes/{node_id}/doc-requirements` | Create Doc Requirement | AI Orchestrator |

### Contracts (Tier-3)

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/contracts` | List Contracts | AI Orchestrator |
| `POST` | `/contracts` | Create Contract | AI Orchestrator |
| `GET` | `/contracts/{contract_id}` | Get Contract | AI Orchestrator |
| `POST` | `/contracts/{contract_id}/reject` | Reject Contract | AI Orchestrator |
| `POST` | `/contracts/{contract_id}/send` | Send For Signing | AI Orchestrator |
| `POST` | `/contracts/{contract_id}/sign` | Sign Contract | AI Orchestrator |

### Approval Chains & RBAC (Tier-3)

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/approval-chains` | List Chains | AI Orchestrator |
| `POST` | `/approval-chains` | Create Chain | AI Orchestrator |
| `GET` | `/approval-chains/{chain_id}` | Get Chain | AI Orchestrator |
| `POST` | `/approval-chains/{chain_id}/levels` | Add Level | AI Orchestrator |
| `GET` | `/approval-delegations` | List Delegations | AI Orchestrator |
| `POST` | `/approval-delegations` | Create Delegation | AI Orchestrator |
| `DELETE` | `/approval-delegations/{delegation_id}` | Revoke Delegation | AI Orchestrator |
| `GET` | `/approval-inbox` | Approval Inbox | AI Orchestrator |
| `GET` | `/user-department-roles` | List Dept Roles | AI Orchestrator |
| `POST` | `/user-department-roles` | Grant Dept Role | AI Orchestrator |
| `DELETE` | `/user-department-roles/{role_id}` | Revoke Dept Role | AI Orchestrator |

### Bộ hồ sơ gọi vốn (re-core 2026-08-03)

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/dossier-kinds` | List Kinds | AI Orchestrator |
| `GET` | `/dossiers` | List Dossiers | AI Orchestrator |
| `POST` | `/dossiers` | Create Dossier | AI Orchestrator |
| `GET` | `/dossiers/{dossier_id}` | Get Dossier | AI Orchestrator |
| `POST` | `/dossiers/{dossier_id}/analyze` | Analyze Dossier | AI Orchestrator |
| `POST` | `/dossiers/{dossier_id}/members` | Add Member | AI Orchestrator |
| `DELETE` | `/dossiers/{dossier_id}/members/{doc_kind}` | Remove Member | AI Orchestrator |
| `GET` | `/dossiers/{dossier_id}/report` | Get Report | AI Orchestrator |
