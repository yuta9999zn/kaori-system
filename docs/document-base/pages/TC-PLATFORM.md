---
code: TC-PLATFORM
title: "Ca kiểm thử: Quản trị nền tảng"
doc_type: test
version: 0.3.0
status: in_review
updated: 2026-11-25
source: docs/source/templates/tc.md + docs/source/data/modules/PLATFORM.json
hash: sha256:d417f4c64e0a31005b3539f38f67636dd251a1bb92d2cf56a179bbfdc448c7c5
---

# Ca kiểm thử: Quản trị nền tảng

| Mục | Nội dung |
|---|---|
| Phân hệ | Quản trị nền tảng (PLATFORM) |
| Tài liệu liên quan | [TEST](TEST.md) · [PRD-PLATFORM](PRD-PLATFORM.md) · [RTM](RTM.md) |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

### UC-PLATFORM-01 · Đăng nhập cổng nền tảng

Điều kiện trước: Tài khoản nhân viên active, đã bật MFA

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-01-MAIN | Luồng chính | Nhân viên nhập email và mật khẩu → Giao diện gọi POST /api/v1/auth/platform/login, nhận status mfa_required và phiếu MFA → Nhân viên nhập mã TOTP 6 chữ số → Giao diện gọi POST /api/v1/auth/mfa/verify, nhận cặp token → Giao diện vào cổng nền tảng, hiện menu theo vai (BASE 12.4) | Có phiên mới đã qua MFA; nhật ký có dòng auth.login thành công kèm mfa true |
| TC-PLATFORM-01-AF01 | Luồng phụ | Tài khoản chưa bật MFA | nhận token nhưng mọi route quản trị trả 403 AUTH.MFA_REQUIRED; giao diện chuyển sang UC-PLATFORM-02 |
| TC-PLATFORM-01-AF02 | Luồng phụ | Chưa đồng ý chính sách | đồng ý trước (UC-IDENTITY-09) |
| TC-PLATFORM-01-EX01 | Ngoại lệ | Sai email, mật khẩu, tài khoản khoá tạm hoặc bị vô hiệu | 401 AUTH.INVALID_CREDENTIALS |
| TC-PLATFORM-01-EX02 | Ngoại lệ | Mã MFA sai hoặc phiếu quá 5 phút | 401 AUTH.MFA_INVALID hoặc AUTH.TOKEN_EXPIRED |

### UC-PLATFORM-02 · Bật MFA cho tài khoản nhân viên

Điều kiện trước: Nhân viên đã đặt mật khẩu bằng lời mời, có ứng dụng xác thực

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-02-MAIN | Luồng chính | Nhân viên nhập lại mật khẩu; giao diện gọi POST /api/v1/auth/mfa/enroll → Nhân viên quét mã QR từ otpauth_uri và nhập mã đầu tiên → Giao diện gọi POST /api/v1/auth/mfa/confirm → Giao diện gọi POST /api/v1/auth/refresh để nhận token mang cờ đã qua MFA | MFA bật; sau khi làm mới token, phiên được tính là đã qua MFA |
| TC-PLATFORM-02-EX01 | Ngoại lệ | Mật khẩu sai | 403 AUTH.PASSWORD_INCORRECT |
| TC-PLATFORM-02-EX02 | Ngoại lệ | Mã sai | 422 AUTH.MFA_INVALID |

### UC-PLATFORM-03 · Dựng cơ cấu doanh nghiệp

Điều kiện trước: Nhân viên đã đăng nhập và qua MFA

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-03-MAIN | Luồng chính | Nhân viên tạo workspace (POST /api/v1/platform/workspaces) → Nhân viên tạo pháp nhân chính kèm trụ sở (POST /api/v1/platform/workspaces/{ws}/enterprises) → Nhân viên tạo công ty con nếu có, chỉ pháp nhân mẹ → Nhân viên thêm chi nhánh và phòng ban cho từng pháp nhân (POST /api/v1/platform/enterprises/{ent}/branches, /departments) | Có workspace active, các pháp nhân (mỗi pháp nhân có trụ sở), chi nhánh, phòng ban; nhật ký có platform.workspace_create, platform.enterprise_create, platform.branch_create, platform.department_create |
| TC-PLATFORM-03-AF01 | Luồng phụ | ADMIN tạo workspace | tự được gán vào workspace đó |
| TC-PLATFORM-03-AF02 | Luồng phụ | Gửi lại cùng Idempotency-Key và cùng nội dung | nhận lại kết quả cũ, không tạo trùng |
| TC-PLATFORM-03-EX01 | Ngoại lệ | Pháp nhân mẹ thuộc workspace khác | 422 ENTERPRISE.PARENT_INVALID |
| TC-PLATFORM-03-EX02 | Ngoại lệ | Phòng ban cha hoặc chi nhánh không thuộc pháp nhân | 422 ORG.DEPARTMENT_INVALID |
| TC-PLATFORM-03-EX03 | Ngoại lệ | Vai SUPPORT hoặc CSM | 403 AUTH.PERMISSION_DENIED |
| TC-PLATFORM-03-EX04 | Ngoại lệ | Workspace không được gán | 404 WORKSPACE.NOT_FOUND |

### UC-PLATFORM-04 · Đình chỉ hoặc đóng workspace

Điều kiện trước: Chưa có route (T-02, bước B6.3)

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-04-MAIN | Luồng chính | Nhân viên mở chi tiết workspace (GET /api/v1/platform/workspaces/{ws}) → Nhân viên chọn đình chỉ hoặc đóng → Giao diện gọi PATCH /api/v1/platform/workspaces/{ws} → Hệ thống đổi trạng thái và ghi kiểm toán | Workspace ở trạng thái suspended hoặc closed; phiên của người dùng bị cắt ở request kế tiếp; dữ liệu giữ nguyên |
| TC-PLATFORM-04-AF01 | Luồng phụ | Kích hoạt lại workspace đã đình chỉ | Theo mô tả của nhánh |
| TC-PLATFORM-04-EX01 | Ngoại lệ | Vai SUPPORT hoặc CSM | 403 AUTH.PERMISSION_DENIED |

### UC-PLATFORM-05 · Mời người quản lý đầu tiên

Điều kiện trước: Nhân viên được gán workspace (D9); pháp nhân đang hoạt động và chưa có người quản lý đang hoạt động, kể cả quản lý chi nhánh (D21)

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-05-MAIN | Luồng chính | Nhân viên nhập email, tên, chọn vai MANAGER và pháp nhân → Giao diện gọi POST /api/v1/platform/workspaces/{ws}/invitations → Hệ thống tạo tài khoản chờ, cấp quyền, trả token một lần → Nhân viên chuyển token cho người quản lý (chưa có kênh thư) → Từ đây mọi lời mời do người quản lý bên khách làm (UC-ORG-04) | Người quản lý có tài khoản chờ, quyền MANAGER ở cả pháp nhân và một token lời mời sống 7 ngày; lời mời người quản lý đầu tiên trước đó (nếu có) bị thay; nhật ký có org.user_invite |
| TC-PLATFORM-05-AF01 | Luồng phụ | Token hết hạn hoặc thất lạc | POST /api/v1/platform/users/{user}/invitation phát token mới, token cũ hết hiệu lực |
| TC-PLATFORM-05-AF02 | Luồng phụ | Email là tài khoản đang hoạt động trong workspace (ví dụ người quản lý công ty mẹ) | chỉ cấp quyền MANAGER, không token; nhật ký có platform.first_manager_grant (D22) |
| TC-PLATFORM-05-EX01 | Ngoại lệ | Email thuộc workspace khác | 409 USER.EMAIL_UNAVAILABLE |
| TC-PLATFORM-05-EX02 | Ngoại lệ | Người đó đã có quyền ở pháp nhân | 409 ORG.ALREADY_GRANTED |
| TC-PLATFORM-05-EX03 | Ngoại lệ | Phát lại cho tài khoản không còn ở trạng thái chờ | 409 USER.ALREADY_ACTIVE |
| TC-PLATFORM-05-EX04 | Ngoại lệ | Vai SUPPORT | 403 AUTH.PERMISSION_DENIED |
| TC-PLATFORM-05-EX05 | Ngoại lệ | Vai khác MANAGER | 422 PLATFORM.ROLE_NOT_ALLOWED; pháp nhân đã có người quản lý đang hoạt động, hoặc email là tài khoản đang chờ → 409 PLATFORM.FIRST_MANAGER_ONLY (D21) |
| TC-PLATFORM-05-EX06 | Ngoại lệ | Người được mời nhận lời mời sau khi pháp nhân đã có người quản lý | 409 AUTH.INVITATION_SUPERSEDED, quyền ở pháp nhân đó và lời mời bị thu hồi |

### UC-PLATFORM-06 · Mời và gán nhân viên Kaori

Điều kiện trước: SUPER_ADMIN đã đăng nhập và qua MFA

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-06-MAIN | Luồng chính | SUPER_ADMIN nhập email, tên, chọn vai và các workspace được gán → Giao diện gọi POST /api/v1/platform/admins/invitations → Hệ thống tạo tài khoản chờ, gán workspace, trả token một lần → Nhân viên mới nhận lời mời và bật MFA (UC-IDENTITY-04, UC-PLATFORM-02) → Về sau SUPER_ADMIN gán thêm hoặc bỏ gán workspace (POST, DELETE /api/v1/platform/admins/{admin}/workspaces) | Có tài khoản nhân viên chờ kèm token lời mời, hoặc phân công workspace đã đổi; nhật ký có platform.admin_invite, platform.admin_assign hoặc platform.admin_unassign |
| TC-PLATFORM-06-AF01 | Luồng phụ | Nhân viên chưa nhận lời mời | POST /api/v1/platform/admins/{admin}/invitation phát lại |
| TC-PLATFORM-06-EX01 | Ngoại lệ | Mời SUPER_ADMIN kèm danh sách workspace | 422 PLATFORM.ASSIGNMENT_INVALID |
| TC-PLATFORM-06-EX02 | Ngoại lệ | Nhân viên không có | 404 PLATFORM.ADMIN_NOT_FOUND |
| TC-PLATFORM-06-EX03 | Ngoại lệ | Bỏ gán một gán không có | 404 PLATFORM.ASSIGNMENT_NOT_FOUND |
| TC-PLATFORM-06-EX04 | Ngoại lệ | Gán vào workspace không tồn tại | 404 WORKSPACE.NOT_FOUND |

### UC-PLATFORM-08 · Thu hồi phiên đăng nhập

Điều kiện trước: Chưa có route (T-05, bước B6.8)

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-08-MAIN | Luồng chính | Giao diện liệt kê các phiên đang mở (GET /api/v1/auth/sessions) → Nhân viên chọn một phiên hoặc thu hồi mọi phiên khác → Hệ thống thu hồi phiên thuộc đúng chủ thể | Phiên được chọn bị thu hồi; request tiếp theo dùng phiên đó nhận 401 AUTH.SESSION_REVOKED |
| TC-PLATFORM-08-EX01 | Ngoại lệ | Mã phiên không thuộc chủ thể | không tìm thấy, không thu hồi |

### UC-PLATFORM-10 · Tạo SUPER_ADMIN đầu tiên

Điều kiện trước: Chưa có SUPER_ADMIN nào đang hoạt động

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-10-MAIN | Luồng chính | Người vận hành chạy kaori-server bootstrap-admin <email> <tên> (thêm --token-file khi không chạy trong terminal) → Lệnh tạo SUPER_ADMIN ở trạng thái chờ và giao token lời mời sống 1 giờ → SUPER_ADMIN nhận lời mời, đặt mật khẩu (POST /api/v1/auth/invitations/accept) → SUPER_ADMIN bật MFA và làm mới token (UC-PLATFORM-02) → SUPER_ADMIN phát hành chính sách rồi tự đồng ý (UC-PLATFORM-11) | Có một SUPER_ADMIN active đã bật MFA; nhật ký có platform.bootstrap |
| TC-PLATFORM-10-AF01 | Luồng phụ | Token thất lạc hoặc hết hạn | chạy lại lệnh; cùng email thì nhận token mới |
| TC-PLATFORM-10-EX01 | Ngoại lệ | Đã có SUPER_ADMIN hoạt động | lệnh dừng với PLATFORM.ALREADY_BOOTSTRAPPED |
| TC-PLATFORM-10-EX02 | Ngoại lệ | Không chạy trong terminal mà thiếu --token-file | lệnh dừng, không in token |

### UC-PLATFORM-11 · Phát hành phiên bản chính sách

Điều kiện trước: SUPER_ADMIN đã đăng nhập và qua MFA

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-11-MAIN | Luồng chính | SUPER_ADMIN nhập nội dung từng văn bản, số phiên bản, ngôn ngữ, tóm tắt thay đổi → SUPER_ADMIN chọn đổi nghĩa (bắt đồng ý lại) hay chỉ sửa câu chữ → Giao diện gửi mọi văn bản trong một request POST /api/v1/platform/policies/versions → Hệ thống ghi các phiên bản trong một giao dịch → SUPER_ADMIN tự đồng ý bản mới (UC-IDENTITY-09) | Có phiên bản mới (chỉ ghi thêm) kèm băm nội dung; nếu requires_reconsent thì mọi token chỉ gọi được route chính sách cho tới khi chủ tài khoản đồng ý; nhật ký có policy.publish |
| TC-PLATFORM-11-AF01 | Luồng phụ | Ngày hiệu lực ở tương lai | phiên bản chỉ thành hiện hành từ ngày đó |
| TC-PLATFORM-11-EX01 | Ngoại lệ | Mã văn bản không có | 404 POLICY.DOCUMENT_NOT_FOUND |
| TC-PLATFORM-11-EX02 | Ngoại lệ | Danh sách rỗng | 422 POLICY.NOTHING_TO_PUBLISH |

### UC-PLATFORM-12 · Đặt lại mật khẩu cho người dùng

Điều kiện trước: Tài khoản active, đã bật MFA; nhân viên được gán workspace của người dùng

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-12-MAIN | Luồng chính | Nhân viên xác minh danh tính ngoài hệ thống → Nhân viên tra mã người dùng (danh sách người dùng: T-01, chưa có) → Giao diện gọi POST /api/v1/platform/users/{user}/password-reset → Nhân viên chuyển token cho người dùng; người dùng làm tiếp UC-IDENTITY-03 | Có token đặt lại sống 1 giờ; nhật ký có platform.password_reset cho mỗi pháp nhân của người dùng |
| TC-PLATFORM-12-EX01 | Ngoại lệ | Chưa bật MFA | 409 USER.MFA_REQUIRED_FOR_RESET |
| TC-PLATFORM-12-EX02 | Ngoại lệ | Chưa nhận lời mời | 409 USER.NOT_ACTIVE |
| TC-PLATFORM-12-EX03 | Ngoại lệ | Ngoài workspace được gán | 404 USER.NOT_FOUND |
| TC-PLATFORM-12-EX04 | Ngoại lệ | Vai CSM | 403 AUTH.PERMISSION_DENIED |
| TC-PLATFORM-12-EX05 | Ngoại lệ | Người dùng mất cả điện thoại lẫn mật khẩu | đặt lại mật khẩu không giúp được vì vẫn cần mã MFA; dùng quy trình full_reset (D19, FR-PLATFORM-042, chưa có) |

### UC-PLATFORM-13 · Xử lý hàng đợi việc lỗi

Điều kiện trước: Tiến trình dùng hàng đợi trong Postgres

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-PLATFORM-13-MAIN | Luồng chính | Giao diện gọi GET /api/v1/platform/queue → SUPER_ADMIN đọc lý do lỗi (mã lỗi và error_id) và tra nguyên nhân trong log → Sau khi sửa nguyên nhân, SUPER_ADMIN giao lại việc (POST /api/v1/platform/queue/dead/{job}/requeue) → Việc không cần nữa thì bỏ (DELETE /api/v1/platform/queue/dead/{job}) | Việc lỗi được giao lại với lượt thử mới hoặc bị bỏ hẳn; nhật ký ghi tenant, loại việc, số lần thử |
| TC-PLATFORM-13-EX01 | Ngoại lệ | Việc không còn trong hàng đợi lỗi | 404 QUEUE.DEAD_JOB_NOT_FOUND |
| TC-PLATFORM-13-EX02 | Ngoại lệ | Vai khác SUPER_ADMIN | 403 AUTH.PERMISSION_DENIED |
