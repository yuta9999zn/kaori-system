---
code: PRD-WORKFLOW
title: "Yêu cầu sản phẩm: Quy trình"
doc_type: prd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/prd.md + docs/source/data/modules/WORKFLOW.json
hash: sha256:c7f84099f33a6c3918f31b005acac2e6072e3afc5fd9f84a586c8faba61872a8
---

# Yêu cầu sản phẩm: Quy trình

| Mục | Nội dung |
|---|---|
| Phân hệ | Quy trình (WORKFLOW) |
| Tài liệu liên quan | [FDD-WORKFLOW](FDD-WORKFLOW.md) · [SRD-WORKFLOW](SRD-WORKFLOW.md) · [RTM](RTM.md) |

## 1. Mô tả

Phân hệ cho doanh nghiệp mô tả quy trình nghiệp vụ thành workflow gồm các bước và nhánh, bắt đầu từ mẫu theo ngành, rồi chạy workflow đó có kiểm soát: mỗi bước khai báo loại tác động, có cổng phê duyệt của con người, có bù trừ khi lỗi và có lệnh dừng.

## 2. Danh sách tính năng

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
## 3. User story

| Mã | User story | Use case |
|---|---|---|
| US-WORKFLOW-01 | Là **MANAGER**, tôi muốn Có sẵn phòng ban và workflow mẫu của ngành mình thay vì dựng từ trang trắng. | UC-WORKFLOW-01 |
| US-WORKFLOW-02 | Là **MANAGER, OPERATOR**, tôi muốn Có một workflow nháp gắn với phòng ban để bắt đầu chỉnh sửa. | UC-WORKFLOW-02 |
| US-WORKFLOW-03 | Là **MANAGER, OPERATOR**, tôi muốn Mô tả đúng các bước, nhánh và người duyệt của quy trình. | UC-WORKFLOW-03 |
| US-WORKFLOW-04 | Là **MANAGER**, tôi muốn Đưa workflow sang trạng thái chạy sau khi chắc chắn không còn chỗ hở. | UC-WORKFLOW-04 |
| US-WORKFLOW-05 | Là **MANAGER, OPERATOR**, tôi muốn Thực thi các bước của workflow trên dữ liệu thật. | UC-WORKFLOW-05 |
| US-WORKFLOW-06 | Là **MANAGER**, tôi muốn Con người quyết định trước khi workflow rủi ro cao thực hiện bước khó đảo ngược. | UC-WORKFLOW-06 |
| US-WORKFLOW-07 | Là **MANAGER**, tôi muốn Ngừng ngay một lần chạy và hoàn tác các tác động đã xảy ra. | UC-WORKFLOW-07 |
| US-WORKFLOW-08 | Là **SUPER_ADMIN, ADMIN**, tôi muốn Thấy các mục bị kẹt ở một chỗ và đưa chúng chạy lại. | UC-WORKFLOW-08 |
## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [TC-WORKFLOW](TC-WORKFLOW.md) sinh từ chính các luồng này.

### UC-WORKFLOW-01 · Bootstrap quy trình theo ngành

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Có sẵn phòng ban và workflow mẫu của ngành mình thay vì dựng từ trang trắng. |
| Kích hoạt | MANAGER mở thư viện mẫu theo ngành và chọn một ngành. |
| Điều kiện trước | Doanh nghiệp chưa bootstrap; danh mục ngành đã được seed. |
| Kết quả sau | Tenant có phòng ban, workflow, KPI mẫu của ngành và một dòng enterprise_industry_bootstrap. |
| Yêu cầu | FR-WORKFLOW-019 |
| Màn hình | `/p2/templates/industries`, `/p2/onboarding/bootstrap-preview` |

**Luồng chính**

1. Hệ thống liệt kê các ngành có mẫu.
2. MANAGER mở một ngành để xem phòng ban và workflow mẫu.
3. MANAGER bấm bootstrap; hệ thống gọi với dry_run=true và hiện số phòng ban, số workflow sẽ tạo.
4. MANAGER bỏ chọn phòng ban không cần rồi xác nhận.
5. Hệ thống nhân bản cấu hình ngành vào tenant và tạo chuỗi duyệt mặc định một cấp MANAGER cho phòng ban chưa có.

**Luồng phụ**

- AF-01: MANAGER chỉ xem trước rồi thoát → không có gì được ghi.

**Luồng ngoại lệ**

- EX-01: Doanh nghiệp đã bootstrap → 409, phải truyền force=true mới làm lại.
- EX-02: enterprise_id trên đường dẫn khác tenant trong JWT → 403.

### UC-WORKFLOW-02 · Tạo workflow

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR |
| Mục tiêu | Có một workflow nháp gắn với phòng ban để bắt đầu chỉnh sửa. |
| Kích hoạt | Người dùng bấm tạo workflow trong thư viện. |
| Điều kiện trước | Doanh nghiệp có ít nhất một phòng ban. |
| Kết quả sau | Workflow mới ở trạng thái DRAFT và mở được trong builder. |
| Yêu cầu | FR-WORKFLOW-001, FR-WORKFLOW-002, FR-WORKFLOW-021 |
| Màn hình | `/p2/workflows`, `/p2/workflows/new`, `/p2/departments` |

**Luồng chính**

1. Người dùng mở thư viện workflow.
2. Người dùng chọn một mẫu và phòng ban.
3. Hệ thống nhân bản mẫu thành workflow kèm bước và cạnh.
4. Giao diện chuyển sang màn chi tiết workflow.

**Luồng phụ**

- AF-01: Người dùng chọn tạo trống → nhập tên và phòng ban ở màn tạo mới, hệ thống tạo workflow không có bước.
- AF-02: Chưa có phòng ban → người dùng tạo phòng ban ở màn Phòng ban trước.

**Luồng ngoại lệ**

- EX-01: Mẫu không tồn tại hoặc đã tắt → 404.
- EX-02: Phòng ban thuộc workspace khác → 403.
- EX-03: Phòng ban không tồn tại → 404.

### UC-WORKFLOW-03 · Chỉnh sửa workflow trong builder

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR |
| Mục tiêu | Mô tả đúng các bước, nhánh và người duyệt của quy trình. |
| Kích hoạt | Người dùng mở một workflow ở thẻ builder. |
| Điều kiện trước | Workflow tồn tại và thuộc tenant của người dùng. |
| Kết quả sau | Bước và cạnh được lưu; mỗi bước có side_effect_class. |
| Yêu cầu | FR-WORKFLOW-003, FR-WORKFLOW-004, FR-WORKFLOW-006, FR-WORKFLOW-007, FR-WORKFLOW-022 |
| Màn hình | `/p2/workflows/[id]` |

**Luồng chính**

1. Người dùng thêm một bước và chọn loại bước.
2. Hệ thống lưu bước và suy ra side_effect_class theo loại node.
3. Người dùng nối cạnh giữa các bước và đặt điều kiện cho nhánh.
4. Người dùng cấu hình cổng phê duyệt bằng cách chọn chuỗi phê duyệt.
5. Người dùng khai báo tài liệu cần có cho từng bước.

**Luồng phụ**

- AF-01: Người dùng chuyển sang thẻ BPMN, vẽ sơ đồ và lưu → hệ thống kiểm tra BPMN 2.0 rồi lưu XML.
- AF-02: Người dùng bấm đồng bộ từ BPMN → hệ thống thay toàn bộ bước và cạnh theo sơ đồ.
- AF-03: Người dùng bấm chạy cố vấn → hệ thống rà soát theo quy tắc ở chế độ nền và hiển thị kết quả.

**Luồng ngoại lệ**

- EX-01: Nối một bước với chính nó → 400.
- EX-02: XML không đúng BPMN 2.0 → 400 mã WORKFLOW.INVALID_BPMN.
- EX-03: Dựng BPMN khi workflow chưa có bước → 422.
- EX-04: Bước hoặc workflow không tồn tại → 404.

### UC-WORKFLOW-04 · Chạy thử và kích hoạt workflow

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Đưa workflow sang trạng thái chạy sau khi chắc chắn không còn chỗ hở. |
| Kích hoạt | MANAGER bấm chuyển trạng thái trên màn chi tiết workflow. |
| Điều kiện trước | Workflow ở trạng thái DRAFT hoặc TESTING và có ít nhất một bước. |
| Kết quả sau | Workflow ở trạng thái TESTING hoặc ACTIVE_BASELINE. |
| Yêu cầu | FR-WORKFLOW-009, FR-WORKFLOW-010, FR-WORKFLOW-011 |
| Màn hình | `/p2/workflows/[id]` |

**Luồng chính**

1. MANAGER chạy thử khô với một bản ghi mẫu.
2. Hệ thống trả về các bước đi qua và cạnh đã chọn; builder tô sáng đường đi.
3. MANAGER bấm chuyển sang TESTING.
4. Hệ thống kiểm tra AI use bị cấm, nhánh chưa nối, cổng phê duyệt chưa có người duyệt.
5. Hệ thống cập nhật trạng thái workflow.

**Luồng phụ**

- AF-01: Workflow đang TESTING → MANAGER chuyển tiếp sang ACTIVE_BASELINE với cùng các kiểm tra.

**Luồng ngoại lệ**

- EX-01: risk_tier là prohibited → 403 mã COMPLIANCE.PROHIBITED_USE.
- EX-02: Còn node quyết định thiếu nhánh → 400 mã WORKFLOW.DANGLING_BRANCH kèm danh sách.
- EX-03: Cổng phê duyệt không có chuỗi duyệt lẫn vai trò duyệt → 400 mã WORKFLOW.EMPTY_APPROVAL_GATE.
- EX-04: Chạy thử khô khi workflow chưa có bước → 404.

### UC-WORKFLOW-05 · Chạy workflow

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR |
| Mục tiêu | Thực thi các bước của workflow trên dữ liệu thật. |
| Kích hoạt | Người dùng bấm chạy trên màn chi tiết workflow đang ACTIVE_BASELINE. |
| Điều kiện trước | Workflow có bước và mọi loại node đều có executor đã đăng ký. |
| Kết quả sau | Có một dòng workflow_runs và các dòng workflow_run_nodes; lần chạy kết thúc ở completed, failed, cancelled hoặc dừng ở awaiting_approval. |
| Yêu cầu | FR-WORKFLOW-012, FR-WORKFLOW-013, FR-WORKFLOW-014, FR-WORKFLOW-010 |
| Màn hình | `/p2/workflows/[id]` |

**Luồng chính**

1. Người dùng bấm chạy; giao diện gửi kèm Idempotency-Key.
2. Hệ thống kiểm tra AI use bị cấm, executor của từng node và hạn mức workflow_concurrent.
3. Hệ thống tạo lần chạy, trả 202 và chạy nền.
4. Runner sắp các bước theo thứ tự tô-pô trên cạnh main và chạy lần lượt.
5. Runner ghi trạng thái và side_effect_class của từng bước.

**Luồng phụ**

- AF-01: Gửi lại cùng Idempotency-Key → hệ thống trả lần chạy đã có, không tạo mới.
- AF-02: Gặp node approval_gate hoặc cổng giám sát → lần chạy dừng ở awaiting_approval.

**Luồng ngoại lệ**

- EX-01: Workflow không có bước → 422.
- EX-02: Có loại node chưa có executor → 422 kèm danh sách loại node thiếu.
- EX-03: Vượt hạn mức workflow_concurrent → 429, không tạo lần chạy.
- EX-04: Một bước thất bại → lần chạy chuyển sang failed và hệ thống chạy bù trừ.

### UC-WORKFLOW-06 · Duyệt cổng giám sát của workflow rủi ro cao

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Con người quyết định trước khi workflow rủi ro cao thực hiện bước khó đảo ngược. |
| Kích hoạt | Runner gặp bước write_non_idempotent hoặc external trong workflow có risk_tier high. |
| Điều kiện trước | Workflow đã được phân loại high trong ai_use_risk_register; lần chạy đang running. |
| Kết quả sau | Bước được chạy sau khi có chấp thuận, hoặc lần chạy bị dừng và bù trừ. |
| Yêu cầu | FR-WORKFLOW-017, FR-WORKFLOW-016 |
| Màn hình | `/p2/approvals` |

**Luồng chính**

1. Runner tạo yêu cầu duyệt loại eu_ai_act_oversight cho vai trò MANAGER và chuyển lần chạy sang awaiting_approval.
2. Hệ thống ghi một dòng ai_decision_audit loại human_oversight_gate.
3. MANAGER mở hộp việc chờ duyệt và chấp thuận.
4. Hệ thống cho lần chạy chạy tiếp; bước đã được chấp thuận không bị hỏi lại.

**Luồng phụ**

- AF-01: MANAGER từ chối → lần chạy chuyển sang failed với lý do approval_rejected.
- AF-02: MANAGER gọi lệnh dừng → xem UC-WORKFLOW-07.

**Luồng ngoại lệ**

- EX-01: Người duyệt không có vai trò MANAGER → 403.
- EX-02: Không đọc được risk_tier do lỗi truy vấn → hệ thống ghi cảnh báo oversight.check_failed.

### UC-WORKFLOW-07 · Dừng một lần chạy

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Ngừng ngay một lần chạy và hoàn tác các tác động đã xảy ra. |
| Kích hoạt | Client gọi POST /workflow-runs/{run_id}/stop kèm lý do. |
| Điều kiện trước | Lần chạy ở trạng thái queued, running hoặc awaiting_approval. |
| Kết quả sau | Lần chạy ở trạng thái cancelled; các yêu cầu duyệt đang chờ bị huỷ; bù trừ đã được gọi; có dòng ai_decision_audit loại human_oversight_stop. |
| Yêu cầu | FR-WORKFLOW-018, FR-WORKFLOW-015 |
| Màn hình |  |

**Luồng chính**

1. Hệ thống kiểm tra trạng thái lần chạy.
2. Hệ thống huỷ các yêu cầu duyệt đang chờ và đặt lần chạy sang cancelled.
3. Hệ thống chạy chuỗi bù trừ ngược từ bước kết thúc gần nhất.
4. Hệ thống ghi nhật ký và trả trạng thái lần chạy.

**Luồng phụ**

- AF-01: Lần chạy đã cancelled → hệ thống trả trạng thái hiện có, không làm gì thêm.
- AF-02: Lần chạy chưa có bước nào chạy → bỏ qua bù trừ.

**Luồng ngoại lệ**

- EX-01: Lần chạy không tồn tại → 404.
- EX-02: Lần chạy đã completed hoặc failed → 409.

### UC-WORKFLOW-08 · Xử lý mục chết trong DLQ

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN |
| Mục tiêu | Thấy các mục bị kẹt ở một chỗ và đưa chúng chạy lại. |
| Kích hoạt | Admin gọi GET /admin/dlq. |
| Điều kiện trước | Người gọi có vai trò SUPER_ADMIN hoặc ADMIN. |
| Kết quả sau | Mục được chọn quay lại hàng chờ hoặc lần chạy được chạy lại. |
| Yêu cầu | FR-WORKFLOW-025 |
| Màn hình |  |

**Luồng chính**

1. Hệ thống trả số mục chết theo từng nguồn.
2. Admin mở một nguồn để xem danh sách mục.
3. Admin thử lại một thông báo hoặc tin nhắn chat, chạy lại một lần chạy thất bại, hoặc xếp hàng lại một email hay webhook bị từ chối.
4. Hệ thống đổi trạng thái mục và lưu kết quả theo Idempotency-Key.

**Luồng phụ**

- AF-01: Admin loại bỏ một thông báo chết thay vì thử lại.

**Luồng ngoại lệ**

- EX-01: Vai trò khác SUPER_ADMIN, ADMIN → 403.
- EX-02: Tên nguồn không thuộc năm nguồn được hỗ trợ → 404.

## 5. Màn hình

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
Đặc tả từng màn hình: [SRD-WORKFLOW](SRD-WORKFLOW.md).

## 6. Truy vết

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-WORKFLOW-001 | Thư viện và tạo workflow | Đã có | UC-WORKFLOW-02 | `/p2/departments`<br>`/p2/workflows`<br>`/p2/workflows/new` | 6 |
| FR-WORKFLOW-002 | Tạo workflow từ mẫu | Đã có | UC-WORKFLOW-02 | `/p2/departments`<br>`/p2/workflows`<br>`/p2/workflows/new` | 6 |
| FR-WORKFLOW-003 | Sửa bước và cạnh trong builder | Đã có | UC-WORKFLOW-03 | `/p2/workflows/[id]` | 8 |
| FR-WORKFLOW-004 | Sơ đồ BPMN 2.0 | Đã có | UC-WORKFLOW-03 | `/p2/workflows/[id]` | 8 |
| FR-WORKFLOW-005 | Danh mục loại node | Một phần | **chưa có use case** | — | — |
| FR-WORKFLOW-006 | Khai báo loại tác động của bước | Đã có | UC-WORKFLOW-03 | `/p2/workflows/[id]` | 8 |
| FR-WORKFLOW-007 | Cạnh có kiểu cổng nối | Đã có | UC-WORKFLOW-03 | `/p2/workflows/[id]` | 8 |
| FR-WORKFLOW-008 | Node trigger | Một phần | **chưa có use case** | — | — |
| FR-WORKFLOW-009 | Kiểm tra trước khi kích hoạt | Đã có | UC-WORKFLOW-04 | `/p2/workflows/[id]` | 6 |
| FR-WORKFLOW-010 | Chặn AI use bị cấm | Đã có | UC-WORKFLOW-04, UC-WORKFLOW-05 | `/p2/workflows/[id]` | 13 |
| FR-WORKFLOW-011 | Chạy thử khô | Đã có | UC-WORKFLOW-04 | `/p2/workflows/[id]` | 6 |
| FR-WORKFLOW-012 | Khởi chạy workflow | Đã có | UC-WORKFLOW-05 | `/p2/workflows/[id]` | 7 |
| FR-WORKFLOW-013 | Theo dõi lần chạy | Một phần | UC-WORKFLOW-05 | `/p2/workflows/[id]` | 7 |
| FR-WORKFLOW-014 | Chống trùng tác động theo bước | Đã có | UC-WORKFLOW-05 | `/p2/workflows/[id]` | 7 |
| FR-WORKFLOW-015 | Bù trừ saga khi lỗi | Đã có | UC-WORKFLOW-07 | — | 5 |
| FR-WORKFLOW-016 | Cổng phê duyệt của con người | Đã có | UC-WORKFLOW-06 | `/p2/approvals` | 5 |
| FR-WORKFLOW-017 | Cổng giám sát EU AI Act | Đã có | UC-WORKFLOW-06 | `/p2/approvals` | 5 |
| FR-WORKFLOW-018 | Dừng lần chạy | Một phần | UC-WORKFLOW-07 | — | 5 |
| FR-WORKFLOW-019 | Mẫu theo ngành và bootstrap | Đã có | UC-WORKFLOW-01 | `/p2/onboarding/bootstrap-preview`<br>`/p2/templates/industries` | 4 |
| FR-WORKFLOW-020 | Phiên bản và chế độ chỉnh sửa | Một phần | **chưa có use case** | — | — |
| FR-WORKFLOW-021 | Phòng ban và liên kết chéo | Một phần | UC-WORKFLOW-02 | `/p2/departments`<br>`/p2/workflows`<br>`/p2/workflows/new` | 6 |
| FR-WORKFLOW-022 | Cố vấn workflow | Đã có | UC-WORKFLOW-03 | `/p2/workflows/[id]` | 8 |
| FR-WORKFLOW-023 | Cộng tác trên workflow | Một phần | **chưa có use case** | — | — |
| FR-WORKFLOW-024 | Nhập và xuất workflow dạng YAML | Một phần | **chưa có use case** | — | — |
| FR-WORKFLOW-025 | Bảng điều khiển DLQ | Một phần | UC-WORKFLOW-08 | — | 4 |
