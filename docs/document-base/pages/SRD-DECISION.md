---
code: SRD-DECISION
title: "Đặc tả màn hình: Quyết định, rủi ro, chiến lược và báo cáo"
doc_type: srd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/srd.md + docs/source/data/modules/DECISION.json
hash: sha256:1420216a1536f3018a2855ea096deb9c971eaf90619c12d9e6437491649b12af
---

# Đặc tả màn hình: Quyết định, rủi ro, chiến lược và báo cáo

| Mục | Nội dung |
|---|---|
| Phân hệ | Quyết định, rủi ro, chiến lược và báo cáo (DECISION) |
| Tài liệu liên quan | [PRD-DECISION](PRD-DECISION.md) · [WEB](WEB.md) · [MSG](MSG.md) · [VR](VR.md) |

Mỗi mục dưới đây là một màn hình: địa chỉ, ai dùng, để làm gì, đã nối API thật hay còn là bản dựng tĩnh, gọi API nào, phục vụ use case nào. Bảng trường, khung dây và hành vi chi tiết của từng màn hình được bổ sung khi lát cắt tương ứng của bản xây lại bắt đầu; lúc đó màn hình được tách thành tài liệu riêng.

## Danh sách màn hình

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
## Đặc tả từng màn hình

### SRD-DECISION-1 · Nhật ký quyết định

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/decisions` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Tra cứu, lọc, đánh dấu đã hành động và xuất CSV các quyết định tự động. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /decisions`<br>`POST /decisions/{decision_id}/action`<br>`GET /decisions/export.csv` |
| Use case | UC-DECISION-01, UC-DECISION-03 |
| Ghi chú | Component 31-decision-log.tsx. Màn hình gửi thêm tham số framework, risk, actioned nhưng GET /decisions không xử lý các tham số này. |

### SRD-DECISION-2 · Nhật ký quyết định (đường dẫn cũ)

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/decisions/log` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Cùng nội dung với /p2/decisions. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /decisions`<br>`POST /decisions/{decision_id}/action`<br>`GET /decisions/export.csv` |
| Use case | UC-DECISION-01 |
| Ghi chú | Dùng chung component 31-decision-log.tsx; sidebar chỉ trỏ tới /p2/decisions. |

### SRD-DECISION-3 · Chi tiết quyết định và ghi đè

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/decisions/[id]` |
| Tác nhân | MANAGER, OPERATOR, ANALYST |
| Mục tiêu | Xem đầy đủ một quyết định, ghi đè, thu hồi ghi đè, đánh dấu đã hành động, yêu cầu AI giải thích. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /decisions/{decision_id}`<br>`POST /decisions/{decision_id}/action`<br>`POST /decisions/{decision_id}/override`<br>`POST /decisions/{decision_id}/override/{override_id}/revoke`<br>`POST /explainability/explain` |
| Use case | UC-DECISION-02 |
| Ghi chú | Component 32b-decisions-id-wired.tsx. |

### SRD-DECISION-4 · Chi tiết quyết định (bản mẫu cũ)

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/decisions/id` |
| Tác nhân | Không dùng cho người dùng cuối |
| Mục tiêu | Bản mẫu giữ lại để tham chiếu thiết kế (SHAP, phản hồi hữu ích/không hữu ích). |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component 32-decisions-id.tsx. Route tĩnh tên 'id' nên gọi quyết định có mã 'id' và gọi endpoint /decisions/{id}/feedback không tồn tại. Nên xoá khi tái cấu trúc frontend. |

### SRD-DECISION-5 · Sổ đăng ký rủi ro

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/risks` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem thẻ tổng hợp, ma trận 5×5, bảng rủi ro; MANAGER thêm rủi ro mới. |
| Hiện trạng | Đã nối API |
| API dùng | — |
| Use case | UC-DECISION-04 |
| Ghi chú | Component f039-risks-hub.tsx gọi auth-service: GET và POST /api/v1/enterprises/risks, GET /api/v1/enterprises/risks/severity-rollup (EnterpriseRiskController.java) — không có trong OpenAPI. |

### SRD-DECISION-6 · Chi tiết rủi ro

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/risks/[riskId]` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem một rủi ro; MANAGER cập nhật trạng thái, tiến độ giảm thiểu hoặc xoá mềm. |
| Hiện trạng | Đã nối API |
| API dùng | — |
| Use case | UC-DECISION-04 |
| Ghi chú | Component f039-risks-detail.tsx gọi auth-service: GET, PATCH, DELETE /api/v1/enterprises/risks/{riskId}. Chưa có tab bằng chứng và lịch sử. |

### SRD-DECISION-7 · Xuất sổ rủi ro

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/risks/export` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Chọn bộ lọc, chọn cột và tải sổ rủi ro dạng CSV. |
| Hiện trạng | Đã nối API |
| API dùng | — |
| Use case | UC-DECISION-05 |
| Ghi chú | Component f039-risks-export.tsx gọi auth-service GET /api/v1/enterprises/risks rồi dựng CSV phía trình duyệt; không có endpoint export, PDF, email. |

### SRD-DECISION-8 · Cảnh báo: lịch sử và quy tắc

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/alerts` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem lịch sử cảnh báo đã bắn; MANAGER tạo, sửa, xoá quy tắc cảnh báo. |
| Hiện trạng | Đã nối API |
| API dùng | — |
| Use case | UC-DECISION-06 |
| Ghi chú | Component 62b-alerts-f037.tsx gọi auth-service: /api/v1/enterprises/alerts và /api/v1/enterprises/alerts/events (EnterpriseAlertController.java). |

### SRD-DECISION-9 · Chi tiết cảnh báo

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/alerts/detail` |
| Tác nhân | MANAGER, OPERATOR |
| Mục tiêu | Xem một cảnh báo và xác nhận, đóng, tạm hoãn, bình luận. |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component 63-alert-detail.tsx dùng dữ liệu mẫu và gọi cứng /api/v1/alerts/al_201 — endpoint này chưa tồn tại ở backend. Không có trên sidebar. |

### SRD-DECISION-10 · Tổng quan chiến lược

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/strategy` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem số objective theo trạng thái của một quý và đi tới OKR. |
| Hiện trạng | Đã nối API |
| API dùng | — |
| Use case | UC-DECISION-07 |
| Ghi chú | Component fnew40-strategy-hub.tsx gọi auth-service GET /api/v1/enterprises/strategy/summary (EnterpriseOkrController.java). Thẻ Lộ trình và Họp đánh giá ghi 'Sắp ra mắt'. |

### SRD-DECISION-11 · OKR theo quý

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/strategy/okr` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem objective và key result; MANAGER tạo, sửa, xoá và cập nhật tiến độ. |
| Hiện trạng | Đã nối API |
| API dùng | — |
| Use case | UC-DECISION-07 |
| Ghi chú | Component fnew40-strategy-okr.tsx gọi auth-service /api/v1/enterprises/strategy/okr. Không dùng bộ endpoint /p2/strategy/okr của ai-orchestrator. |

### SRD-DECISION-12 · Lộ trình chiến lược

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/strategy/timeline` |
| Tác nhân | MANAGER |
| Mục tiêu | Xem milestone của các initiative trên dải thời gian. |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component 54-strategy-timeline.tsx không gọi API nào; backend chưa có thực thể. |

### SRD-DECISION-13 · Họp đánh giá chiến lược

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/strategy/review-meeting` |
| Tác nhân | MANAGER |
| Mục tiêu | Xem lịch họp đánh giá và gói insight chuẩn bị trước cuộc họp. |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component 55-strategy-review-meeting.tsx không gọi API nào. Sidebar trỏ /p2/strategy/review-meetings (có 's') — route này không tồn tại. |

### SRD-DECISION-14 · Trung tâm báo cáo

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/reports/hub` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem mọi báo cáo, lọc, tìm, đi tới sinh tự động hoặc phân phối. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /reports` |
| Use case | UC-DECISION-08, UC-DECISION-09 |
| Ghi chú | Component 47-reports-hub.tsx; khi gọi API lỗi thì rơi về danh sách mẫu MOCK_REPORTS. Sidebar và nhiều liên kết trỏ /p2/reports — route này không có page.tsx. |

### SRD-DECISION-15 · Báo cáo tự động

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/reports/auto` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Cấu hình và chạy sinh báo cáo bằng AI. |
| Hiện trạng | Nối một phần |
| API dùng | `POST /reports/generate` |
| Use case | UC-DECISION-08 |
| Ghi chú | Component 48-report-auto.tsx. Danh sách Gold dataset gọi /api/v1/data/gold/datasets chưa tồn tại nên luôn dùng MOCK_DATASETS; chu kỳ chạy không được lập lịch. |

### SRD-DECISION-16 · Trình dựng báo cáo

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/reports/builder` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Dựng báo cáo từ các khối và xem trước. |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component 49-report-builder.tsx; nút lưu gọi POST /api/v1/reports và /api/v1/reports/templates chưa tồn tại. |

### SRD-DECISION-17 · Thư viện mẫu báo cáo

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/reports/template` |
| Tác nhân | MANAGER, ANALYST |
| Mục tiêu | Duyệt mẫu báo cáo theo ngành và nhân bản vào trình dựng. |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component 50-report-template.tsx; gọi /api/v1/reports/templates chưa tồn tại nên hiển thị MOCK_TEMPLATES. Sidebar trỏ /p2/reports/templates (có 's') — route này không tồn tại. |

### SRD-DECISION-18 · Phân phối báo cáo

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/reports/distribution` |
| Tác nhân | MANAGER |
| Mục tiêu | Chọn báo cáo đã hoàn tất, gửi qua email và xem lịch sử gửi. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /reports`<br>`GET /reports/{report_id}`<br>`POST /reports/{report_id}/distribute`<br>`GET /reports/{report_id}/distributions` |
| Use case | UC-DECISION-09 |
| Ghi chú | Component 51b-report-distribution-wired.tsx. Gửi một lần, thủ công; chưa có lịch, nhóm người nhận, chọn định dạng. |
