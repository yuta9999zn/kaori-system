---
code: PRD-PLATFORM
title: "Yêu cầu sản phẩm: Quản trị nền tảng"
doc_type: prd
version: 0.5.0
status: in_review
updated: 2026-11-25
source: docs/source/templates/prd.md + docs/source/data/modules/PLATFORM.json
hash: sha256:4710241fe5e667db227e3cdc39c7b4db00d79b27f8465bde789df6b3faaebac7
---

# Yêu cầu sản phẩm: Quản trị nền tảng

| Mục | Nội dung |
|---|---|
| Phân hệ | Quản trị nền tảng (PLATFORM) |
| Tài liệu liên quan | [FDD-PLATFORM](FDD-PLATFORM.md) · [SRD-PLATFORM](SRD-PLATFORM.md) · [RTM](RTM.md) |

## 1. Mô tả

Phân hệ cho nhân viên Kaori: đăng nhập cổng quản trị bắt buộc MFA, dựng cơ cấu doanh nghiệp (workspace, pháp nhân, chi nhánh, phòng ban), mời người quản lý đầu tiên, quản lý nhân viên và phân công workspace, đặt lại mật khẩu, phát hành chính sách, xử lý hàng đợi việc nền. Mã ở `kaori-admin` (`platform.rs`, `queue.rs`, lệnh tạo admin đầu tiên), route `/api/v1/platform/*`; màn hình của khuôn mới dựng ở bước B6, giao diện hiện có còn gọi hệ Java đã gỡ nên chưa ghi màn nào.

## 2. Danh sách tính năng

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-PLATFORM-001 | **Đăng nhập riêng cho nhân viên Kaori** | Hệ thống phải cho nhân viên Kaori đăng nhập ở `POST /api/v1/auth/platform/login` bằng email và mật khẩu, cùng thuật toán, khoá tạm, giới hạn tần suất và mã lỗi với người dùng doanh nghiệp (FR-IDENTITY-001, 002). Tài khoản đã bật MFA nhận `status: mfa_required`; chưa bật thì nhận token nhưng không dùng được cổng quản trị cho tới khi bật MFA (FR-PLATFORM-004). Token nhân viên không mang pháp nhân, mang vai quản trị. API có (`POST /api/v1/auth/platform/login`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/routes.rs` |
| FR-PLATFORM-002 | **Bước hai MFA khi đăng nhập** | Hệ thống phải nhận mã TOTP kèm phiếu MFA ở `POST /api/v1/auth/mfa/verify` (dùng chung với người dùng doanh nghiệp). Phiếu sống 5 phút, `aud` `kaori-mfa`; mã sai hoặc đã dùng trả 401 `AUTH.MFA_INVALID` và tính vào bộ đếm khoá tạm. Thành công thì phiên được đánh dấu đã qua MFA. API có (`POST /api/v1/auth/mfa/verify`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-PLATFORM-003 | **Bật MFA TOTP cho nhân viên** | Hệ thống phải cho nhân viên bật MFA ở `POST /api/v1/auth/mfa/enroll` và `/confirm` (FR-IDENTITY-019). Hai route này dùng bộ trích `ActiveSession`, nên nhân viên chưa qua MFA vẫn gọi được để tự bật. Sau khi xác nhận, phiên được tính là đã qua MFA từ lần làm mới token kế tiếp. API có (`POST /api/v1/auth/mfa/enroll`, `POST /api/v1/auth/mfa/confirm`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-PLATFORM-004 | **Bắt buộc MFA với mọi nhân viên Kaori** | Hệ thống phải từ chối mọi route `/api/v1/platform/*` với 403 `AUTH.MFA_REQUIRED` khi token của nhân viên chưa qua MFA, áp cho cả bốn vai SUPER_ADMIN, ADMIN, SUPPORT, CSM (BASE D9). Token người dùng doanh nghiệp nhận 403 `AUTH.WRONG_PORTAL`. | Must | Đã có | `backend/crates/kaori-auth/src/extract.rs` |
| FR-PLATFORM-005 | **Xem và thu hồi phiên đăng nhập** | Hệ thống phải cho nhân viên xem, thu hồi phiên của mình (`GET /api/v1/auth/sessions`, `DELETE /api/v1/auth/sessions/{id}`, `POST /api/v1/auth/sessions/revoke-others`) và thu hồi phiên của người khác (`DELETE /api/v1/platform/{admins,users}/{id}/sessions`), lọc theo cả chủ thể lẫn phiên, chỉ qua dịch vụ xác thực (D8). Chưa làm: T-05 (BASE 12.2, nhóm P1). | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-006 | **Phiên tự hết hạn** | Hệ thống phải cho phiên hết hạn khi bỏ quên 3 ngày hoặc tới thời hạn tối đa (`KAORI_AUTH_SESSION_MAX_H`, mặc định 720 giờ, 1–2160), áp như nhau cho người dùng và nhân viên; access token sống 15 phút. Phiên ngắn hơn cho nhân viên là FR-PLATFORM-039. | Must | Đã có | `backend/crates/kaori-auth/src/service.rs` |
| FR-PLATFORM-007 | **Làm mới token có xoay vòng** | Hệ thống phải làm mới token nhân viên ở route riêng `POST /api/v1/auth/platform/refresh`, đọc cookie `__Host-kaori_prt`, chỉ nhận `Origin` của cổng nền tảng và kiểm `subject_kind` của phiên là nhân viên (BASE D18, 12.6 A), cùng cơ chế xoay vòng, ân hạn và thu hồi khi dùng lại như FR-IDENTITY-004; cờ đã qua MFA của phiên được giữ qua các lần làm mới. Một phần: hiện nhân viên làm mới qua `POST /api/v1/auth/refresh` dùng chung với người dùng doanh nghiệp, refresh token đi trong thân; route riêng và cookie chưa có (T-19, FR-IDENTITY-043); giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-PLATFORM-008 | **Chặn API quản trị theo vai** | Hệ thống phải kiểm vai ở từng route `/api/v1/platform/*` (`require_role`) theo ma trận BASE 12.4; vai không được phép nhận 403 `AUTH.PERMISSION_DENIED`. Đã có: tạo workspace, pháp nhân, chi nhánh, phòng ban chỉ SUPER_ADMIN, ADMIN; mời người dùng và phát lại lời mời SUPER_ADMIN, ADMIN, CSM; đặt lại mật khẩu SUPER_ADMIN, ADMIN, SUPPORT; quản lý nhân viên, phát hành chính sách, hàng đợi chỉ SUPER_ADMIN. Dòng "mời người quản lý đầu tiên, phát lại lời mời đó" của 12.4: D21 đã ép (B6.3a): chỉ vai MANAGER, quyền ở cả pháp nhân (thân không có chi nhánh, phòng ban), khi pháp nhân chưa có người quản lý đang hoạt động, kể cả quản lý chi nhánh (`PLATFORM.ROLE_NOT_ALLOWED` 422, `PLATFORM.FIRST_MANAGER_ONLY` 409); mời lần hai thì lời mời người quản lý đầu tiên trước đó bị thay; email đã có: tài khoản đang hoạt động chỉ được cấp quyền, không token (D22), tài khoản khác bị từ chối; bước nhận lời mời kiểm lại D21 (`AUTH.INVITATION_SUPERSEDED`). Các dòng khác của 12.4 (đình chỉ, đóng workspace, đổi vai, vô hiệu hoá, thu hồi phiên, khôi phục, tra cứu kiểm toán) chưa có route. | Must | Một phần | `backend/crates/kaori-admin/src/platform.rs` |
| FR-PLATFORM-009 | **Tạo và liệt kê workspace** | Hệ thống phải cho SUPER_ADMIN, ADMIN tạo workspace ở `POST /api/v1/platform/workspaces` (tên 1–200 ký tự, trạng thái khởi đầu `active`, 201, cần `Idempotency-Key`); ADMIN tạo thì tự được gán vào workspace đó. `GET /api/v1/platform/workspaces` trả workspace nhân viên được gán (SUPER_ADMIN thấy mọi workspace), phân trang theo con trỏ, xếp theo thời điểm tạo. Ghi nhật ký `platform.workspace_create`. API có (`POST`, `GET /api/v1/platform/workspaces`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/platform.rs` |
| FR-PLATFORM-010 | **Sửa, đình chỉ, đóng workspace** | Hệ thống phải cho xem chi tiết, sửa, đình chỉ, đóng workspace (`GET`, `PATCH /api/v1/platform/workspaces/{ws}`); chỉ SUPER_ADMIN, ADMIN đổi trạng thái; phiên của người dùng bị cắt ở request kế tiếp; đóng không xoá dữ liệu. Chưa làm: T-02 (BASE 12.2, nhóm P0). Bảng đã có trạng thái `active`, `suspended`, `closed`. | Must | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-011 | **Quản lý thành viên workspace** | Hệ thống phải cho nhân viên Kaori mời người quản lý đầu tiên của một pháp nhân (D21) và hỗ trợ người dùng của workspace. Một phần: đã có mời ở `POST /api/v1/platform/workspaces/{ws}/invitations` (SUPER_ADMIN, ADMIN, CSM: email, tên, vai MANAGER, pháp nhân; trả token lời mời một lần), phát lại lời mời (FR-PLATFORM-035), đặt lại mật khẩu (FR-PLATFORM-034). D21 đã ép (B6.3a): chỉ vai MANAGER, quyền ở cả pháp nhân (thân không có chi nhánh, phòng ban), khi pháp nhân chưa có người quản lý đang hoạt động, kể cả quản lý chi nhánh (`PLATFORM.ROLE_NOT_ALLOWED` 422, `PLATFORM.FIRST_MANAGER_ONLY` 409); mời lần hai thì lời mời người quản lý đầu tiên trước đó bị thay; email đã có: tài khoản đang hoạt động chỉ được cấp quyền, không token (D22), tài khoản khác bị từ chối; bước nhận lời mời kiểm lại D21 (`AUTH.INVITATION_SUPERSEDED`). Chưa có danh sách, chi tiết (T-01), đổi vai (T-06), vô hiệu hoá (T-07) ở cổng nền tảng. Giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/platform.rs` |
| FR-PLATFORM-012 | **Sinh và thu hồi activation key** | Sinh khoá kích hoạt cho workspace. Hoãn theo BASE D12: doanh nghiệp vào bằng lời mời; ba màn Platform Key của khuôn ẩn ở B6. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-013 | **Nhật ký kiểm toán của workspace** | Hệ thống phải cho nhân viên tra cứu nhật ký kiểm toán (`GET /api/v1/platform/audit`, `GET .../audit/{id}`): bắt buộc khoảng thời gian, tối đa 31 ngày, mỗi trang tối đa 200 dòng; tra cứu xuyên tenant tự ghi một dòng kiểm toán; SUPER_ADMIN mọi workspace, ADMIN và SUPPORT chỉ `workspace_id` được gán (không kèm dòng không có workspace), CSM không (BASE 12.4, 12.6 D). Chưa làm: T-09 (BASE 12.2, nhóm P1). Nhật ký đã được ghi (FR-PLATFORM-023). | Should | Chưa có | `backend/crates/kaori-db/src/audit.rs` |
| FR-PLATFORM-014 | **Billing theo từng workspace** | Mức dùng và hạn mức của workspace. Hoãn (BASE D17, mục 3): thanh toán và gói cước nằm ngoài nền; tab Billing của workspace ẩn ở B6. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-015 | **Mời và quản lý nhân viên Kaori** | Hệ thống phải cho SUPER_ADMIN quản lý nhân viên Kaori. Một phần: đã có mời (`POST /api/v1/platform/admins/invitations`: email, tên, vai, danh sách workspace được gán; SUPER_ADMIN không gán workspace được, trả 422 `PLATFORM.ASSIGNMENT_INVALID`), phát lại lời mời, gán và bỏ gán workspace. Chưa có danh sách, chi tiết, đổi vai, vô hiệu hoá nhân viên: T-04 (`GET /api/v1/platform/admins`, `GET`, `PATCH /api/v1/platform/admins/{admin}`; BASE 12.2, nhóm P0). Giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/platform.rs` |
| FR-PLATFORM-016 | **Nhân viên đặt mật khẩu bằng lời mời** | Hệ thống phải cho nhân viên được mời tự đặt mật khẩu ở `POST /api/v1/auth/invitations/accept` bằng token lời mời (7 ngày). Một phần: chưa có kênh gửi thư, SUPER_ADMIN chuyển token tay; chưa có đường đặt lại mật khẩu cho chính nhân viên Kaori (route đặt lại mật khẩu chỉ nhận người dùng doanh nghiệp). Giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-PLATFORM-017 | **Tổng quan billing nền tảng** | Số liệu billing toàn nền tảng. Hoãn (BASE D17, mục 3); năm màn Billing của khuôn ẩn ở B6. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-018 | **Danh sách quota theo doanh nghiệp** | Hạn mức và trạng thái mức dùng theo doanh nghiệp. Hoãn (BASE D17). | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-019 | **Xuất CSV billing** | Xuất tệp billing theo tháng. Hoãn (BASE D17). | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-020 | **Chạy tổng hợp billing thủ công** | Kích hoạt tay việc tổng hợp billing. Hoãn (BASE D17). | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-021 | **Bảng số liệu nền tảng** | Bảng số liệu tổng hợp trên trang chủ cổng nền tảng. Hoãn (BASE 12.3): Platform Health chỉ giữ ô hàng đợi (FR-PLATFORM-038) và `/ready`; các số liệu khác nằm ngoài nền. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-022 | **Tinh chỉnh tham số AI** | Sửa tham số AI dùng chung (bảng `platform_ai_config` của hệ cũ). Hoãn (BASE D1, D3): phần AI là module dựng lại khi khách cần; nền không chuyển tiếp tới động cơ Python cũ. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-023 | **Ghi kiểm toán hành động của nhân viên** | Hệ thống phải ghi nhật ký kiểm toán (K-6) trong cùng giao dịch cho mọi thao tác ghi của nhân viên: `platform.bootstrap`, `platform.workspace_create`, `platform.enterprise_create`, `platform.branch_create`, `platform.department_create`, `platform.admin_invite`, `platform.admin_assign`, `platform.admin_unassign`, `org.user_invite` (khi nhân viên mời), `platform.invitation_resend`, `platform.admin_invitation_resend`, `platform.password_reset`, `policy.publish`, giao lại và bỏ việc lỗi của hàng đợi; và việc đọc danh sách pháp nhân của khách (`platform.enterprise_list`). Thao tác lên một người dùng ghi một dòng cho mỗi pháp nhân người đó có quyền. Chưa ghi: đọc danh sách workspace, đọc tổng quan hàng đợi; ghi mọi việc đọc dữ liệu khách theo D20 là phần của T-01, T-09 (BASE 12.6 D). | Must | Đã có | `backend/crates/kaori-admin/src/platform.rs` |
| FR-PLATFORM-024 | **Cấu hình gói cước** | Định nghĩa gói cước. Hoãn (BASE D17). | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-025 | **Theo dõi chuyển đổi pilot** | Theo dõi khách pilot chuyển sang trả phí. Hoãn (BASE D17, D1). | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-026 | **Phát hành phiên bản chính sách** | Hệ thống phải cho SUPER_ADMIN phát hành một hoặc nhiều phiên bản văn bản bắt buộc trong một giao dịch ở `POST /api/v1/platform/policies/versions`: mã văn bản, số phiên bản, ngôn ngữ, nội dung Markdown, ngày hiệu lực (bỏ trống là ngay), tóm tắt thay đổi, `requires_reconsent` (mặc định đúng). Hệ thống tính băm `content_sha256`, ghi nhật ký `policy.publish`. Văn bản không có trả 404 `POLICY.DOCUMENT_NOT_FOUND`; danh sách rỗng trả 422 `POLICY.NOTHING_TO_PUBLISH`. API có (`POST /api/v1/platform/policies/versions`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/platform.rs` |
| FR-PLATFORM-027 | **Xuất bằng chứng đồng ý** | Hệ thống phải cho nhân viên Kaori xuất bằng chứng đồng ý của một người dùng khi có yêu cầu hợp lệ (SRS-CONSENT CS-10), giữ D9, ghi kiểm toán. Chưa làm: T-17 (BASE 12.2, nhóm P2). T-17 hiện chỉ dự kiến route phía doanh nghiệp (`GET /api/v1/org/users/{user}/policy-consents`, FR-ORG-029); route cho nhân viên Kaori cần được thêm vào BASE 12.2. | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-028 | **Tạo SUPER_ADMIN đầu tiên** | Hệ thống phải có lệnh `kaori-server bootstrap-admin <email> <tên> [--token-file <tệp>]` tạo SUPER_ADMIN ở trạng thái chờ trên hệ thống chưa có SUPER_ADMIN hoạt động, và giao token lời mời sống 1 giờ: in ra màn hình chỉ khi chạy trong terminal, còn lại phải ghi vào tệp. Chạy lại cùng email thì phát token mới; email khác thì tài khoản chờ cũ bị vô hiệu. Đã có SUPER_ADMIN hoạt động thì từ chối với `PLATFORM.ALREADY_BOOTSTRAPPED`. | Must | Đã có | `backend/crates/kaori-admin/src/lib.rs` |
| FR-PLATFORM-029 | **Gán nhân viên vào workspace** | Hệ thống phải cho SUPER_ADMIN gán nhân viên vào workspace (`POST /api/v1/platform/admins/{admin}/workspaces`) và bỏ gán (`DELETE /api/v1/platform/admins/{admin}/workspaces/{ws}`) (BASE D9). Nhân viên không có trả 404 `PLATFORM.ADMIN_NOT_FOUND`; workspace không có trả 404 `WORKSPACE.NOT_FOUND`; bỏ gán không có trả 404 `PLATFORM.ASSIGNMENT_NOT_FOUND`. Khi mời, SUPER_ADMIN không nhận danh sách workspace (422 `PLATFORM.ASSIGNMENT_INVALID`); route gán hiện chưa chặn gán cho SUPER_ADMIN (vô hại vì vai này đã thấy mọi workspace). API có (hai route trên), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/platform.rs` |
| FR-PLATFORM-030 | **Tạo và liệt kê pháp nhân** | Hệ thống phải cho SUPER_ADMIN, ADMIN tạo pháp nhân ở `POST /api/v1/platform/workspaces/{ws}/enterprises`: tên pháp lý, tên ngắn, mã số thuế, mã quốc gia, đồng tiền gốc, ngôn ngữ (mặc định `vi-VN`), múi giờ (mặc định `Asia/Ho_Chi_Minh`), pháp nhân mẹ tuỳ chọn (công ty con ở nước khác), và tự tạo trụ sở (mặc định mã `HQ`, tên "Trụ sở chính"). `GET /api/v1/platform/workspaces/{ws}/enterprises` liệt kê pháp nhân, phân trang, và ghi dấu vết `platform.enterprise_list`. Giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/platform.rs` |
| FR-PLATFORM-031 | **Thêm chi nhánh, phòng ban** | Hệ thống phải cho SUPER_ADMIN, ADMIN thêm chi nhánh (`POST /api/v1/platform/enterprises/{ent}/branches`: mã, tên, quốc gia, múi giờ, ngôn ngữ; bỏ trống thì theo pháp nhân) và phòng ban (`POST /api/v1/platform/enterprises/{ent}/departments`: mã, tên, chi nhánh và phòng ban cha tuỳ chọn). Chi nhánh thiếu mã hoặc tên trả 422 `ORG.BRANCH_INVALID`; chi nhánh hay phòng ban cha của phòng ban không thuộc pháp nhân trả 422 `ORG.DEPARTMENT_INVALID`; mã sai khuôn hay tên rỗng mà qua được bước trên trả 422 `DB.CONSTRAINT`; mã trùng trong pháp nhân trả 409 `DB.DUPLICATE`. API có (hai route trên), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/platform.rs` |
| FR-PLATFORM-032 | **Liệt kê chi nhánh, phòng ban** | Hệ thống phải cho nhân viên liệt kê chi nhánh và phòng ban của một pháp nhân (`GET /api/v1/platform/enterprises/{ent}/branches`, `.../departments`). Chưa làm: T-03 (BASE 12.2, nhóm P0). | Must | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-033 | **Danh sách, chi tiết người dùng** | Hệ thống phải cho nhân viên xem người dùng của một workspace và chi tiết một người (`GET /api/v1/platform/workspaces/{ws}/users`, `GET /api/v1/platform/users/{user}`): giữ D9, ghi kiểm toán việc đọc dữ liệu khách, không ghi chuỗi tìm vào log, không trả bí mật MFA. Đây cũng là cách tra mã người dùng cho đặt lại mật khẩu và phát lại lời mời. Chưa làm: T-01 (BASE 12.2, nhóm P0). | Must | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-034 | **Đặt lại mật khẩu người dùng** | Hệ thống phải cho SUPER_ADMIN, ADMIN, SUPPORT phát token đặt lại mật khẩu (1 giờ) cho người dùng doanh nghiệp ở `POST /api/v1/platform/users/{user}/password-reset`, chỉ khi tài khoản đang hoạt động và đã bật MFA (BASE D10). Chưa bật MFA trả 409 `USER.MFA_REQUIRED_FOR_RESET`; chưa kích hoạt trả 409 `USER.NOT_ACTIVE`; không có hoặc ngoài workspace được gán trả 404 `USER.NOT_FOUND`. Khi có quy trình khôi phục (12.6 C), hệ thống sẽ không phát token đặt lại mật khẩu lúc còn yêu cầu khôi phục đang mở (409 `PLATFORM.RECOVERY_CONFLICT`). API có (`POST /api/v1/platform/users/{user}/password-reset`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/platform.rs` |
| FR-PLATFORM-035 | **Phát lại lời mời** | Hệ thống phải cho phát lại lời mời cho người chưa nhận: người dùng doanh nghiệp ở `POST /api/v1/platform/users/{user}/invitation` (SUPER_ADMIN, ADMIN, CSM), nhân viên ở `POST /api/v1/platform/admins/{admin}/invitation` (SUPER_ADMIN). Token cũ hết hiệu lực. Tài khoản không ở trạng thái chờ (đã kích hoạt, bị vô hiệu hoá hay đã rút đồng ý) trả 409 `USER.ALREADY_ACTIVE`. Với người dùng doanh nghiệp, D21 chỉ cho phát lại lời mời của người quản lý đầu tiên còn chờ: mọi quyền của tài khoản là MANAGER đầy đủ do nhân viên cấp, ở pháp nhân chưa có người quản lý đang hoạt động; không thì 409 `PLATFORM.FIRST_MANAGER_ONLY` (B6.3a). Người do doanh nghiệp mời thì người quản lý của doanh nghiệp phát lại (FR-ORG-032, D26). Giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/platform.rs` |
| FR-PLATFORM-036 | **Đặt lại MFA khi mất điện thoại** | Hệ thống phải cho nhân viên đặt lại MFA của một tài khoản mất điện thoại (`POST /api/v1/platform/users/{user}/mfa-reset`, BASE D14, 12.6 C): bảng `account_recovery` là máy trạng thái (`requested`, `approved`, `rejected`, `expired`), loại `mfa_reset`; người tạo (SUPER_ADMIN, ADMIN, SUPPORT) chọn cách xác minh danh tính từ danh sách cố định kèm mã tham chiếu; người duyệt (chỉ SUPER_ADMIN, ADMIN) khác người tạo, tài khoản đã có ít nhất 7 ngày, không do người tạo mời trong 30 ngày, được gán workspace đó; cả hai bước đòi nhập mã TOTP mới; yêu cầu hết hạn sau 24 giờ. Không tạo hay duyệt được khi mật khẩu do nhân viên đặt mà người dùng chưa tự đổi (`users.password_origin`); tạo yêu cầu thì thu hồi mọi token đặt lại mật khẩu đang mở; mọi bước khoá dòng `users`. Kiểm toán ghi theo từng pháp nhân của người dùng (D20). Chưa làm: T-14 (BASE 12.2, nhóm P0). | Must | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-037 | **Lịch sử phiên bản chính sách** | Hệ thống phải cho SUPER_ADMIN xem các phiên bản chính sách đã phát hành (`GET /api/v1/platform/policies`). Chưa làm: T-16 (BASE 12.2, nhóm P1). | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-038 | **Hàng đợi việc nền** | Hệ thống phải cho SUPER_ADMIN xem số liệu hàng đợi (việc chờ, hẹn giờ, đang chạy, lỗi, tuổi việc chờ lâu nhất) và tối đa 200 việc lỗi cũ nhất ở `GET /api/v1/platform/queue`; giao lại một việc lỗi với lượt thử mới (`POST /api/v1/platform/queue/dead/{job}/requeue`) hoặc bỏ hẳn (`DELETE /api/v1/platform/queue/dead/{job}`). Không trả nội dung việc. Việc không có trả 404 `QUEUE.DEAD_JOB_NOT_FOUND`. API có (`GET /api/v1/platform/queue`, `POST .../dead/{job}/requeue`, `DELETE .../dead/{job}`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/queue.rs` |
| FR-PLATFORM-039 | **Phiên nhân viên ngắn hơn** | Hệ thống phải cho phiên của nhân viên Kaori hết khi không có lần làm mới nào trong 30 phút và tối đa 12 giờ, bằng biến cấu hình riêng cho `platform_admin` (BASE D16, Product Owner duyệt ngày 25/11/2026); giao diện cổng nền tảng ngừng làm mới khi người dùng không thao tác 30 phút. Chưa làm: T-21 (BASE 12.2, nhóm P1). Hiện nhân viên dùng cùng mức với người dùng doanh nghiệp (3 ngày, 30 ngày). | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-040 | **Đình chỉ pháp nhân** | Hệ thống phải cho SUPER_ADMIN, ADMIN đình chỉ một pháp nhân (`PATCH /api/v1/platform/enterprises/{ent}`). Chưa làm: T-20 (BASE 12.2, nhóm P2). Cơ chế đã sẵn: đổi trạng thái pháp nhân làm tăng phiên bản quyền, token cấp trước đó nhận `AUTH.TOKEN_STALE`; người còn quyền ở pháp nhân khác làm mới vẫn được (phản hồi có `enterprise_changed`), người hết quyền nhận 403 `AUTH.NO_ENTERPRISE_ACCESS` và mất phiên. | Could | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-041 | **Đặc tả API đầy đủ cho nhân viên** | Hệ thống phải phục vụ đặc tả OpenAPI đầy đủ, kể cả vùng `/platform`, ở `GET /api/v1/platform/openapi.json` chỉ cho nhân viên đã qua MFA; đặc tả công khai `GET /api/v1/openapi.json` không có vùng quản trị. | Could | Đã có | `backend/crates/kaori-server/src/routes.rs` |
| FR-PLATFORM-042 | **Khôi phục khi mất cả hai yếu tố** | Hệ thống phải có quy trình ngoại lệ cho người dùng mất cả điện thoại lẫn mật khẩu khi chưa có kênh thư (BASE D19, 12.6 C): yêu cầu loại `full_reset` trong bảng `account_recovery`, chỉ SUPER_ADMIN mở, kèm mã tham chiếu xác nhận của người quản lý bên khách; một nhân viên khác (SUPER_ADMIN, ADMIN) duyệt, cùng điều kiện và cùng bước nhập lại TOTP như FR-PLATFORM-036; đặt lại cả mật khẩu lẫn MFA; `users.password_origin='staff_reset'` buộc người dùng tự đổi mật khẩu ngay ở lần đăng nhập đầu; ghi chú tự do để ở bảng riêng chỉ SUPER_ADMIN đọc, không vào kiểm toán (K-5). Chưa làm: cùng nhóm với T-14 (BASE 12.2, nhóm P0), làm ở B6.3. | Must | Chưa có | `docs/source/pages/architecture/BASE.md` |
## 3. User story

| Mã | User story | Use case |
|---|---|---|
| US-PLATFORM-01 | Là **SUPER_ADMIN, ADMIN, SUPPORT, CSM**, tôi muốn Vào cổng quản trị với một phiên đã qua MFA. | UC-PLATFORM-01 |
| US-PLATFORM-02 | Là **SUPER_ADMIN, ADMIN, SUPPORT, CSM**, tôi muốn Dùng được cổng quản trị. | UC-PLATFORM-02 |
| US-PLATFORM-03 | Là **SUPER_ADMIN, ADMIN**, tôi muốn Khách mới có workspace, pháp nhân, chi nhánh và phòng ban sẵn sàng trước khi mời người quản lý (D13). | UC-PLATFORM-03 |
| US-PLATFORM-04 | Là **SUPER_ADMIN, ADMIN**, tôi muốn Trạng thái workspace khớp với hợp đồng hiện tại của khách. | UC-PLATFORM-04 |
| US-PLATFORM-05 | Là **SUPER_ADMIN, ADMIN, CSM**, tôi muốn Pháp nhân có người quản lý đầu tiên để tự mời đội của mình (D21). | UC-PLATFORM-05 |
| US-PLATFORM-06 | Là **SUPER_ADMIN**, tôi muốn Đúng người trong đội Kaori có tài khoản với đúng vai và đúng workspace. | UC-PLATFORM-06 |
| US-PLATFORM-08 | Là **SUPER_ADMIN, ADMIN, SUPPORT, CSM**, tôi muốn Chấm dứt phiên trên thiết bị không còn dùng hoặc đáng ngờ. | UC-PLATFORM-08 |
| US-PLATFORM-10 | Là **Người vận hành, SUPER_ADMIN đầu tiên**, tôi muốn Hệ thống trống có người quản trị đầu tiên. | UC-PLATFORM-10 |
| US-PLATFORM-11 | Là **SUPER_ADMIN**, tôi muốn Văn bản bắt buộc mới có hiệu lực và mọi tài khoản đồng ý lại khi cần. | UC-PLATFORM-11 |
| US-PLATFORM-12 | Là **SUPER_ADMIN, ADMIN, SUPPORT**, tôi muốn Người dùng quên mật khẩu lấy lại được tài khoản khi chưa có kênh thư. | UC-PLATFORM-12 |
| US-PLATFORM-13 | Là **SUPER_ADMIN**, tôi muốn Không việc nền nào bị bỏ quên trong hàng đợi lỗi. | UC-PLATFORM-13 |
## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [TC-PLATFORM](TC-PLATFORM.md) sinh từ chính các luồng này.

### UC-PLATFORM-01 · Đăng nhập cổng nền tảng

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT, CSM |
| Mục tiêu | Vào cổng quản trị với một phiên đã qua MFA |
| Kích hoạt | Nhân viên mở trang đăng nhập của cổng nền tảng |
| Điều kiện trước | Tài khoản nhân viên active, đã bật MFA |
| Kết quả sau | Có phiên mới đã qua MFA; nhật ký có dòng auth.login thành công kèm mfa true |
| Yêu cầu | FR-PLATFORM-001, FR-PLATFORM-002, FR-PLATFORM-004 |
| Màn hình |  |

**Luồng chính**

1. Nhân viên nhập email và mật khẩu
2. Giao diện gọi POST /api/v1/auth/platform/login, nhận status mfa_required và phiếu MFA
3. Nhân viên nhập mã TOTP 6 chữ số
4. Giao diện gọi POST /api/v1/auth/mfa/verify, nhận cặp token
5. Giao diện vào cổng nền tảng, hiện menu theo vai (BASE 12.4)

**Luồng phụ**

- AF-01: Tài khoản chưa bật MFA → nhận token nhưng mọi route quản trị trả 403 AUTH.MFA_REQUIRED; giao diện chuyển sang UC-PLATFORM-02
- AF-02: Chưa đồng ý chính sách → đồng ý trước (UC-IDENTITY-09)

**Luồng ngoại lệ**

- EX-01: Sai email, mật khẩu, tài khoản khoá tạm hoặc bị vô hiệu → 401 AUTH.INVALID_CREDENTIALS
- EX-02: Mã MFA sai hoặc phiếu quá 5 phút → 401 AUTH.MFA_INVALID hoặc AUTH.TOKEN_EXPIRED

### UC-PLATFORM-02 · Bật MFA cho tài khoản nhân viên

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT, CSM |
| Mục tiêu | Dùng được cổng quản trị |
| Kích hoạt | Nhân viên đăng nhập lần đầu sau khi nhận lời mời |
| Điều kiện trước | Nhân viên đã đặt mật khẩu bằng lời mời, có ứng dụng xác thực |
| Kết quả sau | MFA bật; sau khi làm mới token, phiên được tính là đã qua MFA |
| Yêu cầu | FR-PLATFORM-003, FR-PLATFORM-004 |
| Màn hình |  |

**Luồng chính**

1. Nhân viên nhập lại mật khẩu; giao diện gọi POST /api/v1/auth/mfa/enroll
2. Nhân viên quét mã QR từ otpauth_uri và nhập mã đầu tiên
3. Giao diện gọi POST /api/v1/auth/mfa/confirm
4. Giao diện gọi POST /api/v1/auth/refresh để nhận token mang cờ đã qua MFA

**Luồng ngoại lệ**

- EX-01: Mật khẩu sai → 403 AUTH.PASSWORD_INCORRECT
- EX-02: Mã sai → 422 AUTH.MFA_INVALID

### UC-PLATFORM-03 · Dựng cơ cấu doanh nghiệp

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN |
| Mục tiêu | Khách mới có workspace, pháp nhân, chi nhánh và phòng ban sẵn sàng trước khi mời người quản lý (D13) |
| Kích hoạt | Kaori ký hợp đồng với khách |
| Điều kiện trước | Nhân viên đã đăng nhập và qua MFA |
| Kết quả sau | Có workspace active, các pháp nhân (mỗi pháp nhân có trụ sở), chi nhánh, phòng ban; nhật ký có platform.workspace_create, platform.enterprise_create, platform.branch_create, platform.department_create |
| Yêu cầu | FR-PLATFORM-009, FR-PLATFORM-030, FR-PLATFORM-031 |
| Màn hình |  |

**Luồng chính**

1. Nhân viên tạo workspace (POST /api/v1/platform/workspaces)
2. Nhân viên tạo pháp nhân chính kèm trụ sở (POST /api/v1/platform/workspaces/{ws}/enterprises)
3. Nhân viên tạo công ty con nếu có, chỉ pháp nhân mẹ
4. Nhân viên thêm chi nhánh và phòng ban cho từng pháp nhân (POST /api/v1/platform/enterprises/{ent}/branches, /departments)

**Luồng phụ**

- AF-01: ADMIN tạo workspace → tự được gán vào workspace đó
- AF-02: Gửi lại cùng Idempotency-Key và cùng nội dung → nhận lại kết quả cũ, không tạo trùng

**Luồng ngoại lệ**

- EX-01: Pháp nhân mẹ thuộc workspace khác → 422 ENTERPRISE.PARENT_INVALID
- EX-02: Phòng ban cha hoặc chi nhánh không thuộc pháp nhân → 422 ORG.DEPARTMENT_INVALID
- EX-03: Vai SUPPORT hoặc CSM → 403 AUTH.PERMISSION_DENIED
- EX-04: Workspace không được gán → 404 WORKSPACE.NOT_FOUND

### UC-PLATFORM-04 · Đình chỉ hoặc đóng workspace

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN |
| Mục tiêu | Trạng thái workspace khớp với hợp đồng hiện tại của khách |
| Kích hoạt | Khách tạm ngừng hoặc chấm dứt hợp đồng |
| Điều kiện trước | Chưa có route (T-02, bước B6.3) |
| Kết quả sau | Workspace ở trạng thái suspended hoặc closed; phiên của người dùng bị cắt ở request kế tiếp; dữ liệu giữ nguyên |
| Yêu cầu | FR-PLATFORM-010 |
| Màn hình |  |

**Luồng chính**

1. Nhân viên mở chi tiết workspace (GET /api/v1/platform/workspaces/{ws})
2. Nhân viên chọn đình chỉ hoặc đóng
3. Giao diện gọi PATCH /api/v1/platform/workspaces/{ws}
4. Hệ thống đổi trạng thái và ghi kiểm toán

**Luồng phụ**

- AF-01: Kích hoạt lại workspace đã đình chỉ

**Luồng ngoại lệ**

- EX-01: Vai SUPPORT hoặc CSM → 403 AUTH.PERMISSION_DENIED

### UC-PLATFORM-05 · Mời người quản lý đầu tiên

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN, CSM |
| Mục tiêu | Pháp nhân có người quản lý đầu tiên để tự mời đội của mình (D21) |
| Kích hoạt | Cơ cấu doanh nghiệp đã dựng xong |
| Điều kiện trước | Nhân viên được gán workspace (D9); pháp nhân đang hoạt động và chưa có người quản lý đang hoạt động, kể cả quản lý chi nhánh (D21) |
| Kết quả sau | Người quản lý có tài khoản chờ, quyền MANAGER ở cả pháp nhân và một token lời mời sống 7 ngày; lời mời người quản lý đầu tiên trước đó (nếu có) bị thay; nhật ký có org.user_invite |
| Yêu cầu | FR-PLATFORM-011, FR-PLATFORM-035 |
| Màn hình |  |

**Luồng chính**

1. Nhân viên nhập email, tên, chọn vai MANAGER và pháp nhân
2. Giao diện gọi POST /api/v1/platform/workspaces/{ws}/invitations
3. Hệ thống tạo tài khoản chờ, cấp quyền, trả token một lần
4. Nhân viên chuyển token cho người quản lý (chưa có kênh thư)
5. Từ đây mọi lời mời do người quản lý bên khách làm (UC-ORG-04)

**Luồng phụ**

- AF-01: Token hết hạn hoặc thất lạc → POST /api/v1/platform/users/{user}/invitation phát token mới, token cũ hết hiệu lực
- AF-02: Email là tài khoản đang hoạt động trong workspace (ví dụ người quản lý công ty mẹ) → chỉ cấp quyền MANAGER, không token; nhật ký có platform.first_manager_grant (D22)

**Luồng ngoại lệ**

- EX-01: Email thuộc workspace khác → 409 USER.EMAIL_UNAVAILABLE
- EX-02: Người đó đã có quyền ở pháp nhân → 409 ORG.ALREADY_GRANTED
- EX-03: Phát lại cho tài khoản không còn ở trạng thái chờ → 409 USER.ALREADY_ACTIVE
- EX-04: Vai SUPPORT → 403 AUTH.PERMISSION_DENIED
- EX-05: Vai khác MANAGER → 422 PLATFORM.ROLE_NOT_ALLOWED; pháp nhân đã có người quản lý đang hoạt động, hoặc email là tài khoản đang chờ → 409 PLATFORM.FIRST_MANAGER_ONLY (D21)
- EX-06: Người được mời nhận lời mời sau khi pháp nhân đã có người quản lý → 409 AUTH.INVITATION_SUPERSEDED, quyền ở pháp nhân đó và lời mời bị thu hồi

### UC-PLATFORM-06 · Mời và gán nhân viên Kaori

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN |
| Mục tiêu | Đúng người trong đội Kaori có tài khoản với đúng vai và đúng workspace |
| Kích hoạt | Có nhân viên mới hoặc phân công lại khách |
| Điều kiện trước | SUPER_ADMIN đã đăng nhập và qua MFA |
| Kết quả sau | Có tài khoản nhân viên chờ kèm token lời mời, hoặc phân công workspace đã đổi; nhật ký có platform.admin_invite, platform.admin_assign hoặc platform.admin_unassign |
| Yêu cầu | FR-PLATFORM-015, FR-PLATFORM-016, FR-PLATFORM-029 |
| Màn hình |  |

**Luồng chính**

1. SUPER_ADMIN nhập email, tên, chọn vai và các workspace được gán
2. Giao diện gọi POST /api/v1/platform/admins/invitations
3. Hệ thống tạo tài khoản chờ, gán workspace, trả token một lần
4. Nhân viên mới nhận lời mời và bật MFA (UC-IDENTITY-04, UC-PLATFORM-02)
5. Về sau SUPER_ADMIN gán thêm hoặc bỏ gán workspace (POST, DELETE /api/v1/platform/admins/{admin}/workspaces)

**Luồng phụ**

- AF-01: Nhân viên chưa nhận lời mời → POST /api/v1/platform/admins/{admin}/invitation phát lại

**Luồng ngoại lệ**

- EX-01: Mời SUPER_ADMIN kèm danh sách workspace → 422 PLATFORM.ASSIGNMENT_INVALID
- EX-02: Nhân viên không có → 404 PLATFORM.ADMIN_NOT_FOUND
- EX-03: Bỏ gán một gán không có → 404 PLATFORM.ASSIGNMENT_NOT_FOUND
- EX-04: Gán vào workspace không tồn tại → 404 WORKSPACE.NOT_FOUND

### UC-PLATFORM-08 · Thu hồi phiên đăng nhập

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT, CSM |
| Mục tiêu | Chấm dứt phiên trên thiết bị không còn dùng hoặc đáng ngờ |
| Kích hoạt | Nhân viên mở trang phiên của mình |
| Điều kiện trước | Chưa có route (T-05, bước B6.8) |
| Kết quả sau | Phiên được chọn bị thu hồi; request tiếp theo dùng phiên đó nhận 401 AUTH.SESSION_REVOKED |
| Yêu cầu | FR-PLATFORM-005 |
| Màn hình |  |

**Luồng chính**

1. Giao diện liệt kê các phiên đang mở (GET /api/v1/auth/sessions)
2. Nhân viên chọn một phiên hoặc thu hồi mọi phiên khác
3. Hệ thống thu hồi phiên thuộc đúng chủ thể

**Luồng ngoại lệ**

- EX-01: Mã phiên không thuộc chủ thể → không tìm thấy, không thu hồi

### UC-PLATFORM-10 · Tạo SUPER_ADMIN đầu tiên

| Mục | Nội dung |
|---|---|
| Tác nhân | Người vận hành, SUPER_ADMIN đầu tiên |
| Mục tiêu | Hệ thống trống có người quản trị đầu tiên |
| Kích hoạt | Triển khai mới, cơ sở dữ liệu vừa chạy migration |
| Điều kiện trước | Chưa có SUPER_ADMIN nào đang hoạt động |
| Kết quả sau | Có một SUPER_ADMIN active đã bật MFA; nhật ký có platform.bootstrap |
| Yêu cầu | FR-PLATFORM-028 |
| Màn hình |  |

**Luồng chính**

1. Người vận hành chạy kaori-server bootstrap-admin <email> <tên> (thêm --token-file khi không chạy trong terminal)
2. Lệnh tạo SUPER_ADMIN ở trạng thái chờ và giao token lời mời sống 1 giờ
3. SUPER_ADMIN nhận lời mời, đặt mật khẩu (POST /api/v1/auth/invitations/accept)
4. SUPER_ADMIN bật MFA và làm mới token (UC-PLATFORM-02)
5. SUPER_ADMIN phát hành chính sách rồi tự đồng ý (UC-PLATFORM-11)

**Luồng phụ**

- AF-01: Token thất lạc hoặc hết hạn → chạy lại lệnh; cùng email thì nhận token mới

**Luồng ngoại lệ**

- EX-01: Đã có SUPER_ADMIN hoạt động → lệnh dừng với PLATFORM.ALREADY_BOOTSTRAPPED
- EX-02: Không chạy trong terminal mà thiếu --token-file → lệnh dừng, không in token

### UC-PLATFORM-11 · Phát hành phiên bản chính sách

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN |
| Mục tiêu | Văn bản bắt buộc mới có hiệu lực và mọi tài khoản đồng ý lại khi cần |
| Kích hoạt | Bộ phận pháp lý duyệt bản điều khoản hoặc chính sách quyền riêng tư mới |
| Điều kiện trước | SUPER_ADMIN đã đăng nhập và qua MFA |
| Kết quả sau | Có phiên bản mới (chỉ ghi thêm) kèm băm nội dung; nếu requires_reconsent thì mọi token chỉ gọi được route chính sách cho tới khi chủ tài khoản đồng ý; nhật ký có policy.publish |
| Yêu cầu | FR-PLATFORM-026, FR-PLATFORM-037 |
| Màn hình |  |

**Luồng chính**

1. SUPER_ADMIN nhập nội dung từng văn bản, số phiên bản, ngôn ngữ, tóm tắt thay đổi
2. SUPER_ADMIN chọn đổi nghĩa (bắt đồng ý lại) hay chỉ sửa câu chữ
3. Giao diện gửi mọi văn bản trong một request POST /api/v1/platform/policies/versions
4. Hệ thống ghi các phiên bản trong một giao dịch
5. SUPER_ADMIN tự đồng ý bản mới (UC-IDENTITY-09)

**Luồng phụ**

- AF-01: Ngày hiệu lực ở tương lai → phiên bản chỉ thành hiện hành từ ngày đó

**Luồng ngoại lệ**

- EX-01: Mã văn bản không có → 404 POLICY.DOCUMENT_NOT_FOUND
- EX-02: Danh sách rỗng → 422 POLICY.NOTHING_TO_PUBLISH

### UC-PLATFORM-12 · Đặt lại mật khẩu cho người dùng

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Người dùng quên mật khẩu lấy lại được tài khoản khi chưa có kênh thư |
| Kích hoạt | Người dùng liên hệ bộ phận hỗ trợ |
| Điều kiện trước | Tài khoản active, đã bật MFA; nhân viên được gán workspace của người dùng |
| Kết quả sau | Có token đặt lại sống 1 giờ; nhật ký có platform.password_reset cho mỗi pháp nhân của người dùng |
| Yêu cầu | FR-PLATFORM-034, FR-PLATFORM-033, FR-PLATFORM-042 |
| Màn hình |  |

**Luồng chính**

1. Nhân viên xác minh danh tính ngoài hệ thống
2. Nhân viên tra mã người dùng (danh sách người dùng: T-01, chưa có)
3. Giao diện gọi POST /api/v1/platform/users/{user}/password-reset
4. Nhân viên chuyển token cho người dùng; người dùng làm tiếp UC-IDENTITY-03

**Luồng ngoại lệ**

- EX-01: Chưa bật MFA → 409 USER.MFA_REQUIRED_FOR_RESET
- EX-02: Chưa nhận lời mời → 409 USER.NOT_ACTIVE
- EX-03: Ngoài workspace được gán → 404 USER.NOT_FOUND
- EX-04: Vai CSM → 403 AUTH.PERMISSION_DENIED
- EX-05: Người dùng mất cả điện thoại lẫn mật khẩu → đặt lại mật khẩu không giúp được vì vẫn cần mã MFA; dùng quy trình full_reset (D19, FR-PLATFORM-042, chưa có)

### UC-PLATFORM-13 · Xử lý hàng đợi việc lỗi

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN |
| Mục tiêu | Không việc nền nào bị bỏ quên trong hàng đợi lỗi |
| Kích hoạt | Báo động có việc trong hàng đợi lỗi, hoặc SUPER_ADMIN mở trang hàng đợi |
| Điều kiện trước | Tiến trình dùng hàng đợi trong Postgres |
| Kết quả sau | Việc lỗi được giao lại với lượt thử mới hoặc bị bỏ hẳn; nhật ký ghi tenant, loại việc, số lần thử |
| Yêu cầu | FR-PLATFORM-038 |
| Màn hình |  |

**Luồng chính**

1. Giao diện gọi GET /api/v1/platform/queue
2. SUPER_ADMIN đọc lý do lỗi (mã lỗi và error_id) và tra nguyên nhân trong log
3. Sau khi sửa nguyên nhân, SUPER_ADMIN giao lại việc (POST /api/v1/platform/queue/dead/{job}/requeue)
4. Việc không cần nữa thì bỏ (DELETE /api/v1/platform/queue/dead/{job})

**Luồng ngoại lệ**

- EX-01: Việc không còn trong hàng đợi lỗi → 404 QUEUE.DEAD_JOB_NOT_FOUND
- EX-02: Vai khác SUPER_ADMIN → 403 AUTH.PERMISSION_DENIED

## 5. Màn hình

_Chưa có dữ liệu._
Đặc tả từng màn hình: [SRD-PLATFORM](SRD-PLATFORM.md).

## 6. Truy vết

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-PLATFORM-001 | Đăng nhập riêng cho nhân viên Kaori | Một phần | UC-PLATFORM-01 | — | 5 |
| FR-PLATFORM-002 | Bước hai MFA khi đăng nhập | Một phần | UC-PLATFORM-01 | — | 5 |
| FR-PLATFORM-003 | Bật MFA TOTP cho nhân viên | Một phần | UC-PLATFORM-02 | — | 3 |
| FR-PLATFORM-004 | Bắt buộc MFA với mọi nhân viên Kaori | Đã có | UC-PLATFORM-01, UC-PLATFORM-02 | — | 8 |
| FR-PLATFORM-005 | Xem và thu hồi phiên đăng nhập | Chưa có | UC-PLATFORM-08 | — | 2 |
| FR-PLATFORM-006 | Phiên tự hết hạn | Đã có | **chưa có use case** | — | — |
| FR-PLATFORM-007 | Làm mới token có xoay vòng | Một phần | **chưa có use case** | — | — |
| FR-PLATFORM-008 | Chặn API quản trị theo vai | Một phần | **chưa có use case** | — | — |
| FR-PLATFORM-009 | Tạo và liệt kê workspace | Một phần | UC-PLATFORM-03 | — | 7 |
| FR-PLATFORM-010 | Sửa, đình chỉ, đóng workspace | Chưa có | UC-PLATFORM-04 | — | 3 |
| FR-PLATFORM-011 | Quản lý thành viên workspace | Một phần | UC-PLATFORM-05 | — | 9 |
| FR-PLATFORM-012 | Sinh và thu hồi activation key | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-013 | Nhật ký kiểm toán của workspace | Chưa có | **chưa có use case** | — | — |
| FR-PLATFORM-014 | Billing theo từng workspace | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-015 | Mời và quản lý nhân viên Kaori | Một phần | UC-PLATFORM-06 | — | 6 |
| FR-PLATFORM-016 | Nhân viên đặt mật khẩu bằng lời mời | Một phần | UC-PLATFORM-06 | — | 6 |
| FR-PLATFORM-017 | Tổng quan billing nền tảng | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-018 | Danh sách quota theo doanh nghiệp | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-019 | Xuất CSV billing | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-020 | Chạy tổng hợp billing thủ công | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-021 | Bảng số liệu nền tảng | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-022 | Tinh chỉnh tham số AI | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-023 | Ghi kiểm toán hành động của nhân viên | Đã có | **chưa có use case** | — | — |
| FR-PLATFORM-024 | Cấu hình gói cước | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-025 | Theo dõi chuyển đổi pilot | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-026 | Phát hành phiên bản chính sách | Một phần | UC-PLATFORM-11 | — | 4 |
| FR-PLATFORM-027 | Xuất bằng chứng đồng ý | Chưa có | **chưa có use case** | — | — |
| FR-PLATFORM-028 | Tạo SUPER_ADMIN đầu tiên | Đã có | UC-PLATFORM-10 | — | 4 |
| FR-PLATFORM-029 | Gán nhân viên vào workspace | Một phần | UC-PLATFORM-06 | — | 6 |
| FR-PLATFORM-030 | Tạo và liệt kê pháp nhân | Một phần | UC-PLATFORM-03 | — | 7 |
| FR-PLATFORM-031 | Thêm chi nhánh, phòng ban | Một phần | UC-PLATFORM-03 | — | 7 |
| FR-PLATFORM-032 | Liệt kê chi nhánh, phòng ban | Chưa có | **chưa có use case** | — | — |
| FR-PLATFORM-033 | Danh sách, chi tiết người dùng | Chưa có | UC-PLATFORM-12 | — | 6 |
| FR-PLATFORM-034 | Đặt lại mật khẩu người dùng | Một phần | UC-PLATFORM-12 | — | 6 |
| FR-PLATFORM-035 | Phát lại lời mời | Một phần | UC-PLATFORM-05 | — | 9 |
| FR-PLATFORM-036 | Đặt lại MFA khi mất điện thoại | Chưa có | **chưa có use case** | — | — |
| FR-PLATFORM-037 | Lịch sử phiên bản chính sách | Chưa có | UC-PLATFORM-11 | — | 4 |
| FR-PLATFORM-038 | Hàng đợi việc nền | Một phần | UC-PLATFORM-13 | — | 3 |
| FR-PLATFORM-039 | Phiên nhân viên ngắn hơn | Chưa có | **chưa có use case** | — | — |
| FR-PLATFORM-040 | Đình chỉ pháp nhân | Chưa có | **chưa có use case** | — | — |
| FR-PLATFORM-041 | Đặc tả API đầy đủ cho nhân viên | Đã có | **chưa có use case** | — | — |
| FR-PLATFORM-042 | Khôi phục khi mất cả hai yếu tố | Chưa có | UC-PLATFORM-12 | — | 6 |
