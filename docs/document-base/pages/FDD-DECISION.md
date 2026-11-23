---
code: FDD-DECISION
title: "Thiết kế chức năng: Quyết định, rủi ro, chiến lược và báo cáo"
doc_type: fdd
version: 0.3.0
status: in_review
updated: 2026-11-23
source: docs/source/templates/fdd.md + docs/source/data/modules/DECISION.json
hash: sha256:9ad40bfe6a479858e6e0c7f461ff8222731b99088978fb705a49f2c3d618db8e
---

# Thiết kế chức năng: Quyết định, rủi ro, chiến lược và báo cáo

| Mục | Nội dung |
|---|---|
| Phân hệ | Quyết định, rủi ro, chiến lược và báo cáo (DECISION) · Decisions, Risks, Strategy and Reports |
| Tài liệu liên quan | [BRD](BRD.md) · [PRINCIPLES](PRINCIPLES.md) · [PRD-DECISION](PRD-DECISION.md) · [SRD-DECISION](SRD-DECISION.md) · [ENT-DECISION](ENT-DECISION.md) · [API-DECISION](API-DECISION.md) · [TC-DECISION](TC-DECISION.md) |

## 1. Mục đích và phạm vi

Phân hệ ghi lại và cho tra cứu mọi quyết định tự động của hệ thống, cho phép con người ghi đè và đánh dấu đã hành động. Kèm theo là sổ đăng ký rủi ro, quy tắc cảnh báo, OKR theo quý và báo cáo do AI sinh.

Doanh nghiệp chỉ tin một hệ thống ra quyết định tự động khi truy được vì sao nó quyết định như vậy và sửa được khi nó sai. Phân hệ lưu mỗi quyết định kèm độ tin cậy, phương án thay thế và lập luận trong một nhật ký bất biến, rồi đưa phản hồi của con người (ghi đè, đã hành động) trở lại hệ thống qua event. Sổ rủi ro, cảnh báo và OKR giúp lãnh đạo theo dõi việc cần làm sau khi có insight. Báo cáo tự động đóng gói kết quả phân tích thành tài liệu gửi được cho người không dùng hệ thống.

**Trong phạm vi**

- Nhật ký quyết định tự động (decision_audit_log): danh sách phân trang cursor, lọc, tìm kiếm, xuất CSV
- Chi tiết quyết định: độ tin cậy, phương án thay thế, lập luận, lịch sử ghi đè
- Ghi đè quyết định của AI và thu hồi ghi đè; phát event kaori.feedback.actions
- Đánh dấu quyết định đã hành động (decision_actions)
- Giải thích quyết định bằng LLM (top factors + narrative)
- Sổ đăng ký rủi ro: CRUD thủ công, ma trận 5×5 likelihood × impact, tổng hợp theo mức độ, xuất CSV phía client
- Quy tắc cảnh báo theo tenant và lịch sử cảnh báo đã bắn; cảnh báo mặc định 80%/95% quota billing
- OKR theo quý: objective, key result, cập nhật tiến độ, tự tính trạng thái, tổng quan theo quý
- Báo cáo: sinh tự động bằng AI từ mẫu, danh sách, chi tiết, xuất PDF, phân phối thủ công qua email

**Ngoài phạm vi**

- Tự phát hiện rủi ro từ dữ liệu (v0 chỉ nhập tay; cột source='auto' để dành cho bản sau)
- Hộp thư cảnh báo có ack / resolve / snooze / bình luận (F-058 — chưa có backend)
- Metric cảnh báo ngoài billing_quota_pct và kênh ngoài email (v0 chỉ hỗ trợ một metric, một kênh)
- Đánh giá quy tắc cảnh báo tự đặt — CRUD đã có nhưng dispatcher chỉ bắn hai cảnh báo mặc định 80%/95% quota billing
- Lộ trình chiến lược (timeline) và họp đánh giá (review meeting) — backend chưa có thực thể tương ứng
- Trình dựng báo cáo kéo-thả và thư viện mẫu báo cáo theo workspace — giao diện mẫu, chưa có endpoint
- Lập lịch báo cáo định kỳ — chưa có scheduler, 'Lưu' chạy giống 'Chạy ngay'
- Xuất sổ rủi ro dạng PDF / gửi email — hoãn, backend không có endpoint export
- Nhật ký lời gọi AI (ai_decision_audit) và các kiểm soát EU AI Act — thuộc phân hệ COMPLIANCE
- Danh sách khách hàng có rủi ro và chỉ số North Star — thuộc phân hệ CUSTOMER
## 2. Quy trình nghiệp vụ

| # | Tác nhân | Bước | Tham chiếu |
|---|---|---|---|
| 1 | Hệ thống | Mỗi khi pipeline hoặc AI ra một quyết định tự động, ghi một dòng vào decision_audit_log kèm confidence, method, alternatives và reasoning | UC-DECISION-01 |
| 2 | Người dùng | Mở nhật ký quyết định, lọc theo loại / thời gian / từ khoá để tìm quyết định cần xem | `/p2/decisions` |
| 3 | Người dùng | Mở chi tiết một quyết định, xem độ tin cậy, phương án thay thế và yêu cầu AI giải thích | `/p2/decisions/[id]` |
| 4 | Người dùng | Nếu không đồng ý, ghi đè bằng giá trị đúng kèm lý do; nếu đã xử lý, đánh dấu đã hành động | UC-DECISION-02 |
| 5 | Hệ thống | Lưu ghi đè vào decision_overrides (chỉ thêm) và phát event kaori.feedback.actions | UC-DECISION-02 |
| 6 | Người dùng | Ghi nhận rủi ro phát sinh vào sổ rủi ro với likelihood, impact, người phụ trách và kế hoạch giảm thiểu | `/p2/risks` |
| 7 | Hệ thống | Tính điểm và mức độ rủi ro, hiển thị trên ma trận 5×5 | UC-DECISION-04 |
| 8 | Người dùng | Đặt mục tiêu OKR theo quý và cập nhật tiến độ key result | `/p2/strategy/okr` |
| 9 | AI | Sinh báo cáo từ mẫu và các lần phân tích gần nhất qua llm-gateway | UC-DECISION-08 |
| 10 | Người dùng | Gửi báo cáo đã hoàn tất cho người nhận qua email | `/p2/reports/distribution` |

```mermaid
flowchart TB
    s1["1. Hệ thống: Mỗi khi pipeline hoặc AI ra một quyết định tự động, ghi một "]
    s2["2. Người dùng: Mở nhật ký quyết định, lọc theo loại / thời gian / từ khoá"]
    s3["3. Người dùng: Mở chi tiết một quyết định, xem độ tin cậy, phương án thay"]
    s4["4. Người dùng: Nếu không đồng ý, ghi đè bằng giá trị đúng kèm lý do  nếu "]
    s5["5. Hệ thống: Lưu ghi đè vào decision_overrides  chỉ thêm  và phát event k"]
    s6["6. Người dùng: Ghi nhận rủi ro phát sinh vào sổ rủi ro với likelihood, im"]
    s7["7. Hệ thống: Tính điểm và mức độ rủi ro, hiển thị trên ma trận 5×5"]
    s8["8. Người dùng: Đặt mục tiêu OKR theo quý và cập nhật tiến độ key result"]
    s9["9. AI: Sinh báo cáo từ mẫu và các lần phân tích gần nhất qua llm-gateway"]
    s10["10. Người dùng: Gửi báo cáo đã hoàn tất cho người nhận qua email"]
    s1 --> s2
    s2 --> s3
    s3 --> s4
    s4 --> s5
    s5 --> s6
    s6 --> s7
    s7 --> s8
    s8 --> s9
    s9 --> s10
```
## 3. Vai trò và quyền

| Vai trò | Làm được gì trong phân hệ |
|---|---|
| `MANAGER` | Xem nhật ký quyết định, ghi đè và thu hồi ghi đè; tạo/sửa/xoá rủi ro, quy tắc cảnh báo và OKR; sinh và phân phối báo cáo |
| `OPERATOR` | Xem nhật ký quyết định, đánh dấu đã hành động; xem rủi ro, cảnh báo, OKR (chỉ đọc); sinh và xem báo cáo |
| `ANALYST` | Tra cứu và xuất nhật ký quyết định ra CSV, yêu cầu AI giải thích quyết định; xuất sổ rủi ro ra CSV; xem OKR và báo cáo |
| `VIEWER` | Xem nhật ký quyết định, sổ rủi ro, lịch sử cảnh báo, OKR và báo cáo (chỉ đọc đối với rủi ro, cảnh báo, OKR) |
## 4. Phân rã chức năng

Cột "Hiện trạng" phản ánh mã nguồn của hệ thống hiện tại, là điểm xuất phát của bản xây lại ([REBUILD-RUST](REBUILD-RUST.md)).

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-DECISION-001 | **Ghi nhật ký mọi quyết định tự động** | Hệ thống phải ghi một dòng vào decision_audit_log cho mỗi quyết định tự động, gồm decision_type, subject, chosen_value, confidence, method, alternatives và reasoning. | Must | Đã có | `services/ai-orchestrator/shared/audit.py` |
| FR-DECISION-002 | **Nhật ký quyết định bất biến** | Hệ thống phải chặn mọi lệnh UPDATE và DELETE trên decision_audit_log ở tầng cơ sở dữ liệu. | Must | Đã có | `infrastructure/postgres/migrations/001_init.sql` |
| FR-DECISION-003 | **Liệt kê quyết định phân trang cursor** | Hệ thống phải trả danh sách quyết định của tenant theo cursor (mặc định 50, tối đa 500 dòng mỗi trang), lọc được theo type, from, to và từ khoá q. | Must | Đã có | `GET /decisions` |
| FR-DECISION-004 | **Xuất nhật ký quyết định ra CSV** | Hệ thống phải xuất nhật ký quyết định theo bộ lọc hiện tại ra CSV UTF-8 có BOM, tối đa 10.000 dòng, và gắn header X-Export-Truncated khi bị cắt. | Should | Đã có | `GET /decisions/export.csv` |
| FR-DECISION-005 | **Xem chi tiết quyết định** | Hệ thống phải trả chi tiết một quyết định kèm toàn bộ lịch sử ghi đè, và trả 404 khi quyết định không thuộc tenant. | Must | Đã có | `GET /decisions/{decision_id}` |
| FR-DECISION-006 | **Đánh dấu quyết định đã hành động** | Hệ thống phải cho bật/tắt cờ is_actioned của một quyết định kèm ghi chú tối đa 2.000 ký tự, lưu theo kiểu UPSERT vào decision_actions. | Should | Đã có | `POST /decisions/{decision_id}/action` |
| FR-DECISION-007 | **Ghi đè quyết định của AI** | Hệ thống phải cho người dùng ghi đè một quyết định bằng giá trị đúng (tối đa 500 ký tự) và lý do bắt buộc (tối đa 2.000 ký tự), lưu thành dòng mới và phát event kaori.feedback.actions. | Must | Đã có | `POST /decisions/{decision_id}/override` |
| FR-DECISION-008 | **Thu hồi ghi đè** | Hệ thống phải cho thu hồi một ghi đè còn hiệu lực và trả 409 nếu ghi đè đó đã bị thu hồi trước đó. | Should | Đã có | `POST /decisions/{decision_id}/override/{override_id}/revoke` |
| FR-DECISION-009 | **Giải thích quyết định bằng AI** | Hệ thống phải sinh danh sách top factors, narrative và giải thích độ tin cậy cho một quyết định qua llm-gateway; kết quả không được lưu lại. | Should | Đã có | `POST /explainability/explain` |
| FR-DECISION-010 | **Quản lý sổ đăng ký rủi ro** | Hệ thống phải cho liệt kê, xem, tạo, sửa, xoá mềm rủi ro theo tenant, lọc theo status, severity, category, và trả số rủi ro theo từng mức độ. | Must | Chưa có | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/EnterpriseRiskController.java` (đã gỡ, xem commit `20003d49d6e3`) |
| FR-DECISION-011 | **Tự tính điểm và mức rủi ro** | Hệ thống phải tự tính score = likelihood × impact và suy ra severity bằng trigger cơ sở dữ liệu trên mỗi lần thêm hoặc sửa rủi ro. | Must | Đã có | `infrastructure/postgres/migrations/033_risk_items.sql` |
| FR-DECISION-012 | **Xuất sổ rủi ro ra tệp** | Hệ thống phải cho xuất sổ rủi ro theo bộ lọc và cột đã chọn; hiện chỉ có CSV sinh phía trình duyệt, chưa có endpoint export, PDF và gửi email. | Should | Một phần | `frontend/components/p2/templates/f039-risks-export.tsx` |
| FR-DECISION-013 | **Quản lý quy tắc cảnh báo** | Hệ thống phải cho liệt kê, tạo, sửa, xoá mềm quy tắc cảnh báo theo tenant và liệt kê lịch sử cảnh báo; hiện quy tắc tự đặt chỉ được lưu, chưa có dispatcher nào đánh giá chúng để bắn cảnh báo. | Must | Chưa có | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/EnterpriseAlertController.java` (đã gỡ, xem commit `20003d49d6e3`) |
| FR-DECISION-014 | **Cảnh báo ngưỡng quota billing** | Hệ thống phải gửi email cảnh báo khi tenant lần đầu vượt 80% hoặc 95% quota trong tháng billing, tôn trọng cooldown 6 giờ và ghi alert_events cho cả lần bắn lẫn lần bị chặn. | Must | Chưa có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/BillingAlertService.java` (đã gỡ, xem commit `20003d49d6e3`) |
| FR-DECISION-015 | **Xử lý từng cảnh báo** | Hệ thống phải cho người dùng xác nhận, đóng, tạm hoãn và bình luận trên một cảnh báo đã bắn. | Could | Chưa có | `frontend/components/p2/templates/63-alert-detail.tsx` |
| FR-DECISION-016 | **Quản lý OKR theo quý** | Hệ thống phải cho tạo, sửa, xoá mềm objective cùng 1–10 key result theo quý, cập nhật current_value của từng key result và trả tổng quan số objective theo trạng thái. | Must | Chưa có | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/EnterpriseOkrController.java` (đã gỡ, xem commit `20003d49d6e3`) |
| FR-DECISION-017 | **Tự tính trạng thái OKR** | Hệ thống phải tự tính trạng thái objective (on_track, at_risk, off_track) từ độ trễ giữa phần quý đã trôi qua và tiến độ trung bình của key result mỗi lần lưu. | Should | Chưa có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/OkrService.java` (đã gỡ, xem commit `20003d49d6e3`) |
| FR-DECISION-018 | **Liên kết OKR với workflow** | Hệ thống phải cho gắn một workflow vào một OKR kèm trọng số đóng góp; backend đã có nhưng màn hình OKR chưa gọi. | Could | Một phần | `POST /p2/strategy/okr/{okr_id}/link-workflow` |
| FR-DECISION-019 | **Lộ trình chiến lược và họp đánh giá** | Hệ thống phải hiển thị milestone của các initiative theo thời gian và lịch họp đánh giá kèm gói insight do AI chuẩn bị. | Could | Chưa có | `frontend/components/p2/templates/54-strategy-timeline.tsx` |
| FR-DECISION-020 | **Sinh báo cáo tự động bằng AI** | Hệ thống phải nhận yêu cầu sinh báo cáo từ một mẫu, trả 202 kèm report_id ngay, chạy nền qua llm-gateway và chuyển trạng thái sang ready hoặc failed. | Must | Đã có | `POST /reports/generate` |
| FR-DECISION-021 | **Danh sách và chi tiết báo cáo** | Hệ thống phải trả danh sách báo cáo của tenant theo cursor và chi tiết từng báo cáo kèm trạng thái. | Must | Đã có | `GET /reports` |
| FR-DECISION-022 | **Xuất báo cáo PDF** | Hệ thống phải xuất báo cáo ở trạng thái ready ra PDF và trả 409 với báo cáo chưa hoàn tất; backend đã có nhưng chưa màn hình nào gọi. | Should | Một phần | `GET /reports/{report_id}/export.pdf` |
| FR-DECISION-023 | **Phân phối báo cáo qua email** | Hệ thống phải gửi một báo cáo đã ready tới tối đa 50 địa chỉ email mỗi lần, ghi một dòng report_distributions cho mỗi người nhận và trả lịch sử gửi kèm trạng thái outbox. | Should | Đã có | `POST /reports/{report_id}/distribute` |
| FR-DECISION-024 | **Trình dựng báo cáo và thư viện mẫu** | Hệ thống phải cho người dùng dựng báo cáo từ các khối, lưu thành mẫu của workspace và nhân bản mẫu có sẵn. | Could | Chưa có | `frontend/components/p2/templates/49-report-builder.tsx` |
| FR-DECISION-025 | **Lập lịch báo cáo định kỳ** | Hệ thống phải tự chạy lại báo cáo theo chu kỳ người dùng chọn; hiện tham số cadence chỉ được chuyển vào prompt, chưa có scheduler. | Could | Chưa có | `frontend/components/p2/templates/48-report-auto.tsx` |
## 5. Quy tắc nghiệp vụ

| Mã | Quy tắc | Nguồn |
|---|---|---|
| RULE-DECISION-01 | decision_audit_log chỉ được thêm, không được sửa hay xoá; RULE của Postgres biến UPDATE/DELETE thành không làm gì. | `infrastructure/postgres/migrations/001_init.sql` |
| RULE-DECISION-02 | Ghi audit là best-effort: lỗi khi ghi chỉ được log, không làm hỏng luồng nghiệp vụ chính; lời gọi không có enterprise_id thì bỏ qua không ghi; văn bản dài bị cắt còn 4.000 ký tự. | `services/ai-orchestrator/shared/audit.py` |
| RULE-DECISION-03 | Ghi đè là chỉ-thêm: một quyết định có thể có nhiều ghi đè, bản mới nhất chưa bị thu hồi là bản có hiệu lực; mỗi ghi đè chỉ thu hồi được một lần (lần sau trả 409). | `services/ai-orchestrator/routers/decisions.py` |
| RULE-DECISION-04 | Lỗi phát event Kafka không làm huỷ dòng ghi đè hay dòng đã-hành-động đã lưu. | `services/ai-orchestrator/routers/decisions.py` |
| RULE-DECISION-05 | Một lần xuất CSV nhật ký quyết định tối đa 10.000 dòng; vượt ngưỡng thì cắt và báo qua header X-Export-Truncated. | `services/ai-orchestrator/routers/decisions.py` |
| RULE-DECISION-06 | Rủi ro: likelihood và impact là số nguyên 1–5; score = likelihood × impact; severity = critical khi score ≥ 15, high khi ≥ 9, medium khi ≥ 5, còn lại low. Ứng dụng không tự đặt score/severity. | `infrastructure/postgres/migrations/033_risk_items.sql` |
| RULE-DECISION-07 | Chỉ vai trò MANAGER được tạo, sửa, xoá rủi ro, quy tắc cảnh báo và OKR; các vai trò khác chỉ đọc. Xoá là xoá mềm. | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/EnterpriseRiskController.java` (đã gỡ, xem commit `20003d49d6e3`) |
| RULE-DECISION-08 | Quy tắc cảnh báo v0 chỉ nhận metric billing_quota_pct, kênh email, toán tử gt/gte/lt/lte/eq, ngưỡng ≥ 0, cooldown 0–86.400 giây, tên ≤ 120 ký tự. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/AlertRuleService.java` (đã gỡ, xem commit `20003d49d6e3`) |
| RULE-DECISION-09 | OKR: quý viết dạng 'Q[1-4] YYYY'; mỗi objective có 1–10 key result với target > 0; trạng thái theo độ trễ = phần quý đã trôi qua − tiến độ trung bình: ≤ 5% on_track, ≤ 15% at_risk, lớn hơn là off_track. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/OkrService.java` (đã gỡ, xem commit `20003d49d6e3`) |
| RULE-DECISION-10 | Chỉ báo cáo ở trạng thái ready mới được phân phối hoặc xuất PDF; mỗi lần phân phối tối đa 50 người nhận sau khi khử trùng lặp. | `services/ai-orchestrator/reports/service.py` |
## 6. Dữ liệu

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `decision_audit_log` | 14 | Có | decision_id | `enterprises`, `pipeline_runs` |
| `decision_actions` | 7 | Có | decision_id | `decision_audit_log`, `enterprise_users`, `enterprises` |
| `decision_overrides` | 11 | Có | override_id | `decision_audit_log`, `enterprises` |
| `risk_items` | 19 | Có | risk_id | `enterprise_users`, `enterprises` |
| `alert_rules` | 14 | Có | rule_id | `enterprises` |
| `alert_events` | 11 | Có | event_id | `enterprises` |
| `okr_objectives` | 10 | Có | objective_id | `enterprise_users`, `enterprises` |
| `okr_key_results` | 10 | Có | kr_id | `enterprises`, `okr_objectives` |
| `okrs` | 15 | Không | okr_id | `enterprises` |
| `key_results` | 14 | Không | kr_id | `enterprises`, `okrs` |
| `workflow_okr_links` | 7 | Không | link_id | `enterprises`, `okrs` |
| `reports` | 12 | Có | report_id | `enterprises`, `report_templates` |
| `report_templates` | 9 | Có | template_id | `enterprises` |
| `report_distributions` | 11 | Có | distribution_id | `enterprises`, `reports` |
```mermaid
erDiagram
    enterprises ||--o{ alert_events : ""
    enterprises ||--o{ alert_rules : ""
    decision_audit_log ||--o{ decision_actions : ""
    enterprise_users ||--o{ decision_actions : ""
    enterprises ||--o{ decision_actions : ""
    enterprises ||--o{ decision_audit_log : ""
    pipeline_runs ||--o{ decision_audit_log : ""
    decision_audit_log ||--o{ decision_overrides : ""
    enterprises ||--o{ decision_overrides : ""
    enterprises ||--o{ key_results : ""
    okrs ||--o{ key_results : ""
    enterprises ||--o{ okr_key_results : ""
    okr_objectives ||--o{ okr_key_results : ""
    enterprise_users ||--o{ okr_objectives : ""
    enterprises ||--o{ okr_objectives : ""
    enterprises ||--o{ okrs : ""
    enterprises ||--o{ report_distributions : ""
    reports ||--o{ report_distributions : ""
    enterprises ||--o{ report_templates : ""
    enterprises ||--o{ reports : ""
    report_templates ||--o{ reports : ""
    enterprise_users ||--o{ risk_items : ""
    enterprises ||--o{ risk_items : ""
    enterprises ||--o{ workflow_okr_links : ""
    okrs ||--o{ workflow_okr_links : ""
```
Chi tiết từng cột: [ENT-DECISION](ENT-DECISION.md).

## 7. Use case

| Mã | Use case | Tác nhân | Mục tiêu | Yêu cầu |
|---|---|---|---|---|
| UC-DECISION-01 | Tra cứu nhật ký quyết định | ANALYST | Tìm các quyết định tự động của hệ thống trong một khoảng thời gian hoặc theo từ khoá để kiểm tra. | FR-DECISION-001, FR-DECISION-003, FR-DECISION-006 |
| UC-DECISION-02 | Ghi đè quyết định của AI | MANAGER | Sửa một quyết định mà AI chọn sai và để lại lý do cho việc cải thiện về sau. | FR-DECISION-005, FR-DECISION-007, FR-DECISION-008, FR-DECISION-009 |
| UC-DECISION-03 | Xuất nhật ký quyết định ra CSV | ANALYST | Lấy nhật ký quyết định ra tệp để kiểm toán hoặc phân tích ngoài hệ thống. | FR-DECISION-004 |
| UC-DECISION-04 | Ghi nhận và theo dõi rủi ro | MANAGER | Đưa một rủi ro vào sổ, giao người phụ trách và theo dõi tiến độ giảm thiểu. | FR-DECISION-010, FR-DECISION-011 |
| UC-DECISION-05 | Xuất sổ rủi ro ra CSV | ANALYST | Có tệp sổ rủi ro để đưa vào báo cáo hoặc gửi cho bên ngoài. | FR-DECISION-012 |
| UC-DECISION-06 | Thiết lập quy tắc cảnh báo | MANAGER | Khai báo ngưỡng cảnh báo riêng của doanh nghiệp và xem các cảnh báo hệ thống đã bắn. | FR-DECISION-013, FR-DECISION-014 |
| UC-DECISION-07 | Quản lý OKR theo quý | MANAGER | Đặt mục tiêu của quý và biết mục tiêu nào đang chậm so với thời gian. | FR-DECISION-016, FR-DECISION-017 |
| UC-DECISION-08 | Sinh báo cáo tự động | MANAGER | Có một báo cáo tổng hợp do AI viết từ các kết quả phân tích gần nhất. | FR-DECISION-020, FR-DECISION-021, FR-DECISION-025 |
| UC-DECISION-09 | Gửi báo cáo cho người nhận | MANAGER | Chuyển một báo cáo đã hoàn tất tới những người cần đọc qua email. | FR-DECISION-023 |
Luồng chi tiết của từng use case: [PRD-DECISION](PRD-DECISION.md).

## 8. Bản đồ màn hình

```mermaid
flowchart LR
    n0["Cảnh báo: lịch sử và quy tắc"]
    n1["Chi tiết cảnh báo"]
    n2["Nhật ký quyết định"]
    n3["Chi tiết quyết định và ghi đè"]
    n4["Chi tiết quyết định (bản mẫu cũ)"]
    n5["Nhật ký quyết định (đường dẫn cũ)"]
    n6["Báo cáo tự động"]
    n7["Trình dựng báo cáo"]
    n8["Phân phối báo cáo"]
    n9["Trung tâm báo cáo"]
    n10["Thư viện mẫu báo cáo"]
    n11["Sổ đăng ký rủi ro"]
    n12["Chi tiết rủi ro"]
    n13["Xuất sổ rủi ro"]
    n14["Tổng quan chiến lược"]
    n15["OKR theo quý"]
    n16["Họp đánh giá chiến lược"]
    n17["Lộ trình chiến lược"]
    n0 --> n1
    n2 --> n3
    n2 --> n4
    n2 --> n5
    n11 --> n12
    n11 --> n13
    n14 --> n15
    n14 --> n16
    n14 --> n17
```
| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-DECISION-1 | `/p2/decisions` | Nhật ký quyết định | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 3 |
| SRD-DECISION-2 | `/p2/decisions/log` | Nhật ký quyết định (đường dẫn cũ) | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 3 |
| SRD-DECISION-3 | `/p2/decisions/[id]` | Chi tiết quyết định và ghi đè | MANAGER, OPERATOR, ANALYST | Đã nối API | 5 |
| SRD-DECISION-4 | `/p2/decisions/id` | Chi tiết quyết định (bản mẫu cũ) | Không dùng cho người dùng cuối | Bản dựng tĩnh | 0 |
| SRD-DECISION-5 | `/p2/risks` | Sổ đăng ký rủi ro | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 0 |
| SRD-DECISION-6 | `/p2/risks/[riskId]` | Chi tiết rủi ro | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 0 |
| SRD-DECISION-7 | `/p2/risks/export` | Xuất sổ rủi ro | MANAGER, ANALYST | Đã nối API | 0 |
| SRD-DECISION-8 | `/p2/alerts` | Cảnh báo: lịch sử và quy tắc | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 0 |
| SRD-DECISION-9 | `/p2/alerts/detail` | Chi tiết cảnh báo | MANAGER, OPERATOR | Bản dựng tĩnh | 0 |
| SRD-DECISION-10 | `/p2/strategy` | Tổng quan chiến lược | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 0 |
| SRD-DECISION-11 | `/p2/strategy/okr` | OKR theo quý | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 0 |
| SRD-DECISION-12 | `/p2/strategy/timeline` | Lộ trình chiến lược | MANAGER | Bản dựng tĩnh | 0 |
| SRD-DECISION-13 | `/p2/strategy/review-meeting` | Họp đánh giá chiến lược | MANAGER | Bản dựng tĩnh | 0 |
| SRD-DECISION-14 | `/p2/reports/hub` | Trung tâm báo cáo | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-DECISION-15 | `/p2/reports/auto` | Báo cáo tự động | MANAGER, ANALYST | Nối một phần | 1 |
| SRD-DECISION-16 | `/p2/reports/builder` | Trình dựng báo cáo | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-DECISION-17 | `/p2/reports/template` | Thư viện mẫu báo cáo | MANAGER, ANALYST | Bản dựng tĩnh | 0 |
| SRD-DECISION-18 | `/p2/reports/distribution` | Phân phối báo cáo | MANAGER | Đã nối API | 4 |
## 9. Khoảng trống và giải pháp

Những chỗ phân hệ còn thiếu so với yêu cầu, mỗi chỗ kèm giải pháp đề xuất và lát cắt sẽ làm. Sổ đầy đủ: [GAPS](GAPS.md).

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-025 | **Ghi được quyết định nhưng chưa đo được kết quả của nó**<br>Sổ quyết định lưu ai quyết định gì; chưa có bước tự đo lại chỉ số sau khi hành động. | Cao | Mỗi hành động theo một phát hiện khai chỉ số theo dõi và kỳ đo lại. Việc định kỳ đo chỉ số ở cuối kỳ và ghi kết quả cạnh quyết định. Báo cáo giá trị lấy từ đó. | S7 · sau lát phân tích | Đề xuất | Theo tài liệu |
## 10. Câu hỏi mở

- OKR đang có hai bản song song: auth-service (bảng okr_objectives / okr_key_results, màn hình đang dùng) và ai-orchestrator /p2/strategy/okr (bảng okrs / key_results / workflow_okr_links, chưa màn hình nào dùng). Bản nào là chuẩn, bản nào bỏ?
- Các endpoint ghi đè, thu hồi ghi đè và đánh dấu đã hành động không kiểm tra vai trò. Vai trò nào được phép ghi đè quyết định của AI — chỉ MANAGER hay cả OPERATOR/ANALYST?
- Màn hình nhật ký gửi bộ lọc framework, risk, actioned nhưng backend chỉ lọc type, from, to, q. Có cần bổ sung các bộ lọc này ở backend hay bỏ khỏi màn hình?
- Sidebar trỏ /p2/reports, /p2/reports/templates và /p2/strategy/review-meetings nhưng route thật là /p2/reports/hub, /p2/reports/template và /p2/strategy/review-meeting. Chốt tên route nào?
- Quy tắc cảnh báo tự đặt được lưu nhưng chưa bao giờ bắn (dispatcher chỉ xử lý cảnh báo mặc định 80%/95% quota billing), và chỉ nhận metric billing_quota_pct, kênh email. Có nối quy tắc tự đặt vào dispatcher không, metric nghiệp vụ và kênh nào làm trước?
- Báo cáo định kỳ: người dùng chọn chu kỳ nhưng chưa có scheduler. Có cần lập lịch thật trước khi mở cho khách hay bỏ lựa chọn chu kỳ khỏi màn hình?
- Rủi ro hiện chỉ nhập tay. Có cần tự sinh rủi ro từ bất thường dữ liệu hoặc từ cảnh báo, và ai xác nhận rủi ro tự sinh?
