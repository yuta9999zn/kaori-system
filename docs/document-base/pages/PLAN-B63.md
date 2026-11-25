---
code: PLAN-B63
title: "Kế hoạch B6.3: API nhóm P0 của nền"
doc_type: plan
version: 0.2.0
status: in_review
updated: 2026-11-25
source: docs/source/pages/architecture/PLAN-B63.md
hash: sha256:989d3dc20e40e4d67b4da3086a060a799136f39e5e05cbb704de5ddcb9556f9d
---

# Kế hoạch B6.3: API nhóm P0 của nền

> Kế hoạch triển khai bước B6.3 của [BASE](BASE.md) mục 12.5: các tính năng nền mức P0 còn thiếu ở backend Rust (T-22, T-14, T-19, T-01, T-02, T-03, T-04, T-06, T-15, cộng T-11 kéo lên từ P1), theo thiết kế bảo mật ở [BASE](BASE.md) mục 12.6 và các ca `B6-SEC` trong [TEST-SEC](TEST-SEC.md). Viết ngày 25/11/2026. Theo yêu cầu của Product Owner, kế hoạch qua rà độc lập trước khi viết mã. Kế hoạch qua bốn lượt rà (invariant-auditor): lượt đầu KHÔNG ĐẠT với 6 lỗi mức cao; lượt hai còn một lỗi cao (cách tính D21 mở lại đường cho nhân viên tự làm quản lý chi nhánh); lượt ba còn hai lỗi trung bình (tài khoản đang chờ có cả quyền do khách cấp; cách module khai khoá kiểm toán); lượt bốn ĐẠT cả sáu PR. Bản này đã sửa hết và ghi thêm bốn quyết định D22–D25 Product Owner chốt cùng ngày. Mỗi PR lại qua hai lượt rà mã và thử đột biến trước khi gộp.

## 1. Chia PR

| PR | Nội dung | Mã T | Migration |
|---|---|---|---|
| B6.3a | Người quản lý đầu tiên (D21, D22); tài khoản đang chờ chỉ do người quản lý toàn bộ quyền đụng tới (D26); nhật ký khắp workspace (D27); hàm chung "người quản lý đầy đủ cuối cùng"; danh sách khoá được phép trong `details` của kiểm toán | T-22 | 0159 |
| B6.3b | Cổng phiên theo trạng thái: bắt buộc MFA; ma trận bộ trích cho cả B6.3c | T-14 phần 1 | 0160 |
| B6.3c | Khôi phục tài khoản hai người duyệt; đổi mật khẩu khi đang đăng nhập; lệnh khẩn cấp cho nhân viên | T-14 phần 2, T-11 | 0161 |
| B6.3d | Refresh token trong cookie; origin riêng mỗi cổng | T-19 | 0162 |
| B6.3e | Nhân viên đọc người dùng, workspace, cơ cấu; sửa và đình chỉ workspace | T-01, T-02, T-03 | không |
| B6.3f | Thư mục nhân viên; đổi vai người dùng; danh mục module cho menu | T-04, T-06, T-15 | không |

Thứ tự là phụ thuộc thật: B6.3b, B6.3c, B6.3f dùng hàm và danh sách khoá kiểm toán của B6.3a; B6.3c dùng ma trận bộ trích của B6.3b; B6.3d, B6.3e chỉ cần B6.3b. Làm tuần tự để mỗi lượt rà chỉ nhìn một thay đổi.

**Ngoài phạm vi, làm ở B6.8:** bảng `authz_denials` (T-10), tra cứu kiểm toán (T-09) cùng chỉ mục `audit_log` phục vụ nó, chi tiết người dùng phía doanh nghiệp (T-08), phiên nhân viên ngắn hơn (T-21), giới hạn tần suất theo người gọi cho route khôi phục, lời mời và route đọc ở `/platform` (D25). Ca B6-SEC-08 phần `authz_denials`, B6-SEC-10, 11, 14, 21 viết ở B6.8.

## 2. Quy ước chung

| Việc | Quy ước |
|---|---|
| Mã định danh | Ứng dụng sinh `Uuid::now_v7()` như mọi bảng của nền (mig 0153 dòng 10). Schema Rust không có hàm `gen_uuid_v7()`; K-21 ở đây hiểu là "UUIDv7 do ứng dụng sinh" |
| Thứ tự khoá dòng | Một thứ tự cho mọi route để không khoá chết: `platform_admins` (người làm) → `enterprises` (theo id tăng dần) → `user_enterprise_grants` → `users` → `account_recovery` → `invitations` → `auth_sessions`. Grant đứng trước `users` vì trigger `kaori_bump_grant_epoch` (mig 0154) cập nhật dòng `users` sau mỗi lần ghi grant |
| Hai khái niệm người quản lý | **Người quản lý đang hoạt động**: grant `role = 'MANAGER'`, `revoked_at IS NULL`, của người dùng `status = 'active'`, kể cả bị giới hạn chi nhánh hay phòng ban. Dùng cho mọi kiểm D21 (mời, phát lại, nhận lời mời, D22, nhân viên đổi vai). **Người quản lý đầy đủ đang hoạt động**: như trên và `branch_id IS NULL`, `department_id IS NULL`; chỉ người này quản được người dùng (`ORG.SCOPE_LIMITED`). Dùng cho luật người quản lý cuối cùng (`ORG.LAST_MANAGER`). Hàm chung đặt ở `kaori-auth` (mô-đun `managers`), vì `accept_invitation` nằm ở `kaori-auth` và `kaori-admin` đã phụ thuộc `kaori-auth`: `lock_managers(conn, enterprise)` khoá dòng `enterprises` rồi các grant MANAGER còn sống, trả danh sách kèm cờ đầy đủ và cờ do nhân viên cấp (nối `granted_by` với `platform_admins`, vì cột này không ghi loại người cấp) |
| Chống gửi trùng | Lớp chống gửi trùng áp lên `/platform/*`, `/org/*` và route module, không áp lên `/auth/*` (đúng ngoại lệ K-13 ở BASE mục 7). Mọi POST mới ở `/platform`, `/org` cần `Idempotency-Key`. Phản hồi chứa token hay dữ liệu cá nhân dùng `no_replay()` |
| Kiểm toán | Mỗi route ghi mới có mã action riêng (bảng ở từng PR) và cập nhật bảng nhật ký ở BASE mục 8. Việc nhân viên làm với người dùng ghi một dòng cho mỗi pháp nhân của người đó (`audit_for_user_enterprises`, D20) |
| Drift artefact | Sinh lại `docs/api-specs/kaori.openapi.json` và `frontend/lib/api/types/kaori.d.ts` (`npm run gen:api`); kiểm thử hợp đồng của `kaori-http` xanh. Ảnh chụp schema của CI chỉ áp cho hệ cũ; schema Rust do testkit tự kiểm |
| Mã lỗi | Mã mới vào [ERR-LOG](ERR-LOG.md) và `messages.json` (có bản tiếng Anh) cùng PR; một mã chỉ một mã HTTP |
| Tài liệu | Mỗi PR cập nhật trạng thái yêu cầu ở IDENTITY, ORG, PLATFORM và đánh dấu ca B6-SEC đã viết |
| Rà soát | Trước khi mở PR: `rust-backend-reviewer` và `invariant-auditor`; thử đột biến các điều kiện bảo mật |

## 3. B6.3a: người quản lý đầu tiên (T-22, D21, D22)

**Hiện trạng:**
- `invite_user` cho SUPER_ADMIN, ADMIN, CSM mời mọi vai, mọi phạm vi, mọi lúc; email đã có thì cấp thêm quyền; tài khoản đang chờ thì nhận lại token (`Reissue::Allowed`).
- `accept_invitation` (`service.rs` khoảng dòng 1094–1124) không kiểm lại gì về D21.

Hệ quả: nhân viên tạo sẵn hai lời mời quản lý khi pháp nhân còn trống, một cho khách, một cho email của mình. Khách nhận trước; nhân viên nhận sau và thành quản lý thứ hai.

**Luật:** nhân viên chỉ làm được việc với vai MANAGER khi pháp nhân **chưa có người quản lý đang hoạt động** (kể cả bị giới hạn chi nhánh). Quyền nhân viên cấp luôn là quyền đầy đủ cả pháp nhân. Lý do: nếu không tính quản lý chi nhánh, nhân viên tự làm quản lý chi nhánh rồi vẫn mời được quản lý cho khách và giữ vai song song.

**Thay đổi**

| Chỗ | Làm |
|---|---|
| `invite_user` | Vai phải là `MANAGER` (422 `PLATFORM.ROLE_NOT_ALLOWED`). Quyền người quản lý đầu tiên luôn đầy đủ: hai trường `branch_id`, `department_id` bị bỏ khỏi thân của route, nên gửi kèm thì 422 `HTTP.INVALID_BODY` (thân từ chối trường lạ); `invite_into` vẫn kiểm lại và trả `PLATFORM.ROLE_NOT_ALLOWED`. Gọi `lock_managers`; đã có người quản lý đang hoạt động thì 409 `PLATFORM.FIRST_MANAGER_ONLY` |
| Lời mời quản lý đầu tiên trước đó | Cùng giao dịch, với từng tài khoản `invited` khác có grant MANAGER do nhân viên cấp ở pháp nhân này: thu hồi grant MANAGER đó; thu hồi lời mời đang mở khi tài khoản không còn grant nào. Grant còn lại khi đó chỉ có thể là grant MANAGER do nhân viên cấp ở pháp nhân khác còn chưa có người quản lý (xem dòng `/org/invitations`), nên giữ lời mời là an toàn. Mỗi pháp nhân chỉ còn một lời mời người quản lý đầu tiên; ca gõ nhầm email sửa bằng cách mời lại |
| Email đã có trong workspace (D22) | Tài khoản `active`: chỉ cấp grant MANAGER đầy đủ, không phát token. Tài khoản `invited`, `disabled`, `withdrawn`: 409 `PLATFORM.FIRST_MANAGER_ONLY` (nhận lại token của tài khoản đang chờ là chiếm tài khoản đó). Email ở workspace khác giữ `USER.EMAIL_UNAVAILABLE`. Action `platform.first_manager_grant` |
| `invite_into` | Thay `Reissue` bằng `Existing::GrantMore` (quản lý doanh nghiệp) và `Existing::StaffFirstManager` (luật trên). Kiểu buộc mọi chỗ gọi chọn rõ |
| `/org/invitations` (`Existing::GrantMore`) | Với tài khoản đang chờ (D26): còn lời mời chưa dùng, chưa thu hồi do nhân viên tạo (kể cả đã hết hạn) → 409 `ORG.PENDING_STAFF_INVITATION`; tài khoản có quyền ở pháp nhân ngoài các pháp nhân người mời quản lý đầy đủ → 403 `ORG.OUTSIDE_SCOPE` (kiểm bằng hàm `kaori_user_grants_within`, mig 0159, SECURITY DEFINER chỉ trả đúng sai vì RLS che grant ngoài phạm vi). Thêm nữa, lời mời đang mở phải do chính người gọi phát, không thì 409 `ORG.PENDING_FOREIGN_INVITATION` (người gọi phát lại trước rồi mới cấp): tài khoản chờ đã bị thu hồi hết quyền thì hàm trên trả đúng với mọi tập, nên chỉ chốt này giữ được "người cầm token luôn là người cấp quyền" (rà bất biến lượt 2). Người cầm token (nhân viên, quản lý ở pháp nhân khác, tài khoản phụ của nhân viên) không bao giờ mở được quyền mà chính họ không tự cấp được |
| `POST /org/users/{user}/invitation` (mới, D26) | Quản lý doanh nghiệp phát lại lời mời cho tài khoản đang chờ, cùng hai điều kiện trên; khoá theo `lock_for_user`; `no_replay()`; action `org.invitation_resend`, một dòng cho mỗi pháp nhân của người đó. Thay cho đường nhân viên phát lại lời mời của người do khách mời (D21 không cho nữa) |
| `resend_user_invitation` | Chỉ phát lại khi tài khoản `invited`, **mọi** grant còn sống là MANAGER đầy đủ do nhân viên cấp, và mọi pháp nhân đó (khoá theo id tăng dần) vẫn chưa có người quản lý đang hoạt động. Không đạt thì 409 `PLATFORM.FIRST_MANAGER_ONLY` |
| `accept_invitation` | Với lời mời `created_by_kind = 'platform_admin'`, mục đích `invite`: đọc các grant MANAGER của tài khoản (không khoá) → `lock_managers` cho từng pháp nhân đó theo id tăng dần → khoá `users` → đọc lại grant. Tập pháp nhân đổi thì huỷ giao dịch (nhả khoá) và làm lại, tối đa 3 lần, sau đó trả lỗi `DB.RETRY`. Pháp nhân nào đã có người quản lý đang hoạt động thì grant MANAGER ở đó bị thay thế. Còn ít nhất một grant dùng được thì thu hồi các grant bị thay thế trong cùng giao dịch, trước khi kích hoạt tài khoản, rồi nhận lời mời với các grant còn lại. Không còn grant nào: thu hồi các grant bị thay thế và lời mời, **commit**, rồi trả 409 `AUTH.INVITATION_SUPERSEDED` (như mẫu `verify_mfa`, nếu không lần thu hồi mất theo giao dịch) |
| `revoke` (`org.rs`) | Dùng `lock_managers` và luật người quản lý đầy đủ cuối cùng: người quản lý bị giới hạn chi nhánh không còn được tính là "người quản lý khác" (lỗi có sẵn: hiện thu hồi được người quản lý đầy đủ cuối cùng) |
| Khoá `details` của kiểm toán | Danh sách tĩnh các khoá cấp đầu của nền đặt trong `kaori-db`, kiểm ở `audit::record` (khoá lạ là lỗi lập trình: trả lỗi nội bộ `INTERNAL.UNEXPECTED`, tên khoá chỉ nằm trong log, B6-SEC-22). Danh sách lấy từ mã hiện có, gồm cả `reason`, `locked`, `mfa`, `purpose`, `role`, `workspaces`, `new_invitation`, `versions`, `from`, `wanted`, `changed`, `subject_kind`, `subject_id`, `fields` (module mẫu đang dùng) và khoá của trang hàng đợi, cộng khoá B6.3 sẽ thêm. Module khai khoá riêng bằng phương thức mặc định mới của trait `Module`: `fn audit_detail_keys(&self) -> &'static [&'static str] { &[] }` (ngoại lệ có chủ ý của nguyên tắc không đổi trait: có mặc định nên không module nào gãy). `Registry::new` cộng dồn khoá vào một tập dùng chung có khoá (`RwLock<HashSet>` trong `kaori-db`), nên kiểm thử dựng nhiều registry trong cùng tiến trình vẫn đúng. Khuôn `tools/new-module` thêm phương thức này |
| Thông báo | Sửa câu của `ORG.ALREADY_GRANTED` ("Đổi vai thì thu hồi rồi mời lại") ở B6.3f khi có đổi vai |

**Nhật ký (K-6, D20, D27):** lời mời người quản lý đầu tiên bị thay ghi `platform.first_manager_superseded` (một dòng mỗi grant, gắn pháp nhân); nhận lời mời có quyền bị thay ghi `auth.invitation_superseded` (một dòng mỗi pháp nhân), nhánh hết quyền ghi thêm `auth.invitation_accept` bị từ chối; mời người quản lý đầu tiên, D22 và tạo pháp nhân ghi một dòng cho mỗi pháp nhân của workspace (D27). Giá trị trong `details` chỉ là giá trị đơn hoặc mảng giá trị đơn, không lồng đối tượng; tên khoá không được chứa đoạn gợi ý dữ liệu cá nhân (`email`, `phone`, `name`, `ip`…), kiểm ở `Registry::new` cho khoá của module.

**Kiểm thử phải viết lại** (`kaori-server/tests/n1_onboarding.rs`): hàm `Org::invite` (dòng 706) đổi thành người quản lý Lan mời qua `/org/invitations`; các chỗ đang cho nhân viên mời vai khác MANAGER (dòng 755, 812, 1806) dùng hàm mới; ca phát lại lời mời (dòng 752) đổi sang người quản lý đầu tiên còn chờ; ca dòng 1241 (Lan làm quản lý công ty con) đi đường D22; các chỗ dòng 979, 996, 1115 xem lại theo luật mới.

**Kiểm thử mới:**
- mời vai khác MANAGER, hoặc kèm `branch_id` → 422;
- mời khi đã có người quản lý đang hoạt động, kể cả chỉ là quản lý chi nhánh → 409;
- mời lần hai khi lời mời đầu còn chờ → grant MANAGER của lời mời đầu bị thu hồi;
- quản lý của khách cấp thêm quyền cho tài khoản đang chờ lời mời của nhân viên → 409 `ORG.PENDING_STAFF_INVITATION`;
- phát lại lời mời cho tài khoản có grant không phải MANAGER do nhân viên cấp → 409;
- tài khoản có grant MANAGER ở hai pháp nhân, một pháp nhân đã có quản lý: nhận lời mời chỉ với grant còn lại, grant ở pháp nhân đã có quản lý có `revoked_at` khác NULL;
- lời mời chờ được nhận sau khi pháp nhân đã có quản lý → `AUTH.INVITATION_SUPERSEDED` (bản "hai lời mời chờ" không còn dựng được vì lời mời thứ hai thay lời mời thứ nhất; bản song song thay bằng ca giữ khoá pháp nhân bằng một kết nối riêng, chứng minh bước nhận lời mời chờ khoá);
- D22: tài khoản `active` → chỉ grant, không token; tài khoản `invited` → 409;
- phát lại sau khi đã có quản lý → 409;
- thu hồi người quản lý đầy đủ cuối cùng khi chỉ còn quản lý chi nhánh → `ORG.LAST_MANAGER`;
- ghi kiểm toán với khoá lạ → lỗi;
- lời mời của quản lý doanh nghiệp chạy như cũ;
- B6-SEC-19, B6-SEC-22.

Thử đột biến từng điều kiện.

## 4. B6.3b: cổng phiên theo trạng thái, bắt buộc MFA (T-14 phần 1)

**Hiện trạng:** `auth_sessions.mfa_verified` đã có, được chép qua mỗi lần làm mới; `mfa_confirm` đặt cờ cho họ token hiện tại. Nhưng `kaori_session_state` (mig 0154) không xét cờ; chỉ `PlatformAuth` chặn theo claim `mfa`.

**Mig 0160:** `CREATE OR REPLACE FUNCTION kaori_session_state` lấy `bool_and(mfa_verified)` trên các dòng còn sống của họ token (lệch thì từ chối, không cho qua); thứ tự xét `revoked` → `stale` → `consent_required` → `mfa_required` → `active`. Chạy lại `ALTER FUNCTION … SET search_path` và `REVOKE` như mig 0154 (`CREATE OR REPLACE` xoá cấu hình này). B6.3c thêm `password_change_required` sau `mfa_required` ở mig 0161.

**Ma trận bộ trích** (viết đủ ở PR này, B6.3c chỉ thêm một cột):

| Bộ trích | `active` | `consent_required` | `mfa_required` | `password_change_required` (B6.3c) | Dùng cho |
|---|---|---|---|---|---|
| `AnySession` | ✓ | ✓ | ✓ | ✓ | Đăng xuất, `/auth/policies/*` |
| `MfaPendingSession` | ✓ | – | ✓ | – | `/auth/mfa/enroll`, `/auth/mfa/confirm` |
| `PasswordChangeSession` (B6.3c) | ✓ | – | – | ✓ | `/auth/password` |
| `SelfSession` | ✓ | – | ✓ | ✓ | `/auth/me` |
| `ActiveSession`, `Auth`, `PlatformAuth` | ✓ | `POLICY.CONSENT_REQUIRED` | `AUTH.MFA_ENROLL_REQUIRED` | `AUTH.PASSWORD_CHANGE_REQUIRED` | Mọi route khác, kể cả `/auth/switch-enterprise` |

Kiểm claim `mfa` trong `PlatformAuth` giữ làm lớp thứ hai.

**Khác:**
- **`mfa_confirm`:** cùng giao dịch, thu hồi các họ token khác của cùng chủ thể còn `mfa_verified = false` (lý do `mfa_enabled`). Route vẫn trả 204; mô tả trong đặc tả ghi rõ phải gọi làm mới để nhận token có `mfa = true`.
- **Phiên chưa qua MFA:** đăng nhập và làm mới với `mfa = false` có hạn bỏ quên 1 giờ, tối đa 24 giờ tính từ đầu họ token. Hai mốc này là hằng số trong `service.rs`, không thành biến cấu hình.
- **`/auth/me`:** dùng sẵn `mfa_enabled` và `mfa_verified`. `mfa_verified` lấy từ trạng thái phiên, không lấy từ claim (claim lệch ngay sau `mfa_confirm`). Thêm `password_change_required` ở B6.3c.
- **Race chấp nhận được:** một lần làm mới của phiên S2 chạy song song với `mfa_confirm` có thể chèn dòng mới mà câu thu hồi không thấy. S2 vẫn bị cổng chặn vì `mfa_verified = false`.

**Kiểm thử có sẵn** (testkit của `kaori-module`, module mẫu, `auth_flow.rs`, N1, job `gentest`):
- Testkit dựng người dùng đã có `mfa_secret_enc` và đặt `mfa_verified = true` trên dòng phiên ngay sau đăng nhập, trong giao dịch gieo dữ liệu thử. Không đi qua TOTP thật: `totp::verify` chỉ nhận bước lớn hơn bước đã dùng, nên đăng nhập nhiều lần trong 30 giây sẽ hỏng.
- Chỉ một ca N1 đi trọn luồng bật MFA → xác nhận → làm mới.
- Module sinh bằng `tools/new-module` dùng testkit mới tự nhiên.

**Kiểm thử mới:**
- B6-SEC-05: duyệt toàn bộ đặc tả OpenAPI với cả hai loại chủ thể, cộng thủ công `/platform/openapi.json` (route này không nằm trong đặc tả). Mọi route cần đăng nhập phải trả `AUTH.MFA_ENROLL_REQUIRED`, trừ đúng danh sách trong ma trận.
- B6-SEC-18.
- Token cấp trước thay đổi bị chặn.
- Phiên chưa qua MFA bỏ quên quá 1 giờ thì không làm mới được.
- Thứ tự: thiếu cả đồng ý lẫn MFA thì nhận `POLICY.CONSENT_REQUIRED`.

## 5. B6.3c: khôi phục tài khoản, đổi mật khẩu (T-14 phần 2, T-11, D19, D23, D24)

**Mig 0161**

| Đối tượng | Nội dung |
|---|---|
| `users.password_origin` | `text NOT NULL DEFAULT 'self' CHECK (password_origin IN ('self', 'staff_reset'))` |
| `account_recovery` | `id uuid` (ứng dụng sinh); `user_id`, `workspace_id`; `kind` ∈ `mfa_reset`, `full_reset`; `status` ∈ `requested`, `approved`, `rejected`, `cancelled`, `expired`; `verification_method` ∈ `video_call`, `in_person`, `manager_confirmation`, `id_document_sighted`; `verification_ref`; `customer_confirmation_ref` (bắt buộc với `full_reset`); `requested_by`, `requested_at`, `expires_at` (+24 giờ), `decided_by`, `decided_at`. Chỉ mục duy nhất một dòng `requested` mỗi người dùng. RLS chỉ cho `kaori_is_admin()` |
| `account_recovery_notes` | Ghi chú tự do; chỉ SUPER_ADMIN đọc; không vào kiểm toán (K-5) |
| `kaori_session_state` | Thêm `password_change_required` khi `users.password_origin = 'staff_reset'`; chạy lại `ALTER FUNCTION … SET search_path` và `REVOKE` như mig 0160 |

**Hết hạn:** lúc tạo yêu cầu mới, dưới khoá `users`, đổi các dòng `requested` đã quá hạn sang `expired` trước khi chèn. Lúc duyệt, yêu cầu quá hạn thì đổi sang `expired` và trả 409 `PLATFORM.RECOVERY_EXPIRED`. Không cần việc nền.

**Xác thực lại bằng TOTP:** hàm mới của `AuthService` là `reauth_admin_totp(admin, code)`, vì `kaori-admin` không giữ khoá giải mã bí mật MFA. Hàm dùng chung `mfa_last_step` (không nhận lại bước đã dùng) và bộ đếm khoá tài khoản với đăng nhập. Hàm chạy trong giao dịch riêng, là bước đầu tiên của route: mã sai thì ghi lần thất bại cùng dòng kiểm toán, commit, rồi mới trả 401 (như `verify_mfa`, `service.rs` dòng 500–511). Nếu ghi trong giao dịch của route, lỗi trả về sẽ huỷ luôn lần tăng bộ đếm. Mã sai tính vào bộ đếm (D25), nên không dò được mã; kiểm thử đọc lại `failed_logins` sau một request bị từ chối.

**Route**

| Route | Ai | Làm |
|---|---|---|
| `POST /platform/users/{user}/recovery` | `mfa_reset`: SUPER_ADMIN, ADMIN, SUPPORT. `full_reset`: chỉ SUPER_ADMIN | Thân: `kind`, `verification_method`, `verification_ref`, `customer_confirmation_ref`, `note`, `totp_code`. Xác thực lại. Khoá `users`. Đích phải `active`. `mfa_reset` từ chối tài khoản chưa bật MFA và tài khoản có `password_origin = 'staff_reset'` (409 `PLATFORM.RECOVERY_CONFLICT`). `full_reset` áp được cả cho tài khoản chưa bật MFA. Còn yêu cầu chưa hết hạn thì 409. Thu hồi mọi token đặt lại mật khẩu đang mở. D9. Action `platform.recovery_request` |
| `POST /platform/recovery/{id}/approve` | SUPER_ADMIN, ADMIN | Thân: `totp_code`. Xác thực lại. Người duyệt khác người tạo; tài khoản người duyệt tạo từ 7 ngày trước trở lên; người duyệt **chưa từng** được người tạo mời (D23: mọi dòng `invitations` mục đích `invite` có `created_by` là người tạo, kể cả dòng đã dùng hay đã thu hồi); người duyệt được gán workspace; chưa hết hạn. Khoá theo thứ tự chung, kiểm lại `password_origin = 'self'` với `mfa_reset`. `mfa_reset`: xoá `mfa_secret_enc`, `mfa_pending_enc`, `mfa_last_step`, thu hồi mọi phiên. `full_reset`: như trên, cộng đặt `password_hash = NULL` (mật khẩu cũ không còn dùng được) và phát token đặt lại mật khẩu trả cho **người duyệt** (D24), `no_replay()`. Action `platform.recovery_approve` |
| `POST /platform/recovery/{id}/reject` | SUPER_ADMIN, ADMIN; người tạo được rút (`cancelled`) | Action `platform.recovery_reject` |
| `GET /platform/recovery` | SUPER_ADMIN, ADMIN | Yêu cầu đang mở trong workspace được gán |
| `POST /platform/users/{user}/password-reset` (có sẵn) | Như cũ | Thêm: khoá `users`; còn yêu cầu khôi phục chưa hết hạn thì 409 `PLATFORM.RECOVERY_CONFLICT` |
| `POST /auth/password` (T-11) | `PasswordChangeSession` | Thân: mật khẩu cũ, mật khẩu mới; mới phải khác cũ (`AUTH.PASSWORD_UNCHANGED`). Giới hạn theo nhóm `SignIn`; sai mật khẩu cũ tính vào bộ đếm khoá. Đặt `password_origin = 'self'`, thu hồi các phiên khác. Không có `Idempotency-Key` (route `/auth`). Action `auth.password_change` |

**`password_origin`:** đặt `staff_reset` khi người dùng dùng token đặt lại mật khẩu do nhân viên phát (D10, D19). Token đã đi qua tay nhân viên, nên nhân viên có thể đã tự đặt mật khẩu. Người dùng phải đổi mật khẩu trước khi dùng route nghiệp vụ. Với D10 (MFA còn nguyên), người dùng đổi thêm một lần; chấp nhận để luật đơn giản và đúng.

**Lệnh khẩn cấp `kaori-server recover-admin`:**
- **Tham số:** `--admin <id> --reason <lý do> --token-file <đường dẫn>`, cùng khuôn `bootstrap-admin`. Chọn một trong hai:
  - `--password`: giữ MFA, chỉ phát token đặt lại mật khẩu, cho nhân viên quên mật khẩu;
  - `--mfa`: xoá MFA, thu hồi phiên, phát token, cho SUPER_ADMIN duy nhất mất điện thoại.
- **Giới hạn:** chỉ áp cho tài khoản `active`; token sống 1 giờ, chỉ ghi ra tệp.
- **Ghi lại:** `tracing::warn` và kiểm toán `Actor::System`, kèm lý do.

Người có quyền hạ tầng vốn đã có quyền với cơ sở dữ liệu, nên lệnh này không mở thêm cửa. Nó chỉ để lại dấu vết.

**Kiểm thử:**
- B6-SEC-06, B6-SEC-07. Có ca song song bằng hai kết nối: phát token đặt lại mật khẩu đúng lúc duyệt.
- Mở `mfa_reset`, phát token đặt lại mật khẩu (bị chặn), duyệt.
- Yêu cầu quá hạn rồi tạo lại.
- Duyệt `full_reset` xong, mật khẩu cũ không đăng nhập được.
- D19 chạy trọn: nhận token → đặt mật khẩu → bật MFA → đổi mật khẩu → dùng route nghiệp vụ.
- Về người duyệt: người được người tạo mời từ 40 ngày trước → bị từ chối; tài khoản người duyệt mới tạo → bị từ chối.
- TOTP dùng lại bước cũ; TOTP sai tăng bộ đếm khoá.
- `full_reset` do ADMIN mở → 403.
- Ghi chú không có trong `audit_log`.
- Mỗi pháp nhân của người dùng có dòng kiểm toán.
- Thử đột biến các điều kiện người duyệt.

## 6. B6.3d: cookie và origin (T-19, D15, D18)

**Cấu hình** (`kaori-core` `Config`):

| Biến | Nghĩa | Production |
|---|---|---|
| `KAORI_WEB_ORIGINS_ENTERPRISE`, `KAORI_WEB_ORIGINS_PLATFORM` | Danh sách origin của từng cổng | Bắt buộc, chỉ `https://`, hai danh sách không được trùng nhau; sai thì tiến trình không khởi động (B6-SEC-23) |
| `KAORI_AUTH_BODY_TOKENS` | Máy khách không phải trình duyệt nhận refresh token trong thân | Phải `false` |
| `KAORI_CORS_ORIGINS` | Bỏ; danh sách CORS là hợp hai danh sách trên | Sửa `docker-compose.kaori.yml`, `backend/README.md`, BASE 9.2 và các `HttpConfig` trong kiểm thử |

**Cổng xác định theo route, không theo dữ liệu**, để kiểm origin chạy trước mọi ghi:
- thêm `POST /auth/platform/refresh` (nhóm giới hạn `Refresh`), `POST /auth/platform/mfa/verify` và `POST /auth/platform/invitations/accept` (nhóm `SignIn`); thêm vào ca `every_public_auth_route_is_limited_by_its_own_group`; quy tắc ALB cho `/api/v1/auth/platform/*` như `/auth/platform/login` ở BASE 9.2; sửa các chỗ đang chỉ đường cũ (chú thích lệnh `bootstrap-admin` ở `main.rs`, `kaori-admin/src/lib.rs`, BASE mục 8 bước 2, kiểm thử N1 của SUPER_ADMIN);
- route cũ cùng tên là của cổng doanh nghiệp;
- hàm dịch vụ nhận loại chủ thể mong đợi. Challenge, lời mời hay phiên khác loại thì `AUTH.REFRESH_INVALID` hoặc `AUTH.INVITATION_INVALID`, kiểm ngay sau khi đọc dòng, trước nhánh ân hạn và nhánh phát hiện dùng lại, nên không có tác dụng phụ.

**Bộ trích `WebClient`** quyết định chế độ theo kênh vào:

| Request | Chế độ |
|---|---|
| Có `Origin` thuộc danh sách của đúng cổng, có `X-Kaori-CSRF: 1` | Cookie: refresh token chỉ ở `Set-Cookie` (`__Host-kaori_rt` hoặc `__Host-kaori_prt`; `HttpOnly; Secure; SameSite=Strict; Path=/`; `Max-Age` bằng hạn của token) |
| `Origin` ngoài danh sách, sai cổng, `null`, hoặc thiếu `X-Kaori-CSRF` | 403 `AUTH.ORIGIN_REJECTED`, không ghi gì |
| Không có `Origin` | Thân khi `KAORI_AUTH_BODY_TOKENS=true`; không thì 403 |

**Mig 0162:** `auth_sessions.issued_via text NOT NULL DEFAULT 'body' CHECK (issued_via IN ('cookie', 'body'))` (dòng đã có là `body`). Token phát qua kênh nào chỉ dùng được ở kênh đó, nên token phát qua cookie không nhận được ân hạn 30 giây của chế độ thân.

**Làm mới:**
- Token đọc từ cookie hoặc từ thân, không bao giờ cả hai (`AUTH.REFRESH_AMBIGUOUS`).
- Hai cookie trùng tên thì `AUTH.COOKIE_DUPLICATE`. Đọc thẳng header `Cookie`, tự viết hàm dựng `Set-Cookie`, không thêm phụ thuộc.
- Nhóm giới hạn tần suất `Refresh` cho cả hai route.

**Ân hạn ở chế độ cookie:** token gửi lại trong 10 giây sau khi bị thay thì chỉ cấp access token mới: không xoay, không thu hồi dòng đang sống, không đặt lại cookie. Kẻ cầm token cũ chỉ lấy được access token 15 phút, không lấy được refresh token mới. Chế độ thân giữ 30 giây như hiện nay.

**Đăng xuất:** xoá cookie (`Max-Age=0`). `SessionTokens.refresh_token` thành tuỳ chọn; đặc tả và kiểu TypeScript đổi theo.

**CORS:** `allow_credentials(true)`, thêm `x-kaori-csrf`.

**Kiểm thử:** B6-SEC-01, 02, 03 (kèm "không có tác dụng phụ"), 04 (hai thứ tự phản hồi), 16, 17, 23; token phát qua cookie gửi qua thân → bị từ chối; đăng xuất xoá cookie.

## 7. B6.3e: nhân viên đọc dữ liệu khách, sửa workspace (T-01, T-02, T-03)

| Route | Ai | Ghi chú |
|---|---|---|
| `GET /platform/workspaces/{ws}/users` | Mọi vai, D9 | Phân trang con trỏ (tối đa 200); lọc `status`, `enterprise_id`; trả `mfa_enabled`, không trả bí mật |
| `POST /platform/users/search` | Mọi vai, D9 | Thân `{ email }`; chỉ trong workspace được gán (SUPER_ADMIN: mọi workspace); `no_replay()` để email và kết quả không nằm trong bảng chống gửi trùng; email không vào log, URL, kiểm toán (K-5) |
| `GET /platform/users/{user}` | Mọi vai, D9 | Kèm grant theo pháp nhân |
| `GET /platform/workspaces/{ws}` | Mọi vai, D9 | Kèm số pháp nhân, số người dùng theo trạng thái |
| `PATCH /platform/workspaces/{ws}` | Tên: SUPER_ADMIN, ADMIN. `active` ↔ `suspended`: SUPER_ADMIN, ADMIN. `closed`: chỉ SUPER_ADMIN, kèm `confirm_name` trùng tên workspace | `closed` là trạng thái cuối, không mở lại (`WORKSPACE.INVALID_TRANSITION`). Không xoá dữ liệu (K-2). Đình chỉ, đóng cắt phiên ở request kế tiếp. Action `platform.workspace_update` ghi trạng thái cũ, mới |
| `GET /platform/enterprises/{ent}/branches`, `.../departments` | Mọi vai, D9 | |
| `GET /org/branches`, `GET /org/departments` | Người dùng doanh nghiệp, quyền mới `org.read` (cả bốn vai; thêm vào `PERMISSIONS` của `org.rs`) | Lọc tường minh theo `auth.enterprise_id()` (K-1) cộng RLS; ngoài phạm vi trả 404 |

**Kiểm toán việc đọc (12.6 D, D20):** mỗi request đọc dữ liệu khách của nhân viên ghi một dòng `platform.<đối tượng>_read` cho **mỗi pháp nhân có trong kết quả**, kèm số dòng của pháp nhân đó. Kết quả không gắn pháp nhân nào (danh sách rỗng, người dùng chưa có grant) vẫn ghi một dòng không gắn pháp nhân (chỉ quản trị thấy), để mọi lần đọc đều có dấu vết. `GET /platform/workspaces/{ws}` ghi một dòng cho mỗi pháp nhân của workspace.

**Kiểm thử:** `d9_*` cho mọi route mới; B6-SEC-09 (mỗi pháp nhân trong kết quả một dòng, khách đọc được dòng đó); B6-SEC-20 vế đóng workspace; đình chỉ workspace thì phiên bị cắt ngay; mở lại workspace đã đóng → 409; chéo tenant cho `/org/branches`, `/org/departments`; gửi lại tìm kiếm cùng khoá không trả bản lưu.

## 8. B6.3f: thư mục nhân viên, đổi vai, danh mục module (T-04, T-06, T-15)

| Route | Ai | Ghi chú |
|---|---|---|
| `GET /platform/admins`, `GET /platform/admins/{admin}` | SUPER_ADMIN | Kèm workspace được gán, `mfa_enabled` |
| `PATCH /platform/admins/{admin}` | SUPER_ADMIN | `role`; `status` chỉ `active` ↔ `disabled` và `invited` → `disabled`. Không đổi chính mình (409 `PLATFORM.SELF_CHANGE`). Hạ vai hay vô hiệu hoá một SUPER_ADMIN: khoá mọi dòng SUPER_ADMIN đang hoạt động trước; không còn ai thì 409 `PLATFORM.LAST_SUPER_ADMIN`. Vô hiệu hoá thu hồi mọi phiên. Action `platform.admin_update` |
| `PATCH /org/users/{user}/grants/{enterprise}` | MANAGER đầy đủ của pháp nhân | Đổi `role`, `branch_id`, `department_id`; chi nhánh, phòng ban phải thuộc pháp nhân (như `invite_into`). Không đổi quyền của chính mình (`ORG.SELF_CHANGE`). Dùng `lock_managers` và luật người quản lý đầy đủ cuối cùng: không được hạ vai hay giới hạn chi nhánh người quản lý đầy đủ đang hoạt động cuối cùng (`ORG.LAST_MANAGER`). Action `org.grant_update` ghi vai và phạm vi cũ, mới |
| `PATCH /platform/users/{user}/grants/{enterprise}` | SUPER_ADMIN, ADMIN, D9 | Như trên, cộng D21: khi pháp nhân đã có người quản lý đang hoạt động (kể cả quản lý chi nhánh), không nâng ai thành MANAGER và không bỏ giới hạn chi nhánh, phòng ban của một MANAGER (`PLATFORM.FIRST_MANAGER_ONLY`) |
| `GET /org/modules` | Người dùng doanh nghiệp | Suy từ registry: mã, `title()` có sẵn, đường dẫn trang `/p2/<mã>` (BASE mục 5). Chỉ module mà người gọi có ít nhất một quyền (dữ liệu sẵn ở catalog quyền của `/org/permissions`). Không đổi trait `Module`. Route module vẫn tự kiểm quyền |

Token cũ nhận `AUTH.TOKEN_STALE` sau đổi vai (trigger đã tăng phiên bản quyền).

**Kiểm thử:**
- Tự đổi vai, tự hạ vai: SUPER_ADMIN, MANAGER, và ADMIN tự nâng vai (B6-SEC-20).
- Hạ SUPER_ADMIN cuối cùng: chạy song song.
- Thu hồi M1 song song với hạ vai M2: pháp nhân vẫn còn một người quản lý đầy đủ.
- Giới hạn chi nhánh người quản lý đầy đủ cuối cùng → 409.
- Chi nhánh của pháp nhân khác → 422.
- Nhân viên nâng thành MANAGER thứ hai → 409.
- Đổi trạng thái nhân viên `invited` → `active` → 422.
- Token cũ `TOKEN_STALE`.
- B6-SEC-15.

## 9. Mã lỗi mới

| Mã | HTTP | PR |
|---|---|---|
| `PLATFORM.ROLE_NOT_ALLOWED` | 422 | a |
| `PLATFORM.FIRST_MANAGER_ONLY` | 409 | a, f |
| `AUTH.INVITATION_SUPERSEDED` | 409 | a |
| `ORG.PENDING_STAFF_INVITATION` | 409 | a |
| `AUTH.MFA_ENROLL_REQUIRED` | 403 | b |
| `AUTH.PASSWORD_CHANGE_REQUIRED` | 403 | c |
| `AUTH.PASSWORD_UNCHANGED` | 422 | c |
| `PLATFORM.RECOVERY_CONFLICT` | 409 | c |
| `PLATFORM.RECOVERY_EXPIRED` | 409 | c |
| `PLATFORM.RECOVERY_NOT_FOUND` | 404 | c |
| `PLATFORM.RECOVERY_APPROVER_INVALID` | 403 | c |
| `PLATFORM.REAUTH_INVALID` | 401 | c |
| `AUTH.ORIGIN_REJECTED` | 403 | d |
| `AUTH.REFRESH_AMBIGUOUS` | 422 | d |
| `AUTH.COOKIE_DUPLICATE` | 400 | d |
| `WORKSPACE.INVALID_TRANSITION` | 409 | e |
| `WORKSPACE.CLOSE_CONFIRM_MISMATCH` | 422 | e |
| `PLATFORM.SELF_CHANGE` | 409 | f |
| `PLATFORM.LAST_SUPER_ADMIN` | 409 | f |
| `ORG.SELF_CHANGE` | 409 | f |

## 10. Rủi ro

| Rủi ro | Giảm |
|---|---|
| Cổng MFA làm gãy hàng loạt kiểm thử có sẵn và module sinh ra | Testkit gieo phiên đã qua MFA (mục 4); chạy toàn bộ workspace và job `gentest` |
| Đổi thứ tự khoá trong `accept_invitation` gây khoá chết | Thứ tự khoá chung (mục 2); ca song song mời × nhận |
| Danh sách khoá kiểm toán làm gãy module có sẵn | Liệt kê từ mã hiện có trước khi bật kiểm; module khai thêm khoá bằng phương thức mặc định `audit_detail_keys` |
| `password_change_required` khoá người dùng nếu đổi mật khẩu lỗi | Bộ trích riêng; ca D10 và D19 chạy trọn tới route nghiệp vụ |
| Cookie hỏng khi giao diện và API khác site | Điều kiện triển khai 12.6 A; B6-SEC-23 |
| Giới hạn chấp nhận: pháp nhân chỉ có quản lý chi nhánh thì không ai thêm được người quản lý đầy đủ (nhân viên bị D21 chặn, quản lý chi nhánh bị `ORG.SCOPE_LIMITED`) | Trường hợp hiếm vì người quản lý đầu tiên luôn có quyền đầy đủ; khi gặp thì cần một quyết định riêng của Product Owner |
| Giới hạn chấp nhận: tài khoản đang chờ đã bị thu hồi hết quyền mà còn lời mời mở do người khác phát thì không quản lý nào thêm quyền được (đóng an toàn, D26) | Hỗ trợ: người tạo lời mời phát lại rồi cấp quyền, hoặc chờ lời mời hết hạn và bị thu hồi rồi mời lại |
| Giới hạn chấp nhận: TOTP xác thực lại đúng được commit trước, nên nếu route lỗi sau đó thì mã đã bị tiêu | Người dùng chờ mã kế tiếp (30 giây) |
