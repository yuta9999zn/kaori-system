---
code: PLAN-B63
title: "Kế hoạch B6.3: API nhóm P0 của nền"
doc_type: plan
section: 3
order: 8
---
> Kế hoạch triển khai bước B6.3 của [[page:BASE]] mục 12.5: các tính năng nền mức P0 còn thiếu ở backend Rust (T-22, T-14, T-19, T-01, T-02, T-03, T-04, T-06, T-15), theo thiết kế bảo mật ở [[page:BASE]] mục 12.6 và các ca `B6-SEC` trong [[page:TEST-SEC]]. Viết ngày 25/11/2026. Theo yêu cầu của Product Owner, kế hoạch qua một lượt rà độc lập trước khi viết mã; mỗi PR lại qua hai lượt rà mã và thử đột biến trước khi gộp.

## 1. Chia PR

Chín tính năng chia thành sáu PR, theo thứ tự rủi ro: lỗ hổng đang mở trước, rồi các cổng mà mọi route khác dựa vào, cuối cùng là route đọc.

| PR | Nội dung | Mã T | Migration | Phụ thuộc |
|---|---|---|---|---|
| B6.3a | Nhân viên chỉ mời người quản lý đầu tiên | T-22 (D21) | không | — |
| B6.3b | Cổng bắt buộc MFA theo phiên | T-14 phần 1 (D14) | 0159 | — |
| B6.3c | Khôi phục tài khoản hai người duyệt; đổi mật khẩu khi đang đăng nhập | T-14 phần 2 (D14, D19), T-11 kéo lên từ P1 | 0160 | B6.3b |
| B6.3d | Refresh token trong cookie; origin riêng mỗi cổng | T-19 (D15, D18) | không | B6.3b |
| B6.3e | Nhân viên đọc người dùng, workspace, cơ cấu; sửa và đình chỉ workspace | T-01, T-02, T-03 | 0161 (chỉ mục) | B6.3b |
| B6.3f | Thư mục nhân viên; đổi vai người dùng; danh mục module cho menu | T-04, T-06, T-15 | không | B6.3b |

B6.3c, B6.3d, B6.3e, B6.3f độc lập với nhau sau khi B6.3b gộp, nhưng làm tuần tự để mỗi lượt rà chỉ nhìn một thay đổi.

Ngoài phạm vi B6.3 (giữ ở B6.8): bảng `authz_denials` (T-10), tra cứu kiểm toán (T-09), chi tiết người dùng phía doanh nghiệp (T-08), phiên nhân viên ngắn hơn (T-21). Ca B6-SEC-08 phần "có dòng trong `authz_denials`" và B6-SEC-10, B6-SEC-11, B6-SEC-14, B6-SEC-21 viết ở B6.8.

## 2. B6.3a: chỉ mời người quản lý đầu tiên (T-22)

**Hiện trạng** (`kaori-admin/src/platform.rs` `invite_user`, `resend_user_invitation`; `invite.rs` `invite_into`): SUPER_ADMIN, ADMIN, CSM mời được mọi vai, kể cả khi pháp nhân đã có MANAGER; email đã có trong workspace thì được cấp thêm quyền; tài khoản đang chờ thì nhận lại token (`Reissue::Allowed`). Nhân viên có thể tự tạo hoặc chiếm tài khoản quản lý trong doanh nghiệp của khách.

**Thay đổi**

| Chỗ | Làm |
|---|---|
| `invite_user` | Vai phải là `MANAGER`, không thì 422 `PLATFORM.FIRST_MANAGER_ONLY`. Khoá dòng pháp nhân (`SELECT … FROM enterprises WHERE id = $1 FOR UPDATE`) rồi kiểm "chưa có MANAGER đang hoạt động": không tồn tại grant `role='MANAGER'`, `revoked_at IS NULL` của người dùng `status='active'`. Có rồi thì 409 `PLATFORM.FIRST_MANAGER_ONLY` ("Doanh nghiệp đã có người quản lý; người quản lý mời thêm người") |
| `invite_into` | Thay `Reissue` bằng chính sách cho email đã có: `Existing::GrantMore` (quản lý doanh nghiệp, giữ hành vi cũ: cấp thêm quyền, không phát lại token) và `Existing::Refuse` (nhân viên Kaori). Nhân viên mời email đã có trong workspace thì 409 `PLATFORM.FIRST_MANAGER_ONLY`; người đó do người quản lý bên khách mời. Email ở workspace khác giữ `USER.EMAIL_UNAVAILABLE` |
| `resend_user_invitation` | Chỉ phát lại khi tài khoản `invited` VÀ mọi grant còn sống của tài khoản là `MANAGER` VÀ mỗi pháp nhân đó vẫn chưa có MANAGER đang hoạt động (khoá dòng pháp nhân, cùng giao dịch). Không đạt thì 409 `PLATFORM.FIRST_MANAGER_ONLY` |
| Đặc tả OpenAPI | Mô tả route ghi rõ D21 |

Hai nhân viên cùng mời người quản lý đầu tiên cho một pháp nhân: khoá dòng pháp nhân xếp hàng hai giao dịch; cả hai lời mời được tạo vì chưa ai `active` (D21 cho phép, ví dụ khi gõ nhầm email lần đầu). Lời mời của quản lý doanh nghiệp (`POST /org/invitations`) không đổi.

**Kiểm thử** (Postgres thật, `kaori-admin` hoặc `kaori-server/tests`): mời vai khác MANAGER → 422; mời khi đã có MANAGER `active` → 409; mời khi MANAGER đầu tiên còn `invited` → được; mời email đã có trong workspace (đang hoạt động, đang chờ) → 409, không có grant mới, không có token; phát lại cho tài khoản chờ có grant OPERATOR → 409; phát lại sau khi pháp nhân đã có MANAGER `active` → 409; quản lý doanh nghiệp mời vẫn chạy như cũ. Ca B6-SEC-19. Thử đột biến: bỏ từng điều kiện trong câu kiểm phải làm một ca đỏ.

## 3. B6.3b: cổng bắt buộc MFA (T-14 phần 1)

**Hiện trạng:** cột `auth_sessions.mfa_verified` đã có và được chép qua mỗi lần làm mới; `mfa_confirm` đã đặt `mfa_verified = true` cho họ token hiện tại. Nhưng cổng phiên (`kaori_session_state`, mig 0154) không xét cờ này. Chỉ `PlatformAuth` chặn theo claim `mfa` của token; người dùng doanh nghiệp chưa bật MFA dùng được mọi route.

**Thay đổi**

| Chỗ | Làm |
|---|---|
| Mig 0159 | `CREATE OR REPLACE FUNCTION kaori_session_state`: lấy thêm `mfa_verified` của dòng phiên còn sống; thứ tự xét: `revoked` → `stale` → `consent_required` → **`mfa_required`** (mới) → `active`. Đồng ý chính sách đứng trước MFA (12.6 B). Giữ `SECURITY DEFINER`, `search_path`, quyền như cũ |
| `kaori-db` | `SessionState::MfaRequired` |
| `extract.rs` | `ActiveSession` (và vì thế `Auth`, `PlatformAuth`) trả 403 `AUTH.MFA_ENROLL_REQUIRED` khi `MfaRequired`. Bộ trích mới `MfaPendingSession` nhận `Active` và `MfaRequired`, từ chối `ConsentRequired`. `AnySession` không đổi. Kiểm claim `mfa` trong `PlatformAuth` giữ làm lớp thứ hai |
| `routes.rs` (auth) | `/auth/me`, `/auth/mfa/enroll`, `/auth/mfa/confirm` đổi sang `MfaPendingSession`. `/auth/switch-enterprise` giữ `ActiveSession` (bị chặn khi chưa qua MFA). `/auth/logout`, `/auth/policies/*` giữ `AnySession` |
| `mfa_confirm` | Cùng giao dịch: thu hồi các họ token khác của cùng chủ thể còn `mfa_verified = false` (lý do `mfa_enabled`). Phản hồi ghi rõ máy khách phải gọi làm mới để nhận token có `mfa = true` |
| Trần phiên chưa qua MFA | Đăng nhập và làm mới với `mfa = false`: hạn bỏ quên 1 giờ, tối đa 24 giờ tính từ đầu họ token (hằng số trong `service.rs`, không thêm biến cấu hình: không khách nào cần chỉnh) |
| Lớp chống gửi trùng | Đã chỉ nhận `SessionState::Active`; phiên `mfa_required` gọi route module bị handler chặn bằng `AUTH.MFA_ENROLL_REQUIRED` |
| `/auth/me` | Thêm trường `mfa_enrolled` (tài khoản đã bật) và `mfa_required` (phiên này chưa qua) để giao diện dẫn sang màn bật MFA |

**Ảnh hưởng tới kiểm thử có sẵn:** `kaori-auth/tests/auth_flow.rs`, `kaori-server/tests/n1_onboarding.rs`, testkit của `kaori-module` và module mẫu đang gọi route nghiệp vụ bằng phiên chưa bật MFA. Thêm hàm dựng sẵn "đăng nhập rồi bật MFA" (sinh mã TOTP bằng `kaori_auth::totp` với bí mật trả về từ bước bật) và đổi các kiểm thử dùng nó. Kịch bản N1 thêm bước bật MFA, đúng với D14.

**Kiểm thử:** B6-SEC-05 viết dạng duyệt toàn bộ đặc tả OpenAPI của `kaori-server`: với phiên chưa qua MFA, mọi route cần đăng nhập trả 403 `AUTH.MFA_ENROLL_REQUIRED`, trừ đúng danh sách của `MfaPendingSession` và `AnySession`. Thêm route mới mà quên cổng thì ca này đỏ. B6-SEC-18 (phiên khác bị thu hồi khi bật MFA). Token cấp trước thay đổi (claim thiếu `mfa`) bị chặn. Phiên chưa qua MFA làm mới sau 1 giờ bỏ quên → `AUTH.REFRESH_INVALID`. Thứ tự: phiên vừa thiếu đồng ý vừa chưa MFA nhận `POLICY.CONSENT_REQUIRED`.

## 4. B6.3c: khôi phục tài khoản, đổi mật khẩu (T-14 phần 2, T-11)

**Mig 0160**

| Đối tượng | Nội dung |
|---|---|
| `users.password_origin` | `text NOT NULL DEFAULT 'self' CHECK (password_origin IN ('self', 'staff_reset'))` |
| `account_recovery` | `id uuid DEFAULT gen_uuid_v7()` (K-21); `user_id`, `workspace_id`; `kind` ∈ `mfa_reset`, `full_reset`; `status` ∈ `requested`, `approved`, `rejected`, `cancelled`; `verification_method` ∈ danh sách cố định (`video_call`, `in_person`, `manager_confirmation`, `id_document_sighted`); `verification_ref text` (mã tham chiếu, không chứa dữ liệu cá nhân); `customer_confirmation_ref text` (bắt buộc với `full_reset`); `requested_by`, `requested_at`, `expires_at` (= `requested_at + 24 giờ`), `decided_by`, `decided_at`. Chỉ mục duy nhất một yêu cầu `requested` cho mỗi người dùng. RLS chỉ cho `kaori_is_admin()` |
| `account_recovery_notes` | Ghi chú tự do của người tạo; chỉ SUPER_ADMIN đọc; không vào kiểm toán (K-5) |

Hết hạn tính lúc đọc và lúc duyệt (`status = 'requested' AND expires_at < now()` coi là hết hạn), không cần việc nền.

**Route**

| Route | Ai | Làm |
|---|---|---|
| `POST /platform/users/{user}/recovery` | `mfa_reset`: SUPER_ADMIN, ADMIN, SUPPORT. `full_reset`: chỉ SUPER_ADMIN | Thân: `kind`, `verification_method`, `verification_ref`, `customer_confirmation_ref`, `note`, `totp_code`. Kiểm mã TOTP mới của chính người tạo (không dùng lại bước đã dùng). Khoá dòng `users`. `mfa_reset` bị từ chối khi `password_origin = 'staff_reset'` (409 `PLATFORM.RECOVERY_CONFLICT`). Còn yêu cầu đang mở thì 409. Thu hồi mọi token đặt lại mật khẩu đang mở của người dùng. D9 qua `ensure_workspace` |
| `POST /platform/recovery/{id}/approve` | SUPER_ADMIN, ADMIN | Thân: `totp_code`. Người duyệt khác người tạo; tài khoản người duyệt tạo từ 7 ngày trước trở lên; người duyệt không do người tạo mời trong 30 ngày (tra `invitations.created_by` của lời mời nhân viên); người duyệt được gán workspace (SUPER_ADMIN thấy mọi workspace); yêu cầu chưa hết hạn. Khoá dòng yêu cầu và dòng `users`. Duyệt `mfa_reset`: xoá `mfa_secret_enc`, `mfa_pending_enc`, `mfa_last_step`, thu hồi mọi phiên. Duyệt `full_reset`: như trên, cộng phát token đặt lại mật khẩu trả cho người duyệt một lần |
| `POST /platform/recovery/{id}/reject` | SUPER_ADMIN, ADMIN, hoặc người tạo (rút) | Đóng yêu cầu |
| `GET /platform/recovery` | SUPER_ADMIN, ADMIN | Yêu cầu đang mở trong workspace được gán |
| `POST /auth/password` (T-11) | Mọi phiên đã qua MFA | Thân: mật khẩu cũ, mật khẩu mới. Nhóm giới hạn tần suất `SignIn`; sai mật khẩu cũ tính vào bộ đếm khoá. Đặt `password_origin = 'self'`, thu hồi các phiên khác |

**`password_origin`:** đặt `staff_reset` khi người dùng dùng token đặt lại mật khẩu do nhân viên phát (D10 và D19): token đã đi qua tay nhân viên, nên nhân viên có thể đã tự đặt mật khẩu. Cổng phiên thêm trạng thái `password_change_required` (sau `mfa_required`) khi `password_origin = 'staff_reset'`; chỉ mở `/auth/password`, `/auth/me`, đăng xuất, chính sách. Với D10 (MFA còn nguyên), người dùng phải đổi mật khẩu thêm một lần; chấp nhận để luật đơn giản và đúng.

**Khẩn cấp cho nhân viên:** lệnh `kaori-server recover-admin --admin <id> --token-file <đường dẫn>` (cùng khuôn với `bootstrap-admin`): xoá MFA của một nhân viên, thu hồi phiên, phát token đặt lại mật khẩu, ghi kiểm toán `Actor::System` kèm lý do bắt buộc. Dùng khi SUPER_ADMIN duy nhất mất điện thoại, hoặc nhân viên quên mật khẩu (câu hỏi mở của PLATFORM).

**Kiểm thử:** B6-SEC-06, B6-SEC-07 (cả hai giao dịch song song: phát token đặt lại mật khẩu đúng lúc duyệt; chạy bằng hai kết nối thật), duyệt khi đã hết hạn, người duyệt mới tạo tài khoản, người duyệt do người tạo mời, TOTP dùng lại bước cũ, `full_reset` do ADMIN mở → 403, ghi chú không có trong `audit_log`. Thử đột biến các điều kiện người duyệt.

## 5. B6.3d: cookie và origin (T-19)

**Cấu hình** (`kaori-core` `Config`)

| Biến | Nghĩa | Production |
|---|---|---|
| `KAORI_WEB_ORIGINS_ENTERPRISE`, `KAORI_WEB_ORIGINS_PLATFORM` | Danh sách origin của từng cổng | Bắt buộc, chỉ `https://`; thiếu thì tiến trình không khởi động (B6-SEC-23) |
| `KAORI_AUTH_BODY_TOKENS` | Cho máy khách không phải trình duyệt nhận refresh token trong thân | Phải `false`; khác thì không khởi động |
| `KAORI_CORS_ORIGINS` | Bỏ; danh sách CORS = hợp hai danh sách trên | — |

**Route xác thực có cookie:** đăng nhập (hai cổng), `mfa/verify`, nhận lời mời, làm mới (hai route), đăng xuất. Một bộ trích `WebClient` quyết định chế độ theo kênh vào:

| Request | Chế độ |
|---|---|
| Có `Origin`, nằm trong danh sách của đúng cổng, có `X-Kaori-CSRF: 1` | Cookie: refresh token chỉ ở `Set-Cookie`, thân không có |
| Có `Origin` nhưng ngoài danh sách, sai cổng, `null`, hoặc thiếu `X-Kaori-CSRF` | 403 `AUTH.ORIGIN_REJECTED` |
| Không có `Origin` | Thân (cách cũ) khi `KAORI_AUTH_BODY_TOKENS=true`; không thì 403 |

Cổng của request: đăng nhập theo route; `mfa/verify` và nhận lời mời theo loại chủ thể của challenge hay lời mời; làm mới theo route; đăng xuất theo phiên.

**Làm mới:** thêm `POST /auth/platform/refresh`. Mỗi route kiểm `subject_kind` của dòng phiên khớp với route, sai thì `AUTH.REFRESH_INVALID` (B6-SEC-03). Token đọc từ cookie (`__Host-kaori_rt` hoặc `__Host-kaori_prt`) hoặc từ thân, không bao giờ cả hai (`AUTH.REFRESH_AMBIGUOUS`). Hai cookie trùng tên thì từ chối (đọc thẳng header `Cookie`, không dùng thư viện gộp cookie trùng). Nhóm giới hạn tần suất `Refresh` cho cả hai route.

**Cookie:** `HttpOnly; Secure; SameSite=Strict; Path=/`, `Max-Age` = hạn của refresh token vừa cấp. Đăng xuất và thu hồi phiên hiện tại đặt `Max-Age=0`. Tự viết hàm dựng `Set-Cookie` trong `kaori-auth`, không thêm phụ thuộc.

**Ân hạn ở chế độ cookie:** token gửi lại trong 10 giây sau khi bị thay thì chỉ cấp access token mới: không xoay, không thu hồi dòng đang sống, không đặt lại cookie. Chế độ thân giữ hành vi 30 giây hiện có. Ca B6-SEC-04 chạy hai lần làm mới đồng thời với cả hai thứ tự phản hồi.

**CORS:** `allow_credentials(true)`, thêm `x-kaori-csrf` vào header được phép.

**Kiểm thử:** B6-SEC-01, 02, 03, 04, 16, 17, 23; đăng xuất xoá cookie; cookie đúng `Max-Age`; production thiếu origin không khởi động.

## 6. B6.3e: nhân viên đọc dữ liệu khách, sửa workspace (T-01, T-02, T-03)

| Route | Ai | Ghi chú |
|---|---|---|
| `GET /platform/workspaces/{ws}/users` | Mọi vai, D9 | Phân trang con trỏ (tối đa 200); lọc `status`, `enterprise_id`; không trả bí mật MFA, chỉ trả `mfa_enrolled` |
| `POST /platform/users/search` | Mọi vai, D9 | Thân `{ email }`; chỉ tìm trong workspace được gán (SUPER_ADMIN: mọi workspace); email không vào log, URL, kiểm toán (K-5) |
| `GET /platform/users/{user}` | Mọi vai, D9 | Kèm grant theo pháp nhân |
| `GET /platform/workspaces/{ws}` | Mọi vai, D9 | Kèm số pháp nhân, số người dùng theo trạng thái |
| `PATCH /platform/workspaces/{ws}` | Tên: SUPER_ADMIN, ADMIN. `status` `active`↔`suspended`: SUPER_ADMIN, ADMIN. `closed`: chỉ SUPER_ADMIN, kèm `confirm_code` phải trùng mã workspace | Đóng không xoá dữ liệu (K-2). Đình chỉ, đóng cắt phiên ở request kế tiếp (cổng phiên đã xét `workspaces.status`) |
| `GET /platform/enterprises/{ent}/branches`, `.../departments` | Mọi vai, D9 | |
| `GET /org/branches`, `GET /org/departments` | Người dùng doanh nghiệp | Trong phạm vi pháp nhân (RLS đã có); ngoài phạm vi trả 404 (VC-01) |

**Kiểm toán việc đọc (12.6 D):** mỗi request đọc dữ liệu khách của nhân viên ghi một dòng `platform.<đối tượng>_read` cho mỗi pháp nhân liên quan (danh sách: một dòng cho workspace kèm số dòng trả về; chi tiết: theo pháp nhân của đối tượng). `details` chỉ chứa khoá trong danh sách cho phép. Mig 0161 thêm chỉ mục `audit_log (workspace_id, occurred_at DESC)` và `(actor_id, occurred_at DESC)` phục vụ đọc sau này.

**Kiểm thử:** `d9_*` cho mọi route mới (nhân viên không được gán → 404, không ghi dữ liệu ra); B6-SEC-09; B6-SEC-20 (ADMIN đóng workspace → 403); đình chỉ workspace thì phiên người dùng bị cắt ngay; chéo tenant cho `/org/branches`, `/org/departments`.

## 7. B6.3f: thư mục nhân viên, đổi vai, danh mục module (T-04, T-06, T-15)

| Route | Ai | Ghi chú |
|---|---|---|
| `GET /platform/admins`, `GET /platform/admins/{admin}` | SUPER_ADMIN | Kèm workspace được gán, `mfa_enrolled` |
| `PATCH /platform/admins/{admin}` | SUPER_ADMIN | `role`, `status` (`active`, `disabled`). Không đổi chính mình (409 `PLATFORM.SELF_CHANGE`). Khoá mọi dòng SUPER_ADMIN đang hoạt động (`FOR UPDATE`) trước khi hạ vai hay vô hiệu hoá một SUPER_ADMIN; không còn ai thì 409 `PLATFORM.LAST_SUPER_ADMIN`. Vô hiệu hoá thu hồi mọi phiên |
| `PATCH /org/users/{user}/grants/{enterprise}` | MANAGER có quyền ở cả pháp nhân (không bị giới hạn chi nhánh) | Đổi `role`, `branch_id`, `department_id`. Không đổi quyền của chính mình. Hạ vai MANAGER đang hoạt động cuối cùng → 409 `ORG.LAST_MANAGER` (khoá dòng pháp nhân). Kiểm toán ghi vai cũ, vai mới. Token cũ nhận `AUTH.TOKEN_STALE` (trigger đã tăng phiên bản quyền) |
| `PATCH /platform/users/{user}/grants/{enterprise}` | SUPER_ADMIN, ADMIN, D9 | Như trên; không nâng ai lên MANAGER khi pháp nhân đã có MANAGER đang hoạt động (giữ tinh thần D21) |
| `GET /org/modules` | Người dùng doanh nghiệp | Từ registry module: mã, tên hiển thị (vi, en), đường dẫn trang, quyền cần để xem. Chỉ trả module người gọi có quyền xem; menu chỉ là tiện ích, route module vẫn kiểm quyền |

`GET /org/modules` cần thêm vào trait `Module` hai trường tên hiển thị và đường dẫn trang; cập nhật module mẫu và khuôn của `tools/new-module` cùng PR.

**Kiểm thử:** tự hạ vai, hạ SUPER_ADMIN cuối cùng (hai giao dịch song song), hạ MANAGER cuối cùng, quản lý bị giới hạn chi nhánh đổi vai → 403, nhân viên nâng thành MANAGER thứ hai → 409, token cũ `TOKEN_STALE` sau đổi vai, B6-SEC-15 (gọi thẳng route bị ẩn khỏi menu).

## 8. Việc chung cho mọi PR

| Việc | Cách |
|---|---|
| Mã lỗi mới | Thêm vào [[page:ERR-LOG]] và `messages.json` (có bản tiếng Anh) cùng PR: `PLATFORM.FIRST_MANAGER_ONLY`, `AUTH.MFA_ENROLL_REQUIRED`, `AUTH.PASSWORD_CHANGE_REQUIRED`, `PLATFORM.RECOVERY_CONFLICT`, `PLATFORM.RECOVERY_APPROVER_INVALID`, `PLATFORM.RECOVERY_EXPIRED`, `PLATFORM.REAUTH_INVALID`, `AUTH.ORIGIN_REJECTED`, `AUTH.REFRESH_AMBIGUOUS`, `AUTH.COOKIE_DUPLICATE`, `PLATFORM.SELF_CHANGE`, `PLATFORM.LAST_SUPER_ADMIN`, `WORKSPACE.CLOSE_CONFIRM_MISMATCH` |
| Đặc tả | Sinh lại `docs/api-specs/kaori.openapi.json`; kiểm thử hợp đồng của `kaori-http` xanh |
| Schema | Migration mới theo K-21; ảnh chụp schema của CI sinh lại |
| Tài liệu | Cập nhật trạng thái yêu cầu ở IDENTITY, ORG, PLATFORM ("Chưa có" → "Một phần" khi có API) và đánh dấu ca B6-SEC đã viết |
| Rà soát | Trước khi mở PR: `rust-backend-reviewer` và `invariant-auditor`; thử đột biến các điều kiện bảo mật |
| Cổng CI | `cargo fmt`, `clippy -D warnings`, kiểm thử với Postgres thật, `cargo audit`, `kdocs check` |

## 9. Rủi ro

| Rủi ro | Giảm |
|---|---|
| Cổng MFA làm gãy hàng loạt kiểm thử có sẵn | Thêm hàm dựng sẵn bật MFA trước, đổi kiểm thử trong cùng PR; chạy toàn bộ workspace |
| Cookie hỏng khi giao diện và API khác site | Điều kiện triển khai ở 12.6 A; ca B6-SEC-23; ở máy lập trình dùng `localhost` cho cả hai |
| Đổi chữ ký `invite_into` ảnh hưởng `kaori-admin/src/org.rs` | Kiểu `Existing` buộc mọi chỗ gọi chọn rõ; kiểm thử cũ của lời mời doanh nghiệp giữ nguyên |
| `password_change_required` khoá người dùng nếu `POST /auth/password` lỗi | Kiểm thử trọn luồng D10 và D19 tới khi đăng nhập được |
