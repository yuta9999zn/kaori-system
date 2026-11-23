---
code: PRD-DECISION
title: "Yêu cầu sản phẩm: Quyết định, rủi ro, chiến lược và báo cáo"
doc_type: prd
version: 0.2.0
status: in_review
updated: 2026-11-23
source: docs/source/templates/prd.md + docs/source/data/modules/DECISION.json
hash: sha256:736009b1efdd2349485c95b7dc7d86966e7a4776cbac5e558094ae3843f9dda1
---

# Yêu cầu sản phẩm: Quyết định, rủi ro, chiến lược và báo cáo

| Mục | Nội dung |
|---|---|
| Phân hệ | Quyết định, rủi ro, chiến lược và báo cáo (DECISION) |
| Tài liệu liên quan | [FDD-DECISION](FDD-DECISION.md) · [SRD-DECISION](SRD-DECISION.md) · [RTM](RTM.md) |

## 1. Mô tả

Phân hệ ghi lại và cho tra cứu mọi quyết định tự động của hệ thống, cho phép con người ghi đè và đánh dấu đã hành động. Kèm theo là sổ đăng ký rủi ro, quy tắc cảnh báo, OKR theo quý và báo cáo do AI sinh.

## 2. Danh sách tính năng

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
## 3. User story

| Mã | User story | Use case |
|---|---|---|
| US-DECISION-01 | Là **ANALYST**, tôi muốn Tìm các quyết định tự động của hệ thống trong một khoảng thời gian hoặc theo từ khoá để kiểm tra. | UC-DECISION-01 |
| US-DECISION-02 | Là **MANAGER**, tôi muốn Sửa một quyết định mà AI chọn sai và để lại lý do cho việc cải thiện về sau. | UC-DECISION-02 |
| US-DECISION-03 | Là **ANALYST**, tôi muốn Lấy nhật ký quyết định ra tệp để kiểm toán hoặc phân tích ngoài hệ thống. | UC-DECISION-03 |
| US-DECISION-04 | Là **MANAGER**, tôi muốn Đưa một rủi ro vào sổ, giao người phụ trách và theo dõi tiến độ giảm thiểu. | UC-DECISION-04 |
| US-DECISION-05 | Là **ANALYST**, tôi muốn Có tệp sổ rủi ro để đưa vào báo cáo hoặc gửi cho bên ngoài. | UC-DECISION-05 |
| US-DECISION-06 | Là **MANAGER**, tôi muốn Khai báo ngưỡng cảnh báo riêng của doanh nghiệp và xem các cảnh báo hệ thống đã bắn. | UC-DECISION-06 |
| US-DECISION-07 | Là **MANAGER**, tôi muốn Đặt mục tiêu của quý và biết mục tiêu nào đang chậm so với thời gian. | UC-DECISION-07 |
| US-DECISION-08 | Là **MANAGER**, tôi muốn Có một báo cáo tổng hợp do AI viết từ các kết quả phân tích gần nhất. | UC-DECISION-08 |
| US-DECISION-09 | Là **MANAGER**, tôi muốn Chuyển một báo cáo đã hoàn tất tới những người cần đọc qua email. | UC-DECISION-09 |
## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [TC-DECISION](TC-DECISION.md) sinh từ chính các luồng này.

### UC-DECISION-01 · Tra cứu nhật ký quyết định

| Mục | Nội dung |
|---|---|
| Tác nhân | ANALYST |
| Mục tiêu | Tìm các quyết định tự động của hệ thống trong một khoảng thời gian hoặc theo từ khoá để kiểm tra. |
| Kích hoạt | Người dùng mở mục 'Nhật ký quyết định' trên sidebar. |
| Điều kiện trước | Đã đăng nhập vào workspace; tenant đã có quyết định trong decision_audit_log. |
| Kết quả sau | Danh sách quyết định khớp bộ lọc được hiển thị; không có dữ liệu nào bị thay đổi. |
| Yêu cầu | FR-DECISION-001, FR-DECISION-003, FR-DECISION-006 |
| Màn hình | `/p2/decisions`, `/p2/decisions/log` |

**Luồng chính**

1. Người dùng mở /p2/decisions.
2. Hệ thống gọi GET /decisions và hiển thị trang đầu, sắp xếp mới nhất trước.
3. Người dùng nhập từ khoá hoặc chọn bộ lọc.
4. Hệ thống gọi lại GET /decisions với tham số tương ứng.
5. Người dùng bấm 'Tải thêm'; hệ thống dùng cursor của trang trước để lấy trang kế.

**Luồng phụ**

- AF-01: Người dùng tick ô 'đã hành động' ngay trên một dòng → hệ thống gọi POST /decisions/{decision_id}/action và cập nhật dòng đó.
- AF-02: Người dùng bấm vào một dòng → chuyển sang /p2/decisions/[id].

**Luồng ngoại lệ**

- EX-01: cursor không hợp lệ → hệ thống trả 400 'Invalid cursor'.
- EX-02: from lớn hơn to → hệ thống trả 400 'from must be ≤ to'.

### UC-DECISION-02 · Ghi đè quyết định của AI

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Sửa một quyết định mà AI chọn sai và để lại lý do cho việc cải thiện về sau. |
| Kích hoạt | Người dùng mở chi tiết một quyết định và thấy giá trị AI chọn không đúng. |
| Điều kiện trước | Quyết định tồn tại và thuộc tenant của người dùng. |
| Kết quả sau | Một dòng mới trong decision_overrides; event override.created được phát lên kaori.feedback.actions; quyết định gốc không đổi. |
| Yêu cầu | FR-DECISION-005, FR-DECISION-007, FR-DECISION-008, FR-DECISION-009 |
| Màn hình | `/p2/decisions/[id]` |

**Luồng chính**

1. Người dùng mở /p2/decisions/[id].
2. Hệ thống gọi GET /decisions/{decision_id}, hiển thị chi tiết và lịch sử ghi đè.
3. Người dùng nhập giá trị đúng và lý do, bấm ghi đè.
4. Hệ thống gọi POST /decisions/{decision_id}/override, lưu dòng ghi đè kèm giá trị gốc và người thực hiện.
5. Hệ thống phát event và hiển thị ghi đè mới ở đầu lịch sử.

**Luồng phụ**

- AF-01: Người dùng thu hồi một ghi đè cũ → hệ thống gọi POST /decisions/{decision_id}/override/{override_id}/revoke và đánh dấu đã thu hồi.
- AF-02: Người dùng bấm 'Giải thích' → hệ thống gọi POST /explainability/explain và hiển thị top factors cùng narrative.

**Luồng ngoại lệ**

- EX-01: Quyết định không thuộc tenant → hệ thống trả 404 'Decision not found'.
- EX-02: Ghi đè đã bị thu hồi trước đó → hệ thống trả 409 kèm thời điểm thu hồi đầu tiên.
- EX-03: Kafka không sẵn sàng → hệ thống vẫn lưu ghi đè, chỉ ghi log lỗi phát event.

### UC-DECISION-03 · Xuất nhật ký quyết định ra CSV

| Mục | Nội dung |
|---|---|
| Tác nhân | ANALYST |
| Mục tiêu | Lấy nhật ký quyết định ra tệp để kiểm toán hoặc phân tích ngoài hệ thống. |
| Kích hoạt | Người dùng bấm nút xuất CSV trên màn hình nhật ký. |
| Điều kiện trước | Đã đăng nhập; đang ở màn hình nhật ký quyết định. |
| Kết quả sau | Trình duyệt tải về tệp kaori-decisions-<ngày>.csv mã hoá UTF-8 có BOM. |
| Yêu cầu | FR-DECISION-004 |
| Màn hình | `/p2/decisions` |

**Luồng chính**

1. Người dùng đặt bộ lọc mong muốn trên /p2/decisions.
2. Người dùng bấm xuất CSV.
3. Hệ thống gọi GET /decisions/export.csv với cùng bộ lọc.
4. Hệ thống trả dòng tiêu đề và các dòng dữ liệu; trình duyệt lưu thành tệp.

**Luồng phụ**

- AF-01: Không đặt bộ lọc nào → hệ thống xuất các quyết định mới nhất của tenant.

**Luồng ngoại lệ**

- EX-01: Kết quả vượt 10.000 dòng → hệ thống chỉ xuất 10.000 dòng đầu và gắn header X-Export-Truncated: true.
- EX-02: from lớn hơn to → hệ thống trả 400.

### UC-DECISION-04 · Ghi nhận và theo dõi rủi ro

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Đưa một rủi ro vào sổ, giao người phụ trách và theo dõi tiến độ giảm thiểu. |
| Kích hoạt | Lãnh đạo nhận ra một rủi ro mới từ insight, cảnh báo hoặc cuộc họp. |
| Điều kiện trước | Người dùng có vai trò MANAGER trong workspace. |
| Kết quả sau | Rủi ro được lưu trong risk_items với score và severity do cơ sở dữ liệu tính; xuất hiện trên ma trận 5×5. |
| Yêu cầu | FR-DECISION-010, FR-DECISION-011 |
| Màn hình | `/p2/risks`, `/p2/risks/[riskId]` |

**Luồng chính**

1. Người dùng mở /p2/risks; hệ thống hiển thị thẻ tổng hợp, ma trận 5×5 và bảng rủi ro.
2. Người dùng bấm thêm rủi ro, nhập tiêu đề, loại, likelihood, impact, kế hoạch giảm thiểu, người phụ trách, hạn.
3. Hệ thống kiểm tra dữ liệu và lưu; trigger tính score và severity.
4. Người dùng mở /p2/risks/[riskId] để cập nhật trạng thái và tiến độ giảm thiểu.
5. Hệ thống lưu thay đổi và tính lại score, severity nếu likelihood hoặc impact đổi.

**Luồng phụ**

- AF-01: Người dùng xoá rủi ro → hệ thống xoá mềm, rủi ro biến khỏi danh sách.
- AF-02: Người dùng lọc theo status / severity / category trên bảng.

**Luồng ngoại lệ**

- EX-01: Người dùng không phải MANAGER thực hiện tạo/sửa/xoá → hệ thống trả 403.
- EX-02: likelihood hoặc impact ngoài 1–5, tiến độ ngoài 0–100, hoặc status/category không hợp lệ → hệ thống trả lỗi 400 dạng problem+json.
- EX-03: Gửi yêu cầu sửa không có trường nào → hệ thống từ chối 'at least one field must be provided'.

### UC-DECISION-05 · Xuất sổ rủi ro ra CSV

| Mục | Nội dung |
|---|---|
| Tác nhân | ANALYST |
| Mục tiêu | Có tệp sổ rủi ro để đưa vào báo cáo hoặc gửi cho bên ngoài. |
| Kích hoạt | Người dùng mở mục 'Xuất' của nhóm Rủi ro. |
| Điều kiện trước | Đã đăng nhập; tenant có rủi ro trong sổ. |
| Kết quả sau | Trình duyệt tải về tệp CSV UTF-8 có BOM chứa các cột đã chọn. |
| Yêu cầu | FR-DECISION-012 |
| Màn hình | `/p2/risks/export` |

**Luồng chính**

1. Người dùng mở /p2/risks/export.
2. Người dùng chọn bộ lọc và các cột cần xuất.
3. Hệ thống lấy danh sách rủi ro theo bộ lọc.
4. Trình duyệt tự dựng CSV trong bộ nhớ và tải về.

**Luồng phụ**

- AF-01: Không chọn bộ lọc → xuất toàn bộ rủi ro lấy được trong một trang (tối đa 200 dòng).

**Luồng ngoại lệ**

- EX-01: Lỗi khi lấy danh sách → màn hình hiển thị thông báo lỗi, không sinh tệp.
- EX-02: Người dùng cần PDF hoặc gửi email → chưa hỗ trợ.

### UC-DECISION-06 · Thiết lập quy tắc cảnh báo

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Khai báo ngưỡng cảnh báo riêng của doanh nghiệp và xem các cảnh báo hệ thống đã bắn. |
| Kích hoạt | Người dùng mở tab 'Quy tắc' trên màn hình Cảnh báo. |
| Điều kiện trước | Người dùng có vai trò MANAGER. |
| Kết quả sau | Quy tắc được lưu trong alert_rules. Quy tắc tự đặt chưa được dispatcher đánh giá; tab 'Lịch sử' hiện chỉ có cảnh báo mặc định quota billing. |
| Yêu cầu | FR-DECISION-013, FR-DECISION-014 |
| Màn hình | `/p2/alerts` |

**Luồng chính**

1. Người dùng mở /p2/alerts; hệ thống hiển thị lịch sử cảnh báo và danh sách quy tắc.
2. Người dùng bấm tạo quy tắc, nhập tên, metric, toán tử, ngưỡng, kênh, cooldown.
3. Hệ thống kiểm tra và lưu quy tắc.
4. Hệ thống hiển thị quy tắc mới trong danh sách quy tắc của tenant.

**Luồng phụ**

- AF-01: Người dùng sửa hoặc xoá mềm một quy tắc có sẵn.
- AF-02: Khi tenant lần đầu vượt 80% hoặc 95% quota billing trong tháng → hệ thống đưa email quota-alert vào notification_outbox, ghi alert_events và hiển thị trong tab 'Lịch sử', kể cả khi tenant không có quy tắc riêng.

**Luồng ngoại lệ**

- EX-01: Người dùng không phải MANAGER → hệ thống trả 403.
- EX-02: metric, toán tử hoặc kênh ngoài danh sách cho phép → hệ thống từ chối kèm danh sách giá trị hợp lệ.
- EX-03: Cảnh báo quota billing lặp lại trong cooldown 6 giờ → hệ thống ghi một dòng alert_events suppressed, không gửi email.

### UC-DECISION-07 · Quản lý OKR theo quý

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Đặt mục tiêu của quý và biết mục tiêu nào đang chậm so với thời gian. |
| Kích hoạt | Đầu quý hoặc sau buổi họp chiến lược. |
| Điều kiện trước | Người dùng có vai trò MANAGER. |
| Kết quả sau | Objective và key result được lưu; trạng thái objective được tính lại; thẻ tổng quan trên /p2/strategy cập nhật. |
| Yêu cầu | FR-DECISION-016, FR-DECISION-017 |
| Màn hình | `/p2/strategy`, `/p2/strategy/okr` |

**Luồng chính**

1. Người dùng mở /p2/strategy, chọn quý; hệ thống hiển thị số objective theo trạng thái.
2. Người dùng vào /p2/strategy/okr và bấm thêm objective.
3. Người dùng nhập tiêu đề, quý và 1–10 key result (tiêu đề, đơn vị, target, giá trị hiện tại).
4. Hệ thống kiểm tra, lưu và tính trạng thái.
5. Trong quý, người dùng kéo thanh tiến độ của key result; hệ thống lưu current_value và tính lại trạng thái objective.

**Luồng phụ**

- AF-01: Người dùng sửa objective và đặt trạng thái thủ công → hệ thống giữ trạng thái người dùng chọn cho lần lưu đó.
- AF-02: Người dùng xoá mềm objective.

**Luồng ngoại lệ**

- EX-01: Quý không đúng dạng 'Q[1-4] YYYY' → hệ thống từ chối.
- EX-02: Không có key result hoặc quá 10 key result → hệ thống từ chối.
- EX-03: Người dùng không phải MANAGER → hệ thống trả 403.

### UC-DECISION-08 · Sinh báo cáo tự động

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Có một báo cáo tổng hợp do AI viết từ các kết quả phân tích gần nhất. |
| Kích hoạt | Người dùng mở 'Báo cáo → Tự động' và điền biểu mẫu. |
| Điều kiện trước | Đã đăng nhập. Nên có ít nhất một lần phân tích ở trạng thái complete; nếu chưa có, báo cáo chỉ dựa trên khung mặc định của mẫu. |
| Kết quả sau | Một dòng reports ở trạng thái ready hoặc failed; email thông báo được đưa vào notification_outbox cho người nhận chính. |
| Yêu cầu | FR-DECISION-020, FR-DECISION-021, FR-DECISION-025 |
| Màn hình | `/p2/reports/auto`, `/p2/reports/hub` |

**Luồng chính**

1. Người dùng mở /p2/reports/auto, nhập tên báo cáo, mục tiêu, chu kỳ và email người nhận.
2. Người dùng bấm chạy; hệ thống gọi POST /reports/generate với mẫu 'Báo cáo tổng hợp tháng'.
3. Hệ thống trả 202 kèm report_id và chạy nền.
4. AI sinh nội dung theo output_schema của mẫu qua llm-gateway.
5. Hệ thống chuyển báo cáo sang ready; người dùng thấy báo cáo trong /p2/reports/hub.

**Luồng phụ**

- AF-01: Người dùng bấm 'Lưu' thay vì 'Chạy ngay' → hệ thống xử lý giống hệt vì chưa có scheduler.

**Luồng ngoại lệ**

- EX-01: template_id không tồn tại → hệ thống trả 404.
- EX-02: LLM lỗi hoặc đầu ra không đạt schema → báo cáo chuyển sang failed, không mất dấu.
- EX-03: Endpoint danh sách Gold dataset chưa có → màn hình dùng danh sách dataset mẫu viết cứng.

### UC-DECISION-09 · Gửi báo cáo cho người nhận

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Chuyển một báo cáo đã hoàn tất tới những người cần đọc qua email. |
| Kích hoạt | Người dùng bấm biểu tượng gửi trên một báo cáo ở /p2/reports/hub. |
| Điều kiện trước | Báo cáo ở trạng thái ready. |
| Kết quả sau | Mỗi người nhận có một dòng report_distributions và một dòng notification_outbox; lịch sử gửi hiển thị trạng thái từng email. |
| Yêu cầu | FR-DECISION-023 |
| Màn hình | `/p2/reports/distribution`, `/p2/reports/hub` |

**Luồng chính**

1. Người dùng mở /p2/reports/distribution và chọn báo cáo (hoặc đi thẳng từ hub với tham số report).
2. Người dùng nhập danh sách email và lời nhắn tuỳ chọn.
3. Hệ thống gọi POST /reports/{report_id}/distribute, khử trùng lặp và tạo dòng gửi cho từng người nhận.
4. Hệ thống trả tóm tắt số thành công / thất bại.
5. Người dùng xem lịch sử gửi qua GET /reports/{report_id}/distributions.

**Luồng phụ**

- AF-01: Một người nhận lỗi → hệ thống đánh dấu failed cho người đó và tiếp tục với những người còn lại.

**Luồng ngoại lệ**

- EX-01: Báo cáo chưa ready → hệ thống trả 409.
- EX-02: Danh sách rỗng hoặc quá 50 địa chỉ → hệ thống trả 400.
- EX-03: Báo cáo không thuộc tenant → hệ thống trả 404.

## 5. Màn hình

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
Đặc tả từng màn hình: [SRD-DECISION](SRD-DECISION.md).

## 6. Truy vết

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-DECISION-001 | Ghi nhật ký mọi quyết định tự động | Đã có | UC-DECISION-01 | `/p2/decisions`<br>`/p2/decisions/log` | 5 |
| FR-DECISION-002 | Nhật ký quyết định bất biến | Đã có | **chưa có use case** | — | — |
| FR-DECISION-003 | Liệt kê quyết định phân trang cursor | Đã có | UC-DECISION-01 | `/p2/decisions`<br>`/p2/decisions/log` | 5 |
| FR-DECISION-004 | Xuất nhật ký quyết định ra CSV | Đã có | UC-DECISION-03 | `/p2/decisions` | 4 |
| FR-DECISION-005 | Xem chi tiết quyết định | Đã có | UC-DECISION-02 | `/p2/decisions/[id]` | 6 |
| FR-DECISION-006 | Đánh dấu quyết định đã hành động | Đã có | UC-DECISION-01 | `/p2/decisions`<br>`/p2/decisions/log` | 5 |
| FR-DECISION-007 | Ghi đè quyết định của AI | Đã có | UC-DECISION-02 | `/p2/decisions/[id]` | 6 |
| FR-DECISION-008 | Thu hồi ghi đè | Đã có | UC-DECISION-02 | `/p2/decisions/[id]` | 6 |
| FR-DECISION-009 | Giải thích quyết định bằng AI | Đã có | UC-DECISION-02 | `/p2/decisions/[id]` | 6 |
| FR-DECISION-010 | Quản lý sổ đăng ký rủi ro | Chưa có | UC-DECISION-04 | `/p2/risks`<br>`/p2/risks/[riskId]` | 6 |
| FR-DECISION-011 | Tự tính điểm và mức rủi ro | Đã có | UC-DECISION-04 | `/p2/risks`<br>`/p2/risks/[riskId]` | 6 |
| FR-DECISION-012 | Xuất sổ rủi ro ra tệp | Một phần | UC-DECISION-05 | `/p2/risks/export` | 4 |
| FR-DECISION-013 | Quản lý quy tắc cảnh báo | Chưa có | UC-DECISION-06 | `/p2/alerts` | 6 |
| FR-DECISION-014 | Cảnh báo ngưỡng quota billing | Chưa có | UC-DECISION-06 | `/p2/alerts` | 6 |
| FR-DECISION-015 | Xử lý từng cảnh báo | Chưa có | **chưa có use case** | — | — |
| FR-DECISION-016 | Quản lý OKR theo quý | Chưa có | UC-DECISION-07 | `/p2/strategy`<br>`/p2/strategy/okr` | 6 |
| FR-DECISION-017 | Tự tính trạng thái OKR | Chưa có | UC-DECISION-07 | `/p2/strategy`<br>`/p2/strategy/okr` | 6 |
| FR-DECISION-018 | Liên kết OKR với workflow | Một phần | **chưa có use case** | — | — |
| FR-DECISION-019 | Lộ trình chiến lược và họp đánh giá | Chưa có | **chưa có use case** | — | — |
| FR-DECISION-020 | Sinh báo cáo tự động bằng AI | Đã có | UC-DECISION-08 | `/p2/reports/auto`<br>`/p2/reports/hub` | 5 |
| FR-DECISION-021 | Danh sách và chi tiết báo cáo | Đã có | UC-DECISION-08 | `/p2/reports/auto`<br>`/p2/reports/hub` | 5 |
| FR-DECISION-022 | Xuất báo cáo PDF | Một phần | **chưa có use case** | — | — |
| FR-DECISION-023 | Phân phối báo cáo qua email | Đã có | UC-DECISION-09 | `/p2/reports/distribution`<br>`/p2/reports/hub` | 5 |
| FR-DECISION-024 | Trình dựng báo cáo và thư viện mẫu | Chưa có | **chưa có use case** | — | — |
| FR-DECISION-025 | Lập lịch báo cáo định kỳ | Chưa có | UC-DECISION-08 | `/p2/reports/auto`<br>`/p2/reports/hub` | 5 |
