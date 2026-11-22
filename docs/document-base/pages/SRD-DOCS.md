---
code: SRD-DOCS
title: "Đặc tả màn hình: Tài liệu, hợp đồng và phê duyệt"
doc_type: srd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/srd.md + docs/source/data/modules/DOCS.json
hash: sha256:7521eb4fb59ce4ce69cd05f1525099eee9ae9c2703ee8caebe87328b1fbe7fa6
---

# Đặc tả màn hình: Tài liệu, hợp đồng và phê duyệt

| Mục | Nội dung |
|---|---|
| Phân hệ | Tài liệu, hợp đồng và phê duyệt (DOCS) |
| Tài liệu liên quan | [PRD-DOCS](PRD-DOCS.md) · [WEB](WEB.md) · [MSG](MSG.md) · [VR](VR.md) |

Mỗi mục dưới đây là một màn hình: địa chỉ, ai dùng, để làm gì, đã nối API thật hay còn là bản dựng tĩnh, gọi API nào, phục vụ use case nào. Bảng trường, khung dây và hành vi chi tiết của từng màn hình được bổ sung khi lát cắt tương ứng của bản xây lại bắt đầu; lúc đó màn hình được tách thành tài liệu riêng.

## Danh sách màn hình

| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-DOCS-1 | `/p2/documents` | Kho tài liệu | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 27 |
| SRD-DOCS-2 | `/p2/document-templates` | Quản lý mẫu loại tài liệu | MANAGER | Đã nối API | 4 |
| SRD-DOCS-3 | `/p2/contracts` | Hợp đồng | MANAGER, OPERATOR | Đã nối API | 6 |
| SRD-DOCS-4 | `/p2/approvals` | Duyệt & Phân quyền | MANAGER, approver | Đã nối API | 9 |
| SRD-DOCS-5 | `/p2/dossiers` | Bộ hồ sơ gọi vốn | MANAGER | Đã nối API | 3 |
| SRD-DOCS-6 | `/p2/dossiers/[id]` | Chi tiết bộ hồ sơ | MANAGER | Đã nối API | 6 |
## Đặc tả từng màn hình

### SRD-DOCS-1 · Kho tài liệu

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/documents` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Duyệt cây thư mục, nộp và tải file, soạn tài liệu, điền thuộc tính, xem bảng chỉ mục, ghi chú và phân tích nhóm tài liệu. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /document-folders`<br>`POST /document-folders`<br>`DELETE /document-folders/{folder_id}`<br>`GET /document-folders/{folder_id}/breadcrumb`<br>`GET /document-folders/{folder_id}/files`<br>`GET /document-folders/{folder_id}/page`<br>`PATCH /document-folders/{folder_id}/page`<br>`GET /document-folders/{folder_id}/page/versions`<br>`POST /document-folders/{folder_id}/page/restore`<br>`GET /document-repository/search`<br>`GET /document-repository/timeline`<br>`GET /document-repository/index`<br>`GET /document-repository/{doc_id}/download`<br>`GET /document-repository/files/{file_id}/download`<br>`POST /document-repository/{doc_id}/cleanliness`<br>`PATCH /document-repository/{doc_id}/metadata`<br>`POST /document-repository/authored`<br>`GET /document-repository/{doc_id}/content`<br>`PATCH /document-repository/{doc_id}/content`<br>`GET /document-repository/{doc_id}/history`<br>`POST /document-repository/{doc_id}/regenerate`<br>`GET /document-repository/{doc_id}/notes`<br>`POST /document-repository/{doc_id}/notes`<br>`DELETE /document-repository/{doc_id}/notes/{note_id}`<br>`POST /document-repository/insights`<br>`GET /document-repository/insights/{insight_id}`<br>`GET /document-templates` |
| Use case | UC-DOCS-01, UC-DOCS-02, UC-DOCS-03 |
| Ghi chú | Component gốc: frontend/components/p2/templates/70-document-repository.tsx, dùng các component trong frontend/components/p2/dms/. Tải file lên đi qua POST /upload của data-pipeline (không có trong OpenAPI của orchestrator). |

### SRD-DOCS-2 · Quản lý mẫu loại tài liệu

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/document-templates` |
| Tác nhân | MANAGER |
| Mục tiêu | Tạo, nhân bản, sửa, tắt mẫu loại tài liệu và dựng mẫu từ file. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /document-templates`<br>`POST /document-templates`<br>`PATCH /document-templates/{template_id}`<br>`POST /document-templates/from-file` |
| Use case | UC-DOCS-02 |
| Ghi chú | Component: frontend/components/p2/dms/template-manager.tsx. Màn này không có mục trong sidebar. |

### SRD-DOCS-3 · Hợp đồng

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/contracts` |
| Tác nhân | MANAGER, OPERATOR |
| Mục tiêu | Liệt kê hợp đồng theo trạng thái, tạo hợp đồng, gửi ký, ký và từ chối. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /contracts`<br>`POST /contracts`<br>`GET /contracts/{contract_id}`<br>`POST /contracts/{contract_id}/send`<br>`POST /contracts/{contract_id}/sign`<br>`POST /contracts/{contract_id}/reject` |
| Use case | UC-DOCS-04 |
| Ghi chú | Component: frontend/components/p2/templates/61-contracts.tsx. Form tạo hiện chỉ nhập một bên ký. |

### SRD-DOCS-4 · Duyệt & Phân quyền

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/approvals` |
| Tác nhân | MANAGER, approver |
| Mục tiêu | Xem hộp việc chờ duyệt và ra quyết định; cấu hình chuỗi phê duyệt; gán vai trò chức năng theo phòng ban. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /approval-inbox`<br>`POST /workflow-runs/{run_id}/approve`<br>`GET /approval-chains`<br>`POST /approval-chains`<br>`GET /approval-chains/{chain_id}`<br>`POST /approval-chains/{chain_id}/levels`<br>`GET /user-department-roles`<br>`POST /user-department-roles`<br>`DELETE /user-department-roles/{role_id}` |
| Use case | UC-DOCS-05, UC-DOCS-06 |
| Ghi chú | Component: frontend/components/p2/templates/62-approvals-config.tsx, ba thẻ inbox, chains, roles. Chưa có thẻ uỷ quyền. |

### SRD-DOCS-5 · Bộ hồ sơ gọi vốn

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/dossiers` |
| Tác nhân | MANAGER |
| Mục tiêu | Liệt kê và tạo bộ hồ sơ gọi vốn. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /dossiers`<br>`POST /dossiers`<br>`GET /dossier-kinds` |
| Use case | UC-DOCS-07 |
| Ghi chú | Component: frontend/components/p2/templates/fnew-dossier-hub.tsx. |

### SRD-DOCS-6 · Chi tiết bộ hồ sơ

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/dossiers/[id]` |
| Tác nhân | MANAGER |
| Mục tiêu | Gắn tài liệu vào sáu loại, chạy phân tích cả bộ và đọc báo cáo A–F. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /dossiers/{dossier_id}`<br>`GET /dossier-kinds`<br>`POST /dossiers/{dossier_id}/members`<br>`DELETE /dossiers/{dossier_id}/members/{doc_kind}`<br>`POST /dossiers/{dossier_id}/analyze`<br>`GET /dossiers/{dossier_id}/report` |
| Use case | UC-DOCS-07 |
| Ghi chú | Component: frontend/components/p2/templates/fnew-dossier-detail.tsx. |
