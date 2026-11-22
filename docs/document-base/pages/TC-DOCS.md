---
code: TC-DOCS
title: "Ca kiểm thử: Tài liệu, hợp đồng và phê duyệt"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/tc.md + docs/source/data/modules/DOCS.json
hash: sha256:a3dd2e6bc20edb716d588e66b0e3315310b88c3719f340b0266989fa1468683f
---

# Ca kiểm thử: Tài liệu, hợp đồng và phê duyệt

| Mục | Nội dung |
|---|---|
| Phân hệ | Tài liệu, hợp đồng và phê duyệt (DOCS) |
| Tài liệu liên quan | [TEST](TEST.md) · [PRD-DOCS](PRD-DOCS.md) · [RTM](RTM.md) |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

### UC-DOCS-01 · Nộp tài liệu vào kho

Điều kiện trước: Đã có thư mục đích; người dùng đã đăng nhập.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DOCS-01-MAIN | Luồng chính | Người dùng mở kho tài liệu và chọn thư mục trên cây. → Người dùng chọn file và tải lên. → Giao diện gửi file qua POST /upload của data-pipeline kèm thư mục đích. → Hệ thống lưu byte theo SHA-256 và ghi dòng tài liệu trong thư mục. → Trang thư mục tải lại danh sách file. | File có trong danh sách của thư mục, tải xuống được, và là bản hiện hành. |
| TC-DOCS-01-AF01 | Luồng phụ | Chưa có thư mục | người dùng tạo thư mục mới trước. |
| TC-DOCS-01-AF02 | Luồng phụ | File là bảng (csv, xlsx) | người dùng bấm chấm độ sạch; chưa sạch thì hệ thống đề nghị chạy 5 bước làm sạch. |
| TC-DOCS-01-EX01 | Ngoại lệ | Tạo thư mục trùng tên ở cùng cấp | 409 'Đã có thư mục cùng tên ở cấp này'. |
| TC-DOCS-01-EX02 | Ngoại lệ | Thư mục cha không tồn tại | 404. |
| TC-DOCS-01-EX03 | Ngoại lệ | Tải xuống file mà blob không còn | 409. |

### UC-DOCS-02 · Thiết lập mẫu loại tài liệu cho thư mục

Điều kiện trước: Có ít nhất các mẫu toàn cục do hệ thống seed.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DOCS-02-MAIN | Luồng chính | Hệ thống liệt kê mẫu toàn cục và mẫu của tenant. → MANAGER nhân bản một mẫu toàn cục hoặc tạo mẫu mới. → MANAGER sửa danh sách trường thuộc tính, bố cục mục và nhãn mặc định rồi lưu. → MANAGER mở trang thư mục trong kho và gắn mẫu cho thư mục. → Người dùng điền thuộc tính cho từng tài liệu; bảng chỉ mục của thư mục hiện các cột theo mẫu. | Tenant có mẫu riêng; thư mục gắn mẫu hiển thị form thuộc tính và bảng chỉ mục theo mẫu. |
| TC-DOCS-02-AF01 | Luồng phụ | MANAGER tải một file mẫu lên | hệ thống dựng bản nháp mẫu ở chế độ nền (202) để MANAGER chỉnh tiếp. |
| TC-DOCS-02-AF02 | Luồng phụ | MANAGER tắt một mẫu (is_active=false) | mẫu không còn trong danh sách chọn. |
| TC-DOCS-02-EX01 | Ngoại lệ | Sửa trực tiếp mẫu toàn cục | 403 'Mẫu hệ thống chỉ đọc — hãy nhân bản (clone) để tùy chỉnh'. |
| TC-DOCS-02-EX02 | Ngoại lệ | type_key đã tồn tại trong tenant | 409. |
| TC-DOCS-02-EX03 | Ngoại lệ | Giá trị thuộc tính chưa hợp lệ | hệ thống vẫn lưu và trả cảnh báo. |

### UC-DOCS-03 · Soạn tài liệu theo mẫu

Điều kiện trước: Thư mục đã gắn mẫu loại tài liệu hoặc người dùng chọn mẫu khi tạo.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DOCS-03-MAIN | Luồng chính | Người dùng nhập tên tài liệu và chọn tạo. → Hệ thống tạo tài liệu với các mục theo section_outline của mẫu. → Người dùng viết nội dung từng mục và lưu. → Hệ thống tạo phiên bản mới và cập nhật lịch sử thay đổi. → Người dùng thêm ghi chú cho tài liệu nếu cần. | Có tài liệu soạn trong thư mục; mỗi lần lưu là một phiên bản mới. |
| TC-DOCS-03-AF01 | Luồng phụ | Người dùng nhập yêu cầu cho AI | hệ thống soạn nháp ở chế độ nền, tài liệu ở trạng thái generating cho tới khi xong. |
| TC-DOCS-03-AF02 | Luồng phụ | Bản nháp AI chưa đạt | người dùng bấm soạn lại (202). |
| TC-DOCS-03-EX01 | Ngoại lệ | Đã có tài liệu cùng tên trong thư mục | 409 'Đã có tài liệu cùng tên trong thư mục — mở tài liệu đó để sửa'. |
| TC-DOCS-03-EX02 | Ngoại lệ | Yêu cầu AI soạn lại cho file tải lên hoặc bản không phải hiện hành | 409. |
| TC-DOCS-03-EX03 | Ngoại lệ | Sửa nội dung của file tải lên | 409 'Tài liệu file upload không sửa nội dung trực tiếp được'. |

### UC-DOCS-04 · Tạo và ký hợp đồng

Điều kiện trước: Đã có phòng ban sở hữu hợp đồng.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DOCS-04-MAIN | Luồng chính | Người dùng nhập tiêu đề, loại hợp đồng, phòng ban và bên ký. → Hệ thống tạo hợp đồng nháp và cấp số HD-năm-số thứ tự. → Người dùng bấm gửi ký; hợp đồng chuyển sang chờ ký. → Bên đến lượt bấm ký; hệ thống ghi người ký, thời điểm, IP, SHA-256 văn bản. → Khi đủ chữ ký theo sign_mode, hệ thống chuyển hợp đồng sang hiệu lực. | Hợp đồng ở trạng thái hiệu lực; mỗi chữ ký là một dòng contract_signatures không sửa được. |
| TC-DOCS-04-AF01 | Luồng phụ | Hợp đồng sinh ra từ node contract của một lần chạy workflow | khi hợp đồng có hiệu lực, hệ thống cho lần chạy đó chạy tiếp. |
| TC-DOCS-04-AF02 | Luồng phụ | sign_mode=threshold | hợp đồng có hiệu lực khi đạt số chữ ký required_signatures. |
| TC-DOCS-04-EX01 | Ngoại lệ | sign_mode không phải all hoặc threshold | 400. |
| TC-DOCS-04-EX02 | Ngoại lệ | Gửi ký khi hợp đồng không ở trạng thái nháp | 409. |
| TC-DOCS-04-EX03 | Ngoại lệ | Bên chưa đến lượt bấm ký | 409 'chưa đến lượt bên này ký (ký tuần tự)'. |
| TC-DOCS-04-EX04 | Ngoại lệ | Bên đã ký bấm ký lần nữa | 409 'bên này đã ký'. |
| TC-DOCS-04-EX05 | Ngoại lệ | Một bên từ chối khi đang chờ ký | hợp đồng chuyển sang từ chối; người từ chối cần quyền approve trong phòng ban nếu phòng ban đã cấu hình vai trò. |

### UC-DOCS-05 · Cấu hình chuỗi phê duyệt

Điều kiện trước: Đã có phòng ban.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DOCS-05-MAIN | Luồng chính | MANAGER tạo chuỗi phê duyệt với tên. → MANAGER thêm cấp 1: vai trò duyệt, chế độ quyết định, SLA. → MANAGER thêm các cấp tiếp theo nếu cần. → MANAGER mở thẻ vai trò và gán vai trò chức năng cho người dùng trong phòng ban. | Chuỗi phê duyệt có ít nhất một cấp và chọn được trong builder workflow. |
| TC-DOCS-05-AF01 | Luồng phụ | MANAGER gỡ một vai trò chức năng đã gán. | Theo mô tả của nhánh |
| TC-DOCS-05-EX01 | Ngoại lệ | Thêm cấp có số thứ tự đã tồn tại trong chuỗi | 409. |
| TC-DOCS-05-EX02 | Ngoại lệ | Vai trò chức năng không thuộc năm vai trò cho phép | 400. |
| TC-DOCS-05-EX03 | Ngoại lệ | Người dùng đã có vai trò đó trong phòng ban | 409. |

### UC-DOCS-06 · Duyệt yêu cầu đang chờ

Điều kiện trước: Có lần chạy workflow đang dừng ở cổng phê duyệt mà vai trò của người gọi nằm trong approver_roles hoặc người gọi là người được chỉ định.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DOCS-06-MAIN | Luồng chính | Hệ thống liệt kê các yêu cầu chờ duyệt kèm workflow, bước, cấp và SLA còn lại. → Người duyệt chọn một yêu cầu và bấm duyệt. → Hệ thống kiểm tra vai trò của người duyệt với approver_roles của yêu cầu. → Nếu là cấp cuối, hệ thống ghi approved và cho lần chạy chạy tiếp. | Yêu cầu được ghi quyết định; lần chạy chạy tiếp, chuyển sang cấp sau, hoặc thất bại vì bị từ chối. |
| TC-DOCS-06-AF01 | Luồng phụ | Chuỗi còn cấp sau | hệ thống chuyển yêu cầu sang cấp kế tiếp, đặt lại đồng hồ SLA, lần chạy vẫn dừng. |
| TC-DOCS-06-AF02 | Luồng phụ | Người duyệt từ chối | hệ thống ghi rejected và đánh dấu lần chạy thất bại với lý do approval_rejected. |
| TC-DOCS-06-EX01 | Ngoại lệ | Vai trò của người gọi không nằm trong approver_roles | 403. |
| TC-DOCS-06-EX02 | Ngoại lệ | Yêu cầu được chỉ định cho người khác | 403. |
| TC-DOCS-06-EX03 | Ngoại lệ | Lần chạy không còn yêu cầu đang chờ | 404. |

### UC-DOCS-07 · Phân tích bộ hồ sơ gọi vốn

Điều kiện trước: Tài liệu đã được nộp vào kho và đã trích được văn bản.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-DOCS-07-MAIN | Luồng chính | Founder tạo bộ hồ sơ với tên và giai đoạn gọi vốn. → Founder gắn tài liệu của kho vào từng loại trong sáu loại. → Founder bấm phân tích; hệ thống trả 202 và chuyển bộ hồ sơ sang analyzing. → Hệ thống trích các con số có nguồn từ từng tài liệu bằng model nội bộ. → Hệ thống đối chiếu cùng một chỉ số giữa các tài liệu và kiểm tra số học trong bộ. → Hệ thống tính điểm sẵn sàng, ráp báo cáo A–F và chuyển bộ hồ sơ sang ready. → Founder mở báo cáo và xem từng mâu thuẫn kèm trích dẫn. | Bộ hồ sơ ở trạng thái ready và có báo cáo A–F mới nhất. |
| TC-DOCS-07-AF01 | Luồng phụ | Gắn tài liệu mới cho loại đã có | tài liệu mới thay tài liệu cũ của loại đó. |
| TC-DOCS-07-AF02 | Luồng phụ | Model nội bộ không chạy | báo cáo vẫn ra, thiếu phần SWOT và mang cờ degraded=true. |
| TC-DOCS-07-EX01 | Ngoại lệ | doc_kind không thuộc sáu loại | 422. |
| TC-DOCS-07-EX02 | Ngoại lệ | Tài liệu không có trong kho hoặc không phải bản hiện hành | 404 'Không tìm thấy tài liệu trong Kho'. |
| TC-DOCS-07-EX03 | Ngoại lệ | Bấm phân tích khi bộ hồ sơ chưa có tài liệu nào | 409 'Bộ hồ sơ chưa có tài liệu nào để phân tích'. |
| TC-DOCS-07-EX04 | Ngoại lệ | Mở báo cáo khi chưa phân tích lần nào | 404 kèm gợi ý chạy phân tích trước. |
| TC-DOCS-07-EX05 | Ngoại lệ | Phân tích nền gặp lỗi | bộ hồ sơ chuyển sang failed. |
