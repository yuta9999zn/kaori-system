---
code: TC-PLATFORM
title: "Ca kiểm thử: Quản trị nền tảng"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/tc.md + docs/source/data/modules/PLATFORM.json
hash: sha256:2622ee54d9cd666b988bd4a48211537c6bc95223bdba12fa7e016f4580110413
---

# Ca kiểm thử: Quản trị nền tảng

| Mục | Nội dung |
|---|---|
| Phân hệ | Quản trị nền tảng (PLATFORM) |
| Tài liệu liên quan | [TEST](TEST.md) · [PRD-PLATFORM](PRD-PLATFORM.md) · [RTM](RTM.md) |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

### UC-PLATFORM-01 · Đăng nhập cổng platform

Điều kiện trước: Tài khoản tồn tại trong platform_admins và đang hoạt động

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-01-MAIN | Luồng chính | Admin nhập email và mật khẩu → Hệ thống kiểm tra email không bị khoá và đối chiếu mật khẩu → Tài khoản chưa bật MFA: hệ thống tạo phiên và trả cặp token → Giao diện lưu token và chuyển tới /platform | Có một dòng admin_sessions mới; trình duyệt giữ access token và refresh token loại platform |
| TC-PLATFORM-01-AF01 | Luồng phụ | Tài khoản đã bật MFA | hệ thống trả mfa_challenge_token, giao diện chuyển tới /platform/login/mfa |
| TC-PLATFORM-01-AF02 | Luồng phụ | Admin nhập đúng mã TOTP 6 chữ số | hệ thống đánh dấu challenge đã dùng, tạo phiên và trả cặp token |
| TC-PLATFORM-01-EX01 | Ngoại lệ | Sai email, sai mật khẩu hoặc tài khoản đã bị vô hiệu hoá | 401 AUTH.INVALID_CREDENTIALS với cùng một thông báo |
| TC-PLATFORM-01-EX02 | Ngoại lệ | Đủ 5 lần sai | 423 kèm lockout_remaining_seconds |
| TC-PLATFORM-01-EX03 | Ngoại lệ | Challenge quá 5 phút | 401 AUTH.MFA_CHALLENGE_EXPIRED, giao diện đưa về trang đăng nhập |
| TC-PLATFORM-01-EX04 | Ngoại lệ | Mã TOTP sai | 401 AUTH.MFA_INVALID_CODE; sai đủ 5 lần thì challenge bị đóng |

### UC-PLATFORM-02 · Bật MFA cho tài khoản admin

Điều kiện trước: Admin đã đăng nhập; có ứng dụng xác thực TOTP

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-02-MAIN | Luồng chính | Admin bấm bật MFA → Hệ thống sinh secret, lưu dạng mã hoá và trả secret cùng otpauth URL → Admin thêm tài khoản vào ứng dụng xác thực và nhập mã 6 chữ số → Hệ thống kiểm tra mã và bật MFA cho tài khoản | mfa_enabled của admin là true; sự kiện được ghi vào platform_admin_audit_log |
| TC-PLATFORM-02-AF01 | Luồng phụ | Admin rời trang trước khi xác minh | secret đã lưu nhưng MFA chưa bật, lần đăng nhập sau chưa bị hỏi mã |
| TC-PLATFORM-02-EX01 | Ngoại lệ | Gọi xác minh khi chưa khởi tạo | 409 mfa-not-initiated |
| TC-PLATFORM-02-EX02 | Ngoại lệ | Mã sai hoặc hết hạn | 400 invalid-code |
| TC-PLATFORM-02-EX03 | Ngoại lệ | Sai đủ 5 lần | 423 kèm lockout_remaining_seconds, khoá xác minh 900 giây |

### UC-PLATFORM-03 · Tạo workspace và cấp activation key

Điều kiện trước: Admin đã đăng nhập; gói cước cần gán đã có trong subscription_plans

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-03-MAIN | Luồng chính | Admin nhập tên workspace, chọn gói cước và nhập ngành → Hệ thống kiểm tra plan_code, lưu workspace và tạo bản ghi doanh nghiệp → Giao diện chuyển tới trang tổng quan của workspace → Admin mở tab key, nhập nhãn tuỳ chọn và bấm sinh key → Hệ thống trả key gốc một lần và ghi sự kiện key.generated → Admin sao chép key và gửi cho khách hàng qua kênh ngoài hệ thống | Có workspace trạng thái active, bản ghi doanh nghiệp gắn với workspace (khi có ngành) và một activation key chưa dùng |
| TC-PLATFORM-03-AF01 | Luồng phụ | Admin thu hồi một key chưa dùng trên cùng tab; hệ thống kiểm tra key thuộc đúng workspace trên đường dẫn | Theo mô tả của nhánh |
| TC-PLATFORM-03-AF02 | Luồng phụ | Admin bỏ trống ngành | workspace được tạo nhưng chưa có bản ghi doanh nghiệp |
| TC-PLATFORM-03-EX01 | Ngoại lệ | plan_code không tồn tại | 400 invalid-plan-code |
| TC-PLATFORM-03-EX02 | Ngoại lệ | Sinh quá 20 key trong một giờ cho cùng workspace | 429 rate-limit-exceeded |
| TC-PLATFORM-03-EX03 | Ngoại lệ | Thu hồi key không thuộc workspace hoặc đã thu hồi | 404 key-not-found |

### UC-PLATFORM-04 · Cập nhật hoặc ngừng workspace

Điều kiện trước: Workspace tồn tại

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-04-MAIN | Luồng chính | Hệ thống tải thông tin workspace → Admin sửa tên, gói cước hoặc trạng thái và bấm lưu → Hệ thống kiểm tra plan_code và trạng thái hợp lệ rồi lưu → Giao diện quay về trang tổng quan của workspace | Tên, gói cước hoặc trạng thái của workspace được cập nhật |
| TC-PLATFORM-04-AF01 | Luồng phụ | Admin bấm xoá | hệ thống chuyển trạng thái sang inactive và giao diện quay về danh sách workspace |
| TC-PLATFORM-04-EX01 | Ngoại lệ | Workspace không tồn tại | 404 workspace-not-found |
| TC-PLATFORM-04-EX02 | Ngoại lệ | Request không có trường nào | 400 Empty update |
| TC-PLATFORM-04-EX03 | Ngoại lệ | plan_code không tồn tại | 400 invalid-plan-code |

### UC-PLATFORM-05 · Quản lý thành viên workspace

Điều kiện trước: Workspace đã có bản ghi doanh nghiệp

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-05-MAIN | Luồng chính | Hệ thống tải danh sách thành viên của workspace → Admin nhập email và chọn một trong bốn vai trò doanh nghiệp → Hệ thống tạo người dùng với mật khẩu ngẫu nhiên và gửi email mời kèm liên kết đặt mật khẩu → Giao diện cập nhật danh sách | Thành viên được thêm hoặc gỡ; sự kiện được ghi vào workspace_audit_log |
| TC-PLATFORM-05-AF01 | Luồng phụ | Admin gỡ một thành viên khỏi workspace | Theo mô tả của nhánh |
| TC-PLATFORM-05-AF02 | Luồng phụ | Đổi vai trò thành viên qua PATCH /api/v1/platform/workspaces/{id}/members/{userId}; giao diện chưa có thao tác này | Theo mô tả của nhánh |
| TC-PLATFORM-05-EX01 | Ngoại lệ | Workspace chưa có bản ghi doanh nghiệp | 409 enterprise-not-provisioned |
| TC-PLATFORM-05-EX02 | Ngoại lệ | Email đã là thành viên | 409 member-already-exists |
| TC-PLATFORM-05-EX03 | Ngoại lệ | Gỡ hoặc hạ vai trò MANAGER cuối cùng | 409 last-manager |

### UC-PLATFORM-06 · Mời và quản lý platform admin

Điều kiện trước: Người thực hiện đã đăng nhập cổng platform

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-06-MAIN | Luồng chính | SUPER_ADMIN nhập email, họ tên và chọn vai trò → Hệ thống tạo tài khoản với mật khẩu ngẫu nhiên, tạo token đặt mật khẩu và gửi email mời → Giao diện chuyển tới trang chi tiết của admin vừa tạo | Có tài khoản admin mới ở trạng thái hoạt động với mật khẩu ngẫu nhiên, hoặc tài khoản hiện có được đổi vai trò hay trạng thái |
| TC-PLATFORM-06-AF01 | Luồng phụ | Trên trang chi tiết, SUPER_ADMIN đổi họ tên, vai trò hoặc bật tắt trạng thái hoạt động | Theo mô tả của nhánh |
| TC-PLATFORM-06-AF02 | Luồng phụ | SUPER_ADMIN gửi email đặt lại mật khẩu cho một admin tại /platform/admins/[id]/reset-password | Theo mô tả của nhánh |
| TC-PLATFORM-06-EX01 | Ngoại lệ | Email đã tồn tại | 409 admin-already-exists |
| TC-PLATFORM-06-EX02 | Ngoại lệ | Vai trò ngoài ba giá trị cho phép hoặc họ tên trống | 400 invalid-request |
| TC-PLATFORM-06-EX03 | Ngoại lệ | Admin nhận email nhưng không đặt được mật khẩu vì chưa có endpoint tiêu thụ token của platform_admin_password_resets | Theo mô tả của nhánh |

### UC-PLATFORM-07 · Theo dõi quota và xuất billing

Điều kiện trước: Phép tổng hợp billing hằng ngày đã chạy cho tháng hiện tại

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-07-MAIN | Luồng chính | Hệ thống hiện số liệu tổng hợp của tháng hiện tại → Admin mở danh sách quota và lọc theo gói hoặc trạng thái → Admin mở chi tiết một doanh nghiệp để xem mức dùng theo tháng → Admin mở trang xuất, chọn tháng và bộ lọc rồi tải CSV | Admin có danh sách doanh nghiệp theo trạng thái mức dùng hoặc một tệp CSV của tháng |
| TC-PLATFORM-07-AF01 | Luồng phụ | Admin xem billing của một workspace cụ thể tại tab billing của workspace đó | Theo mô tả của nhánh |
| TC-PLATFORM-07-EX01 | Ngoại lệ | Tham số month sai định dạng | 400 invalid-month |
| TC-PLATFORM-07-EX02 | Ngoại lệ | plan hoặc status ngoài danh sách cho phép | 400 invalid-plan-code hoặc invalid-status |
| TC-PLATFORM-07-EX03 | Ngoại lệ | enterprise_id không tồn tại | 404 enterprise-not-found |

### UC-PLATFORM-08 · Thu hồi phiên đăng nhập

Điều kiện trước: Admin đã đăng nhập

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-08-MAIN | Luồng chính | Hệ thống liệt kê các phiên đang hoạt động của admin → Admin chọn một phiên và bấm thu hồi → Hệ thống thu hồi phiên thuộc đúng admin đó và ghi sự kiện admin.session.revoked | Phiên được chọn có revoked_at; request tiếp theo dùng phiên đó nhận 401 |
| TC-PLATFORM-08-AF01 | Luồng phụ | Admin bấm thu hồi tất cả phiên khác; hệ thống giữ lại phiên hiện tại | Theo mô tả của nhánh |
| TC-PLATFORM-08-EX01 | Ngoại lệ | session_id không phải UUID | 400 invalid-id |
| TC-PLATFORM-08-EX02 | Ngoại lệ | Phiên không tồn tại hoặc thuộc admin khác | 404 session-not-found |

### UC-PLATFORM-09 · Tinh chỉnh tham số AI

Điều kiện trước: Admin có vai trò SUPER_ADMIN hoặc ADMIN

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-09-MAIN | Luồng chính | Hệ thống liệt kê các tham số, tham số đang được áp dụng xếp trước → Admin sửa giá trị của một tham số và lưu → Hệ thống kiểm tra kiểu và khoảng giá trị khai báo trên dòng tham số rồi lưu | Giá trị mới được lưu trong platform_ai_config; bộ đệm cấu hình bị xoá nên giá trị có hiệu lực sau vài giây |
| TC-PLATFORM-09-AF01 | Luồng phụ | Tham số có applied=false vẫn hiển thị nhưng chưa được mã nguồn sử dụng | Theo mô tả của nhánh |
| TC-PLATFORM-09-EX01 | Ngoại lệ | Vai trò SUPPORT | 403 |
| TC-PLATFORM-09-EX02 | Ngoại lệ | Giá trị sai kiểu hoặc ngoài khoảng min, max | 400 |
