---
code: PRD-COMPLIANCE
title: "Yêu cầu sản phẩm: Tuân thủ và kiểm toán"
doc_type: prd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/prd.md + docs/source/data/modules/COMPLIANCE.json
hash: sha256:facc0f4f060606bdfdb6cbcd42d9dd77ad8a47f08318833435f5775d168efde2
---

# Yêu cầu sản phẩm: Tuân thủ và kiểm toán

| Mục | Nội dung |
|---|---|
| Phân hệ | Tuân thủ và kiểm toán (COMPLIANCE) |
| Tài liệu liên quan | [FDD-COMPLIANCE](FDD-COMPLIANCE.md) · [SRD-COMPLIANCE](SRD-COMPLIANCE.md) · [RTM](RTM.md) |

## 1. Mô tả

Phân hệ thực thi các kiểm soát theo EU AI Act (phân loại rủi ro AI-use, giám sát của con người, công bố nội dung do AI tạo, model card, sổ sự cố, kiểm tra thiên lệch dữ liệu) và giữ các nhật ký kiểm toán: lời gọi AI, truy cập chéo tenant, khoá mã hoá trường theo tenant.

## 2. Danh sách tính năng

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-COMPLIANCE-001 | **Phân loại rủi ro AI-use** | Hệ thống phải cho ghi một AI-use (tuỳ chọn gắn workflow_id) với risk_tier thuộc prohibited, high, limited, minimal, kèm danh mục Annex III và lý do, và trả 422 khi risk_tier không hợp lệ. | Must | Đã có | `POST /compliance/ai-uses` |
| FR-COMPLIANCE-002 | **Suy ra kiểm soát theo mức rủi ro** | Hệ thống phải tự gán danh sách kiểm soát bắt buộc cho mỗi phân loại dựa trên risk_tier và lưu cùng dòng phân loại. | Must | Đã có | `services/ai-orchestrator/reasoning/compliance_controls.py` |
| FR-COMPLIANCE-003 | **Sổ đăng ký AI-use của tenant** | Hệ thống phải trả toàn bộ sổ đăng ký AI-use của tenant, mới nhất trước, lọc được theo risk_tier, tối đa 500 dòng. | Must | Đã có | `GET /compliance/ai-uses/register` |
| FR-COMPLIANCE-004 | **Tra phân loại mới nhất của workflow** | Hệ thống phải trả phân loại rủi ro mới nhất của một workflow theo workflow_id, hoặc null nếu chưa phân loại. | Should | Đã có | `GET /compliance/ai-uses` |
| FR-COMPLIANCE-005 | **Chặn workflow bị cấm** | Hệ thống phải từ chối cập nhật và chạy workflow có phân loại mới nhất là prohibited bằng lỗi 403 problem+json mã COMPLIANCE.PROHIBITED_USE. | Must | Đã có | `services/ai-orchestrator/routers/workflow_builder.py` |
| FR-COMPLIANCE-006 | **Cổng giám sát của con người** | Hệ thống phải tạm dừng run của workflow rủi ro cao trước mỗi node có side_effect_class là write_non_idempotent hoặc external và tạo yêu cầu duyệt gate_kind = eu_ai_act_oversight. | Must | Đã có | `services/ai-orchestrator/workflow_runtime/runner.py` |
| FR-COMPLIANCE-007 | **Dừng run dưới giám sát con người** | Hệ thống phải cho dừng một run đang queued, running hoặc awaiting_approval, huỷ các yêu cầu duyệt đang chờ, chạy bù trừ saga và ghi audit; backend đã có nhưng chưa màn hình nào gọi. | Must | Một phần | `POST /workflow-runs/{run_id}/stop` |
| FR-COMPLIANCE-008 | **Disclosure cho nội dung do AI tạo** | Hệ thống phải gắn vào mọi kết quả sinh của llm-gateway một disclosure gồm generated_by_ai, model, method và thông báo tiếng Việt, tiếng Anh. | Must | Đã có | `services/llm-gateway/models.py` |
| FR-COMPLIANCE-009 | **Chatbot tự nhận là AI** | Hệ thống phải phát một sự kiện SSE loại disclosure ở đầu mỗi lượt trả lời của trợ lý chat để người dùng biết đang trò chuyện với AI. | Must | Đã có | `services/ai-orchestrator/chat/agent.py` |
| FR-COMPLIANCE-010 | **Soạn model card** | Hệ thống phải cho ghi model card theo cặp model + version gồm mục đích sử dụng, năng lực, giới hạn, tóm tắt dữ liệu huấn luyện, tóm tắt đánh giá, biện pháp giảm rủi ro; backend đã có nhưng chưa có màn hình. | Should | Một phần | `POST /compliance/model-cards` |
| FR-COMPLIANCE-011 | **Đánh giá độ đầy đủ model card** | Hệ thống phải tính và lưu cùng model card danh sách các mục bắt buộc còn thiếu và cờ complete. | Should | Đã có | `services/ai-orchestrator/reasoning/compliance_controls.py` |
| FR-COMPLIANCE-012 | **Tra cứu model card** | Hệ thống phải trả danh sách model card của tenant và model card mới nhất của một cặp model + version; backend đã có nhưng chưa có màn hình. | Should | Một phần | `GET /compliance/model-cards/lookup` |
| FR-COMPLIANCE-013 | **Ghi nhận sự cố AI** | Hệ thống phải cho quản trị viên ghi một sự cố AI với loại, mức độ, tiêu đề và liên kết tuỳ chọn tới decision, run, workflow; backend đã có nhưng chưa có màn hình. | Must | Một phần | `POST /admin/incidents` |
| FR-COMPLIANCE-014 | **Theo dõi vòng đời sự cố** | Hệ thống phải cho liệt kê sự cố theo status và severity, và chuyển trạng thái sự cố kèm ghi chú xử lý; chưa có màn hình. | Must | Một phần | `PATCH /admin/incidents/{incident_id}` |
| FR-COMPLIANCE-015 | **Tổng hợp giám sát sau triển khai** | Hệ thống phải trả số sự cố chưa đóng theo mức độ, số run lỗi và số lời gọi AI có độ tin cậy dưới ngưỡng trong cửa sổ 1–90 ngày; chưa có màn hình. | Should | Một phần | `GET /admin/incidents/summary` |
| FR-COMPLIANCE-016 | **Kiểm tra thiên lệch dữ liệu** | Hệ thống phải kiểm tra mất cân bằng đại diện trên các cột nhạy cảm ở Stage 4 và đính báo cáo bias riêng vào scorecard chất lượng. | Should | Đã có | `services/data-pipeline/data_plane/silver/bias.py` |
| FR-COMPLIANCE-017 | **Nhật ký lời gọi AI** | Hệ thống phải ghi một dòng ai_decision_audit sau mỗi lời gọi LLM gồm model_version, prompt_hash, output_hash, confidence, consent_external, pii_redacted, độ trễ, số token và chi phí. | Must | Đã có | `services/llm-gateway/ai_governance.py` |
| FR-COMPLIANCE-018 | **Nhật ký lời gọi AI bất biến** | Hệ thống phải chặn xoá và chặn sửa các trường lõi của ai_decision_audit ở tầng cơ sở dữ liệu, chỉ cho cập nhật các trường ghi đè của con người. | Must | Đã có | `infrastructure/postgres/migrations/098_ai_governance_audit.sql` |
| FR-COMPLIANCE-019 | **Tra cứu và xuất nhật ký lời gọi AI** | Hệ thống phải cho tra cứu và xuất nhật ký lời gọi AI của tenant; hiện chỉ có hàm đọc nội bộ, chưa có endpoint và màn hình. | Should | Một phần | `services/ai-orchestrator/shared/ai_governance.py` |
| FR-COMPLIANCE-020 | **Nhật ký truy cập chéo tenant** | Hệ thống phải ghi vào cross_tenant_attempts mỗi lần RLS từ chối ghi chéo tenant và mỗi lần admin vượt RLS; bảng và hàm ghi đã có nhưng chưa nơi nào trong mã nghiệp vụ gọi hàm ghi. | Must | Một phần | `services/ai-orchestrator/shared/db.py` |
| FR-COMPLIANCE-021 | **Nhật ký sự kiện phân quyền** | Hệ thống phải cho xem và xuất các sự kiện phân quyền (bị từ chối, đổi vai trò, truy cập chéo workspace, khớp chính sách ABAC). | Could | Chưa có | `frontend/components/p2/templates/72-authz-audits.tsx` |
| FR-COMPLIANCE-022 | **Mã hoá trường theo khoá tenant** | Hệ thống phải mã hoá và giải mã từng trường nhạy cảm bằng AES-256-GCM với khoá riêng của tenant, và giải mã được dữ liệu cũ bằng lịch sử khoá. | Must | Đã có | `services/ai-orchestrator/shared/crypto.py` |
| FR-COMPLIANCE-023 | **Xoay khoá mã hoá trường** | Hệ thống phải cho xoay khoá mã hoá của tenant, tăng version, lưu khoá cũ vào lịch sử và trả trạng thái khoá hiện tại; chưa có màn hình. | Must | Một phần | `POST /p2/auth/field-key/rotate` |
| FR-COMPLIANCE-024 | **Mã hoá lại sau khi xoay khoá** | Hệ thống phải mã hoá lại mọi cột đã đăng ký theo khoá hiện tại, bỏ qua dòng đã ở khoá mới, và trả trạng thái tiến trình; chưa có màn hình. | Should | Một phần | `POST /p2/auth/field-key/reencrypt` |
## 3. User story

| Mã | User story | Use case |
|---|---|---|
| US-COMPLIANCE-01 | Là **MANAGER**, tôi muốn Ghi nhận mức rủi ro theo EU AI Act của một ứng dụng AI hoặc workflow để hệ thống áp đúng kiểm soát. | UC-COMPLIANCE-01 |
| US-COMPLIANCE-02 | Là **ANALYST**, tôi muốn Xem doanh nghiệp đang có những AI-use nào, mức rủi ro và kiểm soát bắt buộc của từng cái. | UC-COMPLIANCE-02 |
| US-COMPLIANCE-03 | Là **Hệ thống**, tôi muốn Không để một AI-use bị cấm theo Art 5 được đưa vào vận hành. | UC-COMPLIANCE-03 |
| US-COMPLIANCE-04 | Là **MANAGER**, tôi muốn Bảo đảm có người chịu trách nhiệm xem xét trước khi AI thực hiện hành động khó đảo ngược. | UC-COMPLIANCE-04 |
| US-COMPLIANCE-05 | Là **Hệ thống**, tôi muốn Người nhận luôn biết nội dung do AI tạo và mọi lời gọi AI đều truy vết được. | UC-COMPLIANCE-05 |
| US-COMPLIANCE-06 | Là **ADMIN**, tôi muốn Có sổ sự cố để giám sát sau triển khai và nhận ra sự cố phải báo cáo. | UC-COMPLIANCE-06 |
| US-COMPLIANCE-07 | Là **ADMIN**, tôi muốn Thay khoá mã hoá định kỳ hoặc sau sự cố mà không mất khả năng đọc dữ liệu cũ. | UC-COMPLIANCE-07 |
## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [TC-COMPLIANCE](TC-COMPLIANCE.md) sinh từ chính các luồng này.

### UC-COMPLIANCE-01 · Phân loại rủi ro một AI-use

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Ghi nhận mức rủi ro theo EU AI Act của một ứng dụng AI hoặc workflow để hệ thống áp đúng kiểm soát. |
| Kích hoạt | Doanh nghiệp đưa một workflow hoặc ứng dụng AI mới vào sử dụng. |
| Điều kiện trước | Đã đăng nhập vào workspace. |
| Kết quả sau | Một dòng mới trong ai_use_risk_register với controls_required và status; một dòng ai_decision_audit loại risk_classification. |
| Yêu cầu | FR-COMPLIANCE-001, FR-COMPLIANCE-002 |
| Màn hình | `/p2/compliance` |

**Luồng chính**

1. Người dùng mở /p2/compliance và đọc mô tả bốn mức rủi ro.
2. Người dùng nhập tên AI-use, chọn mức rủi ro, tuỳ chọn nhập danh mục Annex III và lý do.
3. Hệ thống gọi POST /compliance/ai-uses.
4. Hệ thống suy ra danh sách kiểm soát, lưu phân loại và ghi audit.
5. Màn hình tải lại sổ đăng ký, hiển thị dòng mới kèm mức rủi ro và các kiểm soát.

**Luồng phụ**

- AF-01: Chọn mức prohibited → hệ thống lưu với status = blocked và danh sách kiểm soát rỗng.
- AF-02: Phân loại lại cùng workflow → hệ thống thêm dòng mới; dòng mới nhất có hiệu lực.

**Luồng ngoại lệ**

- EX-01: risk_tier không thuộc bốn giá trị cho phép → hệ thống trả 422.
- EX-02: Ghi audit lỗi → hệ thống vẫn trả phân loại đã lưu, chỉ ghi log cảnh báo.

### UC-COMPLIANCE-02 · Rà soát sổ đăng ký AI-use

| Mục | Nội dung |
|---|---|
| Tác nhân | ANALYST |
| Mục tiêu | Xem doanh nghiệp đang có những AI-use nào, mức rủi ro và kiểm soát bắt buộc của từng cái. |
| Kích hoạt | Chuẩn bị cho kiểm toán nội bộ hoặc yêu cầu của khách hàng. |
| Điều kiện trước | Đã đăng nhập; tenant đã có phân loại. |
| Kết quả sau | Sổ đăng ký được hiển thị; không có dữ liệu nào thay đổi. |
| Yêu cầu | FR-COMPLIANCE-003, FR-COMPLIANCE-004 |
| Màn hình | `/p2/compliance` |

**Luồng chính**

1. Người dùng mở /p2/compliance.
2. Hệ thống gọi GET /compliance/ai-uses/register và hiển thị bảng, mới nhất trước.
3. Người dùng xem mức rủi ro, trạng thái và các kiểm soát bắt buộc của từng dòng.

**Luồng phụ**

- AF-01: Tenant chưa có phân loại nào → màn hình hiển thị trạng thái rỗng.

**Luồng ngoại lệ**

- EX-01: Tham số risk_tier không hợp lệ → hệ thống trả 422.
- EX-02: Lỗi tải sổ đăng ký → màn hình hiển thị thông báo lỗi và nút tải lại.

### UC-COMPLIANCE-03 · Chặn workflow bị phân loại cấm

| Mục | Nội dung |
|---|---|
| Tác nhân | Hệ thống |
| Mục tiêu | Không để một AI-use bị cấm theo Art 5 được đưa vào vận hành. |
| Kích hoạt | Người dùng cập nhật hoặc chạy một workflow có phân loại mới nhất là prohibited. |
| Điều kiện trước | Workflow đã được phân loại prohibited trong ai_use_risk_register. |
| Kết quả sau | Workflow không được cập nhật, không có run nào được tạo. |
| Yêu cầu | FR-COMPLIANCE-005 |
| Màn hình | `/p2/compliance` |

**Luồng chính**

1. Người dùng gửi yêu cầu cập nhật hoặc chạy workflow.
2. Hệ thống đọc phân loại mới nhất của workflow trong phạm vi tenant.
3. Hệ thống thấy risk_tier = prohibited và trả 403 problem+json mã COMPLIANCE.PROHIBITED_USE.
4. Giao diện hiển thị thông báo workflow bị chặn theo phân loại EU AI Act.

**Luồng phụ**

- AF-01: Workflow được phân loại lại sang mức khác → yêu cầu tiếp theo được xử lý bình thường.

**Luồng ngoại lệ**

- EX-01: Bảng ai_use_risk_register chưa có trên bản triển khai rút gọn → hệ thống coi như không bị cấm và cho qua.

### UC-COMPLIANCE-04 · Phê duyệt bước có tác động của workflow rủi ro cao

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Bảo đảm có người chịu trách nhiệm xem xét trước khi AI thực hiện hành động khó đảo ngược. |
| Kích hoạt | Run của workflow mức high tới node write_non_idempotent hoặc external. |
| Điều kiện trước | Workflow có phân loại mới nhất là high; node chưa được duyệt trong run này. |
| Kết quả sau | Run chạy tiếp sau khi được duyệt, hoặc ở trạng thái cancelled sau khi bị dừng. |
| Yêu cầu | FR-COMPLIANCE-006, FR-COMPLIANCE-007 |
| Màn hình | `/p2/approvals` |

**Luồng chính**

1. Hệ thống tạm dừng run trước node, tạo yêu cầu duyệt gate_kind = eu_ai_act_oversight giao cho MANAGER.
2. Hệ thống chuyển run sang awaiting_approval.
3. Người dùng mở /p2/approvals, xem yêu cầu và lý do.
4. Người dùng phê duyệt; hệ thống gọi POST /workflow-runs/{run_id}/approve.
5. Run chạy tiếp và thực thi node đó.

**Luồng phụ**

- AF-01: Người có thẩm quyền dừng run qua POST /workflow-runs/{run_id}/stop → hệ thống huỷ yêu cầu duyệt đang chờ, đặt run = cancelled, chạy bù trừ saga cho các node đã chạy và ghi audit human_oversight_stop.
- AF-02: Node thuộc loại pure, read_only hoặc write_idempotent → không cần duyệt, run chạy thẳng.

**Luồng ngoại lệ**

- EX-01: Lỗi cơ sở dữ liệu khi kiểm tra điều kiện giám sát → hệ thống cho node chạy (fail-open) và ghi log cảnh báo.
- EX-02: Dừng một run đã kết thúc → hệ thống trả 409; dừng một run đã cancelled → trả lại trạng thái hiện tại.
- EX-03: run_id không tồn tại trong tenant → hệ thống trả 404.

### UC-COMPLIANCE-05 · Gắn nhãn và ghi vết nội dung do AI tạo

| Mục | Nội dung |
|---|---|
| Tác nhân | Hệ thống |
| Mục tiêu | Người nhận luôn biết nội dung do AI tạo và mọi lời gọi AI đều truy vết được. |
| Kích hoạt | Một dịch vụ gọi llm-gateway để sinh nội dung, hoặc người dùng mở chat với trợ lý. |
| Điều kiện trước | Lời gọi đi qua llm-gateway (K-3). |
| Kết quả sau | Kết quả trả về có trường disclosure; một dòng ai_decision_audit được thêm. |
| Yêu cầu | FR-COMPLIANCE-008, FR-COMPLIANCE-009, FR-COMPLIANCE-017, FR-COMPLIANCE-018 |
| Màn hình |  |

**Luồng chính**

1. Dịch vụ gửi yêu cầu sinh nội dung tới llm-gateway.
2. llm-gateway chọn mô hình và nhận kết quả.
3. llm-gateway gắn disclosure gồm generated_by_ai, model, method và thông báo hai ngôn ngữ.
4. llm-gateway ghi một dòng ai_decision_audit với hash của prompt và output, độ trễ, số token, chi phí.
5. Kết quả kèm disclosure được trả về dịch vụ gọi.

**Luồng phụ**

- AF-01: Người dùng mở chat → trợ lý phát sự kiện SSE disclosure 'Bạn đang trò chuyện với trợ lý AI của Kaori' trước nội dung trả lời.

**Luồng ngoại lệ**

- EX-01: Ghi ai_decision_audit lỗi → llm-gateway vẫn trả kết quả, lỗi chỉ được log.

### UC-COMPLIANCE-06 · Ghi nhận và theo dõi sự cố AI

| Mục | Nội dung |
|---|---|
| Tác nhân | ADMIN |
| Mục tiêu | Có sổ sự cố để giám sát sau triển khai và nhận ra sự cố phải báo cáo. |
| Kích hoạt | Phát hiện AI cho kết quả sai nghiêm trọng, run lỗi lặp lại hoặc khiếu nại của khách hàng. |
| Điều kiện trước | Người gọi có vai trò SUPER_ADMIN hoặc ADMIN. |
| Kết quả sau | Một dòng ai_incident với public_ref; một dòng ai_decision_audit ghi sự kiện. |
| Yêu cầu | FR-COMPLIANCE-013, FR-COMPLIANCE-014, FR-COMPLIANCE-015 |
| Màn hình |  |

**Luồng chính**

1. Quản trị viên gọi POST /admin/incidents với loại, mức độ, tiêu đề, mô tả và liên kết tới decision / run / workflow nếu có.
2. Hệ thống kiểm tra mức độ, lưu sự cố ở trạng thái open và ghi audit.
3. Quản trị viên gọi GET /admin/incidents để xem danh sách theo trạng thái hoặc mức độ.
4. Quản trị viên gọi PATCH /admin/incidents/{incident_id} để chuyển sang investigating rồi resolved kèm ghi chú xử lý.
5. Quản trị viên gọi GET /admin/incidents/summary để xem tổng hợp giám sát trong cửa sổ thời gian.

**Luồng phụ**

- AF-01: Sự cố mức serious → được đánh dấu là mức phải báo cáo theo Art 73; việc báo cáo ra bên ngoài thực hiện ngoài hệ thống.

**Luồng ngoại lệ**

- EX-01: Vai trò không phải SUPER_ADMIN hoặc ADMIN → hệ thống trả 403.
- EX-02: severity hoặc status không hợp lệ → hệ thống trả 422.
- EX-03: incident_id không tồn tại trong tenant → hệ thống trả 404.

### UC-COMPLIANCE-07 · Xoay khoá mã hoá trường của tenant

| Mục | Nội dung |
|---|---|
| Tác nhân | ADMIN |
| Mục tiêu | Thay khoá mã hoá định kỳ hoặc sau sự cố mà không mất khả năng đọc dữ liệu cũ. |
| Kích hoạt | Đến kỳ xoay khoá hoặc nghi ngờ khoá bị lộ. |
| Điều kiện trước | Ở production, Vault sẵn sàng để ghi khoá mới. |
| Kết quả sau | tenant_field_keys có version mới; khoá cũ nằm trong tenant_field_key_versions; dữ liệu được mã hoá lại theo khoá mới sau khi chạy reencrypt. |
| Yêu cầu | FR-COMPLIANCE-022, FR-COMPLIANCE-023, FR-COMPLIANCE-024 |
| Màn hình |  |

**Luồng chính**

1. Người vận hành gọi POST /p2/auth/field-key/rotate kèm Idempotency-Key.
2. Hệ thống sinh khoá 32 byte mới, ghi vào Vault (production) và tăng version.
3. Hệ thống lưu khoá cũ và khoá mới vào lịch sử, đặt trạng thái mã hoá lại là pending.
4. Người vận hành gọi POST /p2/auth/field-key/reencrypt; hệ thống mã hoá lại các cột đã đăng ký.
5. Người vận hành gọi GET /p2/auth/field-key/reencrypt/status để xác nhận hoàn tất.

**Luồng phụ**

- AF-01: Tenant chưa có khoá → lần gọi rotate đầu tiên tạo version 1, không đặt trạng thái pending.
- AF-02: Gọi lại với cùng Idempotency-Key → hệ thống trả kết quả lần trước, không xoay thêm.

**Luồng ngoại lệ**

- EX-01: Production không ghi được Vault → hệ thống trả 500 và không xoay khoá.
- EX-02: Tenant chưa có khoá khi hỏi trạng thái → hệ thống trả lỗi không tìm thấy khoá.

## 5. Màn hình

| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-COMPLIANCE-1 | `/p2/compliance` | Tuân thủ EU AI Act | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 2 |
| SRD-COMPLIANCE-2 | `/p2/authz/audits` | Nhật ký phân quyền | MANAGER | Bản dựng tĩnh | 0 |
Đặc tả từng màn hình: [SRD-COMPLIANCE](SRD-COMPLIANCE.md).

## 6. Truy vết

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-COMPLIANCE-001 | Phân loại rủi ro AI-use | Đã có | UC-COMPLIANCE-01 | `/p2/compliance` | 5 |
| FR-COMPLIANCE-002 | Suy ra kiểm soát theo mức rủi ro | Đã có | UC-COMPLIANCE-01 | `/p2/compliance` | 5 |
| FR-COMPLIANCE-003 | Sổ đăng ký AI-use của tenant | Đã có | UC-COMPLIANCE-02 | `/p2/compliance` | 4 |
| FR-COMPLIANCE-004 | Tra phân loại mới nhất của workflow | Đã có | UC-COMPLIANCE-02 | `/p2/compliance` | 4 |
| FR-COMPLIANCE-005 | Chặn workflow bị cấm | Đã có | UC-COMPLIANCE-03 | `/p2/compliance` | 3 |
| FR-COMPLIANCE-006 | Cổng giám sát của con người | Đã có | UC-COMPLIANCE-04 | `/p2/approvals` | 6 |
| FR-COMPLIANCE-007 | Dừng run dưới giám sát con người | Một phần | UC-COMPLIANCE-04 | `/p2/approvals` | 6 |
| FR-COMPLIANCE-008 | Disclosure cho nội dung do AI tạo | Đã có | UC-COMPLIANCE-05 | — | 3 |
| FR-COMPLIANCE-009 | Chatbot tự nhận là AI | Đã có | UC-COMPLIANCE-05 | — | 3 |
| FR-COMPLIANCE-010 | Soạn model card | Một phần | **chưa có use case** | — | — |
| FR-COMPLIANCE-011 | Đánh giá độ đầy đủ model card | Đã có | **chưa có use case** | — | — |
| FR-COMPLIANCE-012 | Tra cứu model card | Một phần | **chưa có use case** | — | — |
| FR-COMPLIANCE-013 | Ghi nhận sự cố AI | Một phần | UC-COMPLIANCE-06 | — | 5 |
| FR-COMPLIANCE-014 | Theo dõi vòng đời sự cố | Một phần | UC-COMPLIANCE-06 | — | 5 |
| FR-COMPLIANCE-015 | Tổng hợp giám sát sau triển khai | Một phần | UC-COMPLIANCE-06 | — | 5 |
| FR-COMPLIANCE-016 | Kiểm tra thiên lệch dữ liệu | Đã có | **chưa có use case** | — | — |
| FR-COMPLIANCE-017 | Nhật ký lời gọi AI | Đã có | UC-COMPLIANCE-05 | — | 3 |
| FR-COMPLIANCE-018 | Nhật ký lời gọi AI bất biến | Đã có | UC-COMPLIANCE-05 | — | 3 |
| FR-COMPLIANCE-019 | Tra cứu và xuất nhật ký lời gọi AI | Một phần | **chưa có use case** | — | — |
| FR-COMPLIANCE-020 | Nhật ký truy cập chéo tenant | Một phần | **chưa có use case** | — | — |
| FR-COMPLIANCE-021 | Nhật ký sự kiện phân quyền | Chưa có | **chưa có use case** | — | — |
| FR-COMPLIANCE-022 | Mã hoá trường theo khoá tenant | Đã có | UC-COMPLIANCE-07 | — | 5 |
| FR-COMPLIANCE-023 | Xoay khoá mã hoá trường | Một phần | UC-COMPLIANCE-07 | — | 5 |
| FR-COMPLIANCE-024 | Mã hoá lại sau khi xoay khoá | Một phần | UC-COMPLIANCE-07 | — | 5 |
