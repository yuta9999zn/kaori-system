---
code: TC-ORG
title: "Ca kiểm thử: Tổ chức doanh nghiệp"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/tc.md + docs/source/data/modules/ORG.json
hash: sha256:db3f59e62534e51308551c91bc55b6b431845320a0d7ced66394f8ea72e55a0f
---

# Ca kiểm thử: Tổ chức doanh nghiệp

| Mục | Nội dung |
|---|---|
| Phân hệ | Tổ chức doanh nghiệp (ORG) |
| Tài liệu liên quan | [TEST](TEST.md) · [PRD-ORG](PRD-ORG.md) · [RTM](RTM.md) |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

### UC-ORG-01 · Xem cây tổ chức

Điều kiện trước: Người dùng đã đăng nhập; doanh nghiệp thuộc một workspace

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ORG-01-MAIN | Luồng chính | Hệ thống tải cây tập đoàn, mảng kinh doanh, doanh nghiệp của workspace → Người dùng mở rộng các nút và chọn một doanh nghiệp → Hệ thống tải chi nhánh và phòng ban của doanh nghiệp được chọn → Người dùng bấm vào một phòng ban để sang trang workflow của phòng ban đó | Không thay đổi dữ liệu |
| TC-ORG-01-AF01 | Luồng phụ | Doanh nghiệp chưa thuộc tập đoàn nào | cây chỉ có nút doanh nghiệp |
| TC-ORG-01-EX01 | Ngoại lệ | Doanh nghiệp được chọn thuộc workspace khác | 403 enterprise in different workspace |
| TC-ORG-01-EX02 | Ngoại lệ | Doanh nghiệp không tồn tại | 404 enterprise not found |

### UC-ORG-02 · Chuyển doanh nghiệp trong cây tổ chức

Điều kiện trước: Workspace có ít nhất một mảng kinh doanh

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ORG-02-MAIN | Luồng chính | MANAGER chọn doanh nghiệp cần chuyển → MANAGER chọn mảng kinh doanh đích → Hệ thống kiểm tra nút cha cùng workspace và cập nhật liên kết cha → Giao diện báo thành công và tải lại cây | Doanh nghiệp gắn với nút cha mới; cây được tải lại |
| TC-ORG-02-AF01 | Luồng phụ | Qua API, có thể gắn doanh nghiệp trực tiếp dưới tập đoàn hoặc dưới một doanh nghiệp cha; giao diện chưa hỗ trợ hai lựa chọn này | Theo mô tả của nhánh |
| TC-ORG-02-EX01 | Ngoại lệ | Truyền không đúng một nút cha | 400 |
| TC-ORG-02-EX02 | Ngoại lệ | Nút cha thuộc workspace khác | 400 target parent is in a different workspace |
| TC-ORG-02-EX03 | Ngoại lệ | Doanh nghiệp cha tạo vòng lặp | 400 would create a cycle |
| TC-ORG-02-EX04 | Ngoại lệ | Nút cha không tồn tại | 404 target parent not found |

### UC-ORG-03 · Tạo phòng ban

Điều kiện trước: Người dùng đã đăng nhập

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ORG-03-MAIN | Luồng chính | Hệ thống liệt kê các phòng ban hiện có → MANAGER nhập tên, chọn loại phòng ban, mức nhạy cảm dữ liệu cá nhân và mô tả → Hệ thống tạo phòng ban dưới doanh nghiệp của người gọi và tạo nguồn dữ liệu Manual upload → Giao diện tải lại danh sách | Có phòng ban mới trạng thái active và một nguồn dữ liệu Manual upload gắn với phòng ban |
| TC-ORG-03-AF01 | Luồng phụ | Từ một dòng phòng ban, MANAGER mở trang workflow của phòng ban đó | Theo mô tả của nhánh |
| TC-ORG-03-EX01 | Ngoại lệ | Loại phòng ban hoặc mức nhạy cảm ngoài danh sách cho phép | 422 |
| TC-ORG-03-EX02 | Ngoại lệ | Tên trống hoặc dài quá 200 ký tự | 422 |

### UC-ORG-04 · Mời người dùng

Điều kiện trước: Người dùng đăng nhập với vai trò MANAGER

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ORG-04-MAIN | Luồng chính | MANAGER nhập một hoặc nhiều email và chọn vai trò → Giao diện gửi từng email một tới POST /api/v1/enterprises/users → Hệ thống tạo người dùng với mật khẩu ngẫu nhiên và tạo token đặt mật khẩu → Hệ thống gửi email mời qua notification-service → Giao diện hiện kết quả từng email | Mỗi email hợp lệ có một tài khoản mới với cờ must_change_password bật; email mời đã được gửi đi theo cơ chế cố gắng tối đa |
| TC-ORG-04-AF01 | Luồng phụ | Gửi email thất bại không huỷ việc tạo người dùng; MANAGER có thể tạm ngừng rồi kích hoạt lại người dùng sau | Theo mô tả của nhánh |
| TC-ORG-04-EX01 | Ngoại lệ | Người gọi không phải MANAGER | 403 |
| TC-ORG-04-EX02 | Ngoại lệ | Email đã tồn tại trong doanh nghiệp | 409 user-already-exists |
| TC-ORG-04-EX03 | Ngoại lệ | Email sai định dạng | 400 invalid-email |
| TC-ORG-04-EX04 | Ngoại lệ | Vai trò ngoài bốn vai trò cho phép | 400 invalid-role |

### UC-ORG-05 · Đổi vai trò hoặc tạm ngừng người dùng

Điều kiện trước: Người dùng đăng nhập với vai trò MANAGER

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ORG-05-MAIN | Luồng chính | Hệ thống tải danh sách người dùng của doanh nghiệp → MANAGER tìm theo tên, email hoặc lọc theo vai trò → MANAGER đổi vai trò hoặc trạng thái của một người dùng → Hệ thống kiểm tra quy tắc MANAGER cuối cùng rồi lưu | Vai trò hoặc trạng thái của người dùng được cập nhật |
| TC-ORG-05-AF01 | Luồng phụ | MANAGER xoá người dùng; hệ thống đặt trạng thái deleted | Theo mô tả của nhánh |
| TC-ORG-05-AF02 | Luồng phụ | MANAGER áp dụng vai trò gợi ý theo phòng ban và cấp bậc qua PATCH /enterprise-users/{user_id}/role; giao diện /p2 chưa có thao tác này | Theo mô tả của nhánh |
| TC-ORG-05-EX01 | Ngoại lệ | Thay đổi làm mất MANAGER active cuối cùng | 409 last-manager |
| TC-ORG-05-EX02 | Ngoại lệ | Người dùng không thuộc doanh nghiệp của người gọi | 404 user-not-found |
| TC-ORG-05-EX03 | Ngoại lệ | Request không có vai trò lẫn trạng thái | 400 Empty update |

### UC-ORG-06 · Khởi tạo tổ chức theo mẫu ngành

Điều kiện trước: Doanh nghiệp chưa bootstrap; mẫu ngành đang được kích hoạt

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ORG-06-MAIN | Luồng chính | Hệ thống tải chi tiết mẫu ngành → Hệ thống chạy thử bootstrap và hiện phòng ban, workflow sẽ được tạo → MANAGER bỏ chọn các phòng ban không bắt buộc → MANAGER xác nhận áp dụng → Hệ thống tạo phòng ban, workflow lõi và ghi nhận lần bootstrap | Phòng ban và workflow lõi của ngành được tạo; có một dòng enterprise_industry_bootstrap cho doanh nghiệp |
| TC-ORG-06-AF01 | Luồng phụ | MANAGER chỉ xem trước rồi rời trang | không có dữ liệu nào được ghi |
| TC-ORG-06-AF02 | Luồng phụ | Gọi lại với force=true | lần bootstrap cũ bị thay thế |
| TC-ORG-06-EX01 | Ngoại lệ | Doanh nghiệp đã bootstrap và không truyền force | 409 |
| TC-ORG-06-EX02 | Ngoại lệ | Mẫu ngành không tồn tại hoặc không kích hoạt | 404 industry not found or inactive |
| TC-ORG-06-EX03 | Ngoại lệ | enterprise_id trên đường dẫn khác doanh nghiệp của người gọi | 403 |

### UC-ORG-07 · Cập nhật cài đặt doanh nghiệp

Điều kiện trước: Người dùng đã đăng nhập

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ORG-07-MAIN | Luồng chính | Hệ thống tải cài đặt; nếu chưa có bản ghi thì tạo với giá trị mặc định → MANAGER bật hoặc tắt đồng ý dùng AI bên ngoài, nhận email thông báo, hoặc đổi giao diện sáng tối → Hệ thống kiểm tra người gọi là MANAGER và lưu thay đổi | Bản ghi tenant_settings của doanh nghiệp được cập nhật |
| TC-ORG-07-AF01 | Luồng phụ | Vai trò khác mở trang | chỉ xem, không lưu được |
| TC-ORG-07-EX01 | Ngoại lệ | Người gọi không phải MANAGER | 403 |
| TC-ORG-07-EX02 | Ngoại lệ | theme khác light và dark | 400 invalid-theme |
| TC-ORG-07-EX03 | Ngoại lệ | Request không có trường nào | 400 Empty update |

### UC-ORG-08 · Gửi yêu cầu nâng cấp gói cước

Điều kiện trước: Người dùng đăng nhập với vai trò MANAGER; chưa có yêu cầu nâng cấp đang chờ

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ORG-08-MAIN | Luồng chính | Hệ thống hiện gói hiện tại và các gói có thể chọn → MANAGER chọn gói đích và gửi yêu cầu → Hệ thống kiểm tra gói đích tồn tại, khác gói hiện tại và chưa có yêu cầu đang chờ → Hệ thống ghi nhận yêu cầu | Có một dòng subscription_change_requests ở trạng thái chờ; gói hiện tại chưa thay đổi |
| TC-ORG-08-AF01 | Luồng phụ | MANAGER xem mức dùng, dự báo cuối tháng và cờ cảnh báo trước khi quyết định | Theo mô tả của nhánh |
| TC-ORG-08-EX01 | Ngoại lệ | Đã có yêu cầu đang chờ | 409 upgrade-pending |
| TC-ORG-08-EX02 | Ngoại lệ | Gói đích không tồn tại hoặc trùng gói hiện tại | 400 invalid-plan |
| TC-ORG-08-EX03 | Ngoại lệ | Người gọi không phải MANAGER | 403 |
| TC-ORG-08-EX04 | Ngoại lệ | Màn hình /p2 hiện gọi đường dẫn chưa tồn tại nên bước tải và gửi báo lỗi | Theo mô tả của nhánh |
