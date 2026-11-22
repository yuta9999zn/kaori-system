---
code: TC-COMPLIANCE
title: "Ca kiểm thử: Tuân thủ và kiểm toán"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/tc.md + docs/source/data/modules/COMPLIANCE.json
hash: sha256:5311b2071161b2d97a7f2b40c7bca51f14a6141c06d165f5b7d3ec5b762857a1
---

# Ca kiểm thử: Tuân thủ và kiểm toán

| Mục | Nội dung |
|---|---|
| Phân hệ | Tuân thủ và kiểm toán (COMPLIANCE) |
| Tài liệu liên quan | [TEST](TEST.md) · [PRD-COMPLIANCE](PRD-COMPLIANCE.md) · [RTM](RTM.md) |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

### UC-COMPLIANCE-01 · Phân loại rủi ro một AI-use

Điều kiện trước: Đã đăng nhập vào workspace.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-COMPLIANCE-01-MAIN | Luồng chính | Người dùng mở /p2/compliance và đọc mô tả bốn mức rủi ro. → Người dùng nhập tên AI-use, chọn mức rủi ro, tuỳ chọn nhập danh mục Annex III và lý do. → Hệ thống gọi POST /compliance/ai-uses. → Hệ thống suy ra danh sách kiểm soát, lưu phân loại và ghi audit. → Màn hình tải lại sổ đăng ký, hiển thị dòng mới kèm mức rủi ro và các kiểm soát. | Một dòng mới trong ai_use_risk_register với controls_required và status; một dòng ai_decision_audit loại risk_classification. |
| TC-COMPLIANCE-01-AF01 | Luồng phụ | Chọn mức prohibited | hệ thống lưu với status = blocked và danh sách kiểm soát rỗng. |
| TC-COMPLIANCE-01-AF02 | Luồng phụ | Phân loại lại cùng workflow | hệ thống thêm dòng mới; dòng mới nhất có hiệu lực. |
| TC-COMPLIANCE-01-EX01 | Ngoại lệ | risk_tier không thuộc bốn giá trị cho phép | hệ thống trả 422. |
| TC-COMPLIANCE-01-EX02 | Ngoại lệ | Ghi audit lỗi | hệ thống vẫn trả phân loại đã lưu, chỉ ghi log cảnh báo. |

### UC-COMPLIANCE-02 · Rà soát sổ đăng ký AI-use

Điều kiện trước: Đã đăng nhập; tenant đã có phân loại.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-COMPLIANCE-02-MAIN | Luồng chính | Người dùng mở /p2/compliance. → Hệ thống gọi GET /compliance/ai-uses/register và hiển thị bảng, mới nhất trước. → Người dùng xem mức rủi ro, trạng thái và các kiểm soát bắt buộc của từng dòng. | Sổ đăng ký được hiển thị; không có dữ liệu nào thay đổi. |
| TC-COMPLIANCE-02-AF01 | Luồng phụ | Tenant chưa có phân loại nào | màn hình hiển thị trạng thái rỗng. |
| TC-COMPLIANCE-02-EX01 | Ngoại lệ | Tham số risk_tier không hợp lệ | hệ thống trả 422. |
| TC-COMPLIANCE-02-EX02 | Ngoại lệ | Lỗi tải sổ đăng ký | màn hình hiển thị thông báo lỗi và nút tải lại. |

### UC-COMPLIANCE-03 · Chặn workflow bị phân loại cấm

Điều kiện trước: Workflow đã được phân loại prohibited trong ai_use_risk_register.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-COMPLIANCE-03-MAIN | Luồng chính | Người dùng gửi yêu cầu cập nhật hoặc chạy workflow. → Hệ thống đọc phân loại mới nhất của workflow trong phạm vi tenant. → Hệ thống thấy risk_tier = prohibited và trả 403 problem+json mã COMPLIANCE.PROHIBITED_USE. → Giao diện hiển thị thông báo workflow bị chặn theo phân loại EU AI Act. | Workflow không được cập nhật, không có run nào được tạo. |
| TC-COMPLIANCE-03-AF01 | Luồng phụ | Workflow được phân loại lại sang mức khác | yêu cầu tiếp theo được xử lý bình thường. |
| TC-COMPLIANCE-03-EX01 | Ngoại lệ | Bảng ai_use_risk_register chưa có trên bản triển khai rút gọn | hệ thống coi như không bị cấm và cho qua. |

### UC-COMPLIANCE-04 · Phê duyệt bước có tác động của workflow rủi ro cao

Điều kiện trước: Workflow có phân loại mới nhất là high; node chưa được duyệt trong run này.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-COMPLIANCE-04-MAIN | Luồng chính | Hệ thống tạm dừng run trước node, tạo yêu cầu duyệt gate_kind = eu_ai_act_oversight giao cho MANAGER. → Hệ thống chuyển run sang awaiting_approval. → Người dùng mở /p2/approvals, xem yêu cầu và lý do. → Người dùng phê duyệt; hệ thống gọi POST /workflow-runs/{run_id}/approve. → Run chạy tiếp và thực thi node đó. | Run chạy tiếp sau khi được duyệt, hoặc ở trạng thái cancelled sau khi bị dừng. |
| TC-COMPLIANCE-04-AF01 | Luồng phụ | Người có thẩm quyền dừng run qua POST /workflow-runs/{run_id}/stop | hệ thống huỷ yêu cầu duyệt đang chờ, đặt run = cancelled, chạy bù trừ saga cho các node đã chạy và ghi audit human_oversight_stop. |
| TC-COMPLIANCE-04-AF02 | Luồng phụ | Node thuộc loại pure, read_only hoặc write_idempotent | không cần duyệt, run chạy thẳng. |
| TC-COMPLIANCE-04-EX01 | Ngoại lệ | Lỗi cơ sở dữ liệu khi kiểm tra điều kiện giám sát | hệ thống cho node chạy (fail-open) và ghi log cảnh báo. |
| TC-COMPLIANCE-04-EX02 | Ngoại lệ | Dừng một run đã kết thúc | hệ thống trả 409; dừng một run đã cancelled → trả lại trạng thái hiện tại. |
| TC-COMPLIANCE-04-EX03 | Ngoại lệ | run_id không tồn tại trong tenant | hệ thống trả 404. |

### UC-COMPLIANCE-05 · Gắn nhãn và ghi vết nội dung do AI tạo

Điều kiện trước: Lời gọi đi qua llm-gateway (K-3).

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-COMPLIANCE-05-MAIN | Luồng chính | Dịch vụ gửi yêu cầu sinh nội dung tới llm-gateway. → llm-gateway chọn mô hình và nhận kết quả. → llm-gateway gắn disclosure gồm generated_by_ai, model, method và thông báo hai ngôn ngữ. → llm-gateway ghi một dòng ai_decision_audit với hash của prompt và output, độ trễ, số token, chi phí. → Kết quả kèm disclosure được trả về dịch vụ gọi. | Kết quả trả về có trường disclosure; một dòng ai_decision_audit được thêm. |
| TC-COMPLIANCE-05-AF01 | Luồng phụ | Người dùng mở chat | trợ lý phát sự kiện SSE disclosure 'Bạn đang trò chuyện với trợ lý AI của Kaori' trước nội dung trả lời. |
| TC-COMPLIANCE-05-EX01 | Ngoại lệ | Ghi ai_decision_audit lỗi | llm-gateway vẫn trả kết quả, lỗi chỉ được log. |

### UC-COMPLIANCE-06 · Ghi nhận và theo dõi sự cố AI

Điều kiện trước: Người gọi có vai trò SUPER_ADMIN hoặc ADMIN.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-COMPLIANCE-06-MAIN | Luồng chính | Quản trị viên gọi POST /admin/incidents với loại, mức độ, tiêu đề, mô tả và liên kết tới decision / run / workflow nếu có. → Hệ thống kiểm tra mức độ, lưu sự cố ở trạng thái open và ghi audit. → Quản trị viên gọi GET /admin/incidents để xem danh sách theo trạng thái hoặc mức độ. → Quản trị viên gọi PATCH /admin/incidents/{incident_id} để chuyển sang investigating rồi resolved kèm ghi chú xử lý. → Quản trị viên gọi GET /admin/incidents/summary để xem tổng hợp giám sát trong cửa sổ thời gian. | Một dòng ai_incident với public_ref; một dòng ai_decision_audit ghi sự kiện. |
| TC-COMPLIANCE-06-AF01 | Luồng phụ | Sự cố mức serious | được đánh dấu là mức phải báo cáo theo Art 73; việc báo cáo ra bên ngoài thực hiện ngoài hệ thống. |
| TC-COMPLIANCE-06-EX01 | Ngoại lệ | Vai trò không phải SUPER_ADMIN hoặc ADMIN | hệ thống trả 403. |
| TC-COMPLIANCE-06-EX02 | Ngoại lệ | severity hoặc status không hợp lệ | hệ thống trả 422. |
| TC-COMPLIANCE-06-EX03 | Ngoại lệ | incident_id không tồn tại trong tenant | hệ thống trả 404. |

### UC-COMPLIANCE-07 · Xoay khoá mã hoá trường của tenant

Điều kiện trước: Ở production, Vault sẵn sàng để ghi khoá mới.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-COMPLIANCE-07-MAIN | Luồng chính | Người vận hành gọi POST /p2/auth/field-key/rotate kèm Idempotency-Key. → Hệ thống sinh khoá 32 byte mới, ghi vào Vault (production) và tăng version. → Hệ thống lưu khoá cũ và khoá mới vào lịch sử, đặt trạng thái mã hoá lại là pending. → Người vận hành gọi POST /p2/auth/field-key/reencrypt; hệ thống mã hoá lại các cột đã đăng ký. → Người vận hành gọi GET /p2/auth/field-key/reencrypt/status để xác nhận hoàn tất. | tenant_field_keys có version mới; khoá cũ nằm trong tenant_field_key_versions; dữ liệu được mã hoá lại theo khoá mới sau khi chạy reencrypt. |
| TC-COMPLIANCE-07-AF01 | Luồng phụ | Tenant chưa có khoá | lần gọi rotate đầu tiên tạo version 1, không đặt trạng thái pending. |
| TC-COMPLIANCE-07-AF02 | Luồng phụ | Gọi lại với cùng Idempotency-Key | hệ thống trả kết quả lần trước, không xoay thêm. |
| TC-COMPLIANCE-07-EX01 | Ngoại lệ | Production không ghi được Vault | hệ thống trả 500 và không xoay khoá. |
| TC-COMPLIANCE-07-EX02 | Ngoại lệ | Tenant chưa có khoá khi hỏi trạng thái | hệ thống trả lỗi không tìm thấy khoá. |
