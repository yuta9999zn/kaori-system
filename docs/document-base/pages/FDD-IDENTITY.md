---
code: FDD-IDENTITY
title: "Thiết kế chức năng: Định danh và truy cập"
doc_type: fdd
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/fdd.md + docs/source/data/modules/IDENTITY.json
hash: sha256:88f71c8007deabe727916f06f2e33eee2b8f2e9926c6058fc1b8b7a00a01f52d
---

# Thiết kế chức năng: Định danh và truy cập

| Mục | Nội dung |
|---|---|
| Phân hệ | Định danh và truy cập (IDENTITY) · Identity and Access |
| Tài liệu liên quan | [BRD](BRD.md) · [PRINCIPLES](PRINCIPLES.md) · [PRD-IDENTITY](PRD-IDENTITY.md) · [SRD-IDENTITY](SRD-IDENTITY.md) · [ENT-IDENTITY](ENT-IDENTITY.md) · [API-IDENTITY](API-IDENTITY.md) · [TC-IDENTITY](TC-IDENTITY.md) |

## 1. Mục đích và phạm vi

Phân hệ xác thực người dùng doanh nghiệp (mật khẩu, SSO, activation key), cấp và kiểm tra JWT, và phân quyền theo vai trò (RBAC) cho cổng /p2.

Mọi phân hệ khác của Kaori chỉ chạy được khi biết chắc người gọi là ai, thuộc doanh nghiệp nào và giữ vai trò gì. Phân hệ này cấp JWT RS256 tại auth-service, kiểm tra JWT một lần tại api-gateway rồi chuyển danh tính xuống các service qua header tin cậy, nhờ đó tenant không bao giờ được nhận từ query, body hay header do client gửi. Phân hệ cũng là nơi doanh nghiệp bắt đầu dùng sản phẩm: nhận activation key, tạo tài khoản MANAGER đầu tiên, rồi mời đồng nghiệp. Việc khoá tài khoản khi đăng nhập sai, xoay vòng refresh token và thu hồi token giúp doanh nghiệp đưa dữ liệu kinh doanh lên hệ thống mà không phải tự vận hành hạ tầng bảo mật.

**Trong phạm vi**

- Đăng nhập bằng email và mật khẩu, khoá tạm tài khoản khi nhập sai nhiều lần
- Cấp access token và refresh token JWT RS256, làm mới token, đăng xuất
- Quên mật khẩu, đặt lại mật khẩu bằng token gửi qua email, đổi mật khẩu khi đang đăng nhập
- Kích hoạt workspace lần đầu bằng activation key và tạo tài khoản MANAGER đầu tiên
- Đăng nhập SSO qua Google (OAuth 2.0); mã nguồn cho Microsoft đã có nhưng chưa cấu hình
- Kiểm tra JWT tại api-gateway và chuyển X-User-ID, X-Enterprise-ID, X-User-Role xuống các service
- RBAC bốn vai trò doanh nghiệp MANAGER, OPERATOR, ANALYST, VIEWER và màn hình quản lý vai trò /p2/authz/rbac
- Endpoint MFA TOTP và khoá mã hoá trường dữ liệu theo tenant ở ai-orchestrator (nhóm Auth Security)

**Ngoài phạm vi**

- Đăng nhập, MFA và quản lý phiên của nhân viên Kaori trên cổng /platform (thuộc phân hệ PLATFORM)
- Mời, sửa, xoá người dùng doanh nghiệp ở góc độ quản trị tổ chức (thuộc phân hệ ORG; màn hình /p2/authz/rbac dùng chung API)
- ABAC, Hybrid PDP, vai trò tuỳ chỉnh và nhật ký phân quyền: mới có màn hình khung, chưa có backend (kế hoạch Phase 2)
- Permission Claims trong JWT (FR-CLM-01..08): mới có trong tài liệu BA, JWT hiện không mang claim permissions
- Đăng ký tự do không cần activation key: sản phẩm bán theo mô hình có nhân viên Kaori cấp workspace trước
- Cổng cá nhân /p4 và Studio /p3: chưa có mã nguồn đăng nhập riêng
## 2. Quy trình nghiệp vụ

| # | Tác nhân | Bước | Tham chiếu |
|---|---|---|---|
| 1 | Người dùng | Nhận activation key do nhân viên Kaori cấp, mở trang đăng ký và nhập key cùng email, mật khẩu của quản trị viên đầu tiên | `/register` |
| 2 | Hệ thống | Kiểm tra key còn hiệu lực, tạo tài khoản vai trò MANAGER cho doanh nghiệp gắn với key, thu hồi key và trả về cặp access token, refresh token | UC-IDENTITY-04 |
| 3 | Người dùng | Ở các lần sau, đăng nhập bằng email và mật khẩu hoặc bằng tài khoản Google | `/login` |
| 4 | Hệ thống | Kiểm tra thông tin đăng nhập, đếm số lần sai, cấp access token 15 phút và refresh token 7 ngày | UC-IDENTITY-01 |
| 5 | Hệ thống | Với mỗi request sau đó, api-gateway kiểm tra JWT và chuyển danh tính, vai trò, doanh nghiệp xuống service qua header tin cậy | UC-IDENTITY-05 |
| 6 | Hệ thống | Khi access token hết hạn, giao diện gọi làm mới token; refresh token cũ bị vô hiệu và thay bằng cặp token mới | UC-IDENTITY-05 |
| 7 | Người dùng | MANAGER mở màn hình phân quyền để mời thành viên và gán một trong bốn vai trò | `/p2/authz/rbac` |
| 8 | Người dùng | Khi quên mật khẩu, yêu cầu email đặt lại và đặt mật khẩu mới qua liên kết trong email | UC-IDENTITY-03 |

```mermaid
flowchart TB
    s1["1. Người dùng: Nhận activation key do nhân viên Kaori cấp, mở trang đăng "]
    s2["2. Hệ thống: Kiểm tra key còn hiệu lực, tạo tài khoản vai trò MANAGER cho"]
    s3["3. Người dùng: Ở các lần sau, đăng nhập bằng email và mật khẩu hoặc bằng "]
    s4["4. Hệ thống: Kiểm tra thông tin đăng nhập, đếm số lần sai, cấp access tok"]
    s5["5. Hệ thống: Với mỗi request sau đó, api-gateway kiểm tra JWT và chuyển d"]
    s6["6. Hệ thống: Khi access token hết hạn, giao diện gọi làm mới token  refre"]
    s7["7. Người dùng: MANAGER mở màn hình phân quyền để mời thành viên và gán mộ"]
    s8["8. Người dùng: Khi quên mật khẩu, yêu cầu email đặt lại và đặt mật khẩu m"]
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
| `Khách chưa đăng nhập` | Đăng nhập bằng mật khẩu hoặc Google, yêu cầu đặt lại mật khẩu, kích hoạt workspace bằng activation key |
| `MANAGER` | Đăng nhập, đổi mật khẩu; xem danh sách thành viên và mời, đổi vai trò, tạm ngừng, xoá thành viên trên màn hình RBAC |
| `OPERATOR` | Đăng nhập, đổi mật khẩu; xem danh sách thành viên và vai trò (chỉ đọc) |
| `ANALYST` | Đăng nhập, đổi mật khẩu; xem danh sách thành viên và vai trò (chỉ đọc) |
| `VIEWER` | Đăng nhập, đổi mật khẩu; xem danh sách thành viên và vai trò (chỉ đọc) |
| `Hệ thống (api-gateway, auth-service)` | Kiểm tra chữ ký và hạn của JWT, từ chối token đã thu hồi, gắn header danh tính cho service phía sau |
## 4. Phân rã chức năng

Cột "Hiện trạng" phản ánh mã nguồn của hệ thống hiện tại, là điểm xuất phát của bản xây lại ([REBUILD-RUST](REBUILD-RUST.md)).

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-IDENTITY-001 | **Đăng nhập bằng email và mật khẩu** | Hệ thống phải xác thực email và mật khẩu qua POST /auth/login và trả về access token, refresh token, vai trò, enterprise_id, user_id và cờ mustChangePassword. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/AuthController.java` |
| FR-IDENTITY-002 | **Khoá tạm khi đăng nhập sai** | Hệ thống phải khoá đăng nhập của một email trong 900 giây sau 5 lần sai liên tiếp và trả mã 423 kèm số giây còn lại. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/AuthService.java` |
| FR-IDENTITY-003 | **Cấp JWT RS256 có thời hạn** | Hệ thống phải ký access token (mặc định 15 phút) và refresh token (mặc định 7 ngày) bằng RS256, mang các claim sub, enterprise_id, role, type, token_kind và jti. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/security/JwtUtil.java` |
| FR-IDENTITY-004 | **Làm mới token có xoay vòng** | Hệ thống phải đổi refresh token hợp lệ lấy cặp token mới qua POST /auth/refresh, đồng thời vô hiệu refresh token vừa dùng để nó không dùng được lần thứ hai. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/AuthService.java` |
| FR-IDENTITY-005 | **Đăng xuất thu hồi token** | Hệ thống phải đưa access token vào danh sách thu hồi cho tới khi hết hạn và xoá refresh token khi gọi POST /auth/logout; giao diện /p2 hiện chỉ xoá token ở trình duyệt, chưa gọi endpoint này. | Must | Một phần | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/AuthController.java` |
| FR-IDENTITY-006 | **Yêu cầu đặt lại mật khẩu** | Hệ thống phải luôn trả 200 cho POST /auth/forgot-password và chỉ gửi email chứa liên kết đặt lại (token hiệu lực 3600 giây) khi email tồn tại. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/AuthService.java` |
| FR-IDENTITY-007 | **Đặt lại mật khẩu bằng token** | Hệ thống phải đổi mật khẩu khi token đặt lại còn hạn và chưa dùng, đánh dấu token đã dùng, tắt cờ must_change_password và xoá refresh token hiện có của người dùng. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/AuthService.java` |
| FR-IDENTITY-008 | **Đổi mật khẩu khi đang đăng nhập** | Hệ thống phải kiểm tra lại mật khẩu hiện tại trước khi đổi sang mật khẩu mới qua POST /auth/users/me/change-password; backend đã có, giao diện chưa có màn hình gọi endpoint này. | Should | Một phần | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/AuthController.java` |
| FR-IDENTITY-009 | **Bắt buộc đổi mật khẩu lần đầu** | Hệ thống phải đưa người dùng được mời tới bước đổi mật khẩu ở lần đăng nhập đầu; backend đã trả cờ mustChangePassword nhưng trang /login chưa đọc cờ này. | Should | Một phần | `services/auth-service/src/main/java/com/kaorisystem/auth/service/EnterpriseUserService.java` |
| FR-IDENTITY-010 | **Kích hoạt workspace bằng activation key** | Hệ thống phải tạo tài khoản MANAGER đầu tiên cho doanh nghiệp gắn với activation key hợp lệ, thu hồi key sau khi dùng và đăng nhập luôn cho người vừa kích hoạt. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/AuthService.java` |
| FR-IDENTITY-011 | **Đăng nhập SSO qua Google** | Hệ thống phải cấp URL uỷ quyền của nhà cung cấp, xử lý callback, phát hành sso_code dùng một lần và đổi sso_code lấy JWT cùng dạng với đăng nhập mật khẩu. | Should | Đã có | `GET /p2/auth/sso/{provider}/start` |
| FR-IDENTITY-012 | **SSO chỉ cho người đã được mời** | Hệ thống phải từ chối callback SSO với mã 403 khi email do nhà cung cấp trả về chưa được xác minh hoặc không khớp tài khoản doanh nghiệp nào. | Must | Đã có | `GET /p2/auth/sso/{provider}/callback` |
| FR-IDENTITY-013 | **Đăng nhập SSO qua Microsoft** | Hệ thống phải hỗ trợ nhà cung cấp microsoft theo cùng luồng với Google; mã nguồn đã có nhưng trả 503 cho tới khi cấu hình MICROSOFT_CLIENT_ID và secret. | Could | Một phần | `services/ai-orchestrator/routers/sso.py` |
| FR-IDENTITY-014 | **Gateway kiểm tra JWT mọi request** | Hệ thống phải từ chối request không có Bearer token hợp lệ, token sai loại hoặc token đã thu hồi, trừ danh sách đường dẫn công khai khai báo trong JwtAuthFilter. | Must | Đã có | `services/api-gateway/src/main/java/com/kaorisystem/gateway/filter/JwtAuthFilter.java` |
| FR-IDENTITY-015 | **Chuyển danh tính qua header tin cậy** | Hệ thống phải xoá các header X-User-ID, X-Enterprise-ID, X-User-Role, X-Session-Id do client gửi và ghi lại chúng từ claim của JWT trước khi chuyển request xuống service. | Must | Đã có | `services/api-gateway/src/main/java/com/kaorisystem/gateway/filter/JwtAuthFilter.java` |
| FR-IDENTITY-016 | **Lỗi xác thực theo RFC 7807** | Hệ thống phải trả lỗi xác thực dạng application/problem+json kèm mã máy đọc được; api-gateway đã làm vậy, còn các endpoint /auth/* của người dùng doanh nghiệp vẫn trả đối tượng ErrorResponse riêng. | Should | Một phần | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/AuthController.java` |
| FR-IDENTITY-017 | **RBAC bốn vai trò doanh nghiệp** | Hệ thống phải chỉ chấp nhận bốn vai trò MANAGER, OPERATOR, ANALYST, VIEWER cho người dùng doanh nghiệp và chặn mọi đường dẫn không khai báo quyền trong SecurityConfig. | Must | Đã có | `services/auth-service/src/main/java/com/kaorisystem/auth/security/SecurityConfig.java` |
| FR-IDENTITY-018 | **Màn hình quản lý vai trò thành viên** | Hệ thống phải cho MANAGER xem danh sách thành viên, mời thành viên, đổi vai trò, tạm ngừng và xoá thành viên trên /p2/authz/rbac. | Must | Đã có | `frontend/components/p2/templates/68-authz-rbac.tsx` |
| FR-IDENTITY-019 | **MFA TOTP cho người dùng doanh nghiệp** | Hệ thống phải cho người dùng đăng ký, xác minh, xem trạng thái và tắt MFA TOTP kèm 10 mã dự phòng; endpoint đã có ở ai-orchestrator nhưng gateway chưa định tuyến, đăng nhập chưa kiểm tra MFA và chưa có màn hình. | Should | Một phần | `POST /p2/auth/mfa/enroll` |
| FR-IDENTITY-020 | **Xoay khoá mã hoá trường dữ liệu** | Hệ thống phải cho xem phiên bản khoá, xoay khoá mã hoá trường dữ liệu của tenant và mã hoá lại dữ liệu cũ; endpoint đã có ở ai-orchestrator nhưng gateway chưa định tuyến và chưa có màn hình. | Could | Một phần | `POST /p2/auth/field-key/rotate` |
| FR-IDENTITY-021 | **Vai trò chức năng theo phòng ban** | Hệ thống phải cho gán, liệt kê và thu hồi vai trò chức năng của một người dùng trong một phòng ban, và từ chối gán trùng với mã 409. | Should | Đã có | `POST /user-department-roles` |
| FR-IDENTITY-022 | **ABAC và mô phỏng chính sách** | Hệ thống phải cho soạn chính sách ABAC và mô phỏng quyết định allow/deny của PDP; hiện chỉ có màn hình khung gọi /api/v2/enterprise/authz/abac/* chưa tồn tại ở backend. | Could | Chưa có | `frontend/components/p2/templates/70-authz-abac-builder.tsx` |
| FR-IDENTITY-023 | **Vai trò tuỳ chỉnh** | Hệ thống phải cho doanh nghiệp tự định nghĩa vai trò hẹp hơn bốn vai trò chuẩn; hiện chỉ có màn hình khung gọi /api/v2/enterprise/authz/custom-roles chưa tồn tại ở backend. | Could | Chưa có | `frontend/components/p2/templates/69-authz-custom-role.tsx` |
| FR-IDENTITY-024 | **Nhật ký sự kiện phân quyền** | Hệ thống phải cho xem và xuất CSV các sự kiện phân quyền (bị từ chối, nâng quyền, truy cập chéo workspace); hiện chỉ có màn hình khung gọi /api/v2/enterprise/authz/audit chưa tồn tại ở backend. | Could | Chưa có | `frontend/components/p2/templates/72-authz-audits.tsx` |
| FR-IDENTITY-025 | **Permission Claims trong JWT** | Hệ thống phải đưa danh sách claim quyền (FR-CLM-01..08) vào JWT khi cấp token và kiểm tra claim ở backend; JwtUtil hiện không ghi claim permissions. | Could | Chưa có | `docs/ba/2.2_FRD_Functional_Requirements_Document.md` |
| FR-IDENTITY-026 | **Đồng ý chính sách khi đăng ký** | Hệ thống phải từ chối tạo tài khoản khi request đăng ký không kèm phiên bản hiện hành của Điều khoản sử dụng và Chính sách bảo vệ dữ liệu cá nhân mà người dùng đã đồng ý. | Must | Chưa có | `docs/source/pages/spec/SRS-CONSENT.md` |
| FR-IDENTITY-027 | **Đồng ý ở lần đăng nhập đầu** | Hệ thống phải yêu cầu người dùng được mời và người dùng đăng nhập một lần đồng ý hai văn bản bắt buộc trước khi vào hệ thống. | Must | Chưa có | `docs/source/pages/spec/SRS-CONSENT.md` |
| FR-IDENTITY-028 | **Chặn tài khoản chưa đồng ý** | Hệ thống phải chỉ cho tài khoản chưa đồng ý bản hiện hành gọi các endpoint xem chính sách, đồng ý và đăng xuất; endpoint khác trả lỗi POLICY.CONSENT_REQUIRED. | Must | Chưa có | `docs/source/pages/spec/SRS-CONSENT.md` |
| FR-IDENTITY-029 | **Đồng ý lại khi chính sách đổi** | Hệ thống phải yêu cầu mọi tài khoản đồng ý lại ở lần đăng nhập kế tiếp sau khi một phiên bản mới có thay đổi nghĩa được phát hành. | Must | Chưa có | `docs/source/pages/spec/SRS-CONSENT.md` |
| FR-IDENTITY-030 | **Lưu bằng chứng đồng ý** | Hệ thống phải ghi một bản ghi chỉ ghi thêm cho mỗi lần đồng ý: người dùng, phiên bản, băm nội dung, thời điểm, cách thức, ngôn ngữ, địa chỉ mạng, trình duyệt. | Must | Chưa có | `docs/source/pages/spec/SRS-CONSENT.md` |
| FR-IDENTITY-031 | **Rút lại sự đồng ý** | Hệ thống phải cho người dùng rút lại sự đồng ý sau khi nêu rõ hệ quả, rồi thu hồi mọi phiên đăng nhập của người đó. | Should | Chưa có | `docs/source/pages/spec/SRS-CONSENT.md` |
| FR-IDENTITY-032 | **Xem toàn văn chính sách công khai** | Hệ thống phải cho xem toàn văn phiên bản hiện hành của từng văn bản mà không cần đăng nhập, bằng ngôn ngữ giao diện đang dùng. | Must | Chưa có | `docs/source/pages/spec/SRS-CONSENT.md` |
## 5. Quy tắc nghiệp vụ

| Mã | Quy tắc | Nguồn |
|---|---|---|
| RULE-IDENTITY-01 | Danh tính và doanh nghiệp của người gọi chỉ lấy từ JWT. Gateway xoá mọi header X-User-ID, X-Enterprise-ID, X-User-Role, X-Session-Id do client gửi, kể cả trên đường dẫn công khai. | `services/api-gateway/src/main/java/com/kaorisystem/gateway/filter/JwtAuthFilter.java` |
| RULE-IDENTITY-02 | Sau 5 lần đăng nhập sai của cùng một email, email đó bị khoá 900 giây. Cửa sổ đếm là cố định: thời hạn bộ đếm chỉ đặt ở lần sai đầu tiên, không gia hạn theo từng lần sai. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/AuthService.java` |
| RULE-IDENTITY-03 | Mật khẩu mới dài từ 8 đến 100 ký tự và được lưu dưới dạng băm BCrypt với cost 12. | `services/auth-service/src/main/java/com/kaorisystem/auth/dto/AuthDtos.java` |
| RULE-IDENTITY-04 | Mỗi người dùng doanh nghiệp chỉ có một refresh token hợp lệ tại một thời điểm; mỗi refresh token chỉ dùng được một lần và bị thay bằng token mới sau khi làm mới. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/AuthService.java` |
| RULE-IDENTITY-05 | Yêu cầu quên mật khẩu luôn trả 200 dù email có tồn tại hay không, để không lộ danh sách email đã đăng ký. | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/AuthController.java` |
| RULE-IDENTITY-06 | Activation key chỉ dùng được một lần. Tài khoản tạo ra từ lần kích hoạt luôn có vai trò MANAGER và trạng thái active. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/AuthService.java` |
| RULE-IDENTITY-07 | Tài khoản có trạng thái khác active không đăng nhập được, kể cả khi mật khẩu đúng hoặc đăng nhập qua SSO. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/SsoExchangeService.java` |
| RULE-IDENTITY-08 | State của luồng SSO có hiệu lực 600 giây; sso_code có hiệu lực 60 giây và chỉ đổi được một lần. SSO không tự tạo tài khoản: email phải đã có trong enterprise_users. | `services/ai-orchestrator/routers/sso.py` |
| RULE-IDENTITY-09 | Chỉ access token mới gọi được API; refresh token hoặc MFA challenge token gửi ở header Authorization bị từ chối với mã AUTH.TOKEN_INVALID. Sai lệch đồng hồ được chấp nhận tối đa 30 giây. | `services/api-gateway/src/main/java/com/kaorisystem/gateway/filter/JwtAuthFilter.java` |
| RULE-IDENTITY-10 | Chỉ vai trò MANAGER được mời, đổi vai trò, tạm ngừng hoặc xoá thành viên; các vai trò khác nhận mã 403. | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/EnterpriseUserController.java` |
| RULE-IDENTITY-11 | Ô đồng ý không được đánh dấu sẵn; mỗi văn bản một ô riêng; im lặng không phải là đồng ý. | `docs/source/pages/spec/SRS-CONSENT.md` |
| RULE-IDENTITY-12 | Tài khoản tự đăng ký và bản ghi đồng ý của nó được tạo trong cùng một giao dịch. | `docs/source/pages/spec/SRS-CONSENT.md` |
| RULE-IDENTITY-13 | Backend quyết định việc đã đồng ý hay chưa; kiểm ở giao diện chỉ để phản hồi nhanh. | `docs/source/pages/spec/SRS-CONSENT.md` |
## 6. Dữ liệu

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `enterprise_users` | 11 | Không | user_id | `enterprises` |
| `password_reset_tokens` | 6 | Không | token_id | `enterprise_users` |
| `sso_identities` | 10 | Không | sso_identity_id | `enterprises` |
| `sso_oauth_state` | 6 | Không | state_token | — |
| `sso_exchange_codes` | 9 | Không | code | `enterprises`, `sso_identities` |
| `mfa_secrets` | 9 | Không | user_id | `enterprises` |
| `mfa_backup_codes` | 6 | Không | code_id | `enterprises`, `mfa_secrets` |
| `user_department_roles` | 6 | Có | id | — |
| `tenant_field_keys` | 10 | Không | key_id | `enterprises` |
| `tenant_field_key_versions` | 6 | Không | enterprise_id, version | `enterprises` |
```mermaid
erDiagram
    enterprises ||--o{ enterprise_users : ""
    enterprises ||--o{ mfa_backup_codes : ""
    mfa_secrets ||--o{ mfa_backup_codes : ""
    enterprises ||--o{ mfa_secrets : ""
    enterprise_users ||--o{ password_reset_tokens : ""
    enterprises ||--o{ sso_exchange_codes : ""
    sso_identities ||--o{ sso_exchange_codes : ""
    enterprises ||--o{ sso_identities : ""
    enterprises ||--o{ tenant_field_key_versions : ""
    enterprises ||--o{ tenant_field_keys : ""
```
Chi tiết từng cột: [ENT-IDENTITY](ENT-IDENTITY.md).

## 7. Use case

| Mã | Use case | Tác nhân | Mục tiêu | Yêu cầu |
|---|---|---|---|---|
| UC-IDENTITY-01 | Đăng nhập bằng email và mật khẩu | MANAGER, OPERATOR, ANALYST, VIEWER | Vào được cổng doanh nghiệp /p2 với đúng vai trò của mình | FR-IDENTITY-001, FR-IDENTITY-002, FR-IDENTITY-003, FR-IDENTITY-009 |
| UC-IDENTITY-02 | Đăng nhập bằng Google SSO | MANAGER, OPERATOR, ANALYST, VIEWER | Đăng nhập mà không cần nhập mật khẩu Kaori | FR-IDENTITY-011, FR-IDENTITY-012, FR-IDENTITY-013 |
| UC-IDENTITY-03 | Khôi phục mật khẩu | Khách chưa đăng nhập | Đặt được mật khẩu mới khi quên mật khẩu cũ | FR-IDENTITY-006, FR-IDENTITY-007 |
| UC-IDENTITY-04 | Kích hoạt workspace bằng activation key | Khách chưa đăng nhập | Tạo tài khoản quản trị đầu tiên cho doanh nghiệp vừa được cấp workspace | FR-IDENTITY-010 |
| UC-IDENTITY-05 | Duy trì và kết thúc phiên làm việc | MANAGER, OPERATOR, ANALYST, VIEWER | Làm việc liên tục quá 15 phút mà không phải đăng nhập lại, và thoát an toàn khi xong | FR-IDENTITY-004, FR-IDENTITY-005, FR-IDENTITY-014, FR-IDENTITY-015 |
| UC-IDENTITY-06 | Quản lý vai trò thành viên | MANAGER | Mỗi thành viên có đúng vai trò cần cho công việc của họ | FR-IDENTITY-017, FR-IDENTITY-018 |
| UC-IDENTITY-07 | Đổi mật khẩu khi đang đăng nhập | MANAGER, OPERATOR, ANALYST, VIEWER | Thay mật khẩu đang dùng bằng mật khẩu mới mà không cần email đặt lại | FR-IDENTITY-008, FR-IDENTITY-009 |
| UC-IDENTITY-08 | Đồng ý chính sách khi đăng ký | Người đăng ký | tạo được tài khoản sau khi đã đọc và đồng ý hai văn bản bắt buộc | FR-IDENTITY-026, FR-IDENTITY-030, FR-IDENTITY-032 |
| UC-IDENTITY-09 | Đồng ý lại khi đăng nhập | Người dùng đã có tài khoản | tiếp tục dùng hệ thống sau khi chính sách thay đổi hoặc ở lần đăng nhập đầu | FR-IDENTITY-027, FR-IDENTITY-028, FR-IDENTITY-029, FR-IDENTITY-030 |
Luồng chi tiết của từng use case: [PRD-IDENTITY](PRD-IDENTITY.md).

## 8. Bản đồ màn hình

```mermaid
flowchart LR
    n0["Quên mật khẩu"]
    n1["Đăng nhập doanh nghiệp"]
    n2["Soạn chính sách ABAC"]
    n3["Nhật ký phân quyền"]
    n4["Vai trò tuỳ chỉnh"]
    n5["Phân quyền RBAC"]
    n6["Mô phỏng chính sách ABAC"]
    n7["Kích hoạt workspace"]
    n8["Đặt lại mật khẩu"]
    n9["Hoàn tất đăng nhập SSO"]
```
| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-IDENTITY-1 | `/login` | Đăng nhập doanh nghiệp | Khách chưa đăng nhập | Đã nối API | 2 |
| SRD-IDENTITY-2 | `/forgot-password` | Quên mật khẩu | Khách chưa đăng nhập | Đã nối API | 1 |
| SRD-IDENTITY-3 | `/reset-password` | Đặt lại mật khẩu | Khách chưa đăng nhập | Đã nối API | 1 |
| SRD-IDENTITY-4 | `/sso-callback` | Hoàn tất đăng nhập SSO | Khách chưa đăng nhập | Đã nối API | 1 |
| SRD-IDENTITY-5 | `/register` | Kích hoạt workspace | Khách chưa đăng nhập | Đã nối API | 1 |
| SRD-IDENTITY-6 | `/p2/authz/rbac` | Phân quyền RBAC | MANAGER | Đã nối API | 4 |
| SRD-IDENTITY-7 | `/p2/authz/custom-role` | Vai trò tuỳ chỉnh | MANAGER | Bản dựng tĩnh | 0 |
| SRD-IDENTITY-8 | `/p2/authz/abac-builder` | Soạn chính sách ABAC | MANAGER | Bản dựng tĩnh | 0 |
| SRD-IDENTITY-9 | `/p2/authz/simulate` | Mô phỏng chính sách ABAC | MANAGER | Bản dựng tĩnh | 0 |
| SRD-IDENTITY-10 | `/p2/authz/audits` | Nhật ký phân quyền | MANAGER | Bản dựng tĩnh | 0 |
## 9. Khoảng trống và giải pháp

Những chỗ phân hệ còn thiếu so với yêu cầu, mỗi chỗ kèm giải pháp đề xuất và lát cắt sẽ làm. Sổ đầy đủ: [GAPS](GAPS.md).

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-005 | **Không có bước đồng ý chính sách khi tạo tài khoản**<br>Form đăng ký không có ô đồng ý; liên kết Chính sách bảo mật ở trang đăng nhập chưa trỏ tới đâu; không có bảng lưu bằng chứng đồng ý. | Cao | Hai văn bản bắt buộc có phiên bản; backend từ chối đăng ký thiếu sự đồng ý; token chưa đồng ý chỉ gọi được endpoint chính sách; bản ghi đồng ý chỉ ghi thêm; đồng ý lại khi chính sách đổi. | S1 · kaori-auth | Đã có đặc tả | Đã kiểm trong mã |
| GAP-006 | **Hai cổng dùng chung kho đăng nhập của trình duyệt**<br>Đăng nhập cổng quản trị ở một tab làm tab doanh nghiệp bị đăng xuất. | Thấp | Mỗi cổng một kho token riêng (khoá lưu khác nhau) và một hàm làm mới token riêng; token của cổng này không dùng được ở cổng kia (đã được backend kiểm theo loại token). | S1 · frontend | Đề xuất | Đã gặp khi chạy thật |
| GAP-007 | **Xác thực nhiều lớp của người dùng doanh nghiệp chưa hoạt động trọn vẹn**<br>Có endpoint thiết lập xác thực nhiều lớp cho người dùng doanh nghiệp nhưng cửa vào chưa định tuyến, và bước đăng nhập không kiểm. | Trung bình | Đăng nhập hai bước dùng chung cho cả hai cổng. Doanh nghiệp đặt chính sách: bắt buộc với `MANAGER`, tuỳ chọn với vai khác. Product Owner chốt mặc định. | S1 · kaori-auth | Đề xuất | Agent báo, chưa kiểm lại |
| GAP-008 | **Đăng xuất không thu hồi được token**<br>Đăng xuất chỉ xoá token ở trình duyệt; token truy cập vẫn dùng được tới khi hết hạn. | Trung bình | Mỗi lần đăng nhập là một phiên có mã; token mang mã phiên; đăng xuất và rút lại sự đồng ý thu hồi phiên; lớp cửa vào kiểm phiên qua bộ đệm. | S1 · kaori-auth | Đề xuất | Agent báo, chưa kiểm lại |
## 10. Câu hỏi mở

- MFA cho người dùng doanh nghiệp: endpoint /p2/auth/mfa/* đã có nhưng gateway chưa định tuyến và POST /auth/login không kiểm tra MFA. Vai trò nào bắt buộc MFA và khi nào bật?
- Người dùng được mời có cờ must_change_password nhưng /login không xử lý cờ. Có cần màn hình đổi mật khẩu bắt buộc, hay chỉ dựa vào liên kết đặt lại trong email mời?
- Đăng xuất trên giao diện chỉ xoá token ở trình duyệt, không gọi POST /auth/logout, nên access token vẫn dùng được tới khi hết hạn 15 phút. Có chấp nhận rủi ro này không?
- Mỗi người dùng chỉ có một refresh token, nên đăng nhập trên thiết bị thứ hai làm thiết bị thứ nhất không làm mới phiên được. Đây là chủ ý hay cần hỗ trợ nhiều thiết bị?
- Sau SSO, giao diện chuyển tới /dashboard của giao diện ver 1 thay vì /p2/dashboard. Đích đúng là gì?
- Các endpoint /auth/* của người dùng doanh nghiệp trả ErrorResponse thay vì RFC 7807 như gateway và cổng platform. Có chuẩn hoá về một dạng lỗi không?
- Bốn màn hình /p2/authz/custom-role, abac-builder, simulate, audits gọi /api/v2 chưa tồn tại. Giữ route chờ Phase 2 hay gỡ khỏi bản phát hành?
- Permission Claims (FR-CLM-01..08) được tài liệu BA ghi là đã áp dụng cho một số route, nhưng JWT hiện không có claim permissions. Phạm vi và thời điểm triển khai thực tế là gì?
- CR-007: người dùng không đồng ý phiên bản mới thì dữ liệu tài khoản được giữ bao lâu trước khi xoá?
- CR-007: trang đăng ký và đăng nhập hiện chưa có ô đồng ý; liên kết Chính sách bảo mật ở trang đăng nhập chưa trỏ tới đâu.
