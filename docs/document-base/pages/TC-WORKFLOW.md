---
code: TC-WORKFLOW
title: "Ca kiểm thử: Quy trình"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/tc.md + docs/source/data/modules/WORKFLOW.json
hash: sha256:896e73746715cf0e2184f95f516b56dc831d5ad9988446ba3949bdafdd79098f
---

# Ca kiểm thử: Quy trình

| Mục | Nội dung |
|---|---|
| Phân hệ | Quy trình (WORKFLOW) |
| Tài liệu liên quan | [TEST](TEST.md) · [PRD-WORKFLOW](PRD-WORKFLOW.md) · [RTM](RTM.md) |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

### UC-WORKFLOW-01 · Bootstrap quy trình theo ngành

Điều kiện trước: Doanh nghiệp chưa bootstrap; danh mục ngành đã được seed.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-WORKFLOW-01-MAIN | Luồng chính | Hệ thống liệt kê các ngành có mẫu. → MANAGER mở một ngành để xem phòng ban và workflow mẫu. → MANAGER bấm bootstrap; hệ thống gọi với dry_run=true và hiện số phòng ban, số workflow sẽ tạo. → MANAGER bỏ chọn phòng ban không cần rồi xác nhận. → Hệ thống nhân bản cấu hình ngành vào tenant và tạo chuỗi duyệt mặc định một cấp MANAGER cho phòng ban chưa có. | Tenant có phòng ban, workflow, KPI mẫu của ngành và một dòng enterprise_industry_bootstrap. |
| TC-WORKFLOW-01-AF01 | Luồng phụ | MANAGER chỉ xem trước rồi thoát | không có gì được ghi. |
| TC-WORKFLOW-01-EX01 | Ngoại lệ | Doanh nghiệp đã bootstrap | 409, phải truyền force=true mới làm lại. |
| TC-WORKFLOW-01-EX02 | Ngoại lệ | enterprise_id trên đường dẫn khác tenant trong JWT | 403. |

### UC-WORKFLOW-02 · Tạo workflow

Điều kiện trước: Doanh nghiệp có ít nhất một phòng ban.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-WORKFLOW-02-MAIN | Luồng chính | Người dùng mở thư viện workflow. → Người dùng chọn một mẫu và phòng ban. → Hệ thống nhân bản mẫu thành workflow kèm bước và cạnh. → Giao diện chuyển sang màn chi tiết workflow. | Workflow mới ở trạng thái DRAFT và mở được trong builder. |
| TC-WORKFLOW-02-AF01 | Luồng phụ | Người dùng chọn tạo trống | nhập tên và phòng ban ở màn tạo mới, hệ thống tạo workflow không có bước. |
| TC-WORKFLOW-02-AF02 | Luồng phụ | Chưa có phòng ban | người dùng tạo phòng ban ở màn Phòng ban trước. |
| TC-WORKFLOW-02-EX01 | Ngoại lệ | Mẫu không tồn tại hoặc đã tắt | 404. |
| TC-WORKFLOW-02-EX02 | Ngoại lệ | Phòng ban thuộc workspace khác | 403. |
| TC-WORKFLOW-02-EX03 | Ngoại lệ | Phòng ban không tồn tại | 404. |

### UC-WORKFLOW-03 · Chỉnh sửa workflow trong builder

Điều kiện trước: Workflow tồn tại và thuộc tenant của người dùng.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-WORKFLOW-03-MAIN | Luồng chính | Người dùng thêm một bước và chọn loại bước. → Hệ thống lưu bước và suy ra side_effect_class theo loại node. → Người dùng nối cạnh giữa các bước và đặt điều kiện cho nhánh. → Người dùng cấu hình cổng phê duyệt bằng cách chọn chuỗi phê duyệt. → Người dùng khai báo tài liệu cần có cho từng bước. | Bước và cạnh được lưu; mỗi bước có side_effect_class. |
| TC-WORKFLOW-03-AF01 | Luồng phụ | Người dùng chuyển sang thẻ BPMN, vẽ sơ đồ và lưu | hệ thống kiểm tra BPMN 2.0 rồi lưu XML. |
| TC-WORKFLOW-03-AF02 | Luồng phụ | Người dùng bấm đồng bộ từ BPMN | hệ thống thay toàn bộ bước và cạnh theo sơ đồ. |
| TC-WORKFLOW-03-AF03 | Luồng phụ | Người dùng bấm chạy cố vấn | hệ thống rà soát theo quy tắc ở chế độ nền và hiển thị kết quả. |
| TC-WORKFLOW-03-EX01 | Ngoại lệ | Nối một bước với chính nó | 400. |
| TC-WORKFLOW-03-EX02 | Ngoại lệ | XML không đúng BPMN 2.0 | 400 mã WORKFLOW.INVALID_BPMN. |
| TC-WORKFLOW-03-EX03 | Ngoại lệ | Dựng BPMN khi workflow chưa có bước | 422. |
| TC-WORKFLOW-03-EX04 | Ngoại lệ | Bước hoặc workflow không tồn tại | 404. |

### UC-WORKFLOW-04 · Chạy thử và kích hoạt workflow

Điều kiện trước: Workflow ở trạng thái DRAFT hoặc TESTING và có ít nhất một bước.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-WORKFLOW-04-MAIN | Luồng chính | MANAGER chạy thử khô với một bản ghi mẫu. → Hệ thống trả về các bước đi qua và cạnh đã chọn; builder tô sáng đường đi. → MANAGER bấm chuyển sang TESTING. → Hệ thống kiểm tra AI use bị cấm, nhánh chưa nối, cổng phê duyệt chưa có người duyệt. → Hệ thống cập nhật trạng thái workflow. | Workflow ở trạng thái TESTING hoặc ACTIVE_BASELINE. |
| TC-WORKFLOW-04-AF01 | Luồng phụ | Workflow đang TESTING | MANAGER chuyển tiếp sang ACTIVE_BASELINE với cùng các kiểm tra. |
| TC-WORKFLOW-04-EX01 | Ngoại lệ | risk_tier là prohibited | 403 mã COMPLIANCE.PROHIBITED_USE. |
| TC-WORKFLOW-04-EX02 | Ngoại lệ | Còn node quyết định thiếu nhánh | 400 mã WORKFLOW.DANGLING_BRANCH kèm danh sách. |
| TC-WORKFLOW-04-EX03 | Ngoại lệ | Cổng phê duyệt không có chuỗi duyệt lẫn vai trò duyệt | 400 mã WORKFLOW.EMPTY_APPROVAL_GATE. |
| TC-WORKFLOW-04-EX04 | Ngoại lệ | Chạy thử khô khi workflow chưa có bước | 404. |

### UC-WORKFLOW-05 · Chạy workflow

Điều kiện trước: Workflow có bước và mọi loại node đều có executor đã đăng ký.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-WORKFLOW-05-MAIN | Luồng chính | Người dùng bấm chạy; giao diện gửi kèm Idempotency-Key. → Hệ thống kiểm tra AI use bị cấm, executor của từng node và hạn mức workflow_concurrent. → Hệ thống tạo lần chạy, trả 202 và chạy nền. → Runner sắp các bước theo thứ tự tô-pô trên cạnh main và chạy lần lượt. → Runner ghi trạng thái và side_effect_class của từng bước. | Có một dòng workflow_runs và các dòng workflow_run_nodes; lần chạy kết thúc ở completed, failed, cancelled hoặc dừng ở awaiting_approval. |
| TC-WORKFLOW-05-AF01 | Luồng phụ | Gửi lại cùng Idempotency-Key | hệ thống trả lần chạy đã có, không tạo mới. |
| TC-WORKFLOW-05-AF02 | Luồng phụ | Gặp node approval_gate hoặc cổng giám sát | lần chạy dừng ở awaiting_approval. |
| TC-WORKFLOW-05-EX01 | Ngoại lệ | Workflow không có bước | 422. |
| TC-WORKFLOW-05-EX02 | Ngoại lệ | Có loại node chưa có executor | 422 kèm danh sách loại node thiếu. |
| TC-WORKFLOW-05-EX03 | Ngoại lệ | Vượt hạn mức workflow_concurrent | 429, không tạo lần chạy. |
| TC-WORKFLOW-05-EX04 | Ngoại lệ | Một bước thất bại | lần chạy chuyển sang failed và hệ thống chạy bù trừ. |

### UC-WORKFLOW-06 · Duyệt cổng giám sát của workflow rủi ro cao

Điều kiện trước: Workflow đã được phân loại high trong ai_use_risk_register; lần chạy đang running.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-WORKFLOW-06-MAIN | Luồng chính | Runner tạo yêu cầu duyệt loại eu_ai_act_oversight cho vai trò MANAGER và chuyển lần chạy sang awaiting_approval. → Hệ thống ghi một dòng ai_decision_audit loại human_oversight_gate. → MANAGER mở hộp việc chờ duyệt và chấp thuận. → Hệ thống cho lần chạy chạy tiếp; bước đã được chấp thuận không bị hỏi lại. | Bước được chạy sau khi có chấp thuận, hoặc lần chạy bị dừng và bù trừ. |
| TC-WORKFLOW-06-AF01 | Luồng phụ | MANAGER từ chối | lần chạy chuyển sang failed với lý do approval_rejected. |
| TC-WORKFLOW-06-AF02 | Luồng phụ | MANAGER gọi lệnh dừng | xem UC-WORKFLOW-07. |
| TC-WORKFLOW-06-EX01 | Ngoại lệ | Người duyệt không có vai trò MANAGER | 403. |
| TC-WORKFLOW-06-EX02 | Ngoại lệ | Không đọc được risk_tier do lỗi truy vấn | hệ thống ghi cảnh báo oversight.check_failed. |

### UC-WORKFLOW-07 · Dừng một lần chạy

Điều kiện trước: Lần chạy ở trạng thái queued, running hoặc awaiting_approval.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-WORKFLOW-07-MAIN | Luồng chính | Hệ thống kiểm tra trạng thái lần chạy. → Hệ thống huỷ các yêu cầu duyệt đang chờ và đặt lần chạy sang cancelled. → Hệ thống chạy chuỗi bù trừ ngược từ bước kết thúc gần nhất. → Hệ thống ghi nhật ký và trả trạng thái lần chạy. | Lần chạy ở trạng thái cancelled; các yêu cầu duyệt đang chờ bị huỷ; bù trừ đã được gọi; có dòng ai_decision_audit loại human_oversight_stop. |
| TC-WORKFLOW-07-AF01 | Luồng phụ | Lần chạy đã cancelled | hệ thống trả trạng thái hiện có, không làm gì thêm. |
| TC-WORKFLOW-07-AF02 | Luồng phụ | Lần chạy chưa có bước nào chạy | bỏ qua bù trừ. |
| TC-WORKFLOW-07-EX01 | Ngoại lệ | Lần chạy không tồn tại | 404. |
| TC-WORKFLOW-07-EX02 | Ngoại lệ | Lần chạy đã completed hoặc failed | 409. |

### UC-WORKFLOW-08 · Xử lý mục chết trong DLQ

Điều kiện trước: Người gọi có vai trò SUPER_ADMIN hoặc ADMIN.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-WORKFLOW-08-MAIN | Luồng chính | Hệ thống trả số mục chết theo từng nguồn. → Admin mở một nguồn để xem danh sách mục. → Admin thử lại một thông báo hoặc tin nhắn chat, chạy lại một lần chạy thất bại, hoặc xếp hàng lại một email hay webhook bị từ chối. → Hệ thống đổi trạng thái mục và lưu kết quả theo Idempotency-Key. | Mục được chọn quay lại hàng chờ hoặc lần chạy được chạy lại. |
| TC-WORKFLOW-08-AF01 | Luồng phụ | Admin loại bỏ một thông báo chết thay vì thử lại. | Theo mô tả của nhánh |
| TC-WORKFLOW-08-EX01 | Ngoại lệ | Vai trò khác SUPER_ADMIN, ADMIN | 403. |
| TC-WORKFLOW-08-EX02 | Ngoại lệ | Tên nguồn không thuộc năm nguồn được hỗ trợ | 404. |
