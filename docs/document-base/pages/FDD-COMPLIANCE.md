---
code: FDD-COMPLIANCE
title: "Thiết kế chức năng: Tuân thủ và kiểm toán"
doc_type: fdd
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/fdd.md + docs/source/data/modules/COMPLIANCE.json
hash: sha256:f48c2860014a4586e7eb90e0ae94ed33539c5a7bf03169c2d3778ba590f051c6
---

# Thiết kế chức năng: Tuân thủ và kiểm toán

| Mục | Nội dung |
|---|---|
| Phân hệ | Tuân thủ và kiểm toán (COMPLIANCE) · Compliance and Audit |
| Tài liệu liên quan | [BRD](BRD.md) · [PRINCIPLES](PRINCIPLES.md) · [PRD-COMPLIANCE](PRD-COMPLIANCE.md) · [SRD-COMPLIANCE](SRD-COMPLIANCE.md) · [ENT-COMPLIANCE](ENT-COMPLIANCE.md) · [API-COMPLIANCE](API-COMPLIANCE.md) · [TC-COMPLIANCE](TC-COMPLIANCE.md) |

## 1. Mục đích và phạm vi

Phân hệ thực thi các kiểm soát theo EU AI Act (phân loại rủi ro AI-use, giám sát của con người, công bố nội dung do AI tạo, model card, sổ sự cố, kiểm tra thiên lệch dữ liệu) và giữ các nhật ký kiểm toán: lời gọi AI, truy cập chéo tenant, khoá mã hoá trường theo tenant.

Doanh nghiệp dùng AI để ra quyết định cần chứng minh được với khách hàng, kiểm toán và cơ quan quản lý rằng AI được dùng đúng mức rủi ro, có con người giám sát và mọi lời gọi đều để lại dấu vết. Phân hệ biến các nghĩa vụ đó thành quy tắc mà hệ thống tự thực thi (chặn, tạm dừng chờ duyệt, gắn nhãn AI) thay vì chỉ là tài liệu. Kaori chọn hướng 'trust-first, conformity-ready' theo ADR-0041: làm ngay các kiểm soát có giá trị kỹ thuật, để sẵn điểm nâng cấp lên tuân thủ đầy đủ khi bán vào EU. Nhật ký bất biến và mã hoá theo tenant là nền để các phân hệ khác được tin cậy.

**Trong phạm vi**

- Phân loại rủi ro AI-use / workflow theo 4 mức (prohibited, high, limited, minimal) và sổ đăng ký AI-use của tenant (K-22)
- Tự suy ra danh sách kiểm soát bắt buộc theo mức rủi ro
- Chặn workflow bị phân loại prohibited khi cập nhật và khi chạy
- Cổng giám sát của con người trước bước có tác động của workflow rủi ro cao; dừng run có bù trừ saga (K-23)
- Gắn disclosure 'do AI tạo' vào mọi kết quả sinh ở llm-gateway; chatbot tự nhận là AI (K-24)
- Model card Annex IV-lite theo model + version và đánh giá độ đầy đủ (K-25)
- Sổ sự cố AI và tổng hợp giám sát sau triển khai (K-26)
- Kiểm tra thiên lệch đại diện trên cột nhạy cảm ở cổng chất lượng Stage 4 (Art 10)
- Nhật ký lời gọi AI bất biến (ai_decision_audit)
- Nhật ký truy cập chéo tenant (cross_tenant_attempts)
- Khoá mã hoá trường theo tenant: mã hoá AES-256-GCM, xoay khoá, mã hoá lại, lịch sử phiên bản khoá

**Ngoài phạm vi**

- Đánh giá hợp quy đầy đủ, CE marking, đại diện uỷ quyền tại EU, tài liệu kỹ thuật Annex IV đầy đủ — chưa làm vì chưa bán vào EU (ADR-0041)
- Nghĩa vụ GPAI (Art 53-55) của nhà cung cấp mô hình — thuộc bên cung cấp mô hình, Kaori chỉ theo dõi
- Tự động ghi sự cố từ run lỗi hoặc quyết định độ tin cậy thấp — bản hiện tại chỉ ghi tay qua API
- Màn hình cho sổ sự cố, model card, nhật ký lời gọi AI, nhật ký chéo tenant, khoá mã hoá — chưa có giao diện
- Nhật ký sự kiện phân quyền RBAC/ABAC (/p2/authz/audits) — màn hình mẫu, endpoint chưa tồn tại
- Nhật ký quyết định nghiệp vụ decision_audit_log và màn hình tra cứu — thuộc phân hệ DECISION
- Hộp thư duyệt và chuỗi phê duyệt — thuộc phân hệ workflow; phân hệ này chỉ tạo yêu cầu duyệt loại eu_ai_act_oversight
- MFA và khoá chính TOTP — thuộc phân hệ xác thực
## 2. Quy trình nghiệp vụ

| # | Tác nhân | Bước | Tham chiếu |
|---|---|---|---|
| 1 | Người dùng | Khai báo một AI-use hoặc workflow và chọn mức rủi ro theo EU AI Act | `/p2/compliance` |
| 2 | Hệ thống | Suy ra các kiểm soát bắt buộc theo mức rủi ro, lưu vào sổ đăng ký và ghi audit | UC-COMPLIANCE-01 |
| 3 | Hệ thống | Nếu mức là prohibited: đặt trạng thái blocked và từ chối cập nhật, chạy workflow đó | UC-COMPLIANCE-03 |
| 4 | Hệ thống | Nếu mức là high: khi run tới bước write_non_idempotent hoặc external, tạm dừng và tạo yêu cầu duyệt eu_ai_act_oversight | UC-COMPLIANCE-04 |
| 5 | Người dùng | Phê duyệt để run chạy tiếp, hoặc dừng run | `/p2/approvals` |
| 6 | AI | Mỗi kết quả sinh qua llm-gateway mang kèm disclosure (model, cách gọi, thông báo do AI tạo) | UC-COMPLIANCE-05 |
| 7 | Hệ thống | Ghi một dòng ai_decision_audit cho mỗi lời gọi AI và mỗi sự kiện tuân thủ | UC-COMPLIANCE-05 |
| 8 | Người dùng | Quản trị viên ghi nhận sự cố AI và theo dõi tới khi resolved | UC-COMPLIANCE-06 |

```mermaid
flowchart TB
    s1["1. Người dùng: Khai báo một AI-use hoặc workflow và chọn mức rủi ro theo "]
    s2["2. Hệ thống: Suy ra các kiểm soát bắt buộc theo mức rủi ro, lưu vào sổ đă"]
    s3["3. Hệ thống: Nếu mức là prohibited: đặt trạng thái blocked và từ chối cập"]
    s4["4. Hệ thống: Nếu mức là high: khi run tới bước write_non_idempotent hoặc "]
    s5["5. Người dùng: Phê duyệt để run chạy tiếp, hoặc dừng run"]
    s6["6. AI: Mỗi kết quả sinh qua llm-gateway mang kèm disclosure  model, cách "]
    s7["7. Hệ thống: Ghi một dòng ai_decision_audit cho mỗi lời gọi AI và mỗi sự "]
    s8["8. Người dùng: Quản trị viên ghi nhận sự cố AI và theo dõi tới khi resolv"]
    s1 --> s2
    s2 --> s3
    s3 --> s4
    s4 --> s5
    s5 --> s6
    s6 --> s7
    s7 --> s8
```
## 3. Vai trò và quyền

| Vai trò | Làm được gì trong phân hệ |
|---|---|
| `MANAGER` | Phân loại rủi ro cho AI-use / workflow, xem sổ đăng ký AI-use; phê duyệt hoặc dừng bước có tác động của workflow rủi ro cao |
| `OPERATOR` | Xem sổ đăng ký AI-use và mức rủi ro của workflow mình vận hành |
| `ANALYST` | Xem sổ đăng ký AI-use; xem báo cáo thiên lệch dữ liệu trong scorecard chất lượng |
| `VIEWER` | Xem sổ đăng ký AI-use |
| `ADMIN` | Ghi nhận sự cố AI, cập nhật trạng thái sự cố, xem tổng hợp giám sát sau triển khai (API /admin/incidents yêu cầu SUPER_ADMIN hoặc ADMIN) |
| `SUPER_ADMIN` | Như ADMIN đối với sổ sự cố AI |
## 4. Phân rã chức năng

Cột "Hiện trạng" phản ánh mã nguồn của hệ thống hiện tại, là điểm xuất phát của bản xây lại ([REBUILD-RUST](REBUILD-RUST.md)).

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
## 5. Quy tắc nghiệp vụ

| Mã | Quy tắc | Nguồn |
|---|---|---|
| RULE-COMPLIANCE-01 | risk_tier chỉ nhận một trong bốn giá trị: prohibited, high, limited, minimal. Phân loại mới nhất theo classified_at là phân loại có hiệu lực của workflow. | `infrastructure/postgres/migrations/134_ai_use_risk_register.sql` |
| RULE-COMPLIANCE-02 | Kiểm soát theo mức: high → K-23 giám sát con người, K-25 model card, K-26 giám sát sau triển khai, K-6 audit log; limited → K-24 minh bạch, K-6 audit log; minimal và prohibited → không có kiểm soát runtime. | `services/ai-orchestrator/reasoning/compliance_controls.py` |
| RULE-COMPLIANCE-03 | AI-use mức prohibited được lưu với status = blocked; workflow gắn với nó không được cập nhật hay chạy (403 COMPLIANCE.PROHIBITED_USE). | `services/ai-orchestrator/routers/workflow_builder.py` |
| RULE-COMPLIANCE-04 | Cổng giám sát chỉ kích hoạt khi đủ ba điều kiện: workflow mức high, node có side_effect_class là write_non_idempotent hoặc external, và node đó chưa được duyệt trong run này. Lỗi khi kiểm tra thì cho chạy tiếp (fail-open). | `services/ai-orchestrator/workflow_runtime/oversight.py` |
| RULE-COMPLIANCE-05 | Yêu cầu duyệt eu_ai_act_oversight mặc định giao cho vai trò MANAGER với SLA 240 phút. | `services/ai-orchestrator/workflow_runtime/runner.py` |
| RULE-COMPLIANCE-06 | Model card có sáu mục bắt buộc (intended_purpose, capabilities, limitations, training_data_summary, evaluation_summary, risk_mitigations). Card thiếu mục vẫn được lưu và gắn cờ, không bị chặn. Ghi lại là thêm dòng mới; bản mới nhất có hiệu lực. | `services/ai-orchestrator/routers/compliance_model_card.py` |
| RULE-COMPLIANCE-07 | Sự cố AI: severity thuộc low / medium / high / serious, trong đó serious là mức phải báo cáo theo Art 73; status thuộc open / investigating / resolved. Chỉ SUPER_ADMIN và ADMIN được ghi, xem, cập nhật. | `services/ai-orchestrator/reasoning/incident_rules.py` |
| RULE-COMPLIANCE-08 | Thiên lệch dữ liệu: cột nhạy cảm nhận diện theo tên (giới tính, tuổi, vùng, dân tộc, tôn giáo…); gắn cờ khi một giá trị chiếm quá 0,8 số dòng (mức high khi quá 0,95); bỏ qua cột có dưới 30 dòng; ngưỡng chỉnh qua KAORI_BIAS_*. Báo cáo bias không tính vào điểm chất lượng 7 chiều. | `services/data-pipeline/data_plane/silver/bias.py` |
| RULE-COMPLIANCE-09 | Ghi audit không được làm hỏng nghiệp vụ chính: lỗi khi ghi ai_decision_audit cho phân loại, model card, sự cố hay dừng run chỉ được log. | `services/ai-orchestrator/routers/compliance_risk.py` |
| RULE-COMPLIANCE-10 | Ở profile production, khoá mã hoá trường phải nằm trong Vault (key_ref dạng vault:<path>); khoá inline và biến môi trường bị từ chối, xoay khoá thất bại nếu không ghi được Vault. | `services/ai-orchestrator/shared/crypto.py` |
## 6. Dữ liệu

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `ai_use_risk_register` | 13 | Có | ai_use_id | `workflows` |
| `ai_incident` | 15 | Có | incident_id | — |
| `ai_model_card` | 19 | Có | model_card_id | — |
| `ai_decision_audit` | 26 | Có | audit_id | `enterprises` |
| `cross_tenant_attempts` | 10 | Không | id | — |
| `tenant_field_keys` | 10 | Không | key_id | `enterprises` |
| `tenant_field_key_versions` | 6 | Không | enterprise_id, version | `enterprises` |
```mermaid
erDiagram
    enterprises ||--o{ ai_decision_audit : ""
    workflows ||--o{ ai_use_risk_register : ""
    enterprises ||--o{ tenant_field_key_versions : ""
    enterprises ||--o{ tenant_field_keys : ""
```
Chi tiết từng cột: [ENT-COMPLIANCE](ENT-COMPLIANCE.md).

## 7. Use case

| Mã | Use case | Tác nhân | Mục tiêu | Yêu cầu |
|---|---|---|---|---|
| UC-COMPLIANCE-01 | Phân loại rủi ro một AI-use | MANAGER | Ghi nhận mức rủi ro theo EU AI Act của một ứng dụng AI hoặc workflow để hệ thống áp đúng kiểm soát. | FR-COMPLIANCE-001, FR-COMPLIANCE-002 |
| UC-COMPLIANCE-02 | Rà soát sổ đăng ký AI-use | ANALYST | Xem doanh nghiệp đang có những AI-use nào, mức rủi ro và kiểm soát bắt buộc của từng cái. | FR-COMPLIANCE-003, FR-COMPLIANCE-004 |
| UC-COMPLIANCE-03 | Chặn workflow bị phân loại cấm | Hệ thống | Không để một AI-use bị cấm theo Art 5 được đưa vào vận hành. | FR-COMPLIANCE-005 |
| UC-COMPLIANCE-04 | Phê duyệt bước có tác động của workflow rủi ro cao | MANAGER | Bảo đảm có người chịu trách nhiệm xem xét trước khi AI thực hiện hành động khó đảo ngược. | FR-COMPLIANCE-006, FR-COMPLIANCE-007 |
| UC-COMPLIANCE-05 | Gắn nhãn và ghi vết nội dung do AI tạo | Hệ thống | Người nhận luôn biết nội dung do AI tạo và mọi lời gọi AI đều truy vết được. | FR-COMPLIANCE-008, FR-COMPLIANCE-009, FR-COMPLIANCE-017, FR-COMPLIANCE-018 |
| UC-COMPLIANCE-06 | Ghi nhận và theo dõi sự cố AI | ADMIN | Có sổ sự cố để giám sát sau triển khai và nhận ra sự cố phải báo cáo. | FR-COMPLIANCE-013, FR-COMPLIANCE-014, FR-COMPLIANCE-015 |
| UC-COMPLIANCE-07 | Xoay khoá mã hoá trường của tenant | ADMIN | Thay khoá mã hoá định kỳ hoặc sau sự cố mà không mất khả năng đọc dữ liệu cũ. | FR-COMPLIANCE-022, FR-COMPLIANCE-023, FR-COMPLIANCE-024 |
Luồng chi tiết của từng use case: [PRD-COMPLIANCE](PRD-COMPLIANCE.md).

## 8. Bản đồ màn hình

```mermaid
flowchart LR
    n0["Nhật ký phân quyền"]
    n1["Tuân thủ EU AI Act"]
```
| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-COMPLIANCE-1 | `/p2/compliance` | Tuân thủ EU AI Act | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 2 |
| SRD-COMPLIANCE-2 | `/p2/authz/audits` | Nhật ký phân quyền | MANAGER | Bản dựng tĩnh | 0 |
## 9. Khoảng trống và giải pháp

Những chỗ phân hệ còn thiếu so với yêu cầu, mỗi chỗ kèm giải pháp đề xuất và lát cắt sẽ làm. Sổ đầy đủ: [GAPS](GAPS.md).

_Chưa ghi nhận khoảng trống nào cho phạm vi này._
## 10. Câu hỏi mở

- Endpoint phân loại rủi ro và soạn model card không kiểm tra vai trò. Vai trò nào được phân loại AI-use, và có cần người thứ hai duyệt khi hạ mức rủi ro của một workflow không?
- Cổng giám sát fail-open khi lỗi kiểm tra, và một workflow chưa phân loại thì không bị cổng nào chặn. Có bắt buộc phân loại trước khi publish workflow, và có chấp nhận fail-open với workflow mức high không?
- docs/K_RULES_INDEX.md ghi K-25 là 'planned — not yet enforced' trong khi mã nguồn đã có model card (mig 137, /compliance/model-cards). Model card thiếu mục hiện chỉ bị gắn cờ: có cần chặn chạy workflow mức high khi model card chưa đầy đủ?
- Sổ sự cố, model card, nhật ký lời gọi AI và khoá mã hoá chỉ có API, chưa có màn hình. Đặt các màn hình này ở cổng doanh nghiệp (/p2) hay cổng quản trị (/platform), và ai là người dùng chính?
- API sổ sự cố yêu cầu SUPER_ADMIN/ADMIN (vai trò nền tảng) nhưng dữ liệu theo tenant. MANAGER của doanh nghiệp có được tự ghi và xem sự cố của mình không?
- Hàm ghi cross_tenant_attempts chưa được gọi ở đâu trong mã nghiệp vụ. Có nối vào acquire_for_tenant để tự ghi mọi lần RLS từ chối không, và ai rà soát nhật ký này?
- Endpoint xoay khoá và mã hoá lại không kiểm tra vai trò. Chỉ SUPER_ADMIN hay cả MANAGER của tenant được xoay khoá?
- Sự cố mức serious phải báo cáo theo Art 73 trong thời hạn luật định. Quy trình báo cáo ra bên ngoài và người chịu trách nhiệm là ai khi Kaori bán vào EU?
