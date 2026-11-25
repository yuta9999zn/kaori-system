---
code: TC-IDENTITY
title: "Ca kiểm thử: Định danh và truy cập"
doc_type: test
version: 0.3.0
status: in_review
updated: 2026-11-24
source: docs/source/templates/tc.md + docs/source/data/modules/IDENTITY.json
hash: sha256:12ccc5889c51a014058965007ea351f50181fd4754c89ac35c11d34a1ae19d65
---

# Ca kiểm thử: Định danh và truy cập

| Mục | Nội dung |
|---|---|
| Phân hệ | Định danh và truy cập (IDENTITY) |
| Tài liệu liên quan | [TEST](TEST.md) · [PRD-IDENTITY](PRD-IDENTITY.md) · [RTM](RTM.md) |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

### UC-IDENTITY-01 · Đăng nhập bằng email và mật khẩu

Điều kiện trước: Tài khoản ở trạng thái active, có quyền ở ít nhất một pháp nhân đang hoạt động

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-01-MAIN | Luồng chính | Người dùng nhập email và mật khẩu, có thể chọn pháp nhân → Giao diện gọi POST /api/v1/auth/login → Hệ thống chuẩn hoá email, băm và đối chiếu mật khẩu, kiểm trạng thái và khoá tạm → Hệ thống chọn pháp nhân làm việc, mở phiên, cấp cặp token kèm policy_consent_required → Giao diện vào cổng doanh nghiệp | Có một phiên mới; bộ đếm lần sai về 0; nhật ký có dòng auth.login thành công. Access token và refresh token hiện trả trong thân phản hồi; theo D15, refresh token sẽ nằm trong cookie HttpOnly và access token chỉ ở bộ nhớ trang (T-19) |
| TC-IDENTITY-01-AF01 | Luồng phụ | Tài khoản đã bật MFA | hệ thống trả status mfa_required kèm phiếu MFA; giao diện xin mã TOTP và gọi POST /api/v1/auth/mfa/verify |
| TC-IDENTITY-01-AF02 | Luồng phụ | Còn văn bản chính sách chưa đồng ý | giao diện chuyển sang UC-IDENTITY-09 |
| TC-IDENTITY-01-EX01 | Ngoại lệ | Sai email hoặc mật khẩu, tài khoản khoá tạm hoặc không hoạt động | 401 AUTH.INVALID_CREDENTIALS, cùng một câu thông báo |
| TC-IDENTITY-01-EX02 | Ngoại lệ | Tài khoản chưa có quyền ở pháp nhân nào | 403 AUTH.NO_ENTERPRISE_ACCESS |
| TC-IDENTITY-01-EX03 | Ngoại lệ | Quá ngưỡng theo IP | 429 AUTH.RATE_LIMITED kèm Retry-After |

### UC-IDENTITY-03 · Khôi phục mật khẩu

Điều kiện trước: Tài khoản active và đã bật MFA (D10); nhân viên được gán workspace của người dùng (D9)

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-03-MAIN | Luồng chính | Nhân viên Kaori xác minh danh tính người dùng ngoài hệ thống → Nhân viên gọi POST /api/v1/platform/users/{user}/password-reset và nhận token một lần → Nhân viên chuyển token cho người dùng → Người dùng mở trang nhận token, nhập mật khẩu mới → Giao diện gọi POST /api/v1/auth/invitations/accept; hệ thống trả status password_reset → Người dùng đăng nhập lại bằng mật khẩu mới và mã MFA | Mật khẩu mới có hiệu lực; mọi phiên cũ kết thúc; token đã dùng; nhật ký có dòng platform.password_reset cho mỗi pháp nhân của người dùng |
| TC-IDENTITY-03-AF01 | Luồng phụ | Khi có kênh gửi thư, người dùng tự yêu cầu ở trang quên mật khẩu (T-13, chưa có) | Theo mô tả của nhánh |
| TC-IDENTITY-03-AF02 | Luồng phụ | Người dùng mất cả điện thoại lẫn mật khẩu | quy trình khôi phục ngoại lệ full_reset: SUPER_ADMIN mở hồ sơ, xác minh danh tính kèm xác nhận của người quản lý bên khách, nhân viên thứ hai duyệt, đặt lại cả mật khẩu lẫn MFA, người dùng phải tự đổi mật khẩu ngay ở lần đăng nhập đầu (D19, FR-PLATFORM-042, chưa có) |
| TC-IDENTITY-03-EX01 | Ngoại lệ | Tài khoản chưa bật MFA | 409 USER.MFA_REQUIRED_FOR_RESET |
| TC-IDENTITY-03-EX02 | Ngoại lệ | Tài khoản chưa nhận lời mời | 409 USER.NOT_ACTIVE; phát lại lời mời thay vì đặt lại mật khẩu |
| TC-IDENTITY-03-EX03 | Ngoại lệ | Token quá 1 giờ hoặc đã dùng | 404 AUTH.INVITATION_INVALID |

### UC-IDENTITY-04 · Nhận lời mời và đặt mật khẩu

Điều kiện trước: Tài khoản ở trạng thái invited; lời mời còn hạn 7 ngày; workspace hoạt động

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-04-MAIN | Luồng chính | Người được mời mở trang nhận lời mời; token sẽ nằm trong fragment của địa chỉ (/accept#token=…; T-18, chưa có) → Người dùng đặt mật khẩu theo VR-003 và đánh dấu đồng ý hai văn bản → Giao diện gọi POST /api/v1/auth/invitations/accept kèm accepted_policy_versions → Hệ thống kiểm mọi điều kiện trước khi ghi, kích hoạt tài khoản, ghi sự đồng ý, mở phiên → Giao diện vào cổng tương ứng | Tài khoản active với mật khẩu do chính người dùng đặt; lời mời đã dùng; người dùng đã đăng nhập; nhật ký có dòng auth.invitation_accept |
| TC-IDENTITY-04-AF01 | Luồng phụ | Không gửi phiên bản đồng ý | tài khoản vẫn kích hoạt, giao diện chuyển sang UC-IDENTITY-09 |
| TC-IDENTITY-04-EX01 | Ngoại lệ | Token sai, hết hạn hoặc bị thay | 404 AUTH.INVITATION_INVALID |
| TC-IDENTITY-04-EX02 | Ngoại lệ | Workspace đang tạm ngừng | 403 AUTH.WORKSPACE_INACTIVE; lời mời còn nguyên |
| TC-IDENTITY-04-EX03 | Ngoại lệ | Không còn quyền ở pháp nhân nào | 403 AUTH.NO_ENTERPRISE_ACCESS; lời mời còn nguyên |
| TC-IDENTITY-04-EX04 | Ngoại lệ | Mật khẩu không đạt VR-003 | 422 VALIDATION.INVALID_FIELD |

### UC-IDENTITY-05 · Duy trì và kết thúc phiên làm việc

Điều kiện trước: Người dùng đã đăng nhập; giao diện còn refresh token

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-05-MAIN | Luồng chính | Một request nhận 401 AUTH.TOKEN_EXPIRED hoặc AUTH.TOKEN_STALE → Giao diện gọi POST /api/v1/auth/refresh với refresh token → Hệ thống xoay refresh token, cấp access token mang quyền hiện tại → Giao diện gửi lại request → Khi xong việc, người dùng bấm đăng xuất; giao diện gọi POST /api/v1/auth/logout | Cặp token mới thay cặp cũ, hoặc phiên bị thu hồi sau khi đăng xuất |
| TC-IDENTITY-05-AF01 | Luồng phụ | Hai tab cùng làm mới trong 30 giây | tab gửi sau nhận cặp mới; refresh token tab kia vừa nhận bị thu hồi, tab đó dùng lại sau 30 giây thì cả phiên bị thu hồi (`AUTH.REFRESH_REUSED`). Giao diện phải làm mới một luồng giữa các tab (Web Locks, T-19) |
| TC-IDENTITY-05-AF02 | Luồng phụ | Pháp nhân đang làm việc bị thu hồi | phản hồi có enterprise_changed true, giao diện tải lại ngữ cảnh |
| TC-IDENTITY-05-EX01 | Ngoại lệ | Refresh token cũ bị gửi lại sau 30 giây | 401 AUTH.REFRESH_REUSED, cả phiên bị thu hồi |
| TC-IDENTITY-05-EX02 | Ngoại lệ | Làm mới trong 60 giây cuối trước thời hạn tối đa của phiên | 401 AUTH.SESSION_EXPIRED; sau hạn → 401 AUTH.REFRESH_INVALID |
| TC-IDENTITY-05-EX03 | Ngoại lệ | Phiên đã thu hồi hoặc tài khoản ngừng | 401 AUTH.REFRESH_INVALID; giao diện về trang đăng nhập |
| TC-IDENTITY-05-EX04 | Ngoại lệ | Không còn quyền ở pháp nhân nào | 403 AUTH.NO_ENTERPRISE_ACCESS, cả phiên bị thu hồi |

### UC-IDENTITY-06 · Quản lý vai trò thành viên

Điều kiện trước: MANAGER có quyền ở cả pháp nhân đang làm việc

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-06-MAIN | Luồng chính | Hệ thống tải danh sách qua GET /api/v1/org/users → MANAGER chọn một thành viên cần đổi vai → MANAGER thu hồi quyền hiện tại (DELETE /api/v1/org/users/{user}/grants/{enterprise}) → MANAGER mời lại cùng email với vai mới (POST /api/v1/org/invitations) → Thành viên làm mới token và nhận vai mới | Quyền của thành viên được cấp hoặc thu hồi; token cũ của người đó nhận AUTH.TOKEN_STALE |
| TC-IDENTITY-06-AF01 | Luồng phụ | Khi có T-06, MANAGER đổi vai trong một bước (PATCH /api/v1/org/users/{user}/grants/{enterprise}) | Theo mô tả của nhánh |
| TC-IDENTITY-06-EX01 | Ngoại lệ | Thu hồi người quản lý cuối cùng đang hoạt động | 409 ORG.LAST_MANAGER |
| TC-IDENTITY-06-EX02 | Ngoại lệ | Người gọi không phải MANAGER | 403 AUTH.PERMISSION_DENIED |

### UC-IDENTITY-07 · Đổi mật khẩu khi đang đăng nhập

Điều kiện trước: Người dùng đã đăng nhập và nhớ mật khẩu hiện tại. Chưa có route (T-11, bước B6.8)

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-07-MAIN | Luồng chính | Người dùng nhập mật khẩu hiện tại và mật khẩu mới → Giao diện gọi POST /api/v1/auth/password → Hệ thống kiểm mật khẩu cũ, kiểm VR-003 cho mật khẩu mới, lưu băm mới → Hệ thống thu hồi các phiên khác, giữ phiên hiện tại | Mật khẩu mới có hiệu lực; các phiên khác bị thu hồi |
| TC-IDENTITY-07-EX01 | Ngoại lệ | Mật khẩu hiện tại sai | từ chối và tính vào bộ đếm khoá tạm |
| TC-IDENTITY-07-EX02 | Ngoại lệ | Quá ngưỡng theo IP | 429 AUTH.RATE_LIMITED |

### UC-IDENTITY-08 · Đồng ý chính sách khi nhận lời mời

Điều kiện trước: Hai văn bản bắt buộc đã có phiên bản hiện hành

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-08-MAIN | Luồng chính | Giao diện tải bản hiện hành qua GET /api/v1/auth/policies/current → Người dùng mở và đọc toàn văn từng văn bản (GET /api/v1/auth/policies/{version_id}) → Người dùng tự đánh dấu hai ô đồng ý → Giao diện gửi mã các phiên bản đã đồng ý cùng mật khẩu → Hệ thống kiểm phiên bản là bản hiện hành, ghi tài khoản và sự đồng ý trong cùng giao dịch | Tài khoản active cùng bản ghi đồng ý cách thức register_form, ghi trong cùng giao dịch |
| TC-IDENTITY-08-AF01 | Luồng phụ | Người dùng đổi ngôn ngữ giao diện | toàn văn hiển thị bằng ngôn ngữ mới, các ô đồng ý trở về chưa đánh dấu |
| TC-IDENTITY-08-EX01 | Ngoại lệ | Thiếu văn bản | 422 POLICY.CONSENT_MISSING, không ghi gì |
| TC-IDENTITY-08-EX02 | Ngoại lệ | Chính sách vừa có phiên bản mới | 409 POLICY.VERSION_OUTDATED; giao diện tải bản mới và yêu cầu đồng ý lại |

### UC-IDENTITY-09 · Đồng ý lại khi đăng nhập

Điều kiện trước: Tài khoản hợp lệ, đã đăng nhập

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-09-MAIN | Luồng chính | Giao diện lấy danh sách còn thiếu qua GET /api/v1/auth/policies/pending → Giao diện hiện điều đã thay đổi và toàn văn → Người dùng đánh dấu từng ô → Giao diện gọi POST /api/v1/auth/policies/consent → Người dùng dùng tiếp hệ thống | Có bản ghi đồng ý cho bản hiện hành (first_login hoặc reconsent); mọi route mở lại ở request kế tiếp |
| TC-IDENTITY-09-AF01 | Luồng phụ | Người dùng không đồng ý | giao diện gọi POST /api/v1/auth/logout; tài khoản giữ nguyên, chưa dùng được |
| TC-IDENTITY-09-EX01 | Ngoại lệ | Gửi thiếu một văn bản bắt buộc | 422 POLICY.CONSENT_MISSING, không ghi gì |
| TC-IDENTITY-09-EX02 | Ngoại lệ | Phiên bản vừa bị thay | 409 POLICY.VERSION_OUTDATED |
| TC-IDENTITY-09-EX03 | Ngoại lệ | Văn bản không áp cho loại tài khoản | 422 POLICY.NOT_APPLICABLE |

### UC-IDENTITY-10 · Bật MFA cho tài khoản

Điều kiện trước: Đã đăng nhập, đã đồng ý chính sách; có ứng dụng xác thực TOTP

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-10-MAIN | Luồng chính | Người dùng nhập lại mật khẩu → Giao diện gọi POST /api/v1/auth/mfa/enroll và nhận bí mật cùng otpauth_uri để hiện mã QR → Người dùng quét mã và nhập mã đầu tiên → Giao diện gọi POST /api/v1/auth/mfa/confirm → Giao diện làm mới token để nhận token mang cờ đã qua MFA | Bí mật TOTP được lưu mã hoá; phiên hiện tại được tính là đã qua MFA từ lần làm mới token kế tiếp; nhật ký có auth.mfa_begin và auth.mfa_enable |
| TC-IDENTITY-10-EX01 | Ngoại lệ | Mật khẩu sai | 403 AUTH.PASSWORD_INCORRECT, tính vào bộ đếm khoá tạm |
| TC-IDENTITY-10-EX02 | Ngoại lệ | Đã bật MFA | 409 AUTH.MFA_ALREADY_ENABLED |
| TC-IDENTITY-10-EX03 | Ngoại lệ | Mã sai hoặc đã dùng | 422 AUTH.MFA_INVALID |
| TC-IDENTITY-10-EX04 | Ngoại lệ | Xác nhận khi chưa bắt đầu | 409 AUTH.MFA_NOT_STARTED |

### UC-IDENTITY-11 · Đổi pháp nhân làm việc

Điều kiện trước: Người dùng có quyền ở nhiều pháp nhân đang hoạt động

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-11-MAIN | Luồng chính | Giao diện lấy danh sách pháp nhân được cấp quyền từ GET /api/v1/auth/me → Người dùng chọn pháp nhân → Giao diện gọi POST /api/v1/auth/switch-enterprise → Hệ thống kiểm quyền, cập nhật phiên, cấp access token mới → Giao diện tải lại dữ liệu theo pháp nhân mới | Phiên chuyển sang pháp nhân mới; access token mới mang vai ở pháp nhân đó; nhật ký có auth.switch_enterprise |
| TC-IDENTITY-11-EX01 | Ngoại lệ | Pháp nhân không được cấp quyền | 403 AUTH.ENTERPRISE_NOT_GRANTED, ghi nhật ký kết quả denied |
| TC-IDENTITY-11-EX02 | Ngoại lệ | Phiên vừa bị thu hồi | 401 AUTH.SESSION_REVOKED |
