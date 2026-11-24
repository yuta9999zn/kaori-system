---
code: PRD-IDENTITY
title: "Yêu cầu sản phẩm: Định danh và truy cập"
doc_type: prd
version: 0.4.0
status: in_review
updated: 2026-11-24
source: docs/source/templates/prd.md + docs/source/data/modules/IDENTITY.json
hash: sha256:2c330473a9b72a1055e2ecc04db275a168a9060ec17c0322ab8caf2e870a5d52
---

# Yêu cầu sản phẩm: Định danh và truy cập

| Mục | Nội dung |
|---|---|
| Phân hệ | Định danh và truy cập (IDENTITY) |
| Tài liệu liên quan | [FDD-IDENTITY](FDD-IDENTITY.md) · [SRD-IDENTITY](SRD-IDENTITY.md) · [RTM](RTM.md) |

## 1. Mô tả

Phân hệ xác thực người dùng doanh nghiệp và nhân viên Kaori (mật khẩu, MFA TOTP, lời mời), cấp và kiểm JWT EdDSA, kiểm phiên ở mỗi request, phân quyền theo vai ở từng pháp nhân và quản lý sự đồng ý chính sách. Mã ở crate `kaori-auth` của nền Rust, route `/api/v1/auth/*`; màn hình của khuôn mới dựng ở bước B6 (BASE 12.3), giao diện hiện có còn gọi hệ Java đã gỡ nên chưa ghi màn nào.

## 2. Danh sách tính năng

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-IDENTITY-001 | **Đăng nhập bằng email và mật khẩu** | Hệ thống phải cho người dùng doanh nghiệp đăng nhập ở `POST /api/v1/auth/login` bằng email (chuẩn hoá chữ thường) và mật khẩu băm argon2id, rồi trả `status: ok` kèm cặp token, hoặc `status: mfa_required` kèm phiếu MFA khi tài khoản đã bật MFA. Trường `enterprise_id` tuỳ chọn chọn pháp nhân làm việc trong các pháp nhân được cấp quyền; bỏ trống thì lấy pháp nhân được cấp sớm nhất. Email không có, mật khẩu sai, tài khoản khoá tạm hay không còn hoạt động đều trả cùng lỗi 401 `AUTH.INVALID_CREDENTIALS`, thời gian xử lý tương đương (vẫn chạy băm khi email không có). Tài khoản chưa có quyền ở pháp nhân nào nhận 403 `AUTH.NO_ENTERPRISE_ACCESS`; chọn pháp nhân không được cấp nhận 403 `AUTH.ENTERPRISE_NOT_GRANTED`. API có (`POST /api/v1/auth/login`, `POST /api/v1/auth/mfa/verify`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-IDENTITY-002 | **Khoá tạm khi đăng nhập sai** | Hệ thống phải khoá tạm tài khoản 15 phút sau 5 lần sai liên tiếp. Tính vào bộ đếm: sai mật khẩu khi đăng nhập, sai mã ở bước MFA của đăng nhập, sai mật khẩu khi bắt đầu bật MFA. Không tính: sai mã khi xác nhận bật MFA. Trong lúc khoá, đăng nhập vẫn trả 401 `AUTH.INVALID_CREDENTIALS` (không có mã 423, không báo số giây còn lại); lần thử trong lúc khoá không kéo dài khoá nhưng vẫn ghi nhật ký `auth.login` kết quả `denied`. Đăng nhập thành công đặt lại bộ đếm. Khoá tạm không cắt phiên đang mở. Còn hở (BASE mục 7): kẻ biết email vẫn khoá tạm được tài khoản người khác vì 5 lần trong 15 phút luôn dưới ngưỡng theo IP. | Must | Đã có | `backend/crates/kaori-auth/src/service.rs` |
| FR-IDENTITY-003 | **Cấp JWT có thời hạn (EdDSA)** | Hệ thống phải cấp access token JWT ký EdDSA (Ed25519, BASE D5), `aud` `kaori-api`, mang `kid`, mặc định sống 15 phút (`KAORI_AUTH_ACCESS_TTL_S`, 60–3600 giây). Token mang mã phiên, pháp nhân đang làm việc, mọi quyền theo pháp nhân (phạm vi pháp nhân), vai quản trị nếu là nhân viên Kaori, cờ đã qua MFA và phiên bản quyền. Khoá ký là bí mật `auth/jwt_signing_key`. Phản hồi chứa token có `Cache-Control: no-store`. | Must | Đã có | `backend/crates/kaori-auth/src/token.rs` |
| FR-IDENTITY-004 | **Làm mới token có xoay vòng** | Hệ thống phải đổi refresh token lấy cặp token mới ở `POST /api/v1/auth/refresh`; refresh token cũ hết hiệu lực ngay. Gửi lại token cũ trong 30 giây (phản hồi trước bị mất, hai tab cùng làm mới) thì được cặp mới, đồng thời mọi refresh token còn sống của phiên bị thu hồi, kể cả token tab kia vừa nhận; nên giao diện phải làm mới một luồng giữa các tab (Web Locks, T-19). Sau 30 giây thì cả họ token bị thu hồi và trả 401 `AUTH.REFRESH_REUSED`. Phiên bỏ quên 3 ngày thì hết; phiên dài tối đa 30 ngày (`KAORI_AUTH_SESSION_MAX_H`) và hạn mỗi refresh token không vượt hạn đó. Làm mới trong 60 giây cuối trước hạn trả 401 `AUTH.SESSION_EXPIRED`; sau hạn, refresh token đã hết hiệu lực nên trả 401 `AUTH.REFRESH_INVALID`, còn access token của phiên đó nhận `AUTH.SESSION_REVOKED`. Không còn quyền ở pháp nhân nào thì trả 403 `AUTH.NO_ENTERPRISE_ACCESS` và cả phiên bị thu hồi. Pháp nhân đang làm việc bị thu hồi mà còn quyền ở nơi khác thì phản hồi có `enterprise_changed: true`. Một phần: refresh token vẫn đi trong thân request và phản hồi, chưa nằm trong cookie (T-19, FR-IDENTITY-037); route nhận cả token của nhân viên (FR-IDENTITY-043); giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-IDENTITY-005 | **Đăng xuất thu hồi phiên** | Hệ thống phải thu hồi cả phiên (họ refresh token) khi gọi `POST /api/v1/auth/logout` (204), ghi nhật ký `auth.logout`; access token của phiên đó bị từ chối ở request kế tiếp với 401 `AUTH.SESSION_REVOKED`. Route này gọi được cả khi chưa đồng ý chính sách. Chưa xoá cookie refresh vì chưa có cookie (T-19). API có (`POST /api/v1/auth/logout`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-IDENTITY-006 | **Yêu cầu đặt lại mật khẩu** | Hệ thống phải cho người dùng tự yêu cầu đặt lại mật khẩu ở `POST /api/v1/auth/password/forgot` khi đã có kênh gửi thư. Chưa làm: T-13 (BASE 12.2, nhóm P2). Trước khi có kênh thư, màn quên mật khẩu chỉ hướng dẫn liên hệ người quản lý hoặc bộ phận hỗ trợ (D14); nhân viên Kaori phát token đặt lại theo FR-PLATFORM-034. | Could | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-007 | **Đặt lại mật khẩu bằng token** | Hệ thống phải nhận token đặt lại mật khẩu ở `POST /api/v1/auth/invitations/accept` (cùng route với lời mời), kiểm mật khẩu mới theo VR-003, đặt mật khẩu, kết thúc mọi phiên đang mở và trả `status: password_reset` mà không đăng nhập luôn, nên tài khoản vẫn phải qua MFA ở lần đăng nhập kế tiếp. Token 256 bit, dùng một lần, chỉ lưu băm, sống 1 giờ; token đã dùng, hết hạn hoặc bị thay trả 404 `AUTH.INVITATION_INVALID`. API có (`POST /api/v1/auth/invitations/accept`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-IDENTITY-008 | **Đổi mật khẩu khi đang đăng nhập** | Hệ thống phải cho người đang đăng nhập đổi mật khẩu ở `POST /api/v1/auth/password`: kiểm mật khẩu cũ, áp nhóm giới hạn đăng nhập, thu hồi các phiên khác. Chưa làm: T-11 (BASE 12.2, nhóm P1). | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-009 | **Đặt mật khẩu lần đầu khi nhận lời mời** | Hệ thống phải để người được mời tự đặt mật khẩu ở `POST /api/v1/auth/invitations/accept`; không có mật khẩu tạm và không có cờ bắt đổi mật khẩu. Hệ thống kiểm mọi điều kiện (lời mời còn mở, tài khoản đang chờ, workspace hoạt động, còn quyền ở ít nhất một pháp nhân) TRƯỚC khi ghi; không đạt thì không đổi gì và lời mời còn nguyên. Thành công thì tài khoản chuyển `active` và đăng nhập luôn (`status: ok`). Workspace tạm ngừng trả 403 `AUTH.WORKSPACE_INACTIVE`. API có (`POST /api/v1/auth/invitations/accept`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-IDENTITY-010 | **Kích hoạt workspace bằng activation key** | Doanh nghiệp tự kích hoạt workspace bằng khoá kích hoạt. Hoãn theo BASE D12: khoá kích hoạt nằm ngoài nền; doanh nghiệp vào hệ thống bằng lời mời (FR-IDENTITY-009), vốn là khoá dùng một lần gắn với một email. Tự đăng ký bằng khoá là một module, khi có nhu cầu. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-011 | **Đăng nhập SSO qua Google** | Đăng nhập một lần qua Google (OAuth 2.0). Hoãn: nền chỉ có email, mật khẩu và MFA TOTP; SSO là module sau (BASE D4, mục 3). Mã SSO của hệ cũ (ai-orchestrator, auth-service Java) không còn dùng được từ khi gỡ Java (D11). | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-012 | **SSO chỉ cho người đã được mời** | SSO không tự tạo tài khoản: email phải đã được mời. Hoãn cùng FR-IDENTITY-011 (BASE D4). Khi làm, người dùng SSO cũng phải đồng ý chính sách ở lần đăng nhập đầu (SRS-CONSENT mục 1). | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-013 | **Đăng nhập SSO qua Microsoft** | Đăng nhập một lần qua Microsoft. Hoãn cùng FR-IDENTITY-011 (BASE D4). | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-014 | **Kiểm token và phiên mỗi request** | Hệ thống phải kiểm ở mỗi request đã đăng nhập: chữ ký, `iss`, `aud`, hạn của token (lệch đồng hồ tối đa 30 giây), rồi gọi `kaori_session_state` trong cơ sở dữ liệu (BASE D6): phiên còn sống, tài khoản và workspace còn hoạt động, phiên bản quyền chưa đổi, đã đồng ý bản chính sách hiện hành. Thiếu token trả 401 `AUTH.TOKEN_MISSING`; token sai trả `AUTH.TOKEN_INVALID`; hết hạn trả `AUTH.TOKEN_EXPIRED`; phiên bị thu hồi hay tài khoản ngừng trả `AUTH.SESSION_REVOKED`. Không có api-gateway: `kaori-server` kiểm ngay trong tiến trình. | Must | Đã có | `backend/crates/kaori-auth/src/extract.rs` |
| FR-IDENTITY-015 | **Danh tính chỉ lấy từ token đã kiểm** | Hệ thống phải dựng danh tính và ngữ cảnh tenant (`TenantContext`: pháp nhân đang làm việc, phạm vi pháp nhân) chỉ từ token đã kiểm, qua bộ trích `Auth` (người dùng doanh nghiệp) hoặc `PlatformAuth` (nhân viên Kaori) trong handler. Không có header danh tính tin cậy `X-User-ID`, `X-Enterprise-ID` như hệ cũ (K-7 cũ); tenant không bao giờ nhận từ query, body hay header (K-12). Danh tính được ghi vào span (`tenant_id`, `user_id`, K-19). | Must | Đã có | `backend/crates/kaori-auth/src/extract.rs` |
| FR-IDENTITY-016 | **Lỗi xác thực theo RFC 7807** | Hệ thống phải trả mọi lỗi, kể cả lỗi xác thực, dạng `application/problem+json` (K-14) với `code` ổn định dạng `MIỀN.LÝ_DO`, `detail` an toàn để hiển thị, `error_id`, `trace_id`, `retryable`; lỗi `internal` không lộ nguyên nhân gốc (ERR-LOG mục 3). Giao diện dịch thông báo theo `code` (sổ thông báo `messages.json`). | Must | Đã có | `backend/crates/kaori-http/src/lib.rs` |
| FR-IDENTITY-017 | **RBAC bốn vai trò doanh nghiệp** | Hệ thống phải gán cho mỗi người dùng một vai MANAGER, OPERATOR, ANALYST hoặc VIEWER ở TỪNG pháp nhân (bảng quyền theo pháp nhân). Quyền là hằng `Permission::new("miền.việc", &[vai…])` do nền và module khai báo; handler kiểm bằng `require` ở pháp nhân đang làm việc hoặc `require_in` ở pháp nhân khác trong phạm vi. Thiếu quyền trả 403 `AUTH.PERMISSION_DENIED`, `detail` nêu mã quyền; pháp nhân ngoài phạm vi trả 404 `ENTERPRISE.NOT_FOUND`. | Must | Đã có | `backend/crates/kaori-auth/src/permission.rs` |
| FR-IDENTITY-018 | **Màn hình quản lý vai trò thành viên** | Hệ thống phải có màn hình để MANAGER xem thành viên, mời, đổi vai, thu hồi quyền. Một phần: API đã có xem danh sách (`GET /api/v1/org/users`), mời (`POST /api/v1/org/invitations`), thu hồi (`DELETE /api/v1/org/users/{user}/grants/{enterprise}`); đổi vai chưa có (T-06; hiện thu hồi rồi mời lại). Màn `/p2/authz/rbac` hiện có gọi API của hệ Java đã gỡ; màn mới dựng ở B6.5 theo khuôn giao diện. | Must | Một phần | `backend/crates/kaori-admin/src/org.rs` |
| FR-IDENTITY-019 | **MFA TOTP cho người dùng doanh nghiệp** | Hệ thống phải cho mọi tài khoản bật MFA TOTP: `POST /api/v1/auth/mfa/enroll` (nhập lại mật khẩu; sai trả 403 `AUTH.PASSWORD_INCORRECT`; đã bật trả 409 `AUTH.MFA_ALREADY_ENABLED`) trả bí mật base32 và `otpauth_uri`; `POST /api/v1/auth/mfa/confirm` nhận mã đầu tiên (sai trả 422 `AUTH.MFA_INVALID`; chưa bắt đầu trả 409 `AUTH.MFA_NOT_STARTED`). Bí mật mã hoá AES-256-GCM bằng khoá nền tảng `auth/mfa_key` (D7). Đăng nhập của tài khoản đã bật MFA cần bước `POST /api/v1/auth/mfa/verify`. Một phần: với người dùng doanh nghiệp MFA vẫn tuỳ chọn; bắt buộc ở lần đăng nhập đầu là FR-IDENTITY-038. Giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-IDENTITY-020 | **Xoay khoá mã hoá trường dữ liệu** | Khoá mã hoá riêng từng tenant cho dữ liệu nghiệp vụ nhạy cảm, có xoay khoá. Hoãn: theo BASE D7, khoá riêng tenant dành cho dữ liệu nghiệp vụ nhạy cảm của module dựng sau (D1); bí mật xác thực dùng một khoá nền tảng. Endpoint của hệ cũ (ai-orchestrator) không thuộc nền. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-021 | **Vai trò chức năng theo phòng ban** | Vai trò chức năng gắn với phòng ban (ví dụ trưởng phòng). Hoãn (BASE D1, mục 3): nền chỉ có quyền theo pháp nhân, có thể giới hạn vào một chi nhánh hoặc phòng ban (FR-ORG-031); vai chức năng là việc của module khi khách cần. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-022 | **ABAC và mô phỏng chính sách** | Phân quyền theo thuộc tính (ABAC) và mô phỏng quyết định. Hoãn (BASE D1): nền dùng RBAC tĩnh theo vai khai trong mã. Bốn màn `/p2/authz/abac-builder`, `simulate`, `custom-role`, `audits` của giao diện cũ gọi `/api/v2` không tồn tại và sẽ ẩn ở B6. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-023 | **Vai trò tuỳ chỉnh** | Doanh nghiệp tự định nghĩa vai. Hoãn (BASE D1): vai cố định bốn giá trị, ràng buộc CHECK ở bảng quyền theo pháp nhân. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-024 | **Nhật ký sự kiện phân quyền** | Hệ thống phải cho MANAGER tra cứu các sự kiện phân quyền (mời, thu hồi, đổi vai) của doanh nghiệp. Sự kiện đã được ghi vào nhật ký kiểm toán (`org.user_invite`, `org.grant_revoke`); tra cứu chưa có: T-09 (`GET /api/v1/org/audit`, BASE 12.2, nhóm P1), xem FR-ORG-027. | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-025 | **Quyền đi trong token theo pháp nhân** | Hệ thống phải đưa vào access token danh sách quyền theo pháp nhân (`grants`: pháp nhân, vai, chi nhánh, phòng ban) và phiên bản quyền (`ep`); quyền cụ thể suy ra từ vai bằng các hằng `Permission`, không có claim `permissions` riêng. Quyền đổi sau khi cấp token thì token bị từ chối với 401 `AUTH.TOKEN_STALE` (FR-IDENTITY-039). | Must | Đã có | `backend/crates/kaori-auth/src/token.rs` |
| FR-IDENTITY-026 | **Đồng ý chính sách khi nhận lời mời** | Hệ thống phải nhận `accepted_policy_versions` trên màn nhận lời mời (`POST /api/v1/auth/invitations/accept`) và ghi sự đồng ý (cách thức `register_form`) cùng giao dịch với việc kích hoạt tài khoản. Mã phiên bản không phải bản hiện hành trả 409 `POLICY.VERSION_OUTDATED`; thiếu văn bản bắt buộc trả 422 `POLICY.CONSENT_MISSING`; lỗi thì không ghi gì. Bỏ trống thì tài khoản vẫn kích hoạt nhưng bị cổng đồng ý chặn (FR-IDENTITY-028). Tự đăng ký bằng khoá kích hoạt: hoãn (D12). API có (`POST /api/v1/auth/invitations/accept`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-IDENTITY-027 | **Đồng ý ở lần đăng nhập đầu** | Hệ thống phải trả `policy_consent_required` và `pending_policies` trong phản hồi đăng nhập và làm mới token, có `GET /api/v1/auth/policies/pending`, và ghi sự đồng ý ở `POST /api/v1/auth/policies/consent` (204, cách thức `first_login`). Áp cho cả người dùng doanh nghiệp lẫn nhân viên Kaori (`audience` `enterprise` hoặc `platform`). API có (`GET /api/v1/auth/policies/pending`, `POST /api/v1/auth/policies/consent`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-IDENTITY-028 | **Chặn tài khoản chưa đồng ý** | Hệ thống phải từ chối mọi route trừ xem chính sách, đồng ý và đăng xuất với 403 `POLICY.CONSENT_REQUIRED` khi tài khoản chưa đồng ý bản hiện hành của mọi văn bản bắt buộc (SRS-CONSENT CS-08). Kiểm ở cổng phiên mỗi request, nên chính sách mới có hiệu lực ngay ở request kế tiếp. | Must | Đã có | `backend/crates/kaori-auth/src/extract.rs` |
| FR-IDENTITY-029 | **Đồng ý lại khi chính sách đổi** | Hệ thống phải bắt mọi tài khoản đồng ý lại khi có phiên bản mới với `requires_reconsent = true` (mặc định); bản sửa biên tập (`requires_reconsent = false`) không bắt đồng ý lại. Lần đồng ý này ghi cách thức `reconsent`. | Must | Đã có | `backend/migrations/0154_auth_sessions_gate.sql` |
| FR-IDENTITY-030 | **Lưu bằng chứng đồng ý** | Hệ thống phải ghi mỗi lần đồng ý thành một dòng chỉ ghi thêm (trigger chặn sửa, xoá) trong bảng `user_policy_consents`: chủ thể, phiên bản, hành động, cách thức, ngôn ngữ của chính phiên bản đã mở, IP (khi có proxy tin cậy), trình duyệt, thời điểm; phiên bản chính sách mang băm nội dung `content_sha256`. Ghi kèm nhật ký `policy.consent`. | Must | Đã có | `backend/migrations/0153_core_org_identity.sql` |
| FR-IDENTITY-031 | **Rút lại sự đồng ý** | Hệ thống phải cho người dùng rút lại sự đồng ý ở `POST /api/v1/auth/policies/withdraw`, thu hồi mọi phiên và báo quản lý (SRS-CONSENT mục 5). Chưa làm: T-17 (BASE 12.2, nhóm P2). Bảng đã nhận hành động `withdraw` và trạng thái tài khoản `withdrawn`. | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-032 | **Xem toàn văn chính sách công khai** | Hệ thống phải cho đọc không cần đăng nhập: `GET /api/v1/auth/policies/current?audience=&language=` (bản hiện hành của văn bản bắt buộc; `audience` sai trả 422 `POLICY.AUDIENCE_INVALID`) và `GET /api/v1/auth/policies/{version_id}` (toàn văn; không có trả 404 `POLICY.NOT_FOUND`). Hai route thuộc nhóm giới hạn đọc công khai. API có (`GET /api/v1/auth/policies/current`, `GET /api/v1/auth/policies/{version_id}`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/routes.rs` |
| FR-IDENTITY-033 | **Đổi pháp nhân làm việc** | Hệ thống phải cho người dùng có quyền ở nhiều pháp nhân đổi pháp nhân làm việc ở `POST /api/v1/auth/switch-enterprise` mà không đăng nhập lại: trả access token mới mang quyền ở pháp nhân đó, cập nhật phiên, ghi nhật ký `auth.switch_enterprise`. Pháp nhân không được cấp trả 403 `AUTH.ENTERPRISE_NOT_GRANTED`; nhân viên Kaori gọi trả 403 `AUTH.WRONG_PORTAL`. Hệ thống chỉ sửa phiên thuộc đúng chủ thể của token. API có (`POST /api/v1/auth/switch-enterprise`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-IDENTITY-034 | **Xem hồ sơ và quyền của mình** | Hệ thống phải trả ở `GET /api/v1/auth/me`: loại tài khoản, email, tên hiển thị, workspace, pháp nhân đang làm việc, danh sách pháp nhân được cấp quyền kèm tên pháp nhân và vai, vai quản trị (nhân viên Kaori), MFA đã bật chưa và phiên đã qua MFA chưa. API có (`GET /api/v1/auth/me`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-IDENTITY-035 | **Sửa hồ sơ của mình** | Hệ thống phải cho người dùng sửa tên hiển thị và ngôn ngữ ở `PATCH /api/v1/auth/me`; không đổi được email. Chưa làm: T-12 (BASE 12.2, nhóm P2). | Could | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-036 | **Xem và thu hồi phiên của mình** | Hệ thống phải cho người dùng xem các phiên đang mở và thu hồi một phiên hay mọi phiên khác: `GET /api/v1/auth/sessions`, `DELETE /api/v1/auth/sessions/{id}`, `POST /api/v1/auth/sessions/revoke-others`; lọc theo cả chủ thể lẫn phiên. Chưa làm: T-05 (BASE 12.2, nhóm P1). | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-037 | **Refresh token trong cookie** | Hệ thống phải giữ refresh token trong cookie `__Host-kaori_rt` (doanh nghiệp) hoặc `__Host-kaori_prt` (nhân viên), `HttpOnly; Secure; SameSite=Strict; Path=/`, `Max-Age` theo hạn bỏ quên của lần xoay. Máy chủ chỉ đọc cookie ở route làm mới và đăng xuất; thấy hai cookie trùng tên thì từ chối. Mọi route đặt hay đọc cookie (đăng nhập, xác nhận MFA, nhận lời mời, làm mới, đăng xuất) đòi `X-Kaori-CSRF: 1` cộng `Origin` đúng cổng (FR-IDENTITY-043). Token đến từ cookie thì phản hồi không bao giờ có refresh token trong thân; request có `Origin` thì bắt buộc chế độ cookie; có cả cookie lẫn `refresh_token` trong thân thì từ chối; production tắt hẳn chế độ trả token trong thân (`KAORI_AUTH_BODY_TOKENS=false`). Đăng xuất xoá đúng cookie (`Max-Age=0`). Access token chỉ ở bộ nhớ trang, cấm `localStorage`; giao diện làm mới dưới khoá Web Locks; ở chế độ cookie nhánh ân hạn chỉ cấp access token mới, không xoay, và rút còn 10 giây. `Path` của cookie không phải ranh giới bảo mật; ranh giới là origin riêng của mỗi cổng (D18). Chưa làm: T-19 (BASE D15, 12.6 A, 12.2 nhóm P0). Hiện refresh token đi trong thân request và phản hồi. | Must | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-038 | **Bắt buộc bật MFA lần đầu** | Hệ thống phải bắt mọi tài khoản, kể cả người dùng doanh nghiệp, bật MFA ở lần đăng nhập đầu (BASE D14, 12.6 B): phiên chưa qua MFA (cờ `mfa_verified` của từng phiên, đưa vào trạng thái mà cổng phiên đọc mỗi request) bị chặn ở mọi bộ trích danh tính với 403 `AUTH.MFA_ENROLL_REQUIRED`; chỉ bộ trích riêng `MfaPendingSession` mở được `/api/v1/auth/me`, `/auth/mfa/enroll`, `/auth/mfa/confirm`, `/auth/logout`, `/auth/policies/*`; `/auth/refresh` vẫn chạy để nhận token có `mfa=true`. Thiếu cả đồng ý lẫn MFA thì trả `POLICY.CONSENT_REQUIRED` trước. Xác nhận MFA thì thu hồi các phiên khác chưa qua MFA. Phiên chưa bật MFA bỏ quên 1 giờ, tối đa 24 giờ. Claim `mfa` thiếu thì coi là `false`. Chưa làm: T-14 (BASE 12.2, nhóm P0). Hiện chỉ nhân viên Kaori bị chặn ở cổng quản trị khi chưa qua MFA (`AUTH.MFA_REQUIRED`, FR-PLATFORM-004). | Must | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-039 | **Đổi quyền có hiệu lực ngay** | Hệ thống phải tăng phiên bản quyền của người dùng khi cấp, thu hồi, đổi vai ở pháp nhân, khi pháp nhân đổi trạng thái hoặc nhân viên đổi vai (trigger ở cơ sở dữ liệu). Token cấp trước đó nhận 401 `AUTH.TOKEN_STALE`; làm mới token thì nhận quyền mới. | Must | Đã có | `backend/migrations/0154_auth_sessions_gate.sql` |
| FR-IDENTITY-040 | **Giới hạn tần suất route xác thực** | Hệ thống phải giới hạn theo địa chỉ IP, trước khi chạm cơ sở dữ liệu hay băm mật khẩu: nhóm đăng nhập, bước MFA, nhận lời mời, bật và xác nhận MFA `KAORI_AUTH_RATE_PER_MIN` mỗi phút (mặc định 20); làm mới token gấp 10; đọc văn bản chính sách gấp 10. Vượt ngưỡng trả 429 `AUTH.RATE_LIMITED` kèm `Retry-After`. Băm mật khẩu có trần số lần chạy cùng lúc; đầy quá 5 giây thì trả 429 `AUTH.BUSY`. Thân request của `/api/v1/auth/*` tối đa 64 KB (413 `HTTP.BODY_TOO_LARGE`). Bộ đếm nằm trong bộ nhớ từng tiến trình: chạy N bản thì ngưỡng thực tế gấp N, đặt lại khi triển khai. IPv6 gom theo dải /64; không biết địa chỉ thì dồn vào một xô chung gấp 50 lần. | Must | Đã có | `backend/crates/kaori-auth/src/ratelimit.rs` |
| FR-IDENTITY-041 | **Ghi nhật ký xác thực** | Hệ thống phải ghi nhật ký kiểm toán (K-6) trong cùng giao dịch cho thành công của: `auth.login` (bước MFA thành công cũng ghi `auth.login` kèm `mfa: true`), `auth.logout`, `auth.session_revoke` (hệ thống tự thu hồi), `auth.mfa_begin`, `auth.mfa_enable`, `auth.switch_enterprise`, `auth.invitation_accept`, `policy.consent`. Lần bị từ chối được ghi cho: đăng nhập (sai mật khẩu, đang khoá, không hoạt động, không có pháp nhân), bước MFA (`auth.mfa_verify`), bắt đầu bật MFA khi sai mật khẩu, đổi pháp nhân, dùng lại refresh token (`auth.refresh`). Các lần bị từ chối khác chưa ghi: email không tồn tại, refresh token không hợp lệ hay hết hạn, lời mời không hợp lệ, workspace tạm ngừng, sai mã khi xác nhận MFA, đồng ý chính sách bị từ chối, token sai ở bộ trích (T-10, FR-IDENTITY-042). | Must | Đã có | `backend/crates/kaori-auth/src/service.rs` |
| FR-IDENTITY-042 | **Ghi kiểm toán lần bị từ chối quyền** | Hệ thống phải ghi nhật ký kiểm toán khi một request bị từ chối vì thiếu quyền (`AUTH.PERMISSION_DENIED`), có gộp hoặc lấy mẫu để không bị lạm dụng làm đầy bảng. Chưa làm: T-10 (BASE 12.2, nhóm P1). | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-IDENTITY-043 | **Route xác thực theo origin của cổng** | Hệ thống phải tách hai cổng theo origin (BASE D18, 12.6 A): mỗi cổng một danh sách `KAORI_WEB_ORIGINS_ENTERPRISE`, `KAORI_WEB_ORIGINS_PLATFORM`; đăng nhập, xác nhận MFA, nhận lời mời, làm mới, đăng xuất của cổng nào chỉ nhận `Origin` của cổng đó; thiếu `Origin` hoặc `Origin: null` thì từ chối; không so `Origin` với `Host`. Làm mới tách hai route: `POST /api/v1/auth/refresh` cho người dùng doanh nghiệp, `POST /api/v1/auth/platform/refresh` (mới) cho nhân viên, mỗi route kiểm `subject_kind` của phiên khớp với route. CORS bật `allow_credentials` và cho header `x-kaori-csrf`. Production thiếu origin hay dùng `http://` thì tiến trình không khởi động. Chưa làm: T-19 (BASE 12.2, nhóm P0). Hiện `/api/v1/auth/refresh` nhận phiên của cả hai loại chủ thể và không kiểm `Origin`. | Must | Chưa có | `docs/source/pages/architecture/BASE.md` |
## 3. User story

| Mã | User story | Use case |
|---|---|---|
| US-IDENTITY-01 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Vào cổng doanh nghiệp với đúng pháp nhân và vai của mình. | UC-IDENTITY-01 |
| US-IDENTITY-03 | Là **Người dùng doanh nghiệp, nhân viên Kaori (SUPER_ADMIN, ADMIN, SUPPORT)**, tôi muốn Đặt được mật khẩu mới khi quên mật khẩu cũ, khi chưa có kênh gửi thư. | UC-IDENTITY-03 |
| US-IDENTITY-04 | Là **Người được mời (người dùng doanh nghiệp hoặc nhân viên Kaori)**, tôi muốn Kích hoạt tài khoản được mời và vào hệ thống. | UC-IDENTITY-04 |
| US-IDENTITY-05 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Làm việc liên tục quá 15 phút mà không phải đăng nhập lại, và thoát an toàn khi xong. | UC-IDENTITY-05 |
| US-IDENTITY-06 | Là **MANAGER**, tôi muốn Mỗi thành viên có đúng vai cần cho công việc của họ. | UC-IDENTITY-06 |
| US-IDENTITY-07 | Là **MANAGER, OPERATOR, ANALYST, VIEWER, nhân viên Kaori**, tôi muốn Thay mật khẩu đang dùng mà không cần token đặt lại. | UC-IDENTITY-07 |
| US-IDENTITY-08 | Là **Người được mời**, tôi muốn Kích hoạt tài khoản sau khi đã đọc và đồng ý hai văn bản bắt buộc. | UC-IDENTITY-08 |
| US-IDENTITY-09 | Là **Người dùng doanh nghiệp, nhân viên Kaori**, tôi muốn Tiếp tục dùng hệ thống sau khi chính sách thay đổi hoặc ở lần đăng nhập đầu. | UC-IDENTITY-09 |
| US-IDENTITY-10 | Là **MANAGER, OPERATOR, ANALYST, VIEWER, nhân viên Kaori**, tôi muốn Tài khoản đòi mã TOTP ở các lần đăng nhập sau. | UC-IDENTITY-10 |
| US-IDENTITY-11 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Làm việc ở một pháp nhân khác trong tập đoàn mà không đăng nhập lại. | UC-IDENTITY-11 |
## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [TC-IDENTITY](TC-IDENTITY.md) sinh từ chính các luồng này.

### UC-IDENTITY-01 · Đăng nhập bằng email và mật khẩu

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Vào cổng doanh nghiệp với đúng pháp nhân và vai của mình |
| Kích hoạt | Người dùng mở trang đăng nhập và bấm đăng nhập |
| Điều kiện trước | Tài khoản ở trạng thái active, có quyền ở ít nhất một pháp nhân đang hoạt động |
| Kết quả sau | Có một phiên mới; bộ đếm lần sai về 0; nhật ký có dòng auth.login thành công. Access token và refresh token hiện trả trong thân phản hồi; theo D15, refresh token sẽ nằm trong cookie HttpOnly và access token chỉ ở bộ nhớ trang (T-19) |
| Yêu cầu | FR-IDENTITY-001, FR-IDENTITY-002, FR-IDENTITY-003, FR-IDENTITY-040 |
| Màn hình |  |

**Luồng chính**

1. Người dùng nhập email và mật khẩu, có thể chọn pháp nhân
2. Giao diện gọi POST /api/v1/auth/login
3. Hệ thống chuẩn hoá email, băm và đối chiếu mật khẩu, kiểm trạng thái và khoá tạm
4. Hệ thống chọn pháp nhân làm việc, mở phiên, cấp cặp token kèm policy_consent_required
5. Giao diện vào cổng doanh nghiệp

**Luồng phụ**

- AF-01: Tài khoản đã bật MFA → hệ thống trả status mfa_required kèm phiếu MFA; giao diện xin mã TOTP và gọi POST /api/v1/auth/mfa/verify
- AF-02: Còn văn bản chính sách chưa đồng ý → giao diện chuyển sang UC-IDENTITY-09

**Luồng ngoại lệ**

- EX-01: Sai email hoặc mật khẩu, tài khoản khoá tạm hoặc không hoạt động → 401 AUTH.INVALID_CREDENTIALS, cùng một câu thông báo
- EX-02: Tài khoản chưa có quyền ở pháp nhân nào → 403 AUTH.NO_ENTERPRISE_ACCESS
- EX-03: Quá ngưỡng theo IP → 429 AUTH.RATE_LIMITED kèm Retry-After

### UC-IDENTITY-03 · Khôi phục mật khẩu

| Mục | Nội dung |
|---|---|
| Tác nhân | Người dùng doanh nghiệp, nhân viên Kaori (SUPER_ADMIN, ADMIN, SUPPORT) |
| Mục tiêu | Đặt được mật khẩu mới khi quên mật khẩu cũ, khi chưa có kênh gửi thư |
| Kích hoạt | Người dùng liên hệ bộ phận hỗ trợ vì quên mật khẩu |
| Điều kiện trước | Tài khoản active và đã bật MFA (D10); nhân viên được gán workspace của người dùng (D9) |
| Kết quả sau | Mật khẩu mới có hiệu lực; mọi phiên cũ kết thúc; token đã dùng; nhật ký có dòng platform.password_reset cho mỗi pháp nhân của người dùng |
| Yêu cầu | FR-IDENTITY-006, FR-IDENTITY-007 |
| Màn hình |  |

**Luồng chính**

1. Nhân viên Kaori xác minh danh tính người dùng ngoài hệ thống
2. Nhân viên gọi POST /api/v1/platform/users/{user}/password-reset và nhận token một lần
3. Nhân viên chuyển token cho người dùng
4. Người dùng mở trang nhận token, nhập mật khẩu mới
5. Giao diện gọi POST /api/v1/auth/invitations/accept; hệ thống trả status password_reset
6. Người dùng đăng nhập lại bằng mật khẩu mới và mã MFA

**Luồng phụ**

- AF-01: Khi có kênh gửi thư, người dùng tự yêu cầu ở trang quên mật khẩu (T-13, chưa có)
- AF-02: Người dùng mất cả điện thoại lẫn mật khẩu → quy trình khôi phục ngoại lệ full_reset: SUPER_ADMIN mở hồ sơ, xác minh danh tính kèm xác nhận của người quản lý bên khách, nhân viên thứ hai duyệt, đặt lại cả mật khẩu lẫn MFA, người dùng phải tự đổi mật khẩu ngay ở lần đăng nhập đầu (D19, FR-PLATFORM-042, chưa có)

**Luồng ngoại lệ**

- EX-01: Tài khoản chưa bật MFA → 409 USER.MFA_REQUIRED_FOR_RESET
- EX-02: Tài khoản chưa nhận lời mời → 409 USER.NOT_ACTIVE; phát lại lời mời thay vì đặt lại mật khẩu
- EX-03: Token quá 1 giờ hoặc đã dùng → 404 AUTH.INVITATION_INVALID

### UC-IDENTITY-04 · Nhận lời mời và đặt mật khẩu

| Mục | Nội dung |
|---|---|
| Tác nhân | Người được mời (người dùng doanh nghiệp hoặc nhân viên Kaori) |
| Mục tiêu | Kích hoạt tài khoản được mời và vào hệ thống |
| Kích hoạt | Người được mời mở đường dẫn chứa token lời mời |
| Điều kiện trước | Tài khoản ở trạng thái invited; lời mời còn hạn 7 ngày; workspace hoạt động |
| Kết quả sau | Tài khoản active với mật khẩu do chính người dùng đặt; lời mời đã dùng; người dùng đã đăng nhập; nhật ký có dòng auth.invitation_accept |
| Yêu cầu | FR-IDENTITY-009, FR-IDENTITY-026 |
| Màn hình |  |

**Luồng chính**

1. Người được mời mở trang nhận lời mời; token sẽ nằm trong fragment của địa chỉ (/accept#token=…; T-18, chưa có)
2. Người dùng đặt mật khẩu theo VR-003 và đánh dấu đồng ý hai văn bản
3. Giao diện gọi POST /api/v1/auth/invitations/accept kèm accepted_policy_versions
4. Hệ thống kiểm mọi điều kiện trước khi ghi, kích hoạt tài khoản, ghi sự đồng ý, mở phiên
5. Giao diện vào cổng tương ứng

**Luồng phụ**

- AF-01: Không gửi phiên bản đồng ý → tài khoản vẫn kích hoạt, giao diện chuyển sang UC-IDENTITY-09

**Luồng ngoại lệ**

- EX-01: Token sai, hết hạn hoặc bị thay → 404 AUTH.INVITATION_INVALID
- EX-02: Workspace đang tạm ngừng → 403 AUTH.WORKSPACE_INACTIVE; lời mời còn nguyên
- EX-03: Không còn quyền ở pháp nhân nào → 403 AUTH.NO_ENTERPRISE_ACCESS; lời mời còn nguyên
- EX-04: Mật khẩu không đạt VR-003 → 422 VALIDATION.INVALID_FIELD

### UC-IDENTITY-05 · Duy trì và kết thúc phiên làm việc

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Làm việc liên tục quá 15 phút mà không phải đăng nhập lại, và thoát an toàn khi xong |
| Kích hoạt | Access token hết hạn giữa phiên, hoặc người dùng bấm đăng xuất |
| Điều kiện trước | Người dùng đã đăng nhập; giao diện còn refresh token |
| Kết quả sau | Cặp token mới thay cặp cũ, hoặc phiên bị thu hồi sau khi đăng xuất |
| Yêu cầu | FR-IDENTITY-004, FR-IDENTITY-005, FR-IDENTITY-037, FR-IDENTITY-039 |
| Màn hình |  |

**Luồng chính**

1. Một request nhận 401 AUTH.TOKEN_EXPIRED hoặc AUTH.TOKEN_STALE
2. Giao diện gọi POST /api/v1/auth/refresh với refresh token
3. Hệ thống xoay refresh token, cấp access token mang quyền hiện tại
4. Giao diện gửi lại request
5. Khi xong việc, người dùng bấm đăng xuất; giao diện gọi POST /api/v1/auth/logout

**Luồng phụ**

- AF-01: Hai tab cùng làm mới trong 30 giây → tab gửi sau nhận cặp mới; refresh token tab kia vừa nhận bị thu hồi, tab đó dùng lại sau 30 giây thì cả phiên bị thu hồi (`AUTH.REFRESH_REUSED`). Giao diện phải làm mới một luồng giữa các tab (Web Locks, T-19)
- AF-02: Pháp nhân đang làm việc bị thu hồi → phản hồi có enterprise_changed true, giao diện tải lại ngữ cảnh

**Luồng ngoại lệ**

- EX-01: Refresh token cũ bị gửi lại sau 30 giây → 401 AUTH.REFRESH_REUSED, cả phiên bị thu hồi
- EX-02: Làm mới trong 60 giây cuối trước thời hạn tối đa của phiên → 401 AUTH.SESSION_EXPIRED; sau hạn → 401 AUTH.REFRESH_INVALID
- EX-03: Phiên đã thu hồi hoặc tài khoản ngừng → 401 AUTH.REFRESH_INVALID; giao diện về trang đăng nhập
- EX-04: Không còn quyền ở pháp nhân nào → 403 AUTH.NO_ENTERPRISE_ACCESS, cả phiên bị thu hồi

### UC-IDENTITY-06 · Quản lý vai trò thành viên

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Mỗi thành viên có đúng vai cần cho công việc của họ |
| Kích hoạt | MANAGER mở trang người dùng của pháp nhân |
| Điều kiện trước | MANAGER có quyền ở cả pháp nhân đang làm việc |
| Kết quả sau | Quyền của thành viên được cấp hoặc thu hồi; token cũ của người đó nhận AUTH.TOKEN_STALE |
| Yêu cầu | FR-IDENTITY-017, FR-IDENTITY-018 |
| Màn hình |  |

**Luồng chính**

1. Hệ thống tải danh sách qua GET /api/v1/org/users
2. MANAGER chọn một thành viên cần đổi vai
3. MANAGER thu hồi quyền hiện tại (DELETE /api/v1/org/users/{user}/grants/{enterprise})
4. MANAGER mời lại cùng email với vai mới (POST /api/v1/org/invitations)
5. Thành viên làm mới token và nhận vai mới

**Luồng phụ**

- AF-01: Khi có T-06, MANAGER đổi vai trong một bước (PATCH /api/v1/org/users/{user}/grants/{enterprise})

**Luồng ngoại lệ**

- EX-01: Thu hồi người quản lý cuối cùng đang hoạt động → 409 ORG.LAST_MANAGER
- EX-02: Người gọi không phải MANAGER → 403 AUTH.PERMISSION_DENIED

### UC-IDENTITY-07 · Đổi mật khẩu khi đang đăng nhập

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER, nhân viên Kaori |
| Mục tiêu | Thay mật khẩu đang dùng mà không cần token đặt lại |
| Kích hoạt | Người dùng mở hồ sơ cá nhân và chọn đổi mật khẩu |
| Điều kiện trước | Người dùng đã đăng nhập và nhớ mật khẩu hiện tại. Chưa có route (T-11, bước B6.8) |
| Kết quả sau | Mật khẩu mới có hiệu lực; các phiên khác bị thu hồi |
| Yêu cầu | FR-IDENTITY-008 |
| Màn hình |  |

**Luồng chính**

1. Người dùng nhập mật khẩu hiện tại và mật khẩu mới
2. Giao diện gọi POST /api/v1/auth/password
3. Hệ thống kiểm mật khẩu cũ, kiểm VR-003 cho mật khẩu mới, lưu băm mới
4. Hệ thống thu hồi các phiên khác, giữ phiên hiện tại

**Luồng ngoại lệ**

- EX-01: Mật khẩu hiện tại sai → từ chối và tính vào bộ đếm khoá tạm
- EX-02: Quá ngưỡng theo IP → 429 AUTH.RATE_LIMITED

### UC-IDENTITY-08 · Đồng ý chính sách khi nhận lời mời

| Mục | Nội dung |
|---|---|
| Tác nhân | Người được mời |
| Mục tiêu | Kích hoạt tài khoản sau khi đã đọc và đồng ý hai văn bản bắt buộc |
| Kích hoạt | Người được mời mở trang nhận lời mời |
| Điều kiện trước | Hai văn bản bắt buộc đã có phiên bản hiện hành |
| Kết quả sau | Tài khoản active cùng bản ghi đồng ý cách thức register_form, ghi trong cùng giao dịch |
| Yêu cầu | FR-IDENTITY-026, FR-IDENTITY-030, FR-IDENTITY-032 |
| Màn hình |  |

**Luồng chính**

1. Giao diện tải bản hiện hành qua GET /api/v1/auth/policies/current
2. Người dùng mở và đọc toàn văn từng văn bản (GET /api/v1/auth/policies/{version_id})
3. Người dùng tự đánh dấu hai ô đồng ý
4. Giao diện gửi mã các phiên bản đã đồng ý cùng mật khẩu
5. Hệ thống kiểm phiên bản là bản hiện hành, ghi tài khoản và sự đồng ý trong cùng giao dịch

**Luồng phụ**

- AF-01: Người dùng đổi ngôn ngữ giao diện → toàn văn hiển thị bằng ngôn ngữ mới, các ô đồng ý trở về chưa đánh dấu

**Luồng ngoại lệ**

- EX-01: Thiếu văn bản → 422 POLICY.CONSENT_MISSING, không ghi gì
- EX-02: Chính sách vừa có phiên bản mới → 409 POLICY.VERSION_OUTDATED; giao diện tải bản mới và yêu cầu đồng ý lại

### UC-IDENTITY-09 · Đồng ý lại khi đăng nhập

| Mục | Nội dung |
|---|---|
| Tác nhân | Người dùng doanh nghiệp, nhân viên Kaori |
| Mục tiêu | Tiếp tục dùng hệ thống sau khi chính sách thay đổi hoặc ở lần đăng nhập đầu |
| Kích hoạt | Đăng nhập hoặc làm mới token trả policy_consent_required true, hoặc một request nhận 403 POLICY.CONSENT_REQUIRED |
| Điều kiện trước | Tài khoản hợp lệ, đã đăng nhập |
| Kết quả sau | Có bản ghi đồng ý cho bản hiện hành (first_login hoặc reconsent); mọi route mở lại ở request kế tiếp |
| Yêu cầu | FR-IDENTITY-027, FR-IDENTITY-028, FR-IDENTITY-029, FR-IDENTITY-030 |
| Màn hình |  |

**Luồng chính**

1. Giao diện lấy danh sách còn thiếu qua GET /api/v1/auth/policies/pending
2. Giao diện hiện điều đã thay đổi và toàn văn
3. Người dùng đánh dấu từng ô
4. Giao diện gọi POST /api/v1/auth/policies/consent
5. Người dùng dùng tiếp hệ thống

**Luồng phụ**

- AF-01: Người dùng không đồng ý → giao diện gọi POST /api/v1/auth/logout; tài khoản giữ nguyên, chưa dùng được

**Luồng ngoại lệ**

- EX-01: Gửi thiếu một văn bản bắt buộc → 422 POLICY.CONSENT_MISSING, không ghi gì
- EX-02: Phiên bản vừa bị thay → 409 POLICY.VERSION_OUTDATED
- EX-03: Văn bản không áp cho loại tài khoản → 422 POLICY.NOT_APPLICABLE

### UC-IDENTITY-10 · Bật MFA cho tài khoản

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER, nhân viên Kaori |
| Mục tiêu | Tài khoản đòi mã TOTP ở các lần đăng nhập sau |
| Kích hoạt | Người dùng mở trang bật MFA (nhân viên Kaori bị đưa tới đây khi chưa qua MFA) |
| Điều kiện trước | Đã đăng nhập, đã đồng ý chính sách; có ứng dụng xác thực TOTP |
| Kết quả sau | Bí mật TOTP được lưu mã hoá; phiên hiện tại được tính là đã qua MFA từ lần làm mới token kế tiếp; nhật ký có auth.mfa_begin và auth.mfa_enable |
| Yêu cầu | FR-IDENTITY-019, FR-IDENTITY-038, FR-IDENTITY-002 |
| Màn hình |  |

**Luồng chính**

1. Người dùng nhập lại mật khẩu
2. Giao diện gọi POST /api/v1/auth/mfa/enroll và nhận bí mật cùng otpauth_uri để hiện mã QR
3. Người dùng quét mã và nhập mã đầu tiên
4. Giao diện gọi POST /api/v1/auth/mfa/confirm
5. Giao diện làm mới token để nhận token mang cờ đã qua MFA

**Luồng ngoại lệ**

- EX-01: Mật khẩu sai → 403 AUTH.PASSWORD_INCORRECT, tính vào bộ đếm khoá tạm
- EX-02: Đã bật MFA → 409 AUTH.MFA_ALREADY_ENABLED
- EX-03: Mã sai hoặc đã dùng → 422 AUTH.MFA_INVALID
- EX-04: Xác nhận khi chưa bắt đầu → 409 AUTH.MFA_NOT_STARTED

### UC-IDENTITY-11 · Đổi pháp nhân làm việc

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Làm việc ở một pháp nhân khác trong tập đoàn mà không đăng nhập lại |
| Kích hoạt | Người dùng chọn pháp nhân khác trong bộ chọn pháp nhân |
| Điều kiện trước | Người dùng có quyền ở nhiều pháp nhân đang hoạt động |
| Kết quả sau | Phiên chuyển sang pháp nhân mới; access token mới mang vai ở pháp nhân đó; nhật ký có auth.switch_enterprise |
| Yêu cầu | FR-IDENTITY-033, FR-IDENTITY-034 |
| Màn hình |  |

**Luồng chính**

1. Giao diện lấy danh sách pháp nhân được cấp quyền từ GET /api/v1/auth/me
2. Người dùng chọn pháp nhân
3. Giao diện gọi POST /api/v1/auth/switch-enterprise
4. Hệ thống kiểm quyền, cập nhật phiên, cấp access token mới
5. Giao diện tải lại dữ liệu theo pháp nhân mới

**Luồng ngoại lệ**

- EX-01: Pháp nhân không được cấp quyền → 403 AUTH.ENTERPRISE_NOT_GRANTED, ghi nhật ký kết quả denied
- EX-02: Phiên vừa bị thu hồi → 401 AUTH.SESSION_REVOKED

## 5. Màn hình

_Chưa có dữ liệu._
Đặc tả từng màn hình: [SRD-IDENTITY](SRD-IDENTITY.md).

## 6. Truy vết

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-IDENTITY-001 | Đăng nhập bằng email và mật khẩu | Một phần | UC-IDENTITY-01 | — | 6 |
| FR-IDENTITY-002 | Khoá tạm khi đăng nhập sai | Đã có | UC-IDENTITY-01, UC-IDENTITY-10 | — | 11 |
| FR-IDENTITY-003 | Cấp JWT có thời hạn (EdDSA) | Đã có | UC-IDENTITY-01 | — | 6 |
| FR-IDENTITY-004 | Làm mới token có xoay vòng | Một phần | UC-IDENTITY-05 | — | 7 |
| FR-IDENTITY-005 | Đăng xuất thu hồi phiên | Một phần | UC-IDENTITY-05 | — | 7 |
| FR-IDENTITY-006 | Yêu cầu đặt lại mật khẩu | Chưa có | UC-IDENTITY-03 | — | 6 |
| FR-IDENTITY-007 | Đặt lại mật khẩu bằng token | Một phần | UC-IDENTITY-03 | — | 6 |
| FR-IDENTITY-008 | Đổi mật khẩu khi đang đăng nhập | Chưa có | UC-IDENTITY-07 | — | 3 |
| FR-IDENTITY-009 | Đặt mật khẩu lần đầu khi nhận lời mời | Một phần | UC-IDENTITY-04 | — | 6 |
| FR-IDENTITY-010 | Kích hoạt workspace bằng activation key | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-011 | Đăng nhập SSO qua Google | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-012 | SSO chỉ cho người đã được mời | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-013 | Đăng nhập SSO qua Microsoft | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-014 | Kiểm token và phiên mỗi request | Đã có | **chưa có use case** | — | — |
| FR-IDENTITY-015 | Danh tính chỉ lấy từ token đã kiểm | Đã có | **chưa có use case** | — | — |
| FR-IDENTITY-016 | Lỗi xác thực theo RFC 7807 | Đã có | **chưa có use case** | — | — |
| FR-IDENTITY-017 | RBAC bốn vai trò doanh nghiệp | Đã có | UC-IDENTITY-06 | — | 4 |
| FR-IDENTITY-018 | Màn hình quản lý vai trò thành viên | Một phần | UC-IDENTITY-06 | — | 4 |
| FR-IDENTITY-019 | MFA TOTP cho người dùng doanh nghiệp | Một phần | UC-IDENTITY-10 | — | 5 |
| FR-IDENTITY-020 | Xoay khoá mã hoá trường dữ liệu | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-021 | Vai trò chức năng theo phòng ban | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-022 | ABAC và mô phỏng chính sách | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-023 | Vai trò tuỳ chỉnh | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-024 | Nhật ký sự kiện phân quyền | Chưa có | **chưa có use case** | — | — |
| FR-IDENTITY-025 | Quyền đi trong token theo pháp nhân | Đã có | **chưa có use case** | — | — |
| FR-IDENTITY-026 | Đồng ý chính sách khi nhận lời mời | Một phần | UC-IDENTITY-04, UC-IDENTITY-08 | — | 10 |
| FR-IDENTITY-027 | Đồng ý ở lần đăng nhập đầu | Một phần | UC-IDENTITY-09 | — | 5 |
| FR-IDENTITY-028 | Chặn tài khoản chưa đồng ý | Đã có | UC-IDENTITY-09 | — | 5 |
| FR-IDENTITY-029 | Đồng ý lại khi chính sách đổi | Đã có | UC-IDENTITY-09 | — | 5 |
| FR-IDENTITY-030 | Lưu bằng chứng đồng ý | Đã có | UC-IDENTITY-08, UC-IDENTITY-09 | — | 9 |
| FR-IDENTITY-031 | Rút lại sự đồng ý | Chưa có | **chưa có use case** | — | — |
| FR-IDENTITY-032 | Xem toàn văn chính sách công khai | Một phần | UC-IDENTITY-08 | — | 4 |
| FR-IDENTITY-033 | Đổi pháp nhân làm việc | Một phần | UC-IDENTITY-11 | — | 3 |
| FR-IDENTITY-034 | Xem hồ sơ và quyền của mình | Một phần | UC-IDENTITY-11 | — | 3 |
| FR-IDENTITY-035 | Sửa hồ sơ của mình | Chưa có | **chưa có use case** | — | — |
| FR-IDENTITY-036 | Xem và thu hồi phiên của mình | Chưa có | **chưa có use case** | — | — |
| FR-IDENTITY-037 | Refresh token trong cookie | Chưa có | UC-IDENTITY-05 | — | 7 |
| FR-IDENTITY-038 | Bắt buộc bật MFA lần đầu | Chưa có | UC-IDENTITY-10 | — | 5 |
| FR-IDENTITY-039 | Đổi quyền có hiệu lực ngay | Đã có | UC-IDENTITY-05 | — | 7 |
| FR-IDENTITY-040 | Giới hạn tần suất route xác thực | Đã có | UC-IDENTITY-01 | — | 6 |
| FR-IDENTITY-041 | Ghi nhật ký xác thực | Đã có | **chưa có use case** | — | — |
| FR-IDENTITY-042 | Ghi kiểm toán lần bị từ chối quyền | Chưa có | **chưa có use case** | — | — |
| FR-IDENTITY-043 | Route xác thực theo origin của cổng | Chưa có | **chưa có use case** | — | — |
