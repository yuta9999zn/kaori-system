---
code: TC-DECISION
title: "Ca kiểm thử: Quyết định, rủi ro, chiến lược và báo cáo"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/tc.md + docs/source/data/modules/DECISION.json
hash: sha256:b11abdc41f9d6af0654d7c8372d1c32a1af97d810c6d8d20a5c639a921b5bd3d
---

# Ca kiểm thử: Quyết định, rủi ro, chiến lược và báo cáo

| Mục | Nội dung |
|---|---|
| Phân hệ | Quyết định, rủi ro, chiến lược và báo cáo (DECISION) |
| Tài liệu liên quan | [TEST](TEST.md) · [PRD-DECISION](PRD-DECISION.md) · [RTM](RTM.md) |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

### UC-DECISION-01 · Tra cứu nhật ký quyết định

Điều kiện trước: Đã đăng nhập vào workspace; tenant đã có quyết định trong decision_audit_log.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DECISION-01-MAIN | Luồng chính | Người dùng mở /p2/decisions. → Hệ thống gọi GET /decisions và hiển thị trang đầu, sắp xếp mới nhất trước. → Người dùng nhập từ khoá hoặc chọn bộ lọc. → Hệ thống gọi lại GET /decisions với tham số tương ứng. → Người dùng bấm 'Tải thêm'; hệ thống dùng cursor của trang trước để lấy trang kế. | Danh sách quyết định khớp bộ lọc được hiển thị; không có dữ liệu nào bị thay đổi. |
| TC-DECISION-01-AF01 | Luồng phụ | Người dùng tick ô 'đã hành động' ngay trên một dòng | hệ thống gọi POST /decisions/{decision_id}/action và cập nhật dòng đó. |
| TC-DECISION-01-AF02 | Luồng phụ | Người dùng bấm vào một dòng | chuyển sang /p2/decisions/[id]. |
| TC-DECISION-01-EX01 | Ngoại lệ | cursor không hợp lệ | hệ thống trả 400 'Invalid cursor'. |
| TC-DECISION-01-EX02 | Ngoại lệ | from lớn hơn to | hệ thống trả 400 'from must be ≤ to'. |

### UC-DECISION-02 · Ghi đè quyết định của AI

Điều kiện trước: Quyết định tồn tại và thuộc tenant của người dùng.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DECISION-02-MAIN | Luồng chính | Người dùng mở /p2/decisions/[id]. → Hệ thống gọi GET /decisions/{decision_id}, hiển thị chi tiết và lịch sử ghi đè. → Người dùng nhập giá trị đúng và lý do, bấm ghi đè. → Hệ thống gọi POST /decisions/{decision_id}/override, lưu dòng ghi đè kèm giá trị gốc và người thực hiện. → Hệ thống phát event và hiển thị ghi đè mới ở đầu lịch sử. | Một dòng mới trong decision_overrides; event override.created được phát lên kaori.feedback.actions; quyết định gốc không đổi. |
| TC-DECISION-02-AF01 | Luồng phụ | Người dùng thu hồi một ghi đè cũ | hệ thống gọi POST /decisions/{decision_id}/override/{override_id}/revoke và đánh dấu đã thu hồi. |
| TC-DECISION-02-AF02 | Luồng phụ | Người dùng bấm 'Giải thích' | hệ thống gọi POST /explainability/explain và hiển thị top factors cùng narrative. |
| TC-DECISION-02-EX01 | Ngoại lệ | Quyết định không thuộc tenant | hệ thống trả 404 'Decision not found'. |
| TC-DECISION-02-EX02 | Ngoại lệ | Ghi đè đã bị thu hồi trước đó | hệ thống trả 409 kèm thời điểm thu hồi đầu tiên. |
| TC-DECISION-02-EX03 | Ngoại lệ | Kafka không sẵn sàng | hệ thống vẫn lưu ghi đè, chỉ ghi log lỗi phát event. |

### UC-DECISION-03 · Xuất nhật ký quyết định ra CSV

Điều kiện trước: Đã đăng nhập; đang ở màn hình nhật ký quyết định.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DECISION-03-MAIN | Luồng chính | Người dùng đặt bộ lọc mong muốn trên /p2/decisions. → Người dùng bấm xuất CSV. → Hệ thống gọi GET /decisions/export.csv với cùng bộ lọc. → Hệ thống trả dòng tiêu đề và các dòng dữ liệu; trình duyệt lưu thành tệp. | Trình duyệt tải về tệp kaori-decisions-<ngày>.csv mã hoá UTF-8 có BOM. |
| TC-DECISION-03-AF01 | Luồng phụ | Không đặt bộ lọc nào | hệ thống xuất các quyết định mới nhất của tenant. |
| TC-DECISION-03-EX01 | Ngoại lệ | Kết quả vượt 10.000 dòng | hệ thống chỉ xuất 10.000 dòng đầu và gắn header X-Export-Truncated: true. |
| TC-DECISION-03-EX02 | Ngoại lệ | from lớn hơn to | hệ thống trả 400. |

### UC-DECISION-04 · Ghi nhận và theo dõi rủi ro

Điều kiện trước: Người dùng có vai trò MANAGER trong workspace.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DECISION-04-MAIN | Luồng chính | Người dùng mở /p2/risks; hệ thống hiển thị thẻ tổng hợp, ma trận 5×5 và bảng rủi ro. → Người dùng bấm thêm rủi ro, nhập tiêu đề, loại, likelihood, impact, kế hoạch giảm thiểu, người phụ trách, hạn. → Hệ thống kiểm tra dữ liệu và lưu; trigger tính score và severity. → Người dùng mở /p2/risks/[riskId] để cập nhật trạng thái và tiến độ giảm thiểu. → Hệ thống lưu thay đổi và tính lại score, severity nếu likelihood hoặc impact đổi. | Rủi ro được lưu trong risk_items với score và severity do cơ sở dữ liệu tính; xuất hiện trên ma trận 5×5. |
| TC-DECISION-04-AF01 | Luồng phụ | Người dùng xoá rủi ro | hệ thống xoá mềm, rủi ro biến khỏi danh sách. |
| TC-DECISION-04-AF02 | Luồng phụ | Người dùng lọc theo status / severity / category trên bảng. | Theo mô tả của nhánh |
| TC-DECISION-04-EX01 | Ngoại lệ | Người dùng không phải MANAGER thực hiện tạo/sửa/xoá | hệ thống trả 403. |
| TC-DECISION-04-EX02 | Ngoại lệ | likelihood hoặc impact ngoài 1–5, tiến độ ngoài 0–100, hoặc status/category không hợp lệ | hệ thống trả lỗi 400 dạng problem+json. |
| TC-DECISION-04-EX03 | Ngoại lệ | Gửi yêu cầu sửa không có trường nào | hệ thống từ chối 'at least one field must be provided'. |

### UC-DECISION-05 · Xuất sổ rủi ro ra CSV

Điều kiện trước: Đã đăng nhập; tenant có rủi ro trong sổ.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DECISION-05-MAIN | Luồng chính | Người dùng mở /p2/risks/export. → Người dùng chọn bộ lọc và các cột cần xuất. → Hệ thống lấy danh sách rủi ro theo bộ lọc. → Trình duyệt tự dựng CSV trong bộ nhớ và tải về. | Trình duyệt tải về tệp CSV UTF-8 có BOM chứa các cột đã chọn. |
| TC-DECISION-05-AF01 | Luồng phụ | Không chọn bộ lọc | xuất toàn bộ rủi ro lấy được trong một trang (tối đa 200 dòng). |
| TC-DECISION-05-EX01 | Ngoại lệ | Lỗi khi lấy danh sách | màn hình hiển thị thông báo lỗi, không sinh tệp. |
| TC-DECISION-05-EX02 | Ngoại lệ | Người dùng cần PDF hoặc gửi email | chưa hỗ trợ. |

### UC-DECISION-06 · Thiết lập quy tắc cảnh báo

Điều kiện trước: Người dùng có vai trò MANAGER.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DECISION-06-MAIN | Luồng chính | Người dùng mở /p2/alerts; hệ thống hiển thị lịch sử cảnh báo và danh sách quy tắc. → Người dùng bấm tạo quy tắc, nhập tên, metric, toán tử, ngưỡng, kênh, cooldown. → Hệ thống kiểm tra và lưu quy tắc. → Hệ thống hiển thị quy tắc mới trong danh sách quy tắc của tenant. | Quy tắc được lưu trong alert_rules. Quy tắc tự đặt chưa được dispatcher đánh giá; tab 'Lịch sử' hiện chỉ có cảnh báo mặc định quota billing. |
| TC-DECISION-06-AF01 | Luồng phụ | Người dùng sửa hoặc xoá mềm một quy tắc có sẵn. | Theo mô tả của nhánh |
| TC-DECISION-06-AF02 | Luồng phụ | Khi tenant lần đầu vượt 80% hoặc 95% quota billing trong tháng | hệ thống đưa email quota-alert vào notification_outbox, ghi alert_events và hiển thị trong tab 'Lịch sử', kể cả khi tenant không có quy tắc riêng. |
| TC-DECISION-06-EX01 | Ngoại lệ | Người dùng không phải MANAGER | hệ thống trả 403. |
| TC-DECISION-06-EX02 | Ngoại lệ | metric, toán tử hoặc kênh ngoài danh sách cho phép | hệ thống từ chối kèm danh sách giá trị hợp lệ. |
| TC-DECISION-06-EX03 | Ngoại lệ | Cảnh báo quota billing lặp lại trong cooldown 6 giờ | hệ thống ghi một dòng alert_events suppressed, không gửi email. |

### UC-DECISION-07 · Quản lý OKR theo quý

Điều kiện trước: Người dùng có vai trò MANAGER.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DECISION-07-MAIN | Luồng chính | Người dùng mở /p2/strategy, chọn quý; hệ thống hiển thị số objective theo trạng thái. → Người dùng vào /p2/strategy/okr và bấm thêm objective. → Người dùng nhập tiêu đề, quý và 1–10 key result (tiêu đề, đơn vị, target, giá trị hiện tại). → Hệ thống kiểm tra, lưu và tính trạng thái. → Trong quý, người dùng kéo thanh tiến độ của key result; hệ thống lưu current_value và tính lại trạng thái objective. | Objective và key result được lưu; trạng thái objective được tính lại; thẻ tổng quan trên /p2/strategy cập nhật. |
| TC-DECISION-07-AF01 | Luồng phụ | Người dùng sửa objective và đặt trạng thái thủ công | hệ thống giữ trạng thái người dùng chọn cho lần lưu đó. |
| TC-DECISION-07-AF02 | Luồng phụ | Người dùng xoá mềm objective. | Theo mô tả của nhánh |
| TC-DECISION-07-EX01 | Ngoại lệ | Quý không đúng dạng 'Q[1-4] YYYY' | hệ thống từ chối. |
| TC-DECISION-07-EX02 | Ngoại lệ | Không có key result hoặc quá 10 key result | hệ thống từ chối. |
| TC-DECISION-07-EX03 | Ngoại lệ | Người dùng không phải MANAGER | hệ thống trả 403. |

### UC-DECISION-08 · Sinh báo cáo tự động

Điều kiện trước: Đã đăng nhập. Nên có ít nhất một lần phân tích ở trạng thái complete; nếu chưa có, báo cáo chỉ dựa trên khung mặc định của mẫu.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DECISION-08-MAIN | Luồng chính | Người dùng mở /p2/reports/auto, nhập tên báo cáo, mục tiêu, chu kỳ và email người nhận. → Người dùng bấm chạy; hệ thống gọi POST /reports/generate với mẫu 'Báo cáo tổng hợp tháng'. → Hệ thống trả 202 kèm report_id và chạy nền. → AI sinh nội dung theo output_schema của mẫu qua llm-gateway. → Hệ thống chuyển báo cáo sang ready; người dùng thấy báo cáo trong /p2/reports/hub. | Một dòng reports ở trạng thái ready hoặc failed; email thông báo được đưa vào notification_outbox cho người nhận chính. |
| TC-DECISION-08-AF01 | Luồng phụ | Người dùng bấm 'Lưu' thay vì 'Chạy ngay' | hệ thống xử lý giống hệt vì chưa có scheduler. |
| TC-DECISION-08-EX01 | Ngoại lệ | template_id không tồn tại | hệ thống trả 404. |
| TC-DECISION-08-EX02 | Ngoại lệ | LLM lỗi hoặc đầu ra không đạt schema | báo cáo chuyển sang failed, không mất dấu. |
| TC-DECISION-08-EX03 | Ngoại lệ | Endpoint danh sách Gold dataset chưa có | màn hình dùng danh sách dataset mẫu viết cứng. |

### UC-DECISION-09 · Gửi báo cáo cho người nhận

Điều kiện trước: Báo cáo ở trạng thái ready.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DECISION-09-MAIN | Luồng chính | Người dùng mở /p2/reports/distribution và chọn báo cáo (hoặc đi thẳng từ hub với tham số report). → Người dùng nhập danh sách email và lời nhắn tuỳ chọn. → Hệ thống gọi POST /reports/{report_id}/distribute, khử trùng lặp và tạo dòng gửi cho từng người nhận. → Hệ thống trả tóm tắt số thành công / thất bại. → Người dùng xem lịch sử gửi qua GET /reports/{report_id}/distributions. | Mỗi người nhận có một dòng report_distributions và một dòng notification_outbox; lịch sử gửi hiển thị trạng thái từng email. |
| TC-DECISION-09-AF01 | Luồng phụ | Một người nhận lỗi | hệ thống đánh dấu failed cho người đó và tiếp tục với những người còn lại. |
| TC-DECISION-09-EX01 | Ngoại lệ | Báo cáo chưa ready | hệ thống trả 409. |
| TC-DECISION-09-EX02 | Ngoại lệ | Danh sách rỗng hoặc quá 50 địa chỉ | hệ thống trả 400. |
| TC-DECISION-09-EX03 | Ngoại lệ | Báo cáo không thuộc tenant | hệ thống trả 404. |
