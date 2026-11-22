---
code: PRD-PLATFORM
title: "Yêu cầu sản phẩm: Quản trị nền tảng"
doc_type: prd
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/prd.md + docs/source/data/modules/PLATFORM.json
hash: sha256:0b913c98281a6eb6a6cc27131e0e20998215c1f4d95a1dea72708c57b1670713
---

# Yêu cầu sản phẩm: Quản trị nền tảng

| Mục | Nội dung |
|---|---|
| Phân hệ | Quản trị nền tảng (PLATFORM) |
| Tài liệu liên quan | [FDD-PLATFORM](FDD-PLATFORM.md) · [SRD-PLATFORM](SRD-PLATFORM.md) · [RTM](RTM.md) |

## 1. Mô tả

Cổng /platform dành cho nhân viên Kaori: đăng nhập có MFA, tạo và quản lý workspace của khách hàng, cấp activation key, quản lý tài khoản admin, theo dõi billing và quota, quản lý phiên đăng nhập và tinh chỉnh tham số AI của nền tảng.

## 2. Danh sách tính năng

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-PLATFORM-001 | **Đăng nhập riêng cho platform admin** | Hệ thống phải xác thực platform admin qua POST /auth/platform/login trên bảng platform_admins, tạo một phiên trong admin_sessions và cấp token mang token_kind=platform cùng session_id. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/PlatformAuthController.java` |
| FR-PLATFORM-002 | **Bước hai MFA khi đăng nhập** | Hệ thống phải trả mfa_challenge_token thay cho phiên khi admin đã bật MFA, và chỉ tạo phiên sau khi POST /auth/platform/mfa/verify nhận đúng mã TOTP 6 chữ số. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/PlatformAuthService.java` |
| FR-PLATFORM-003 | **Bật MFA TOTP cho admin** | Hệ thống phải sinh secret TOTP cùng otpauth URL, và chỉ bật MFA sau khi admin xác minh một mã đúng; sau 5 lần sai phải khoá xác minh 900 giây và trả mã 423. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/PlatformSecurityController.java` |
| FR-PLATFORM-004 | **Bắt buộc MFA với SUPER_ADMIN** | Hệ thống phải từ chối phiên của SUPER_ADMIN chưa bật MFA (FR-PLT-02); mã nguồn hiện chỉ hỏi MFA khi admin đã tự bật, tài khoản mới mời có mfa_enabled=false vẫn đăng nhập được. | Must | Chưa có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/PlatformAdminService.java` |
| FR-PLATFORM-005 | **Xem và thu hồi phiên đăng nhập** | Hệ thống phải cho admin liệt kê các phiên đang hoạt động của mình, thu hồi một phiên và thu hồi mọi phiên khác ngoài phiên hiện tại. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/PlatformSecurityController.java` |
| FR-PLATFORM-006 | **Phiên tự hết hạn** | Hệ thống phải tự thu hồi phiên admin không hoạt động quá 1800 giây hoặc tồn tại quá 86400 giây, và trả 401 cho request dùng phiên đã thu hồi. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/SessionValidator.java` |
| FR-PLATFORM-007 | **Làm mới token platform có xoay vòng** | Hệ thống phải cấp cặp token mới qua POST /auth/platform/refresh khi phiên còn sống, và trả mã AUTH.TOKEN_REPLAYED khi cùng một refresh token được dùng lần thứ hai. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/PlatformAuthController.java` |
| FR-PLATFORM-008 | **Chặn API platform theo vai trò** | Hệ thống phải trả 403 cho mọi request tới /api/v1/platform/** khi vai trò không thuộc SUPER_ADMIN, ADMIN, SUPPORT hoặc token không có token_kind=platform. | Must | Đã có | `services/api-gateway/src/main/java/com/kaorisystem/gateway/filter/JwtAuthFilter.java` |
| FR-PLATFORM-009 | **Tạo và liệt kê workspace** | Hệ thống phải cho tạo workspace với name, plan_code, industry và liệt kê workspace theo cursor với limit tối đa 500. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/WorkspaceController.java` |
| FR-PLATFORM-010 | **Sửa và ngừng workspace** | Hệ thống phải cho đổi tên, gói cước, trạng thái của workspace, và xử lý lệnh xoá bằng cách chuyển trạng thái sang inactive thay vì xoá dữ liệu. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/WorkspaceService.java` |
| FR-PLATFORM-011 | **Quản lý thành viên workspace** | Hệ thống phải cho admin liệt kê, mời, đổi vai trò và gỡ người dùng doanh nghiệp của một workspace; giao diện hiện có liệt kê, mời và gỡ, chưa có thao tác đổi vai trò. | Should | Một phần | `services/auth-service/src/main/java/com/kaorisystem/auth/service/WorkspaceMemberService.java` |
| FR-PLATFORM-012 | **Sinh và thu hồi activation key** | Hệ thống phải sinh key dạng KAORI-XXXXXXXX-XXXXXXXX-XXXXXXXX-XXXXXXXX, trả key gốc đúng một lần, chỉ lưu băm SHA-256, và cho thu hồi key theo workspace. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/PlatformKeyService.java` |
| FR-PLATFORM-013 | **Nhật ký audit của workspace** | Hệ thống phải ghi sự kiện mời, đổi vai trò, gỡ thành viên, sinh và thu hồi key vào workspace_audit_log và cho xem theo cursor. | Should | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/WorkspaceKeyService.java` |
| FR-PLATFORM-014 | **Billing theo từng workspace** | Hệ thống phải trả tóm tắt mức dùng, hạn mức, overage và trạng thái của workspace trong tháng qua GET /api/v1/platform/workspaces/{id}/billing. | Should | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/WorkspaceController.java` |
| FR-PLATFORM-015 | **Mời và quản lý platform admin** | Hệ thống phải cho liệt kê, xem, mời admin mới với vai trò SUPER_ADMIN, ADMIN hoặc SUPPORT, đổi tên, đổi vai trò và bật tắt trạng thái hoạt động. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/PlatformAdminController.java` |
| FR-PLATFORM-016 | **Admin đặt mật khẩu qua email** | Hệ thống phải cho admin được mời hoặc được reset đặt mật khẩu qua liên kết email; hiện token được ghi vào platform_admin_password_resets và email được gửi, nhưng không có endpoint nào tiêu thụ token này. | Must | Một phần | `services/auth-service/src/main/java/com/kaorisystem/auth/service/PlatformAdminService.java` |
| FR-PLATFORM-017 | **Tổng quan billing nền tảng** | Hệ thống phải trả số liệu billing tổng hợp của tháng hiện tại cho toàn nền tảng qua GET /api/v1/platform/billing/overview. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/PlatformBillingController.java` |
| FR-PLATFORM-018 | **Danh sách quota theo doanh nghiệp** | Hệ thống phải liệt kê mức dùng của từng doanh nghiệp theo cursor, lọc được theo plan và status, và cho xem chi tiết một doanh nghiệp. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/PlatformBillingService.java` |
| FR-PLATFORM-019 | **Xuất CSV billing** | Hệ thống phải xuất billing của một tháng thành tệp CSV UTF-8 có BOM, xuống dòng CRLF, tên tệp kaori-billing-<tháng>.csv, lọc được theo plan và status. | Should | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/PlatformBillingController.java` |
| FR-PLATFORM-020 | **Chạy tổng hợp billing thủ công** | Hệ thống phải cho chạy ngay phép tổng hợp billing hằng ngày qua POST /api/v1/platform/billing/aggregate-now và trả 409 khi một lượt khác đang chạy; chưa có nút trên giao diện. | Could | Một phần | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/PlatformBillingController.java` |
| FR-PLATFORM-021 | **Bảng số liệu nền tảng** | Hệ thống phải trả tổng số workspace, workspace active, người dùng, lượt chạy, lượt chạy hôm nay và trạng thái Ollama; hai trường kafka_lag và p95_latency_ms hiện là giá trị cố định. | Should | Một phần | `services/auth-service/src/main/java/com/kaorisystem/auth/service/PlatformStatsService.java` |
| FR-PLATFORM-022 | **Tinh chỉnh tham số AI** | Hệ thống phải cho SUPER_ADMIN hoặc ADMIN xem và sửa từng tham số trong platform_ai_config, kiểm tra kiểu và khoảng giá trị khai báo trên chính dòng tham số. | Should | Đã có | `PATCH /platform/llm/config/{config_key}` |
| FR-PLATFORM-023 | **Ghi audit hành động của admin** | Hệ thống phải ghi sự kiện bật MFA, xác minh MFA, thách thức MFA khi đăng nhập và thu hồi phiên vào platform_admin_audit_log; chưa có endpoint hay màn hình để đọc nhật ký này. | Should | Một phần | `services/auth-service/src/main/java/com/kaorisystem/auth/service/PlatformAdminAuditService.java` |
| FR-PLATFORM-024 | **Cấu hình gói cước** | Hệ thống phải cho tạo và sửa gói cước mà vẫn giữ lịch sử (FR-PLT-06); mã nguồn chỉ đọc bảng subscription_plans, không có API ghi. | Could | Chưa có | `docs/ba/2.2_FRD_Functional_Requirements_Document.md` |
| FR-PLATFORM-025 | **Theo dõi chuyển đổi pilot** | Hệ thống phải hiện danh sách khách pilot, nhắc ngày 25, đề nghị nâng cấp ngày 30 và nâng cấp một bước (FR-PLT-04); chưa có API hay màn hình. | Could | Chưa có | `docs/ba/2.2_FRD_Functional_Requirements_Document.md` |
| FR-PLATFORM-026 | **Phát hành phiên bản chính sách** | Hệ thống phải cho SUPER_ADMIN phát hành phiên bản mới của một văn bản chính sách, kèm tóm tắt thay đổi và lựa chọn có bắt đồng ý lại hay không; phiên bản đã phát hành không sửa được. | Must | Chưa có | `docs/source/pages/spec/SRS-CONSENT.md` |
| FR-PLATFORM-027 | **Xuất bằng chứng đồng ý** | Hệ thống phải cho nhân viên Kaori có thẩm quyền xuất bằng chứng đồng ý của một người dùng khi có yêu cầu hợp lệ. | Should | Chưa có | `docs/source/pages/spec/SRS-CONSENT.md` |
## 3. User story

| Mã | User story | Use case |
|---|---|---|
| US-PLATFORM-01 | Là **SUPER_ADMIN, ADMIN, SUPPORT**, tôi muốn Vào được cổng /platform với một phiên có thể thu hồi. | UC-PLATFORM-01 |
| US-PLATFORM-02 | Là **SUPER_ADMIN, ADMIN, SUPPORT**, tôi muốn Tài khoản của mình yêu cầu mã TOTP ở các lần đăng nhập sau. | UC-PLATFORM-02 |
| US-PLATFORM-03 | Là **SUPER_ADMIN, ADMIN**, tôi muốn Khách hàng mới có workspace và một key để tự kích hoạt. | UC-PLATFORM-03 |
| US-PLATFORM-04 | Là **SUPER_ADMIN, ADMIN**, tôi muốn Thông tin và trạng thái workspace khớp với hợp đồng hiện tại của khách hàng. | UC-PLATFORM-04 |
| US-PLATFORM-05 | Là **SUPER_ADMIN, ADMIN**, tôi muốn Hỗ trợ khách hàng thêm hoặc gỡ người dùng khi họ không tự làm được. | UC-PLATFORM-05 |
| US-PLATFORM-06 | Là **SUPER_ADMIN**, tôi muốn Đúng người trong đội Kaori có tài khoản admin với đúng vai trò. | UC-PLATFORM-06 |
| US-PLATFORM-07 | Là **SUPER_ADMIN, ADMIN, SUPPORT**, tôi muốn Biết doanh nghiệp nào sắp chạm hoặc đã vượt hạn mức và có số liệu để tính phí. | UC-PLATFORM-07 |
| US-PLATFORM-08 | Là **SUPER_ADMIN, ADMIN, SUPPORT**, tôi muốn Chấm dứt phiên trên thiết bị không còn dùng hoặc đáng ngờ. | UC-PLATFORM-08 |
| US-PLATFORM-09 | Là **SUPER_ADMIN, ADMIN**, tôi muốn Đổi một ngưỡng AI dùng chung mà không phải triển khai lại. | UC-PLATFORM-09 |
## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [TC-PLATFORM](TC-PLATFORM.md) sinh từ chính các luồng này.

### UC-PLATFORM-01 · Đăng nhập cổng platform

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Vào được cổng /platform với một phiên có thể thu hồi |
| Kích hoạt | Admin mở /platform/login |
| Điều kiện trước | Tài khoản tồn tại trong platform_admins và đang hoạt động |
| Kết quả sau | Có một dòng admin_sessions mới; trình duyệt giữ access token và refresh token loại platform |
| Yêu cầu | FR-PLATFORM-001, FR-PLATFORM-002, FR-PLATFORM-008 |
| Màn hình | `/platform/login`, `/platform/login/mfa` |

**Luồng chính**

1. Admin nhập email và mật khẩu
2. Hệ thống kiểm tra email không bị khoá và đối chiếu mật khẩu
3. Tài khoản chưa bật MFA: hệ thống tạo phiên và trả cặp token
4. Giao diện lưu token và chuyển tới /platform

**Luồng phụ**

- AF-01: Tài khoản đã bật MFA → hệ thống trả mfa_challenge_token, giao diện chuyển tới /platform/login/mfa
- AF-02: Admin nhập đúng mã TOTP 6 chữ số → hệ thống đánh dấu challenge đã dùng, tạo phiên và trả cặp token

**Luồng ngoại lệ**

- EX-01: Sai email, sai mật khẩu hoặc tài khoản đã bị vô hiệu hoá → 401 AUTH.INVALID_CREDENTIALS với cùng một thông báo
- EX-02: Đủ 5 lần sai → 423 kèm lockout_remaining_seconds
- EX-03: Challenge quá 5 phút → 401 AUTH.MFA_CHALLENGE_EXPIRED, giao diện đưa về trang đăng nhập
- EX-04: Mã TOTP sai → 401 AUTH.MFA_INVALID_CODE; sai đủ 5 lần thì challenge bị đóng

### UC-PLATFORM-02 · Bật MFA cho tài khoản admin

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Tài khoản của mình yêu cầu mã TOTP ở các lần đăng nhập sau |
| Kích hoạt | Admin mở /platform/security/mfa và bấm bật MFA |
| Điều kiện trước | Admin đã đăng nhập; có ứng dụng xác thực TOTP |
| Kết quả sau | mfa_enabled của admin là true; sự kiện được ghi vào platform_admin_audit_log |
| Yêu cầu | FR-PLATFORM-003, FR-PLATFORM-004, FR-PLATFORM-023 |
| Màn hình | `/platform/security/mfa` |

**Luồng chính**

1. Admin bấm bật MFA
2. Hệ thống sinh secret, lưu dạng mã hoá và trả secret cùng otpauth URL
3. Admin thêm tài khoản vào ứng dụng xác thực và nhập mã 6 chữ số
4. Hệ thống kiểm tra mã và bật MFA cho tài khoản

**Luồng phụ**

- AF-01: Admin rời trang trước khi xác minh → secret đã lưu nhưng MFA chưa bật, lần đăng nhập sau chưa bị hỏi mã

**Luồng ngoại lệ**

- EX-01: Gọi xác minh khi chưa khởi tạo → 409 mfa-not-initiated
- EX-02: Mã sai hoặc hết hạn → 400 invalid-code
- EX-03: Sai đủ 5 lần → 423 kèm lockout_remaining_seconds, khoá xác minh 900 giây

### UC-PLATFORM-03 · Tạo workspace và cấp activation key

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN |
| Mục tiêu | Khách hàng mới có workspace và một key để tự kích hoạt |
| Kích hoạt | Admin mở /platform/workspaces/new |
| Điều kiện trước | Admin đã đăng nhập; gói cước cần gán đã có trong subscription_plans |
| Kết quả sau | Có workspace trạng thái active, bản ghi doanh nghiệp gắn với workspace (khi có ngành) và một activation key chưa dùng |
| Yêu cầu | FR-PLATFORM-009, FR-PLATFORM-012, FR-PLATFORM-013 |
| Màn hình | `/platform/workspaces/new`, `/platform/workspaces/[id]`, `/platform/workspaces/[id]/keys` |

**Luồng chính**

1. Admin nhập tên workspace, chọn gói cước và nhập ngành
2. Hệ thống kiểm tra plan_code, lưu workspace và tạo bản ghi doanh nghiệp
3. Giao diện chuyển tới trang tổng quan của workspace
4. Admin mở tab key, nhập nhãn tuỳ chọn và bấm sinh key
5. Hệ thống trả key gốc một lần và ghi sự kiện key.generated
6. Admin sao chép key và gửi cho khách hàng qua kênh ngoài hệ thống

**Luồng phụ**

- AF-01: Admin thu hồi một key chưa dùng trên cùng tab; hệ thống kiểm tra key thuộc đúng workspace trên đường dẫn
- AF-02: Admin bỏ trống ngành → workspace được tạo nhưng chưa có bản ghi doanh nghiệp

**Luồng ngoại lệ**

- EX-01: plan_code không tồn tại → 400 invalid-plan-code
- EX-02: Sinh quá 20 key trong một giờ cho cùng workspace → 429 rate-limit-exceeded
- EX-03: Thu hồi key không thuộc workspace hoặc đã thu hồi → 404 key-not-found

### UC-PLATFORM-04 · Cập nhật hoặc ngừng workspace

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN |
| Mục tiêu | Thông tin và trạng thái workspace khớp với hợp đồng hiện tại của khách hàng |
| Kích hoạt | Admin mở /platform/workspaces/[id]/edit |
| Điều kiện trước | Workspace tồn tại |
| Kết quả sau | Tên, gói cước hoặc trạng thái của workspace được cập nhật |
| Yêu cầu | FR-PLATFORM-010 |
| Màn hình | `/platform/workspaces`, `/platform/workspaces/[id]/edit` |

**Luồng chính**

1. Hệ thống tải thông tin workspace
2. Admin sửa tên, gói cước hoặc trạng thái và bấm lưu
3. Hệ thống kiểm tra plan_code và trạng thái hợp lệ rồi lưu
4. Giao diện quay về trang tổng quan của workspace

**Luồng phụ**

- AF-01: Admin bấm xoá → hệ thống chuyển trạng thái sang inactive và giao diện quay về danh sách workspace

**Luồng ngoại lệ**

- EX-01: Workspace không tồn tại → 404 workspace-not-found
- EX-02: Request không có trường nào → 400 Empty update
- EX-03: plan_code không tồn tại → 400 invalid-plan-code

### UC-PLATFORM-05 · Quản lý thành viên workspace

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN |
| Mục tiêu | Hỗ trợ khách hàng thêm hoặc gỡ người dùng khi họ không tự làm được |
| Kích hoạt | Admin mở /platform/workspaces/[id]/members |
| Điều kiện trước | Workspace đã có bản ghi doanh nghiệp |
| Kết quả sau | Thành viên được thêm hoặc gỡ; sự kiện được ghi vào workspace_audit_log |
| Yêu cầu | FR-PLATFORM-011, FR-PLATFORM-013 |
| Màn hình | `/platform/workspaces/[id]/members`, `/platform/workspaces/[id]/audit` |

**Luồng chính**

1. Hệ thống tải danh sách thành viên của workspace
2. Admin nhập email và chọn một trong bốn vai trò doanh nghiệp
3. Hệ thống tạo người dùng với mật khẩu ngẫu nhiên và gửi email mời kèm liên kết đặt mật khẩu
4. Giao diện cập nhật danh sách

**Luồng phụ**

- AF-01: Admin gỡ một thành viên khỏi workspace
- AF-02: Đổi vai trò thành viên qua PATCH /api/v1/platform/workspaces/{id}/members/{userId}; giao diện chưa có thao tác này

**Luồng ngoại lệ**

- EX-01: Workspace chưa có bản ghi doanh nghiệp → 409 enterprise-not-provisioned
- EX-02: Email đã là thành viên → 409 member-already-exists
- EX-03: Gỡ hoặc hạ vai trò MANAGER cuối cùng → 409 last-manager

### UC-PLATFORM-06 · Mời và quản lý platform admin

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN |
| Mục tiêu | Đúng người trong đội Kaori có tài khoản admin với đúng vai trò |
| Kích hoạt | SUPER_ADMIN mở /platform/admins/invite |
| Điều kiện trước | Người thực hiện đã đăng nhập cổng platform |
| Kết quả sau | Có tài khoản admin mới ở trạng thái hoạt động với mật khẩu ngẫu nhiên, hoặc tài khoản hiện có được đổi vai trò hay trạng thái |
| Yêu cầu | FR-PLATFORM-015, FR-PLATFORM-016 |
| Màn hình | `/platform/admins`, `/platform/admins/invite`, `/platform/admins/[id]`, `/platform/admins/[id]/reset-password` |

**Luồng chính**

1. SUPER_ADMIN nhập email, họ tên và chọn vai trò
2. Hệ thống tạo tài khoản với mật khẩu ngẫu nhiên, tạo token đặt mật khẩu và gửi email mời
3. Giao diện chuyển tới trang chi tiết của admin vừa tạo

**Luồng phụ**

- AF-01: Trên trang chi tiết, SUPER_ADMIN đổi họ tên, vai trò hoặc bật tắt trạng thái hoạt động
- AF-02: SUPER_ADMIN gửi email đặt lại mật khẩu cho một admin tại /platform/admins/[id]/reset-password

**Luồng ngoại lệ**

- EX-01: Email đã tồn tại → 409 admin-already-exists
- EX-02: Vai trò ngoài ba giá trị cho phép hoặc họ tên trống → 400 invalid-request
- EX-03: Admin nhận email nhưng không đặt được mật khẩu vì chưa có endpoint tiêu thụ token của platform_admin_password_resets

### UC-PLATFORM-07 · Theo dõi quota và xuất billing

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Biết doanh nghiệp nào sắp chạm hoặc đã vượt hạn mức và có số liệu để tính phí |
| Kích hoạt | Admin mở /platform/billing/overview |
| Điều kiện trước | Phép tổng hợp billing hằng ngày đã chạy cho tháng hiện tại |
| Kết quả sau | Admin có danh sách doanh nghiệp theo trạng thái mức dùng hoặc một tệp CSV của tháng |
| Yêu cầu | FR-PLATFORM-014, FR-PLATFORM-017, FR-PLATFORM-018, FR-PLATFORM-019 |
| Màn hình | `/platform/billing/overview`, `/platform/billing/quota`, `/platform/billing/enterprises/[id]`, `/platform/billing/export`, `/platform/workspaces/[id]/billing` |

**Luồng chính**

1. Hệ thống hiện số liệu tổng hợp của tháng hiện tại
2. Admin mở danh sách quota và lọc theo gói hoặc trạng thái
3. Admin mở chi tiết một doanh nghiệp để xem mức dùng theo tháng
4. Admin mở trang xuất, chọn tháng và bộ lọc rồi tải CSV

**Luồng phụ**

- AF-01: Admin xem billing của một workspace cụ thể tại tab billing của workspace đó

**Luồng ngoại lệ**

- EX-01: Tham số month sai định dạng → 400 invalid-month
- EX-02: plan hoặc status ngoài danh sách cho phép → 400 invalid-plan-code hoặc invalid-status
- EX-03: enterprise_id không tồn tại → 404 enterprise-not-found

### UC-PLATFORM-08 · Thu hồi phiên đăng nhập

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Chấm dứt phiên trên thiết bị không còn dùng hoặc đáng ngờ |
| Kích hoạt | Admin mở /platform/security/sessions |
| Điều kiện trước | Admin đã đăng nhập |
| Kết quả sau | Phiên được chọn có revoked_at; request tiếp theo dùng phiên đó nhận 401 |
| Yêu cầu | FR-PLATFORM-005, FR-PLATFORM-006 |
| Màn hình | `/platform/security/sessions` |

**Luồng chính**

1. Hệ thống liệt kê các phiên đang hoạt động của admin
2. Admin chọn một phiên và bấm thu hồi
3. Hệ thống thu hồi phiên thuộc đúng admin đó và ghi sự kiện admin.session.revoked

**Luồng phụ**

- AF-01: Admin bấm thu hồi tất cả phiên khác; hệ thống giữ lại phiên hiện tại

**Luồng ngoại lệ**

- EX-01: session_id không phải UUID → 400 invalid-id
- EX-02: Phiên không tồn tại hoặc thuộc admin khác → 404 session-not-found

### UC-PLATFORM-09 · Tinh chỉnh tham số AI

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN |
| Mục tiêu | Đổi một ngưỡng AI dùng chung mà không phải triển khai lại |
| Kích hoạt | Admin mở /platform/llm-config |
| Điều kiện trước | Admin có vai trò SUPER_ADMIN hoặc ADMIN |
| Kết quả sau | Giá trị mới được lưu trong platform_ai_config; bộ đệm cấu hình bị xoá nên giá trị có hiệu lực sau vài giây |
| Yêu cầu | FR-PLATFORM-022 |
| Màn hình | `/platform/llm-config` |

**Luồng chính**

1. Hệ thống liệt kê các tham số, tham số đang được áp dụng xếp trước
2. Admin sửa giá trị của một tham số và lưu
3. Hệ thống kiểm tra kiểu và khoảng giá trị khai báo trên dòng tham số rồi lưu

**Luồng phụ**

- AF-01: Tham số có applied=false vẫn hiển thị nhưng chưa được mã nguồn sử dụng

**Luồng ngoại lệ**

- EX-01: Vai trò SUPPORT → 403
- EX-02: Giá trị sai kiểu hoặc ngoài khoảng min, max → 400

## 5. Màn hình

| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-PLATFORM-1 | `/platform/login` | Đăng nhập platform | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-2 | `/platform/login/mfa` | Xác minh MFA khi đăng nhập | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-3 | `/platform` | Bảng điều khiển nền tảng | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-4 | `/platform/workspaces` | Danh sách workspace | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-5 | `/platform/workspaces/new` | Tạo workspace | SUPER_ADMIN | Đã nối API | 1 |
| SRD-PLATFORM-6 | `/platform/workspaces/[id]` | Tổng quan workspace | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-7 | `/platform/workspaces/[id]/edit` | Sửa workspace | SUPER_ADMIN, ADMIN | Đã nối API | 3 |
| SRD-PLATFORM-8 | `/platform/workspaces/[id]/members` | Thành viên workspace | SUPER_ADMIN, ADMIN | Đã nối API | 3 |
| SRD-PLATFORM-9 | `/platform/workspaces/[id]/keys` | Activation key của workspace | SUPER_ADMIN, ADMIN | Đã nối API | 3 |
| SRD-PLATFORM-10 | `/platform/workspaces/[id]/billing` | Billing của workspace | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-11 | `/platform/workspaces/[id]/audit` | Nhật ký audit của workspace | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-12 | `/platform/admins` | Danh sách platform admin | SUPER_ADMIN | Đã nối API | 1 |
| SRD-PLATFORM-13 | `/platform/admins/invite` | Mời platform admin | SUPER_ADMIN | Đã nối API | 1 |
| SRD-PLATFORM-14 | `/platform/admins/[id]` | Chi tiết platform admin | SUPER_ADMIN | Đã nối API | 2 |
| SRD-PLATFORM-15 | `/platform/admins/[id]/reset-password` | Đặt lại mật khẩu admin | SUPER_ADMIN | Đã nối API | 2 |
| SRD-PLATFORM-16 | `/platform/billing/overview` | Tổng quan billing | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-17 | `/platform/billing/quota` | Hạn mức theo doanh nghiệp | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-18 | `/platform/billing/enterprises/[id]` | Billing của một doanh nghiệp | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-19 | `/platform/billing/export` | Xuất CSV billing | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-20 | `/platform/security/mfa` | Thiết lập MFA | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 2 |
| SRD-PLATFORM-21 | `/platform/security/sessions` | Phiên đăng nhập | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 3 |
| SRD-PLATFORM-22 | `/platform/llm-config` | Tinh chỉnh AI | SUPER_ADMIN, ADMIN | Đã nối API | 2 |
Đặc tả từng màn hình: [SRD-PLATFORM](SRD-PLATFORM.md).

## 6. Truy vết

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-PLATFORM-001 | Đăng nhập riêng cho platform admin | Đã có | UC-PLATFORM-01 | `/platform/login`<br>`/platform/login/mfa` | 7 |
| FR-PLATFORM-002 | Bước hai MFA khi đăng nhập | Đã có | UC-PLATFORM-01 | `/platform/login`<br>`/platform/login/mfa` | 7 |
| FR-PLATFORM-003 | Bật MFA TOTP cho admin | Đã có | UC-PLATFORM-02 | `/platform/security/mfa` | 5 |
| FR-PLATFORM-004 | Bắt buộc MFA với SUPER_ADMIN | Chưa có | UC-PLATFORM-02 | `/platform/security/mfa` | 5 |
| FR-PLATFORM-005 | Xem và thu hồi phiên đăng nhập | Đã có | UC-PLATFORM-08 | `/platform/security/sessions` | 4 |
| FR-PLATFORM-006 | Phiên tự hết hạn | Đã có | UC-PLATFORM-08 | `/platform/security/sessions` | 4 |
| FR-PLATFORM-007 | Làm mới token platform có xoay vòng | Đã có | **chưa có use case** | — | — |
| FR-PLATFORM-008 | Chặn API platform theo vai trò | Đã có | UC-PLATFORM-01 | `/platform/login`<br>`/platform/login/mfa` | 7 |
| FR-PLATFORM-009 | Tạo và liệt kê workspace | Đã có | UC-PLATFORM-03 | `/platform/workspaces/[id]`<br>`/platform/workspaces/[id]/keys`<br>`/platform/workspaces/new` | 6 |
| FR-PLATFORM-010 | Sửa và ngừng workspace | Đã có | UC-PLATFORM-04 | `/platform/workspaces`<br>`/platform/workspaces/[id]/edit` | 5 |
| FR-PLATFORM-011 | Quản lý thành viên workspace | Một phần | UC-PLATFORM-05 | `/platform/workspaces/[id]/audit`<br>`/platform/workspaces/[id]/members` | 6 |
| FR-PLATFORM-012 | Sinh và thu hồi activation key | Đã có | UC-PLATFORM-03 | `/platform/workspaces/[id]`<br>`/platform/workspaces/[id]/keys`<br>`/platform/workspaces/new` | 6 |
| FR-PLATFORM-013 | Nhật ký audit của workspace | Đã có | UC-PLATFORM-03, UC-PLATFORM-05 | `/platform/workspaces/[id]`<br>`/platform/workspaces/[id]/audit`<br>`/platform/workspaces/[id]/keys`<br>`/platform/workspaces/[id]/members`<br>`/platform/workspaces/new` | 12 |
| FR-PLATFORM-014 | Billing theo từng workspace | Đã có | UC-PLATFORM-07 | `/platform/billing/enterprises/[id]`<br>`/platform/billing/export`<br>`/platform/billing/overview`<br>`/platform/billing/quota`<br>`/platform/workspaces/[id]/billing` | 5 |
| FR-PLATFORM-015 | Mời và quản lý platform admin | Đã có | UC-PLATFORM-06 | `/platform/admins`<br>`/platform/admins/[id]`<br>`/platform/admins/[id]/reset-password`<br>`/platform/admins/invite` | 6 |
| FR-PLATFORM-016 | Admin đặt mật khẩu qua email | Một phần | UC-PLATFORM-06 | `/platform/admins`<br>`/platform/admins/[id]`<br>`/platform/admins/[id]/reset-password`<br>`/platform/admins/invite` | 6 |
| FR-PLATFORM-017 | Tổng quan billing nền tảng | Đã có | UC-PLATFORM-07 | `/platform/billing/enterprises/[id]`<br>`/platform/billing/export`<br>`/platform/billing/overview`<br>`/platform/billing/quota`<br>`/platform/workspaces/[id]/billing` | 5 |
| FR-PLATFORM-018 | Danh sách quota theo doanh nghiệp | Đã có | UC-PLATFORM-07 | `/platform/billing/enterprises/[id]`<br>`/platform/billing/export`<br>`/platform/billing/overview`<br>`/platform/billing/quota`<br>`/platform/workspaces/[id]/billing` | 5 |
| FR-PLATFORM-019 | Xuất CSV billing | Đã có | UC-PLATFORM-07 | `/platform/billing/enterprises/[id]`<br>`/platform/billing/export`<br>`/platform/billing/overview`<br>`/platform/billing/quota`<br>`/platform/workspaces/[id]/billing` | 5 |
| FR-PLATFORM-020 | Chạy tổng hợp billing thủ công | Một phần | **chưa có use case** | — | — |
| FR-PLATFORM-021 | Bảng số liệu nền tảng | Một phần | **chưa có use case** | — | — |
| FR-PLATFORM-022 | Tinh chỉnh tham số AI | Đã có | UC-PLATFORM-09 | `/platform/llm-config` | 4 |
| FR-PLATFORM-023 | Ghi audit hành động của admin | Một phần | UC-PLATFORM-02 | `/platform/security/mfa` | 5 |
| FR-PLATFORM-024 | Cấu hình gói cước | Chưa có | **chưa có use case** | — | — |
| FR-PLATFORM-025 | Theo dõi chuyển đổi pilot | Chưa có | **chưa có use case** | — | — |
| FR-PLATFORM-026 | Phát hành phiên bản chính sách | Chưa có | **chưa có use case** | — | — |
| FR-PLATFORM-027 | Xuất bằng chứng đồng ý | Chưa có | **chưa có use case** | — | — |
