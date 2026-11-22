---
code: FDD-PLATFORM
title: "Thiết kế chức năng: Quản trị nền tảng"
doc_type: fdd
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/fdd.md + docs/source/data/modules/PLATFORM.json
hash: sha256:117d8ea66dbc48b22d3b517a7f936a777445d788f73f2d6e958e46bcfce4bbe7
---

# Thiết kế chức năng: Quản trị nền tảng

| Mục | Nội dung |
|---|---|
| Phân hệ | Quản trị nền tảng (PLATFORM) · Platform Administration |
| Tài liệu liên quan | [BRD](BRD.md) · [PRINCIPLES](PRINCIPLES.md) · [PRD-PLATFORM](PRD-PLATFORM.md) · [SRD-PLATFORM](SRD-PLATFORM.md) · [ENT-PLATFORM](ENT-PLATFORM.md) · [API-PLATFORM](API-PLATFORM.md) · [TC-PLATFORM](TC-PLATFORM.md) |

## 1. Mục đích và phạm vi

Cổng /platform dành cho nhân viên Kaori: đăng nhập có MFA, tạo và quản lý workspace của khách hàng, cấp activation key, quản lý tài khoản admin, theo dõi billing và quota, quản lý phiên đăng nhập và tinh chỉnh tham số AI của nền tảng.

Kaori bán theo mô hình có nhân viên hỗ trợ: khách hàng không tự đăng ký mà được nhân viên Kaori tạo workspace, chọn gói và gửi activation key. Phân hệ này là công cụ để đội vận hành làm việc đó, đồng thời theo dõi mức dùng so với hạn mức của từng doanh nghiệp để nhắc nâng cấp và xuất số liệu tính phí. Vì tài khoản admin nhìn được dữ liệu của mọi khách hàng, cổng này tách hẳn khỏi cổng doanh nghiệp: bảng tài khoản riêng, token riêng (token_kind=platform), phiên có thời hạn và thu hồi được, MFA TOTP. Tham số AI dùng chung (RAG, bộ nhớ, embedding) cũng được chỉnh tại đây để không phải triển khai lại khi cần thay ngưỡng.

**Trong phạm vi**

- Đăng nhập cổng platform bằng email và mật khẩu, bước hai MFA TOTP khi tài khoản đã bật MFA
- Bật MFA, xem và thu hồi phiên đăng nhập của chính mình
- Tạo, xem, sửa, ngừng workspace; xem billing và nhật ký audit của từng workspace
- Mời, đổi vai trò, gỡ thành viên doanh nghiệp của một workspace từ phía platform
- Sinh và thu hồi activation key cho workspace
- Mời platform admin, đổi vai trò, vô hiệu hoá, gửi email đặt lại mật khẩu
- Tổng quan billing toàn nền tảng, danh sách quota theo doanh nghiệp, chi tiết một doanh nghiệp, xuất CSV
- Bảng số liệu tổng hợp của nền tảng trên trang chủ /platform
- Xem và sửa tham số AI trong bảng platform_ai_config

**Ngoài phạm vi**

- Đăng nhập và phân quyền của người dùng doanh nghiệp (thuộc phân hệ IDENTITY)
- Màn hình gói cước, hạn mức và yêu cầu nâng cấp phía doanh nghiệp (thuộc phân hệ ORG)
- Pilot Conversion Tracking (FR-PLT-04) và Subscription Plan Config (FR-PLT-06): có trong tài liệu BA, chưa có mã nguồn
- Danh mục khách hàng cho CSM (FR-PLT-07): vai trò CSM chưa có trong mã nguồn, gateway chỉ nhận SUPER_ADMIN, ADMIN, SUPPORT
- Thanh toán và hoá đơn điện tử (FR-BIL-01, FR-BIL-02): chưa có mã nguồn
- Quản lý nhà cung cấp LLM và API key theo tenant: endpoint /platform/llm/api-keys và /platform/llm/catalog/providers không có màn hình trong /platform
- Giám sát hạ tầng, DLQ console, observability: không nằm trong cây route /platform hiện tại
## 2. Quy trình nghiệp vụ

| # | Tác nhân | Bước | Tham chiếu |
|---|---|---|---|
| 1 | Người dùng | Admin đăng nhập tại cổng platform; nếu tài khoản đã bật MFA thì nhập thêm mã TOTP 6 chữ số | UC-PLATFORM-01 |
| 2 | Người dùng | Admin tạo workspace cho khách hàng mới với tên, gói cước và ngành | `/platform/workspaces/new` |
| 3 | Hệ thống | Lưu workspace ở trạng thái active và tạo bản ghi doanh nghiệp gắn với workspace khi có khai báo ngành | UC-PLATFORM-03 |
| 4 | Người dùng | Admin sinh activation key cho workspace và gửi key cho khách hàng | `/platform/workspaces/[id]/keys` |
| 5 | Hệ thống | Hiện key gốc đúng một lần, chỉ lưu băm SHA-256 và ghi sự kiện vào nhật ký audit của workspace | UC-PLATFORM-03 |
| 6 | Người dùng | Khách hàng dùng key để kích hoạt workspace và tạo tài khoản MANAGER đầu tiên (luồng của phân hệ IDENTITY) | UC-PLATFORM-03 |
| 7 | Hệ thống | Hằng ngày tổng hợp số khách hàng duy nhất theo tháng của từng doanh nghiệp và phân loại mức dùng normal, warn, critical, overage | UC-PLATFORM-07 |
| 8 | Người dùng | Admin theo dõi doanh nghiệp sắp chạm hạn mức và xuất CSV billing của tháng | `/platform/billing/quota` |

```mermaid
flowchart TB
    s1["1. Người dùng: Admin đăng nhập tại cổng platform  nếu tài khoản đã bật MF"]
    s2["2. Người dùng: Admin tạo workspace cho khách hàng mới với tên, gói cước v"]
    s3["3. Hệ thống: Lưu workspace ở trạng thái active và tạo bản ghi doanh nghiệ"]
    s4["4. Người dùng: Admin sinh activation key cho workspace và gửi key cho khá"]
    s5["5. Hệ thống: Hiện key gốc đúng một lần, chỉ lưu băm SHA-256 và ghi sự kiệ"]
    s6["6. Người dùng: Khách hàng dùng key để kích hoạt workspace và tạo tài khoả"]
    s7["7. Hệ thống: Hằng ngày tổng hợp số khách hàng duy nhất theo tháng của từn"]
    s8["8. Người dùng: Admin theo dõi doanh nghiệp sắp chạm hạn mức và xuất CSV b"]
    s1 --> s2
    s2 --> s3
    s3 --> s4
    s4 --> s5
    s5 --> s6
    s6 --> s7
    s7 --> s8
```
## 3. Vai trò và quyền

| Vai trò | Làm được gì trong phân hệ |
|---|---|
| `SUPER_ADMIN` | Dùng toàn bộ cổng platform; là vai trò được hiện mục tạo workspace, quản lý admin và tinh chỉnh AI trên sidebar |
| `ADMIN` | Gọi được mọi API /api/v1/platform/** và sửa tham số AI; sidebar ẩn các mục gắn nhãn SUPER_ADMIN |
| `SUPPORT` | Đăng nhập cổng platform và gọi được API /api/v1/platform/** ở tầng gateway; không sửa được tham số AI |
| `Hệ thống (auth-service, api-gateway)` | Kiểm tra vai trò và token_kind ở gateway, kiểm tra hạn phiên ở mỗi request, chạy tổng hợp billing hằng ngày |
## 4. Phân rã chức năng

Cột "Hiện trạng" phản ánh mã nguồn của hệ thống hiện tại, là điểm xuất phát của bản xây lại ([REBUILD-RUST](REBUILD-RUST.md)).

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
## 5. Quy tắc nghiệp vụ

| Mã | Quy tắc | Nguồn |
|---|---|---|
| RULE-PLATFORM-01 | Mọi đường dẫn /api/v1/platform/** chỉ nhận JWT có vai trò SUPER_ADMIN, ADMIN hoặc SUPPORT và token_kind=platform; token của người dùng doanh nghiệp bị từ chối với mã AUTH.FORBIDDEN_ROLE hoặc AUTH.WRONG_TOKEN_KIND. | `services/api-gateway/src/main/java/com/kaorisystem/gateway/filter/JwtAuthFilter.java` |
| RULE-PLATFORM-02 | Activation key gốc chỉ hiển thị một lần khi sinh; hệ thống chỉ lưu băm SHA-256 nên không thể xem lại key. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/PlatformKeyService.java` |
| RULE-PLATFORM-03 | Mỗi workspace sinh tối đa 20 activation key trong một giờ; vượt ngưỡng trả mã 429. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/PlatformKeyService.java` |
| RULE-PLATFORM-04 | Workspace chỉ có ba trạng thái active, inactive, suspended. Xoá workspace là xoá mềm: trạng thái chuyển sang inactive, dữ liệu giữ nguyên. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/WorkspaceService.java` |
| RULE-PLATFORM-05 | plan_code của workspace phải tồn tại trong bảng subscription_plans; mã không tồn tại bị từ chối với lỗi invalid-plan-code. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/WorkspaceService.java` |
| RULE-PLATFORM-06 | Bản ghi doanh nghiệp chỉ được tạo cùng workspace khi có khai báo ngành. Workspace chưa có bản ghi doanh nghiệp thì không mời được thành viên (409 enterprise-not-provisioned) và activation key của nó không kích hoạt được. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/WorkspaceService.java` |
| RULE-PLATFORM-07 | MFA challenge token có hiệu lực 5 phút, cho tối đa 5 lần nhập mã và chỉ dùng được một lần; hết hạn hoặc hết lượt thì admin phải đăng nhập lại từ đầu. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/PlatformAuthService.java` |
| RULE-PLATFORM-08 | Admin chỉ xem và thu hồi được phiên của chính mình; lệnh thu hồi lọc theo cả session_id và admin_id. | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/PlatformSecurityController.java` |
| RULE-PLATFORM-09 | Trạng thái mức dùng xếp theo thứ tự: có overage thì là overage; từ 95% hạn mức là critical; từ 80% là warn; còn lại là normal. Cùng một hàm dùng cho trang billing nền tảng và tab billing của workspace. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/BillingMath.java` |
| RULE-PLATFORM-10 | Không gỡ hoặc hạ vai trò MANAGER cuối cùng của một workspace từ phía platform; hệ thống trả 409 last-manager. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/WorkspaceMemberService.java` |
| RULE-PLATFORM-11 | Phiên bản chính sách đã phát hành chỉ ghi thêm; sửa nội dung là phát hành phiên bản mới. | `docs/source/pages/spec/SRS-CONSENT.md` |
## 6. Dữ liệu

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `workspaces` | 6 | Không | workspace_id | `subscription_plans` |
| `workspace_keys` | 6 | Không | key_id | `workspaces` |
| `workspace_audit_log` | 10 | Không | event_id | `workspaces` |
| `platform_admins` | 14 | Không | admin_id | — |
| `platform_admin_password_resets` | 6 | Không | token_id | `platform_admins` |
| `platform_admin_audit_log` | 10 | Không | event_id | `platform_admins` |
| `admin_sessions` | 9 | Không | session_id | `platform_admins` |
| `mfa_challenges` | 9 | Không | challenge_id | `platform_admins` |
| `subscription_plans` | 5 | Không | plan_code | — |
| `enterprise_monthly_billing` | 11 | Có | billing_id | `enterprises` |
| `platform_ai_config` | 9 | Không | config_key | — |
```mermaid
erDiagram
    platform_admins ||--o{ admin_sessions : ""
    enterprises ||--o{ enterprise_monthly_billing : ""
    platform_admins ||--o{ mfa_challenges : ""
    platform_admins ||--o{ platform_admin_audit_log : ""
    platform_admins ||--o{ platform_admin_password_resets : ""
    workspaces ||--o{ workspace_audit_log : ""
    workspaces ||--o{ workspace_keys : ""
    subscription_plans ||--o{ workspaces : ""
```
Chi tiết từng cột: [ENT-PLATFORM](ENT-PLATFORM.md).

## 7. Use case

| Mã | Use case | Tác nhân | Mục tiêu | Yêu cầu |
|---|---|---|---|---|
| UC-PLATFORM-01 | Đăng nhập cổng platform | SUPER_ADMIN, ADMIN, SUPPORT | Vào được cổng /platform với một phiên có thể thu hồi | FR-PLATFORM-001, FR-PLATFORM-002, FR-PLATFORM-008 |
| UC-PLATFORM-02 | Bật MFA cho tài khoản admin | SUPER_ADMIN, ADMIN, SUPPORT | Tài khoản của mình yêu cầu mã TOTP ở các lần đăng nhập sau | FR-PLATFORM-003, FR-PLATFORM-004, FR-PLATFORM-023 |
| UC-PLATFORM-03 | Tạo workspace và cấp activation key | SUPER_ADMIN, ADMIN | Khách hàng mới có workspace và một key để tự kích hoạt | FR-PLATFORM-009, FR-PLATFORM-012, FR-PLATFORM-013 |
| UC-PLATFORM-04 | Cập nhật hoặc ngừng workspace | SUPER_ADMIN, ADMIN | Thông tin và trạng thái workspace khớp với hợp đồng hiện tại của khách hàng | FR-PLATFORM-010 |
| UC-PLATFORM-05 | Quản lý thành viên workspace | SUPER_ADMIN, ADMIN | Hỗ trợ khách hàng thêm hoặc gỡ người dùng khi họ không tự làm được | FR-PLATFORM-011, FR-PLATFORM-013 |
| UC-PLATFORM-06 | Mời và quản lý platform admin | SUPER_ADMIN | Đúng người trong đội Kaori có tài khoản admin với đúng vai trò | FR-PLATFORM-015, FR-PLATFORM-016 |
| UC-PLATFORM-07 | Theo dõi quota và xuất billing | SUPER_ADMIN, ADMIN, SUPPORT | Biết doanh nghiệp nào sắp chạm hoặc đã vượt hạn mức và có số liệu để tính phí | FR-PLATFORM-014, FR-PLATFORM-017, FR-PLATFORM-018, FR-PLATFORM-019 |
| UC-PLATFORM-08 | Thu hồi phiên đăng nhập | SUPER_ADMIN, ADMIN, SUPPORT | Chấm dứt phiên trên thiết bị không còn dùng hoặc đáng ngờ | FR-PLATFORM-005, FR-PLATFORM-006 |
| UC-PLATFORM-09 | Tinh chỉnh tham số AI | SUPER_ADMIN, ADMIN | Đổi một ngưỡng AI dùng chung mà không phải triển khai lại | FR-PLATFORM-022 |
Luồng chi tiết của từng use case: [PRD-PLATFORM](PRD-PLATFORM.md).

## 8. Bản đồ màn hình

```mermaid
flowchart LR
    n0["Bảng điều khiển nền tảng"]
    n1["Danh sách platform admin"]
    n2["Chi tiết platform admin"]
    n3["Đặt lại mật khẩu admin"]
    n4["Mời platform admin"]
    n5["Billing của một doanh nghiệp"]
    n6["Xuất CSV billing"]
    n7["Tổng quan billing"]
    n8["Hạn mức theo doanh nghiệp"]
    n9["Tinh chỉnh AI"]
    n10["Đăng nhập platform"]
    n11["Xác minh MFA khi đăng nhập"]
    n12["Thiết lập MFA"]
    n13["Phiên đăng nhập"]
    n14["Danh sách workspace"]
    n15["Tổng quan workspace"]
    n16["Nhật ký audit của workspace"]
    n17["Billing của workspace"]
    n18["Sửa workspace"]
    n19["Activation key của workspace"]
    n20["Thành viên workspace"]
    n21["Tạo workspace"]
    n0 --> n1
    n1 --> n2
    n2 --> n3
    n1 --> n4
    n0 --> n5
    n0 --> n6
    n0 --> n7
    n0 --> n8
    n0 --> n9
    n0 --> n10
    n10 --> n11
    n0 --> n12
    n0 --> n13
    n0 --> n14
    n14 --> n15
    n15 --> n16
    n15 --> n17
    n15 --> n18
    n15 --> n19
    n15 --> n20
    n14 --> n21
```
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
## 9. Khoảng trống và giải pháp

Những chỗ phân hệ còn thiếu so với yêu cầu, mỗi chỗ kèm giải pháp đề xuất và lát cắt sẽ làm. Sổ đầy đủ: [GAPS](GAPS.md).

_Chưa ghi nhận khoảng trống nào cho phạm vi này._
## 10. Câu hỏi mở

- Tài liệu BA yêu cầu bắt buộc MFA với SUPER_ADMIN, nhưng mã nguồn chỉ hỏi MFA khi admin đã tự bật. Có chặn đăng nhập của SUPER_ADMIN chưa bật MFA không, và từ khi nào?
- Admin được mời hoặc được reset nhận email có liên kết /reset-password?token=...&platform=1, nhưng không có endpoint nào tiêu thụ token trong platform_admin_password_resets. Admin mới đặt mật khẩu bằng cách nào?
- Gateway và SecurityConfig cho cả ba vai trò SUPER_ADMIN, ADMIN, SUPPORT gọi mọi API /api/v1/platform/**, trong khi ghi chú trong mã nguồn nói SUPPORT chỉ đọc và quản lý admin chỉ dành cho SUPER_ADMIN. Ma trận quyền chính thức theo vai trò là gì?
- Sửa platform admin không có kiểm tra tự vô hiệu hoá chính mình hay hạ vai trò SUPER_ADMIN cuối cùng. Có cần ràng buộc tương tự quy tắc MANAGER cuối cùng không?
- Workspace tạo không có ngành thì không có bản ghi doanh nghiệp, nên activation key của nó không kích hoạt được. Ngành có nên là trường bắt buộc khi tạo workspace?
- workspace_audit_log lấy email người thực hiện từ header X-User-Email, nhưng gateway không sinh header này. Người thực hiện cần được ghi nhận bằng thông tin nào?
- Vai trò CSM có trong tài liệu BA và danh mục màn hình nhưng không có trong mã nguồn. CSM có phải một vai trò platform riêng không?
- Đăng xuất trên giao diện /platform chỉ xoá token ở trình duyệt, không gọi POST /auth/logout nên phiên trong admin_sessions vẫn sống tới khi hết hạn idle. Có cần thu hồi phiên ngay khi đăng xuất không?
- CR-007: nhân viên Kaori dùng chung Điều khoản sử dụng hay cần văn bản riêng?
