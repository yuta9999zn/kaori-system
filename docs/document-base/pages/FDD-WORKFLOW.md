---
code: FDD-WORKFLOW
title: "Thiết kế chức năng: Quy trình"
doc_type: fdd
version: 0.3.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/fdd.md + docs/source/data/modules/WORKFLOW.json
hash: sha256:2fb31a1ce5589ed3e3ff0c432a2a6c7c4aaecda1071acb20749d20c6cb206d92
---

# Thiết kế chức năng: Quy trình

| Mục | Nội dung |
|---|---|
| Phân hệ | Quy trình (WORKFLOW) · Workflow |
| Tài liệu liên quan | [BRD](BRD.md) · [PRINCIPLES](PRINCIPLES.md) · [PRD-WORKFLOW](PRD-WORKFLOW.md) · [SRD-WORKFLOW](SRD-WORKFLOW.md) · [ENT-WORKFLOW](ENT-WORKFLOW.md) · [API-WORKFLOW](API-WORKFLOW.md) · [TC-WORKFLOW](TC-WORKFLOW.md) |

## 1. Mục đích và phạm vi

Phân hệ cho doanh nghiệp mô tả quy trình nghiệp vụ thành workflow gồm các bước và nhánh, bắt đầu từ mẫu theo ngành, rồi chạy workflow đó có kiểm soát: mỗi bước khai báo loại tác động, có cổng phê duyệt của con người, có bù trừ khi lỗi và có lệnh dừng.

Doanh nghiệp vừa và nhỏ thường vận hành theo thói quen, quy trình không được ghi lại nên không đo được và không tự động hoá được. Phân hệ đưa quy trình về dạng có cấu trúc theo phòng ban, dựng sẵn từ mẫu ngành để người dùng không phải bắt đầu từ trang trắng. Khi chạy, mỗi bước phải khai báo nó có ghi dữ liệu hay gọi ra bên ngoài hay không, để hệ thống biết bước nào chạy lại được, bước nào cần chống trùng và bước nào cần bù trừ. Các bước khó đảo ngược của workflow rủi ro cao phải có người duyệt trước khi chạy, và người có thể dừng một lần chạy bất cứ lúc nào. Cách làm này giữ quyền quyết định ở con người trong khi vẫn tự động hoá phần lặp lại.

**Trong phạm vi**

- Thư viện workflow theo phòng ban và tạo workflow trống hoặc từ mẫu
- Builder: bước (node), cạnh (edge), nhánh điều kiện, sơ đồ BPMN 2.0 và đồng bộ BPMN sang bước
- Danh mục loại node kèm side_effect_class, config_schema, ui_schema, type_version, is_trigger
- Cạnh có kiểu cổng nối (main, ai_tool, ai_memory, ai_model)
- Kiểm tra trước khi chuyển workflow sang trạng thái chạy và chạy thử khô (dry-run)
- Runtime: lần chạy (run), trạng thái từng bước, idempotency, bù trừ saga, dừng
- Cổng phê duyệt của con người và cổng giám sát theo EU AI Act
- Mẫu theo ngành 3 tầng (ngành → phòng ban → workflow) và bootstrap vào tenant
- Phòng ban, workflow theo phòng ban và liên kết chéo giữa các workflow
- Cố vấn workflow (rà soát theo quy tắc, tuỳ chọn có diễn giải của Qwen)
- Cộng tác (người sửa, bình luận, khoá sửa), nhập/xuất YAML, bảng điều khiển DLQ

**Ngoài phạm vi**

- Cấu hình chuỗi phê duyệt, hộp việc chờ duyệt và tài liệu gắn với bước (thuộc phân hệ Tài liệu, hợp đồng và phê duyệt)
- Phân loại rủi ro AI của workflow theo EU AI Act (thuộc phân hệ tuân thủ; phân hệ này chỉ đọc risk_tier)
- Chạy workflow trên Temporal: mã worker đã có nhưng tắt mặc định (TEMPORAL_ENABLE_WORKER=false); hiện runner chạy trong tiến trình ai-orchestrator
- Tự kích hoạt workflow theo lịch, webhook, email: cờ is_trigger chỉ dùng cho builder, chưa có tác dụng lúc chạy
- Tự kích hoạt workflow đích qua liên kết chéo: liên kết hiện chỉ được ghi nhận
- Process Mining và chấm điểm adoption của workflow (phân hệ khác)
## 2. Quy trình nghiệp vụ

| # | Tác nhân | Bước | Tham chiếu |
|---|---|---|---|
| 1 | Người dùng | MANAGER chọn ngành, xem trước rồi bootstrap phòng ban và workflow mẫu vào doanh nghiệp | UC-WORKFLOW-01 |
| 2 | Người dùng | Mở thư viện workflow, tạo workflow trống hoặc nhân bản từ mẫu | `/p2/workflows` |
| 3 | Người dùng | Thêm bước, nối cạnh, cấu hình nhánh và cổng phê duyệt trong builder | UC-WORKFLOW-03 |
| 4 | Hệ thống | Gán side_effect_class cho từng bước theo loại node | UC-WORKFLOW-03 |
| 5 | Người dùng | Chạy thử khô với một bản ghi mẫu để xem đường đi qua các nhánh | UC-WORKFLOW-04 |
| 6 | Người dùng | Chuyển workflow sang TESTING hoặc ACTIVE_BASELINE | UC-WORKFLOW-04 |
| 7 | Hệ thống | Kiểm tra AI use bị cấm, nhánh chưa nối và cổng phê duyệt chưa có người duyệt trước khi cho chuyển | UC-WORKFLOW-04 |
| 8 | Người dùng | Bấm chạy workflow | UC-WORKFLOW-05 |
| 9 | Hệ thống | Tạo run, chạy các bước theo thứ tự tô-pô, ghi trạng thái từng bước | UC-WORKFLOW-05 |
| 10 | Hệ thống | Dừng ở cổng phê duyệt hoặc cổng giám sát EU AI Act và chờ người quyết định | UC-WORKFLOW-06 |
| 11 | Người dùng | Người duyệt chấp thuận để chạy tiếp, hoặc dừng lần chạy | UC-WORKFLOW-06 |
| 12 | Hệ thống | Khi một bước thất bại hoặc run bị dừng, chạy bù trừ ngược cho các bước đã có tác động | UC-WORKFLOW-07 |

```mermaid
flowchart TB
    s1["1. Người dùng: MANAGER chọn ngành, xem trước rồi bootstrap phòng ban và w"]
    s2["2. Người dùng: Mở thư viện workflow, tạo workflow trống hoặc nhân bản từ "]
    s3["3. Người dùng: Thêm bước, nối cạnh, cấu hình nhánh và cổng phê duyệt tron"]
    s4["4. Hệ thống: Gán side_effect_class cho từng bước theo loại node"]
    s5["5. Người dùng: Chạy thử khô với một bản ghi mẫu để xem đường đi qua các n"]
    s6["6. Người dùng: Chuyển workflow sang TESTING hoặc ACTIVE_BASELINE"]
    s7["7. Hệ thống: Kiểm tra AI use bị cấm, nhánh chưa nối và cổng phê duyệt chư"]
    s8["8. Người dùng: Bấm chạy workflow"]
    s9["9. Hệ thống: Tạo run, chạy các bước theo thứ tự tô-pô, ghi trạng thái từn"]
    s10["10. Hệ thống: Dừng ở cổng phê duyệt hoặc cổng giám sát EU AI Act và chờ ng"]
    s11["11. Người dùng: Người duyệt chấp thuận để chạy tiếp, hoặc dừng lần chạy"]
    s12["12. Hệ thống: Khi một bước thất bại hoặc run bị dừng, chạy bù trừ ngược ch"]
    s1 --> s2
    s2 --> s3
    s3 --> s4
    s4 --> s5
    s5 --> s6
    s6 --> s7
    s7 --> s8
    s8 --> s9
    s9 --> s10
    s10 --> s11
    s11 --> s12
```
## 3. Vai trò và quyền

| Vai trò | Làm được gì trong phân hệ |
|---|---|
| `MANAGER` | Tạo phòng ban, bootstrap theo ngành, tạo và sửa workflow, chuyển trạng thái, chạy workflow, duyệt cổng phê duyệt và cổng giám sát EU AI Act |
| `OPERATOR` | Tạo và sửa workflow, chạy workflow, nộp dữ liệu form cho bước đọc form |
| `ANALYST` | Xem workflow, chạy thử khô, xem cố vấn workflow và thống kê |
| `VIEWER` | Xem thư viện workflow, mẫu theo ngành và chi tiết workflow |
| `SUPER_ADMIN` | Xem và xử lý mục chết trong bảng điều khiển DLQ qua API |
| `ADMIN` | Xem và xử lý mục chết trong bảng điều khiển DLQ qua API |
| `Hệ thống` | Runner sắp thứ tự và chạy các bước, ghi trạng thái, dừng ở cổng phê duyệt, chạy bù trừ khi lỗi |
## 4. Phân rã chức năng

Cột "Hiện trạng" phản ánh mã nguồn của hệ thống hiện tại, là điểm xuất phát của bản xây lại ([REBUILD-RUST](REBUILD-RUST.md)).

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-WORKFLOW-001 | **Thư viện và tạo workflow** | Hệ thống phải liệt kê workflow của tenant, lọc theo phòng ban, và cho tạo workflow trống gắn với một phòng ban thuộc cùng workspace. | Must | Đã có | `POST /workflows` |
| FR-WORKFLOW-002 | **Tạo workflow từ mẫu** | Hệ thống phải liệt kê các mẫu workflow toàn cục và nhân bản một mẫu đang hoạt động thành workflow thật kèm đủ bước và cạnh. | Must | Đã có | `POST /workflows/from-template` |
| FR-WORKFLOW-003 | **Sửa bước và cạnh trong builder** | Hệ thống phải cho thêm, sửa, xoá bước và cạnh của workflow, từ chối cạnh nối một bước với chính nó, và trả về cây workflow → bước → cạnh cho giao diện. | Must | Đã có | `POST /workflows/{workflow_id}/nodes` |
| FR-WORKFLOW-004 | **Sơ đồ BPMN 2.0** | Hệ thống phải lưu sơ đồ BPMN của workflow sau khi kiểm tra đúng chuẩn BPMN 2.0, dựng sơ đồ từ các bước đang có, và đồng bộ sơ đồ thành bước và cạnh bằng cách thay thế toàn bộ. | Should | Đã có | `POST /workflows/{workflow_id}/bpmn/sync` |
| FR-WORKFLOW-005 | **Danh mục loại node** | Hệ thống phải trả về danh mục loại node gồm side_effect_class, config_schema, ui_schema, type_version và is_trigger để builder dựng form cấu hình; giao diện hiện chưa gọi endpoint này. | Should | Một phần | `GET /workflow-node-types` |
| FR-WORKFLOW-006 | **Khai báo loại tác động của bước** | Hệ thống phải gắn cho mỗi bước một side_effect_class thuộc năm loại pure, read_only, write_idempotent, write_non_idempotent, external; khi người dùng không chọn thì suy ra từ loại node, và YAML nhập vào thiếu trường này bị từ chối. | Must | Đã có | `services/ai-orchestrator/workflow_runtime/side_effect.py` |
| FR-WORKFLOW-007 | **Cạnh có kiểu cổng nối** | Hệ thống phải lưu port_type của mỗi cạnh (main, ai_tool, ai_memory, ai_model); runner chỉ dùng cạnh main để sắp thứ tự chạy, các cạnh còn lại nối tool, bộ nhớ, model vào node agent. | Should | Đã có | `services/ai-orchestrator/workflow_runtime/runner.py` |
| FR-WORKFLOW-008 | **Node trigger** | Hệ thống phải đánh dấu các loại node vào (scheduled_trigger, read_webhook, read_form_submission, read_email) là trigger để builder hiển thị điểm bắt đầu; cờ này chưa làm workflow tự chạy, lần chạy vẫn phải gọi POST /workflows/{workflow_id}/run. | Should | Một phần | `infrastructure/postgres/migrations/114_workflow_typed_ports_triggers.sql` |
| FR-WORKFLOW-009 | **Kiểm tra trước khi kích hoạt** | Hệ thống phải từ chối chuyển workflow sang TESTING hoặc ACTIVE_BASELINE khi còn nhánh quyết định chưa nối hoặc cổng phê duyệt chưa có chuỗi duyệt lẫn vai trò duyệt, và trả danh sách lỗi theo RFC 7807. | Must | Đã có | `PUT /workflows/{workflow_id}` |
| FR-WORKFLOW-010 | **Chặn AI use bị cấm** | Hệ thống phải trả 403 mã COMPLIANCE.PROHIBITED_USE khi chuyển sang trạng thái chạy hoặc khởi chạy một workflow có risk_tier là prohibited trong ai_use_risk_register. | Must | Đã có | `services/ai-orchestrator/routers/workflow_builder.py` |
| FR-WORKFLOW-011 | **Chạy thử khô** | Hệ thống phải mô phỏng một bản ghi mẫu đi qua workflow, đánh giá các node quyết định như lúc chạy thật, và trả về các bước đã đi qua cùng cạnh đã chọn mà không thực thi bước nào. | Should | Đã có | `POST /workflows/{workflow_id}/dry-run` |
| FR-WORKFLOW-012 | **Khởi chạy workflow** | Hệ thống phải tạo một lần chạy và trả 202, sau khi kiểm tra mọi loại node đều có executor (thiếu thì 422) và trừ hạn mức workflow_concurrent (vượt thì 429); cùng Idempotency-Key thì trả lại lần chạy đã có. | Must | Đã có | `POST /workflows/{workflow_id}/run` |
| FR-WORKFLOW-013 | **Theo dõi lần chạy** | Hệ thống phải trả trạng thái của một lần chạy, trạng thái từng bước kèm side_effect_class, và danh sách lần chạy của một workflow; giao diện hiện chỉ khởi chạy, chưa có màn theo dõi lần chạy. | Must | Một phần | `GET /workflow-runs/{run_id}/nodes` |
| FR-WORKFLOW-014 | **Chống trùng tác động theo bước** | Hệ thống phải lưu khoá idempotency của bước gọi API ngoài vào workflow_idempotency_records để lần chạy lại sau khi worker khởi động lại trả kết quả đã lưu thay vì gọi lại đối tác. | Must | Đã có | `services/ai-orchestrator/workflow_runtime/idempotency_store.py` |
| FR-WORKFLOW-015 | **Bù trừ saga khi lỗi** | Hệ thống phải, khi một bước thất bại, duyệt ngược các bước đã hoàn thành có side_effect_class external hoặc write_non_idempotent và gọi hành động bù trừ đã đăng ký cho từng bước. | Must | Đã có | `services/ai-orchestrator/workflow_runtime/compensation.py` |
| FR-WORKFLOW-016 | **Cổng phê duyệt của con người** | Hệ thống phải dừng lần chạy ở node approval_gate với trạng thái awaiting_approval và chỉ chạy tiếp khi người có vai trò trong approver_roles chấp thuận; cổng có chuỗi nhiều cấp thì chuyển sang cấp kế tiếp cho tới cấp cuối. | Must | Đã có | `POST /workflow-runs/{run_id}/approve` |
| FR-WORKFLOW-017 | **Cổng giám sát EU AI Act** | Hệ thống phải dừng lần chạy của workflow có risk_tier high trước mọi bước có side_effect_class write_non_idempotent hoặc external và tạo yêu cầu duyệt loại eu_ai_act_oversight cho vai trò MANAGER. | Must | Đã có | `services/ai-orchestrator/workflow_runtime/oversight.py` |
| FR-WORKFLOW-018 | **Dừng lần chạy** | Hệ thống phải cho dừng một lần chạy đang queued, running hoặc awaiting_approval: huỷ các yêu cầu duyệt đang chờ, đặt trạng thái cancelled và chạy bù trừ; giao diện chưa có nút gọi endpoint này. | Must | Một phần | `POST /workflow-runs/{run_id}/stop` |
| FR-WORKFLOW-019 | **Mẫu theo ngành và bootstrap** | Hệ thống phải liệt kê ngành, phòng ban mẫu và workflow mẫu của ngành, cho xem trước số lượng sẽ tạo (dry_run) và nhân bản cấu hình ngành vào tenant. | Must | Đã có | `POST /enterprises/{enterprise_id}/bootstrap-from-industry` |
| FR-WORKFLOW-020 | **Phiên bản và chế độ chỉnh sửa** | Hệ thống phải ghi mỗi lần tuỳ chỉnh workflow thành một phiên bản và lưu chế độ chỉnh sửa mặc định của doanh nghiệp (simple, advanced, developer); giao diện chưa gọi các endpoint này. | Could | Một phần | `POST /workflows/{workflow_id}/customize` |
| FR-WORKFLOW-021 | **Phòng ban và liên kết chéo** | Hệ thống phải cho tạo phòng ban, xem workflow của một phòng ban, và khai báo liên kết phụ thuộc giữa hai workflow khác nhau; giao diện chỉ hiển thị liên kết chéo, chưa có chỗ tạo. | Should | Một phần | `POST /workflow-cross-links` |
| FR-WORKFLOW-022 | **Cố vấn workflow** | Hệ thống phải rà soát một workflow bằng bộ quy tắc ở chế độ nền, lưu kết quả vào workflow_review ngay, rồi bổ sung phần diễn giải của Qwen nếu có. | Should | Đã có | `POST /workflows/{workflow_id}/advisor/run` |
| FR-WORKFLOW-023 | **Cộng tác trên workflow** | Hệ thống phải cho gán người sửa, bình luận theo bước và giữ khoá sửa có thời hạn cho một workflow; giao diện chưa gọi các endpoint này. | Could | Một phần | `POST /workflows/{workflow_id}/lock` |
| FR-WORKFLOW-024 | **Nhập và xuất workflow dạng YAML** | Hệ thống phải xuất một workflow thành YAML và tạo workflow từ YAML sau khi đối chiếu từng node với danh mục loại node; giao diện chưa gọi các endpoint này. | Could | Một phần | `POST /workflows/import` |
| FR-WORKFLOW-025 | **Bảng điều khiển DLQ** | Hệ thống phải đếm và liệt kê các mục chết theo nguồn (thông báo, tin nhắn chat, lần chạy thất bại, email và webhook bị từ chối) và cho thử lại, chạy lại hoặc xếp hàng lại từng mục, chỉ cho vai trò SUPER_ADMIN hoặc ADMIN; chưa có màn hình. | Should | Một phần | `GET /admin/dlq` |
## 5. Quy tắc nghiệp vụ

| Mã | Quy tắc | Nguồn |
|---|---|---|
| RULE-WORKFLOW-01 | Mỗi bước thuộc đúng một trong năm loại tác động: pure, read_only, write_idempotent, write_non_idempotent, external. | `services/ai-orchestrator/workflow_runtime/side_effect.py` |
| RULE-WORKFLOW-02 | Workflow chỉ được chuyển sang TESTING hoặc ACTIVE_BASELINE khi mọi node quyết định đã nối đủ nhánh và mọi cổng phê duyệt có chuỗi duyệt có cấp hoặc có approver_role. | `services/ai-orchestrator/routers/workflow_builder.py` |
| RULE-WORKFLOW-03 | Workflow có risk_tier prohibited không được kích hoạt và không được chạy. | `services/ai-orchestrator/routers/workflow_builder.py` |
| RULE-WORKFLOW-04 | Cổng giám sát chỉ áp dụng khi đồng thời: risk_tier là high, bước thuộc loại write_non_idempotent hoặc external, và bước đó chưa được chấp thuận trong lần chạy này. | `services/ai-orchestrator/workflow_runtime/oversight.py` |
| RULE-WORKFLOW-05 | Chỉ người có vai trò nằm trong approver_roles của yêu cầu, hoặc đúng người được chỉ định, mới được duyệt; từ chối ở bất kỳ cấp nào làm lần chạy thất bại. | `services/ai-orchestrator/routers/workflow_builder.py` |
| RULE-WORKFLOW-06 | Chỉ dừng được lần chạy đang ở trạng thái queued, running hoặc awaiting_approval; dừng lần chạy đã cancelled trả lại trạng thái hiện có. | `services/ai-orchestrator/routers/workflow_builder.py` |
| RULE-WORKFLOW-07 | Runner chỉ sắp thứ tự chạy theo cạnh có port_type main; cạnh ai_tool, ai_memory, ai_model không tạo thứ tự chạy. | `services/ai-orchestrator/workflow_runtime/runner.py` |
| RULE-WORKFLOW-08 | Mỗi doanh nghiệp chỉ bootstrap theo ngành một lần; gọi lại trả 409 trừ khi truyền force=true, khi đó bản ghi bootstrap cũ bị xoá và tạo lại. | `services/ai-orchestrator/routers/industry_bootstrap.py` |
| RULE-WORKFLOW-09 | Sơ đồ BPMN là nguồn chuẩn khi đồng bộ: đồng bộ thay toàn bộ bước và cạnh của workflow bằng nội dung sơ đồ. | `services/ai-orchestrator/routers/workflow_builder.py` |
| RULE-WORKFLOW-10 | Bảng điều khiển DLQ chỉ nhận vai trò SUPER_ADMIN hoặc ADMIN; vai trò khác bị 403. | `services/ai-orchestrator/routers/dlq_console.py` |
## 6. Dữ liệu

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `workflows` | 23 | Có | workflow_id | `branches`, `departments`, `enterprises`, `workspaces` |
| `workflow_nodes` | 38 | Có | node_id | `mapping_templates`, `workflows` |
| `workflow_edges` | 16 | Có | edge_id | `workflow_nodes`, `workflows` |
| `workflow_templates` | 11 | Không | template_id | — |
| `node_type_catalog` | 18 | Không | id | — |
| `workflow_runs` | 13 | Có | run_id | `enterprises`, `workflows` |
| `workflow_run_nodes` | 16 | Có | run_node_id | `enterprises`, `workflow_nodes`, `workflow_runs` |
| `workflow_node_execution_state` | 13 | Không | state_id | `enterprises` |
| `workflow_events` | 9 | Có | event_id | `enterprises` |
| `workflow_event_sequencer` | 3 | Có | run_id | — |
| `workflow_idempotency_records` | 13 | Có | record_id | `enterprises` |
| `idempotency_records` | 9 | Có | idempotency_key, tenant_id | — |
| `workflow_approvals` | 18 | Có | approval_id | `approval_chains`, `enterprises`, `workflow_nodes`, `workflow_runs` |
| `workflow_cross_links` | 16 | Có | link_id | `workflow_nodes`, `workflows`, `workspaces` |
| `workflow_form_submissions` | 10 | Có | submission_id | `enterprises`, `workflow_runs` |
| `workflow_step_folders` | 13 | Có | folder_id | `workflow_nodes`, `workflows` |
| `workflow_review` | 9 | Có | review_id | `workflows` |
| `workflow_editors` | 9 | Không | editor_id | `enterprises` |
| `workflow_comments` | 12 | Không | comment_id | `enterprises` |
| `workflow_locks` | 8 | Không | lock_id | `enterprises` |
| `workflow_customizations` | 9 | Có | customization_id | `customer_workflow_versions`, `enterprises`, `workflows` |
| `customer_workflow_versions` | 15 | Có | version_id | `enterprises`, `workflow_templates`, `workflows` |
| `enterprise_workflow_mode` | 6 | Có | enterprise_id | `enterprises` |
| `enterprise_industry_bootstrap` | 11 | Có | bootstrap_id | `enterprises`, `industry_templates` |
| `industry_templates` | 15 | Không | industry_id | — |
| `industry_department_templates` | 11 | Không | template_id | `industry_templates` |
| `industry_workflow_links` | 7 | Không | link_id | `industry_department_templates`, `industry_templates`, `workflow_templates` |
| `industry_kpi_templates` | 15 | Không | kpi_template_id | `industry_department_templates`, `industry_templates` |
| `industry_data_schema_templates` | 12 | Không | schema_template_id | `industry_department_templates`, `industry_templates` |
| `industry_role_permission_templates` | 8 | Không | permission_template_id | `industry_templates` |
| `departments` | 11 | Có | department_id | `branches`, `enterprises` |
| `workflow_chat_outbox` | 15 | Có | outbox_id | `enterprises`, `workflow_nodes`, `workflow_runs` |
| `workflow_email_intake` | 14 | Có | email_id | `enterprises`, `workflow_runs` |
| `workflow_webhook_intake` | 11 | Có | webhook_id | `enterprises`, `workflow_runs` |
```mermaid
erDiagram
    enterprises ||--o{ customer_workflow_versions : ""
    workflow_templates ||--o{ customer_workflow_versions : ""
    workflows ||--o{ customer_workflow_versions : ""
    branches ||--o{ departments : ""
    enterprises ||--o{ departments : ""
    enterprises ||--o{ enterprise_industry_bootstrap : ""
    industry_templates ||--o{ enterprise_industry_bootstrap : ""
    enterprises ||--o{ enterprise_workflow_mode : ""
    industry_department_templates ||--o{ industry_data_schema_templates : ""
    industry_templates ||--o{ industry_data_schema_templates : ""
    industry_templates ||--o{ industry_department_templates : ""
    industry_department_templates ||--o{ industry_kpi_templates : ""
    industry_templates ||--o{ industry_kpi_templates : ""
    industry_templates ||--o{ industry_role_permission_templates : ""
    industry_department_templates ||--o{ industry_workflow_links : ""
    industry_templates ||--o{ industry_workflow_links : ""
    workflow_templates ||--o{ industry_workflow_links : ""
    approval_chains ||--o{ workflow_approvals : ""
    enterprises ||--o{ workflow_approvals : ""
    workflow_nodes ||--o{ workflow_approvals : ""
    workflow_runs ||--o{ workflow_approvals : ""
    enterprises ||--o{ workflow_chat_outbox : ""
    workflow_nodes ||--o{ workflow_chat_outbox : ""
    workflow_runs ||--o{ workflow_chat_outbox : ""
    enterprises ||--o{ workflow_comments : ""
    workflow_nodes ||--o{ workflow_cross_links : ""
    workflows ||--o{ workflow_cross_links : ""
    workspaces ||--o{ workflow_cross_links : ""
    customer_workflow_versions ||--o{ workflow_customizations : ""
    enterprises ||--o{ workflow_customizations : ""
    workflows ||--o{ workflow_customizations : ""
    workflow_nodes ||--o{ workflow_edges : ""
    workflows ||--o{ workflow_edges : ""
    enterprises ||--o{ workflow_editors : ""
    enterprises ||--o{ workflow_email_intake : ""
    workflow_runs ||--o{ workflow_email_intake : ""
    enterprises ||--o{ workflow_events : ""
    enterprises ||--o{ workflow_form_submissions : ""
    workflow_runs ||--o{ workflow_form_submissions : ""
    enterprises ||--o{ workflow_idempotency_records : ""
    enterprises ||--o{ workflow_locks : ""
    enterprises ||--o{ workflow_node_execution_state : ""
    mapping_templates ||--o{ workflow_nodes : ""
    workflows ||--o{ workflow_nodes : ""
    workflows ||--o{ workflow_review : ""
    enterprises ||--o{ workflow_run_nodes : ""
    workflow_nodes ||--o{ workflow_run_nodes : ""
    workflow_runs ||--o{ workflow_run_nodes : ""
    enterprises ||--o{ workflow_runs : ""
    workflows ||--o{ workflow_runs : ""
    workflow_nodes ||--o{ workflow_step_folders : ""
    workflows ||--o{ workflow_step_folders : ""
    enterprises ||--o{ workflow_webhook_intake : ""
    workflow_runs ||--o{ workflow_webhook_intake : ""
    branches ||--o{ workflows : ""
    departments ||--o{ workflows : ""
    enterprises ||--o{ workflows : ""
    workspaces ||--o{ workflows : ""
```
Chi tiết từng cột: [ENT-WORKFLOW](ENT-WORKFLOW.md).

## 7. Use case

| Mã | Use case | Tác nhân | Mục tiêu | Yêu cầu |
|---|---|---|---|---|
| UC-WORKFLOW-01 | Bootstrap quy trình theo ngành | MANAGER | Có sẵn phòng ban và workflow mẫu của ngành mình thay vì dựng từ trang trắng. | FR-WORKFLOW-019 |
| UC-WORKFLOW-02 | Tạo workflow | MANAGER, OPERATOR | Có một workflow nháp gắn với phòng ban để bắt đầu chỉnh sửa. | FR-WORKFLOW-001, FR-WORKFLOW-002, FR-WORKFLOW-021 |
| UC-WORKFLOW-03 | Chỉnh sửa workflow trong builder | MANAGER, OPERATOR | Mô tả đúng các bước, nhánh và người duyệt của quy trình. | FR-WORKFLOW-003, FR-WORKFLOW-004, FR-WORKFLOW-006, FR-WORKFLOW-007, FR-WORKFLOW-022 |
| UC-WORKFLOW-04 | Chạy thử và kích hoạt workflow | MANAGER | Đưa workflow sang trạng thái chạy sau khi chắc chắn không còn chỗ hở. | FR-WORKFLOW-009, FR-WORKFLOW-010, FR-WORKFLOW-011 |
| UC-WORKFLOW-05 | Chạy workflow | MANAGER, OPERATOR | Thực thi các bước của workflow trên dữ liệu thật. | FR-WORKFLOW-012, FR-WORKFLOW-013, FR-WORKFLOW-014, FR-WORKFLOW-010 |
| UC-WORKFLOW-06 | Duyệt cổng giám sát của workflow rủi ro cao | MANAGER | Con người quyết định trước khi workflow rủi ro cao thực hiện bước khó đảo ngược. | FR-WORKFLOW-017, FR-WORKFLOW-016 |
| UC-WORKFLOW-07 | Dừng một lần chạy | MANAGER | Ngừng ngay một lần chạy và hoàn tác các tác động đã xảy ra. | FR-WORKFLOW-018, FR-WORKFLOW-015 |
| UC-WORKFLOW-08 | Xử lý mục chết trong DLQ | SUPER_ADMIN, ADMIN | Thấy các mục bị kẹt ở một chỗ và đưa chúng chạy lại. | FR-WORKFLOW-025 |
Luồng chi tiết của từng use case: [PRD-WORKFLOW](PRD-WORKFLOW.md).

## 8. Bản đồ màn hình

```mermaid
flowchart LR
    n0["Phòng ban"]
    n1["Workflow của phòng ban"]
    n2["Xem trước bootstrap theo ngành"]
    n3["Thư viện mẫu theo ngành"]
    n4["Tất cả workflow"]
    n5["Chi tiết workflow và builder"]
    n6["Chi tiết workflow (đường dẫn cũ)"]
    n7["Tất cả workflow (đường dẫn thứ hai)"]
    n8["Chạy thử workflow"]
    n9["Tạo workflow trống"]
    n0 --> n1
    n4 --> n5
    n4 --> n6
    n4 --> n7
    n4 --> n8
    n4 --> n9
```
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
## 9. Khoảng trống và giải pháp

Những chỗ phân hệ còn thiếu so với yêu cầu, mỗi chỗ kèm giải pháp đề xuất và lát cắt sẽ làm. Sổ đầy đủ: [GAPS](GAPS.md).

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-028 | **Vận hành quy trình chỉ có API, chưa có màn hình**<br>Theo dõi lần chạy, dừng lần chạy, hàng đợi lỗi, danh mục node có endpoint nhưng không có màn hình tương ứng. | Trung bình | Màn hình vận hành quy trình: danh sách lần chạy, trạng thái từng bước, nút dừng, việc trong hàng đợi lỗi kèm lý do và nút chạy lại. | S6 · frontend | Đề xuất | Agent báo, chưa kiểm lại |
| GAP-036 | **Chưa có tác tử AI thực hiện việc trong quy trình**<br>Trợ lý AI trả lời câu hỏi và gọi công cụ đọc dữ liệu; quy trình chạy được các node có sẵn; chưa có tác tử AI tự thực hiện việc nhiều bước với quyền hạn và ngân sách riêng. | Trung bình | Tác tử là một loại node của quy trình: khai mục tiêu, danh sách công cụ được phép, ngân sách token và thời gian, loại tác động (K-17). Mỗi tác tử chạy bằng một danh tính máy riêng với phạm vi tenant thu hẹp; công cụ nhận danh tính từ ngữ cảnh, không từ tham số của mô hình (K-16). Bước có tác động không đảo ngược dừng chờ người duyệt (K-23). Mọi hành động ghi vào nhật ký kiểm toán; tác tử có trong sổ đăng ký cách dùng AI (K-22). Đo giá trị theo quy trình (BR-009). | S6 và sau S6 · kaori-workflow, kaori-llm | Đề xuất | Theo tài liệu |
## 10. Câu hỏi mở

- Nhóm 'Quy trình' trên sidebar đã bị ẩn khi tái định vị sản phẩm ngày 2026-08-03; trong mã hiện tại HIDDEN_NAV_GROUPS đang rỗng (ghi chú 2026-11-13 mở lại đủ tính năng) nên nhóm này đang hiển thị. Nhóm Quy trình có ở lại trong sản phẩm chính thức không, hay sẽ ẩn lại?
- Backend có theo dõi lần chạy, trạng thái từng bước và lệnh dừng, nhưng giao diện chỉ có nút chạy. Người dùng theo dõi và dừng một lần chạy ở màn nào, và vai trò nào được dừng?
- Node trigger (lịch, webhook, email) mới là nhãn trong builder, workflow chưa tự chạy. Loại trigger nào cần chạy thật trước, và ai chịu trách nhiệm khi workflow tự chạy sai?
- Runner hiện chạy trong tiến trình ai-orchestrator, lần chạy bị kẹt ở running nếu tiến trình chết. Khi nào bật Temporal worker, và trước đó có cần tác vụ tự dọn lần chạy mồ côi không?
- Các API của builder không kiểm tra vai trò MANAGER/OPERATOR/VIEWER; quyền hiện chỉ dựa vào tenant và phòng ban. Vai trò nào được sửa, kích hoạt và chạy workflow?
- Cổng giám sát EU AI Act giao cố định cho vai trò MANAGER với SLA 240 phút. Có cho cấu hình người duyệt và SLA theo workflow không, và quá SLA thì xử lý thế nào?
- Màn /p2/workflows/id-test là dữ liệu giả trong khi chạy thử khô thật đã có ở màn chi tiết. Xoá màn này hay nối nó vào endpoint dry-run?
- Bảng điều khiển DLQ, cộng tác (người sửa, bình luận, khoá sửa), nhập/xuất YAML và phiên bản tuỳ chỉnh đều chỉ có API. Phần nào cần màn hình trong giai đoạn tới?
