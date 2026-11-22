---
code: SRD-WORKFLOW
title: "Đặc tả màn hình: Quy trình"
doc_type: srd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/srd.md + docs/source/data/modules/WORKFLOW.json
hash: sha256:b03b5ed217f9398b754996b9df0f6fccca329a0eeab85b090bf510155deccd51
---

# Đặc tả màn hình: Quy trình

| Mục | Nội dung |
|---|---|
| Phân hệ | Quy trình (WORKFLOW) |
| Tài liệu liên quan | [PRD-WORKFLOW](PRD-WORKFLOW.md) · [WEB](WEB.md) · [MSG](MSG.md) · [VR](VR.md) |

Mỗi mục dưới đây là một màn hình: địa chỉ, ai dùng, để làm gì, đã nối API thật hay còn là bản dựng tĩnh, gọi API nào, phục vụ use case nào. Bảng trường, khung dây và hành vi chi tiết của từng màn hình được bổ sung khi lát cắt tương ứng của bản xây lại bắt đầu; lúc đó màn hình được tách thành tài liệu riêng.

## Danh sách màn hình

| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-WORKFLOW-1 | `/p2/workflows` | Tất cả workflow | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 4 |
| SRD-WORKFLOW-2 | `/p2/workflows/hub` | Tất cả workflow (đường dẫn thứ hai) | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 4 |
| SRD-WORKFLOW-3 | `/p2/workflows/new` | Tạo workflow trống | MANAGER, OPERATOR | Đã nối API | 2 |
| SRD-WORKFLOW-4 | `/p2/workflows/[id]` | Chi tiết workflow và builder | MANAGER, OPERATOR, ANALYST | Đã nối API | 29 |
| SRD-WORKFLOW-5 | `/p2/workflows/detail` | Chi tiết workflow (đường dẫn cũ) | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 0 |
| SRD-WORKFLOW-6 | `/p2/workflows/id-test` | Chạy thử workflow | MANAGER, OPERATOR | Bản dựng tĩnh | 0 |
| SRD-WORKFLOW-7 | `/p2/departments` | Phòng ban | MANAGER | Đã nối API | 2 |
| SRD-WORKFLOW-8 | `/p2/departments/[deptId]/workflows` | Workflow của phòng ban | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 3 |
| SRD-WORKFLOW-9 | `/p2/templates/industries` | Thư viện mẫu theo ngành | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 2 |
| SRD-WORKFLOW-10 | `/p2/onboarding/bootstrap-preview` | Xem trước bootstrap theo ngành | MANAGER | Đã nối API | 2 |
## Đặc tả từng màn hình

### SRD-WORKFLOW-1 · Tất cả workflow

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/workflows` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem thư viện workflow theo phòng ban, tạo workflow từ mẫu. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /workflows`<br>`GET /departments`<br>`GET /workflow-templates`<br>`POST /workflows/from-template` |
| Use case | UC-WORKFLOW-02 |
| Ghi chú | Component: frontend/components/p2/templates/59-workflow-hub.tsx. |

### SRD-WORKFLOW-2 · Tất cả workflow (đường dẫn thứ hai)

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/workflows/hub` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Cùng nội dung với /p2/workflows. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /workflows`<br>`GET /departments`<br>`GET /workflow-templates`<br>`POST /workflows/from-template` |
| Use case | _chưa gắn use case_ |
| Ghi chú | Render cùng component 59-workflow-hub.tsx. |

### SRD-WORKFLOW-3 · Tạo workflow trống

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/workflows/new` |
| Tác nhân | MANAGER, OPERATOR |
| Mục tiêu | Nhập tên, chọn phòng ban và tạo workflow không có bước. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /workflows`<br>`POST /workflows` |
| Use case | UC-WORKFLOW-02 |
| Ghi chú | Danh sách phòng ban lấy từ /enterprises/{id}/org-detail, endpoint này không có trong OpenAPI của orchestrator. |

### SRD-WORKFLOW-4 · Chi tiết workflow và builder

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/workflows/[id]` |
| Tác nhân | MANAGER, OPERATOR, ANALYST |
| Mục tiêu | Sửa bước và cạnh, vẽ BPMN, xem cây tài liệu và báo cáo, chạy thử khô, chuyển trạng thái, chạy workflow, xem cố vấn. |
| Hiện trạng | Đã nối API |
| API dùng | `PUT /workflows/{workflow_id}`<br>`GET /workflows/{workflow_id}/tree`<br>`POST /workflows/{workflow_id}/nodes`<br>`PUT /workflows/{workflow_id}/nodes/{node_id}`<br>`DELETE /workflows/{workflow_id}/nodes/{node_id}`<br>`POST /workflows/{workflow_id}/edges`<br>`DELETE /workflows/{workflow_id}/edges/{edge_id}`<br>`GET /workflows/{workflow_id}/bpmn`<br>`PUT /workflows/{workflow_id}/bpmn`<br>`POST /workflows/{workflow_id}/bpmn/from-steps`<br>`POST /workflows/{workflow_id}/bpmn/sync`<br>`POST /workflows/{workflow_id}/dry-run`<br>`POST /workflows/{workflow_id}/run`<br>`GET /workflows/{workflow_id}/stats`<br>`GET /workflows/{workflow_id}/advisor`<br>`POST /workflows/{workflow_id}/advisor/run`<br>`GET /workflow-cross-links`<br>`GET /approval-chains`<br>`GET /workflows/{workflow_id}/document-tree`<br>`GET /workflows/{workflow_id}/nodes/{node_id}/doc-requirements`<br>`POST /workflows/{workflow_id}/nodes/{node_id}/doc-requirements`<br>`PUT /doc-requirements/{requirement_id}`<br>`DELETE /doc-requirements/{requirement_id}`<br>`GET /workflow-documents/{attachment_id}/download`<br>`POST /workflow-documents/{attachment_id}/cleanliness`<br>`POST /workflow-documents/{attachment_id}/analyze`<br>`GET /workflow-documents/{attachment_id}/analysis`<br>`GET /document-folders`<br>`GET /document-templates` |
| Use case | UC-WORKFLOW-03, UC-WORKFLOW-04, UC-WORKFLOW-05 |
| Ghi chú | Component: frontend/components/p2/templates/60-workflow-detail.tsx cùng frontend/components/bpmn/BpmnPanel.tsx và frontend/components/p2/workflow/LinearBuilderView.tsx. Bốn thẻ: builder, bpmn, tree, reports. Chưa có phần theo dõi lần chạy và nút dừng. Thẻ cây tài liệu gọi các API tài liệu bước của phân hệ Tài liệu; tải file đi qua POST /upload của data-pipeline. |

### SRD-WORKFLOW-5 · Chi tiết workflow (đường dẫn cũ)

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/workflows/detail` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Chuyển hướng về /p2/workflows để không hỏng liên kết cũ. |
| Hiện trạng | Đã nối API |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Trang chỉ gọi redirect('/p2/workflows'), không có nội dung riêng. |

### SRD-WORKFLOW-6 · Chạy thử workflow

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/workflows/id-test` |
| Tác nhân | MANAGER, OPERATOR |
| Mục tiêu | Mô phỏng chạy từng bước của workflow trong sandbox. |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component: frontend/components/p2/templates/61-workflow-id-test.tsx; các bước và kết quả viết cứng, mô phỏng bằng độ trễ. Chức năng chạy thử thật nằm ở nút dry-run của màn chi tiết. |

### SRD-WORKFLOW-7 · Phòng ban

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/departments` |
| Tác nhân | MANAGER |
| Mục tiêu | Liệt kê và tạo phòng ban của doanh nghiệp. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /departments`<br>`POST /departments` |
| Use case | UC-WORKFLOW-02 |
| Ghi chú | Mã trang nằm trực tiếp trong page.tsx. |

### SRD-WORKFLOW-8 · Workflow của phòng ban

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/departments/[deptId]/workflows` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem workflow và liên kết chéo của một phòng ban. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /departments/{department_id}`<br>`GET /workflows`<br>`GET /workflow-cross-links` |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component: frontend/components/p2/templates/fnew-department-workflows.tsx. |

### SRD-WORKFLOW-9 · Thư viện mẫu theo ngành

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/templates/industries` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem các ngành có mẫu và chi tiết phòng ban, workflow mẫu của từng ngành. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /industries`<br>`GET /industries/{industry_id}` |
| Use case | UC-WORKFLOW-01 |
| Ghi chú | Component: frontend/components/p2/templates/75-industry-template-library.tsx. Màn này không có mục trong sidebar. |

### SRD-WORKFLOW-10 · Xem trước bootstrap theo ngành

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/onboarding/bootstrap-preview` |
| Tác nhân | MANAGER |
| Mục tiêu | Xem số phòng ban và workflow sẽ tạo, bỏ bớt phòng ban, rồi xác nhận bootstrap. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /industries/{industry_id}`<br>`POST /enterprises/{enterprise_id}/bootstrap-from-industry` |
| Use case | UC-WORKFLOW-01 |
| Ghi chú | Component: frontend/components/p2/templates/76-bootstrap-preview.tsx; đọc industry_id từ query string. |
