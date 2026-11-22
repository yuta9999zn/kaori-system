---
code: PRD-IDENTITY
title: "Yêu cầu sản phẩm: Định danh và truy cập"
doc_type: prd
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/prd.md + docs/source/data/modules/IDENTITY.json
hash: sha256:f9182f31941523ad875a567e8a7830c2dcbd9e3b03e361b12e7e32651efdb746
---

# Yêu cầu sản phẩm: Định danh và truy cập

| Mục | Nội dung |
|---|---|
| Phân hệ | Định danh và truy cập (IDENTITY) |
| Tài liệu liên quan | [FDD-IDENTITY](FDD-IDENTITY.md) · [SRD-IDENTITY](SRD-IDENTITY.md) · [RTM](RTM.md) |

## 1. Mô tả

Phân hệ xác thực người dùng doanh nghiệp (mật khẩu, SSO, activation key), cấp và kiểm tra JWT, và phân quyền theo vai trò (RBAC) cho cổng /p2.

## 2. Danh sách tính năng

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
## 3. User story

| Mã | User story | Use case |
|---|---|---|
| US-IDENTITY-01 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Vào được cổng doanh nghiệp /p2 với đúng vai trò của mình. | UC-IDENTITY-01 |
| US-IDENTITY-02 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Đăng nhập mà không cần nhập mật khẩu Kaori. | UC-IDENTITY-02 |
| US-IDENTITY-03 | Là **Khách chưa đăng nhập**, tôi muốn Đặt được mật khẩu mới khi quên mật khẩu cũ. | UC-IDENTITY-03 |
| US-IDENTITY-04 | Là **Khách chưa đăng nhập**, tôi muốn Tạo tài khoản quản trị đầu tiên cho doanh nghiệp vừa được cấp workspace. | UC-IDENTITY-04 |
| US-IDENTITY-05 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Làm việc liên tục quá 15 phút mà không phải đăng nhập lại, và thoát an toàn khi xong. | UC-IDENTITY-05 |
| US-IDENTITY-06 | Là **MANAGER**, tôi muốn Mỗi thành viên có đúng vai trò cần cho công việc của họ. | UC-IDENTITY-06 |
| US-IDENTITY-07 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Thay mật khẩu đang dùng bằng mật khẩu mới mà không cần email đặt lại. | UC-IDENTITY-07 |
| US-IDENTITY-08 | Là **Người đăng ký**, tôi muốn tạo được tài khoản sau khi đã đọc và đồng ý hai văn bản bắt buộc. | UC-IDENTITY-08 |
| US-IDENTITY-09 | Là **Người dùng đã có tài khoản**, tôi muốn tiếp tục dùng hệ thống sau khi chính sách thay đổi hoặc ở lần đăng nhập đầu. | UC-IDENTITY-09 |
## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [TC-IDENTITY](TC-IDENTITY.md) sinh từ chính các luồng này.

### UC-IDENTITY-01 · Đăng nhập bằng email và mật khẩu

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Vào được cổng doanh nghiệp /p2 với đúng vai trò của mình |
| Kích hoạt | Người dùng mở /login và bấm đăng nhập |
| Điều kiện trước | Tài khoản đã tồn tại trong enterprise_users với trạng thái active |
| Kết quả sau | Trình duyệt giữ access token và refresh token; thời điểm đăng nhập gần nhất được cập nhật; bộ đếm lần sai bị xoá |
| Yêu cầu | FR-IDENTITY-001, FR-IDENTITY-002, FR-IDENTITY-003, FR-IDENTITY-009 |
| Màn hình | `/login` |

**Luồng chính**

1. Người dùng nhập email và mật khẩu
2. Hệ thống kiểm tra email không đang bị khoá
3. Hệ thống đối chiếu mật khẩu với băm đã lưu và kiểm tra trạng thái tài khoản
4. Hệ thống cấp access token, refresh token và trả vai trò, enterprise_id, user_id
5. Giao diện lưu token và chuyển tới /p2/dashboard

**Luồng phụ**

- AF-01: Người dùng chọn nút tiếp tục với Google, luồng chuyển sang UC-IDENTITY-02
- AF-02: Tài khoản mới được mời, backend trả mustChangePassword=true; giao diện hiện chưa xử lý cờ này và vẫn vào dashboard

**Luồng ngoại lệ**

- EX-01: Sai email hoặc mật khẩu → hệ thống trả 401 INVALID_CREDENTIALS và tăng bộ đếm lần sai
- EX-02: Đủ 5 lần sai → hệ thống trả 423 LOCKED kèm số giây còn lại, giao diện hiện số phút phải chờ
- EX-03: Tài khoản không ở trạng thái active → hệ thống trả 401 với thông báo tài khoản không hoạt động

### UC-IDENTITY-02 · Đăng nhập bằng Google SSO

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Đăng nhập mà không cần nhập mật khẩu Kaori |
| Kích hoạt | Người dùng bấm nút tiếp tục với Google trên /login |
| Điều kiện trước | GOOGLE_CLIENT_ID và secret đã cấu hình; email Google của người dùng đã được mời vào doanh nghiệp |
| Kết quả sau | Liên kết sso_identities được tạo hoặc cập nhật; người dùng có cặp JWT như đăng nhập mật khẩu; cờ must_change_password bị xoá |
| Yêu cầu | FR-IDENTITY-011, FR-IDENTITY-012, FR-IDENTITY-013 |
| Màn hình | `/login`, `/sso-callback` |

**Luồng chính**

1. Giao diện gọi endpoint start kèm return_url trỏ về /sso-callback
2. Hệ thống lưu state và trả URL uỷ quyền của Google
3. Người dùng xác nhận trên trang Google và được chuyển về endpoint callback
4. Hệ thống kiểm tra state, đổi code lấy thông tin người dùng, tìm tài khoản theo email đã xác minh
5. Hệ thống phát hành sso_code và chuyển trình duyệt về /sso-callback
6. Giao diện đổi sso_code lấy JWT qua auth-service và vào ứng dụng

**Luồng phụ**

- AF-01: Người dùng chọn Microsoft → hệ thống trả 503 vì nhà cung cấp chưa cấu hình, giao diện báo SSO chưa sẵn sàng

**Luồng ngoại lệ**

- EX-01: Email chưa được xác minh ở nhà cung cấp hoặc không khớp tài khoản nào → callback trả 403
- EX-02: sso_code đã dùng hoặc quá 60 giây → auth-service trả 410, giao diện báo mã đã hết hạn
- EX-03: sso_code không tồn tại → auth-service trả 404
- EX-04: auth-service không gọi được ai-orchestrator hoặc thiếu token nội bộ → trả 502 hoặc 503

### UC-IDENTITY-03 · Khôi phục mật khẩu

| Mục | Nội dung |
|---|---|
| Tác nhân | Khách chưa đăng nhập |
| Mục tiêu | Đặt được mật khẩu mới khi quên mật khẩu cũ |
| Kích hoạt | Người dùng bấm quên mật khẩu trên /login |
| Điều kiện trước | Người dùng truy cập được hộp thư của email đã đăng ký |
| Kết quả sau | Mật khẩu mới có hiệu lực; token đặt lại bị đánh dấu đã dùng; refresh token cũ bị xoá |
| Yêu cầu | FR-IDENTITY-006, FR-IDENTITY-007 |
| Màn hình | `/forgot-password`, `/reset-password` |

**Luồng chính**

1. Người dùng nhập email trên /forgot-password
2. Hệ thống tạo token đặt lại, lưu băm SHA-256 của token và gửi email chứa liên kết /reset-password
3. Người dùng mở liên kết và nhập mật khẩu mới
4. Hệ thống kiểm tra token, lưu mật khẩu mới và vô hiệu token
5. Giao diện chuyển về /login kèm thông báo thành công

**Luồng phụ**

- AF-01: Người dùng được mời dùng cùng liên kết đặt lại để đặt mật khẩu lần đầu

**Luồng ngoại lệ**

- EX-01: Email không tồn tại → hệ thống vẫn trả 200 và không gửi email
- EX-02: Token hết hạn, đã dùng hoặc sai → hệ thống trả 400 INVALID_TOKEN
- EX-03: Mật khẩu mới ngắn hơn 8 ký tự → hệ thống từ chối do vi phạm ràng buộc dữ liệu

### UC-IDENTITY-04 · Kích hoạt workspace bằng activation key

| Mục | Nội dung |
|---|---|
| Tác nhân | Khách chưa đăng nhập |
| Mục tiêu | Tạo tài khoản quản trị đầu tiên cho doanh nghiệp vừa được cấp workspace |
| Kích hoạt | Người dùng mở /register với activation key nhận từ nhân viên Kaori |
| Điều kiện trước | Workspace đã được tạo và có bản ghi doanh nghiệp; key chưa bị thu hồi |
| Kết quả sau | Có một tài khoản MANAGER active; key bị thu hồi; người dùng đã đăng nhập |
| Yêu cầu | FR-IDENTITY-010 |
| Màn hình | `/register` |

**Luồng chính**

1. Người dùng dán activation key ở bước 1
2. Người dùng nhập email, mật khẩu và tên hiển thị ở bước 2
3. Hệ thống kiểm tra key còn hiệu lực và tìm doanh nghiệp gắn với workspace của key
4. Hệ thống tạo tài khoản MANAGER, thu hồi key, cấp cặp JWT
5. Giao diện lưu token và chuyển tới /p2/dashboard

**Luồng phụ**

- AF-01: Người dùng mở địa chỉ cũ /onboarding → giao diện chuyển hướng sang /register

**Luồng ngoại lệ**

- EX-01: Key sai, đã thu hồi hoặc đã dùng → hệ thống trả 400 INVALID_KEY
- EX-02: Workspace của key chưa có bản ghi doanh nghiệp → hệ thống cũng trả 400 INVALID_KEY

### UC-IDENTITY-05 · Duy trì và kết thúc phiên làm việc

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Làm việc liên tục quá 15 phút mà không phải đăng nhập lại, và thoát an toàn khi xong |
| Kích hoạt | Access token hết hạn giữa phiên, hoặc người dùng bấm đăng xuất |
| Điều kiện trước | Người dùng đã đăng nhập và trình duyệt còn refresh token |
| Kết quả sau | Cặp token mới thay cặp cũ, hoặc token bị xoá khỏi trình duyệt sau khi đăng xuất |
| Yêu cầu | FR-IDENTITY-004, FR-IDENTITY-005, FR-IDENTITY-014, FR-IDENTITY-015 |
| Màn hình | `/login` |

**Luồng chính**

1. Một request nhận mã 401 vì access token hết hạn
2. Giao diện gọi POST /auth/refresh với refresh token đang giữ
3. Hệ thống kiểm tra refresh token khớp bản đang lưu và chưa từng dùng
4. Hệ thống cấp cặp token mới và thay refresh token đang lưu
5. Giao diện gửi lại request ban đầu với access token mới

**Luồng phụ**

- AF-01: Người dùng bấm đăng xuất → giao diện xoá token ở trình duyệt và chuyển về /login; endpoint POST /auth/logout hiện chưa được giao diện gọi

**Luồng ngoại lệ**

- EX-01: Refresh token hết hạn, đã bị thay hoặc đã dùng → hệ thống trả 401 INVALID_TOKEN, giao diện xoá token và chuyển về /login
- EX-02: Access token nằm trong danh sách thu hồi → gateway trả 401 AUTH.TOKEN_REVOKED

### UC-IDENTITY-06 · Quản lý vai trò thành viên

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Mỗi thành viên có đúng vai trò cần cho công việc của họ |
| Kích hoạt | MANAGER mở /p2/authz/rbac |
| Điều kiện trước | Người dùng đăng nhập với vai trò MANAGER |
| Kết quả sau | Vai trò hoặc trạng thái của thành viên được cập nhật trong enterprise_users và có hiệu lực từ lần cấp token kế tiếp |
| Yêu cầu | FR-IDENTITY-017, FR-IDENTITY-018 |
| Màn hình | `/p2/authz/rbac` |

**Luồng chính**

1. Hệ thống tải danh sách thành viên của doanh nghiệp
2. MANAGER chọn một thành viên và chọn vai trò mới trong bốn vai trò
3. Hệ thống kiểm tra người gọi là MANAGER và thay đổi không làm mất MANAGER cuối cùng
4. Hệ thống lưu vai trò mới và giao diện cập nhật danh sách

**Luồng phụ**

- AF-01: MANAGER mời thành viên mới bằng email và vai trò ngay trên màn hình này
- AF-02: MANAGER tạm ngừng hoặc kích hoạt lại một thành viên
- AF-03: MANAGER xoá một thành viên; hệ thống xoá mềm bằng cách đặt trạng thái deleted

**Luồng ngoại lệ**

- EX-01: Người gọi không phải MANAGER → hệ thống trả 403
- EX-02: Thay đổi làm doanh nghiệp không còn MANAGER active → hệ thống trả 409 last-manager
- EX-03: Email mời đã tồn tại trong doanh nghiệp → hệ thống trả 409 user-already-exists

### UC-IDENTITY-07 · Đổi mật khẩu khi đang đăng nhập

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Thay mật khẩu đang dùng bằng mật khẩu mới mà không cần email đặt lại |
| Kích hoạt | Client gọi POST /auth/users/me/change-password kèm access token |
| Điều kiện trước | Người dùng đã đăng nhập và biết mật khẩu hiện tại |
| Kết quả sau | Mật khẩu mới có hiệu lực; cờ must_change_password bị tắt; refresh token bị xoá nên các phiên khác phải đăng nhập lại |
| Yêu cầu | FR-IDENTITY-008, FR-IDENTITY-009 |
| Màn hình |  |

**Luồng chính**

1. Client gửi mật khẩu hiện tại và mật khẩu mới
2. Gateway kiểm tra JWT và chuyển X-User-ID xuống auth-service
3. Hệ thống đối chiếu mật khẩu hiện tại
4. Hệ thống lưu mật khẩu mới và trả 204

**Luồng phụ**

- AF-01: Người dùng được mời đổi mật khẩu ngay lần đăng nhập đầu; luồng này cần màn hình riêng, hiện chưa có

**Luồng ngoại lệ**

- EX-01: Mật khẩu hiện tại sai → hệ thống trả 400 INVALID_PASSWORD
- EX-02: Request không đi qua gateway nên thiếu X-User-ID → hệ thống trả 401 UNAUTHENTICATED

### UC-IDENTITY-08 · Đồng ý chính sách khi đăng ký

| Mục | Nội dung |
|---|---|
| Tác nhân | Người đăng ký |
| Mục tiêu | tạo được tài khoản sau khi đã đọc và đồng ý hai văn bản bắt buộc |
| Kích hoạt | Người dùng mở form đăng ký |
| Điều kiện trước | Có khoá kích hoạt hợp lệ; hai văn bản đã có phiên bản hiện hành |
| Kết quả sau | Tài khoản được tạo cùng hai bản ghi đồng ý |
| Yêu cầu | FR-IDENTITY-026, FR-IDENTITY-030, FR-IDENTITY-032 |
| Màn hình | `/register` |

**Luồng chính**

1. Người dùng điền thông tin đăng ký
2. Người dùng mở và đọc toàn văn từng văn bản
3. Người dùng tự đánh dấu hai ô đồng ý
4. Người dùng bấm đăng ký
5. Hệ thống kiểm phiên bản đã đồng ý là bản hiện hành
6. Hệ thống tạo tài khoản và hai bản ghi đồng ý trong cùng một giao dịch

**Luồng phụ**

- AF-01: Người dùng đổi ngôn ngữ giao diện → toàn văn hiển thị bằng ngôn ngữ mới, các ô đồng ý trở về chưa đánh dấu

**Luồng ngoại lệ**

- EX-01: Thiếu một trong hai ô → nút đăng ký không bật; gọi thẳng API thì nhận lỗi POLICY.CONSENT_MISSING, không tài khoản nào được tạo
- EX-02: Chính sách vừa có phiên bản mới trong lúc người dùng điền form → hệ thống trả POLICY.VERSION_OUTDATED, giao diện tải bản mới và yêu cầu đồng ý lại

### UC-IDENTITY-09 · Đồng ý lại khi đăng nhập

| Mục | Nội dung |
|---|---|
| Tác nhân | Người dùng đã có tài khoản |
| Mục tiêu | tiếp tục dùng hệ thống sau khi chính sách thay đổi hoặc ở lần đăng nhập đầu |
| Kích hoạt | Đăng nhập thành công nhưng chưa đồng ý bản hiện hành |
| Điều kiện trước | Tài khoản hợp lệ |
| Kết quả sau | Có bản ghi đồng ý cho bản hiện hành; người dùng vào được hệ thống |
| Yêu cầu | FR-IDENTITY-027, FR-IDENTITY-028, FR-IDENTITY-029, FR-IDENTITY-030 |
| Màn hình | `/login` |

**Luồng chính**

1. Người dùng đăng nhập
2. Hệ thống báo còn thiếu sự đồng ý và danh sách phiên bản
3. Giao diện hiện điều đã thay đổi và toàn văn
4. Người dùng đánh dấu và bấm đồng ý
5. Hệ thống ghi bản ghi đồng ý
6. Người dùng vào hệ thống

**Luồng phụ**

- AF-01: Người dùng được mời hoặc đăng nhập một lần lần đầu → cùng màn hình, không có phần điều đã thay đổi

**Luồng ngoại lệ**

- EX-01: Người dùng không đồng ý → hệ thống đăng xuất; tài khoản giữ nguyên nhưng chưa dùng được
- EX-02: Token chưa đồng ý gọi một endpoint nghiệp vụ → lỗi 403 POLICY.CONSENT_REQUIRED

## 5. Màn hình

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
Đặc tả từng màn hình: [SRD-IDENTITY](SRD-IDENTITY.md).

## 6. Truy vết

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-IDENTITY-001 | Đăng nhập bằng email và mật khẩu | Đã có | UC-IDENTITY-01 | `/login` | 6 |
| FR-IDENTITY-002 | Khoá tạm khi đăng nhập sai | Đã có | UC-IDENTITY-01 | `/login` | 6 |
| FR-IDENTITY-003 | Cấp JWT RS256 có thời hạn | Đã có | UC-IDENTITY-01 | `/login` | 6 |
| FR-IDENTITY-004 | Làm mới token có xoay vòng | Đã có | UC-IDENTITY-05 | `/login` | 4 |
| FR-IDENTITY-005 | Đăng xuất thu hồi token | Một phần | UC-IDENTITY-05 | `/login` | 4 |
| FR-IDENTITY-006 | Yêu cầu đặt lại mật khẩu | Đã có | UC-IDENTITY-03 | `/forgot-password`<br>`/reset-password` | 5 |
| FR-IDENTITY-007 | Đặt lại mật khẩu bằng token | Đã có | UC-IDENTITY-03 | `/forgot-password`<br>`/reset-password` | 5 |
| FR-IDENTITY-008 | Đổi mật khẩu khi đang đăng nhập | Một phần | UC-IDENTITY-07 | — | 4 |
| FR-IDENTITY-009 | Bắt buộc đổi mật khẩu lần đầu | Một phần | UC-IDENTITY-01, UC-IDENTITY-07 | `/login` | 10 |
| FR-IDENTITY-010 | Kích hoạt workspace bằng activation key | Đã có | UC-IDENTITY-04 | `/register` | 4 |
| FR-IDENTITY-011 | Đăng nhập SSO qua Google | Đã có | UC-IDENTITY-02 | `/login`<br>`/sso-callback` | 6 |
| FR-IDENTITY-012 | SSO chỉ cho người đã được mời | Đã có | UC-IDENTITY-02 | `/login`<br>`/sso-callback` | 6 |
| FR-IDENTITY-013 | Đăng nhập SSO qua Microsoft | Một phần | UC-IDENTITY-02 | `/login`<br>`/sso-callback` | 6 |
| FR-IDENTITY-014 | Gateway kiểm tra JWT mọi request | Đã có | UC-IDENTITY-05 | `/login` | 4 |
| FR-IDENTITY-015 | Chuyển danh tính qua header tin cậy | Đã có | UC-IDENTITY-05 | `/login` | 4 |
| FR-IDENTITY-016 | Lỗi xác thực theo RFC 7807 | Một phần | **chưa có use case** | — | — |
| FR-IDENTITY-017 | RBAC bốn vai trò doanh nghiệp | Đã có | UC-IDENTITY-06 | `/p2/authz/rbac` | 7 |
| FR-IDENTITY-018 | Màn hình quản lý vai trò thành viên | Đã có | UC-IDENTITY-06 | `/p2/authz/rbac` | 7 |
| FR-IDENTITY-019 | MFA TOTP cho người dùng doanh nghiệp | Một phần | **chưa có use case** | — | — |
| FR-IDENTITY-020 | Xoay khoá mã hoá trường dữ liệu | Một phần | **chưa có use case** | — | — |
| FR-IDENTITY-021 | Vai trò chức năng theo phòng ban | Đã có | **chưa có use case** | — | — |
| FR-IDENTITY-022 | ABAC và mô phỏng chính sách | Chưa có | **chưa có use case** | — | — |
| FR-IDENTITY-023 | Vai trò tuỳ chỉnh | Chưa có | **chưa có use case** | — | — |
| FR-IDENTITY-024 | Nhật ký sự kiện phân quyền | Chưa có | **chưa có use case** | — | — |
| FR-IDENTITY-025 | Permission Claims trong JWT | Chưa có | **chưa có use case** | — | — |
| FR-IDENTITY-026 | Đồng ý chính sách khi đăng ký | Chưa có | UC-IDENTITY-08 | `/register` | 4 |
| FR-IDENTITY-027 | Đồng ý ở lần đăng nhập đầu | Chưa có | UC-IDENTITY-09 | `/login` | 4 |
| FR-IDENTITY-028 | Chặn tài khoản chưa đồng ý | Chưa có | UC-IDENTITY-09 | `/login` | 4 |
| FR-IDENTITY-029 | Đồng ý lại khi chính sách đổi | Chưa có | UC-IDENTITY-09 | `/login` | 4 |
| FR-IDENTITY-030 | Lưu bằng chứng đồng ý | Chưa có | UC-IDENTITY-08, UC-IDENTITY-09 | `/login`<br>`/register` | 8 |
| FR-IDENTITY-031 | Rút lại sự đồng ý | Chưa có | **chưa có use case** | — | — |
| FR-IDENTITY-032 | Xem toàn văn chính sách công khai | Chưa có | UC-IDENTITY-08 | `/register` | 4 |
