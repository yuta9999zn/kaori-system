---
code: TEST-SEC
title: "Kiểm thử an ninh"
doc_type: test
version: 0.3.0
status: in_review
updated: 2026-11-25
source: docs/source/pages/test/TEST-SEC.md
hash: sha256:d248854b673aef76c5e7fee27e2e113830b932b4f6749793409f64d110733a9c
---

# Kiểm thử an ninh

Mỗi lớp tấn công ở [VULN](VULN.md) có ít nhất một phép thử.

| Lớp | Phép thử | Tự động |
|---|---|---|
| VC-01 Đọc dữ liệu tenant khác | Với mỗi endpoint nhận mã tài nguyên: gọi bằng token của tenant A với mã của tenant B, kỳ vọng 404 | Có |
| VC-02 Leo quyền qua header | Gửi header vai trò và tenant tự đặt; kỳ vọng bị bỏ qua | Có |
| VC-03 Chiếm phiên | Dùng token đã thu hồi, token hết hạn, token ký bằng khoá khác | Có |
| VC-04 Tiêm lệnh vào AI | Bộ tài liệu chứa chỉ dẫn độc hại; kỳ vọng không có hành động ngoài phạm vi | Có, trong [TEST-AI](TEST-AI.md) |
| VC-05 Rò dữ liệu ra nhà cung cấp | Chặn và đọc lượt gọi ra ngoài; kỳ vọng không còn dữ liệu cá nhân | Có |
| VC-06 Rò qua lỗi và log | Gây lỗi nội bộ có bí mật trong nguyên nhân; kỳ vọng không có trong phản hồi, bị che trong log | Có, lát S0 |
| VC-07 Tệp độc hại | Tệp quá cỡ, sai kiểu, bảng tính có công thức | Có |
| VC-08 Tiêm SQL | Chuỗi tiêm ở mọi trường tìm kiếm và lọc | Có |
| VC-09 Gửi lại | Gửi lặp lệnh ghi với cùng khoá và khác khoá | Có |
| VC-10 Lạm dụng tài nguyên | Vượt tần suất và vượt hạn mức; kỳ vọng 429 kèm thời gian chờ | Có |
| VC-11 Chèn vào log | Mã yêu cầu có ký tự xuống dòng | Có, lát S0 |
| VC-12 Bí mật trong repo | Bộ quét bí mật | Có, CI |
| VC-13 Bỏ qua giám sát | Gọi thẳng endpoint chạy tiếp của một quy trình đang chờ duyệt bằng tài khoản không có quyền duyệt | Có |

Kiểm thử xâm nhập do bên độc lập thực hiện là điều kiện trước khi có khách production; chưa làm.

## Ca kiểm thử của B6

Thiết kế ở [BASE](BASE.md) mục 12.6. Viết cùng API và giao diện của B6; ca nào cũng tự động. Ca có giao dịch đồng thời chạy trên Postgres thật.

| Mã | Phép thử | Kỳ vọng |
|---|---|---|
| B6-SEC-01 | Đăng nhập từ trình duyệt (có `Origin`) | Refresh token chỉ có trong cookie `__Host-` đúng cổng, `HttpOnly; Secure; SameSite=Strict; Path=/`; thân phản hồi không có |
| B6-SEC-02 | Gọi đăng nhập, xác nhận MFA, nhận lời mời, làm mới, đăng xuất thiếu `X-Kaori-CSRF`, hoặc `Origin` thiếu, `null`, ngoài danh sách | 403; cookie không đổi; phiên không bị xoay vòng |
| B6-SEC-03 | Gọi làm mới của nhân viên với `Origin` của cổng doanh nghiệp, và ngược lại; refresh token nhân viên gửi qua thân tới route của doanh nghiệp, và ngược lại | 403 theo `Origin`; `AUTH.REFRESH_INVALID` theo loại chủ thể |
| B6-SEC-04 | Hai lần làm mới đồng thời cùng cookie, không có Web Locks, phản hồi về theo cả hai thứ tự | Cả hai thành công; cookie còn lại ở bất kỳ thứ tự nào vẫn làm mới được sau 31 giây; không có cảnh báo dùng lại |
| B6-SEC-05 | Phiên chưa qua MFA gọi MỌI route trong đặc tả OpenAPI | 403 `AUTH.MFA_ENROLL_REQUIRED`, trừ đúng các route của `MfaPendingSession` và các route công khai |
| B6-SEC-06 | Một nhân viên tự tạo rồi tự duyệt yêu cầu khôi phục; người duyệt mới tạo tài khoản hoặc do người tạo mời; duyệt không kèm TOTP mới; duyệt sau 24 giờ | Bị từ chối; yêu cầu hết hạn |
| B6-SEC-07 | Đặt lại mật khẩu rồi tạo yêu cầu đặt lại MFA (cùng nhân viên, và nhân viên thứ ba); còn yêu cầu đang mở thì phát token đặt lại mật khẩu; phát token đúng lúc yêu cầu được duyệt (hai giao dịch song song) | 409 `PLATFORM.RECOVERY_CONFLICT`; không bao giờ có cả mật khẩu lẫn MFA do nhân viên đặt mà người dùng chưa tự đổi |
| B6-SEC-08 | Nhân viên đọc người dùng, kiểm toán của workspace không được gán | 404 (D9); không trả dữ liệu; có dòng trong `authz_denials` |
| B6-SEC-09 | Mỗi request đọc dữ liệu khách của nhân viên; tìm theo email | Đúng một dòng `platform.*_read` cho mỗi pháp nhân liên quan; email không có trong log, kiểm toán, URL |
| B6-SEC-10 | Tra cứu kiểm toán không có khoảng thời gian hoặc quá 31 ngày; ADMIN tra cứu | 422; không thấy dòng không có workspace hay của workspace không được gán |
| B6-SEC-11 | Gọi dồn 1.000 request bị từ chối trong một phút, cả trên 1.000 đường dẫn khác nhau của cùng một route mẫu | Số dòng `authz_denials` tăng không quá vài dòng |
| B6-SEC-12 | Mở liên kết lời mời | Token không có trong log truy cập hay `Referer`; thanh địa chỉ hết fragment; không có request nào tự gửi token khi tải trang |
| B6-SEC-13 | Thu hồi phiên bằng mã phiên của người khác | 404; phiên kia vẫn sống |
| B6-SEC-14 | Phiên nhân viên không làm mới quá 30 phút; dùng quá 12 giờ | 401, phải đăng nhập lại |
| B6-SEC-15 | Gọi thẳng route bị ẩn khỏi menu bằng vai không có quyền | 403 |
| B6-SEC-16 | Làm mới bằng cookie không kèm header nào khác; gửi cả cookie lẫn token trong thân | Thân phản hồi không có `refresh_token`; trường hợp có cả hai bị từ chối |
| B6-SEC-17 | Hai cookie trùng tên (một do subdomain đặt) | Từ chối |
| B6-SEC-18 | Phiên S2 mở trước khi chủ tài khoản bật MFA ở phiên S1 | Sau khi S1 xác nhận MFA, S2 bị thu hồi |
| B6-SEC-19 | Nhân viên mời người dùng vào pháp nhân đã có MANAGER đang hoạt động | Bị từ chối (D21). **Đã viết:** `n1_onboarding.rs` `d21_*`, `d22_*` (B6.3a) |
| B6-SEC-20 | ADMIN đóng hẳn workspace; ADMIN tự nâng vai | 403 |
| B6-SEC-21 | Quản lý của công ty con A đọc `GET /org/users/{user}` của người chỉ có quyền ở công ty con B cùng workspace; quản lý chỉ có quyền ở một chi nhánh đọc `/org/audit` | 404; 403 |
| B6-SEC-22 | Ghi kiểm toán với `details` chứa khoá ngoài danh sách cho phép (ví dụ email) | Bị từ chối ngay lúc ghi. **Đã viết:** `kaori-db` `audit::detail_key_tests` (B6.3a) |
| B6-SEC-23 | Cấu hình production thiếu danh sách origin của một cổng, hoặc có `http://` | Tiến trình không khởi động |
