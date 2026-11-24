---
code: FDD-PLATFORM
title: "Thiết kế chức năng: Quản trị nền tảng"
doc_type: fdd
version: 0.5.0
status: in_review
updated: 2026-11-24
source: docs/source/templates/fdd.md + docs/source/data/modules/PLATFORM.json
hash: sha256:b30ec5dc25b4740bf63b3d274fc6b7d9c748aae0b4e29d250669e2ea691bf436
---

# Thiết kế chức năng: Quản trị nền tảng

| Mục | Nội dung |
|---|---|
| Phân hệ | Quản trị nền tảng (PLATFORM) · Platform Administration |
| Tài liệu liên quan | [BRD](BRD.md) · [PRINCIPLES](PRINCIPLES.md) · [PRD-PLATFORM](PRD-PLATFORM.md) · [SRD-PLATFORM](SRD-PLATFORM.md) · [ENT-PLATFORM](ENT-PLATFORM.md) · [API-PLATFORM](API-PLATFORM.md) · [TC-PLATFORM](TC-PLATFORM.md) |

## 1. Mục đích và phạm vi

Phân hệ cho nhân viên Kaori: đăng nhập cổng quản trị bắt buộc MFA, dựng cơ cấu doanh nghiệp (workspace, pháp nhân, chi nhánh, phòng ban), mời người quản lý đầu tiên, quản lý nhân viên và phân công workspace, đặt lại mật khẩu, phát hành chính sách, xử lý hàng đợi việc nền. Mã ở `kaori-admin` (`platform.rs`, `queue.rs`, lệnh tạo admin đầu tiên), route `/api/v1/platform/*`; màn hình của khuôn mới dựng ở bước B6, giao diện hiện có còn gọi hệ Java đã gỡ nên chưa ghi màn nào.

Kaori đưa một doanh nghiệp vào dùng trong dưới một giờ (tiêu chí N1): nhân viên Kaori dựng sẵn cơ cấu, mời người quản lý đầu tiên, rồi doanh nghiệp tự mời đội của mình; theo D21 nhân viên chỉ mời được người quản lý đầu tiên (mã chưa ép, T-22). Vì nhân viên đọc được dữ liệu của khách, mọi vai đều phải qua MFA và chỉ thấy workspace được gán (D9); mỗi thao tác lên dữ liệu khách để lại dấu vết mà quản lý doanh nghiệp đọc được. Khi chưa có kênh gửi thư, nhân viên chỉ đặt lại mật khẩu cho tài khoản đã bật MFA (D10), nên không ai đăng nhập được dưới tên khách. Hàng đợi việc nền trong Postgres thay Kafka và có trang quản trị riêng. Dữ liệu nằm ở các bảng `workspaces`, `enterprises`, `branches`, `departments`, `platform_admins`, `platform_admin_workspaces`, `invitations`, `policy_documents`, `policy_versions`, `audit_log`, `job_queue` (migration 0152–0158); ảnh chụp schema mà tài liệu ENT đọc vẫn là schema cũ nên mục bảng để trống.

**Trong phạm vi**

- Đăng nhập cổng nền tảng, MFA bắt buộc với mọi vai nhân viên, phiên và làm mới token
- Lệnh tạo SUPER_ADMIN đầu tiên trên hệ thống trống
- Tạo và liệt kê workspace; tạo và liệt kê pháp nhân kèm trụ sở; thêm chi nhánh, phòng ban
- Mời người quản lý đầu tiên của pháp nhân (D21; mã chưa giới hạn, T-22), phát lại lời mời, đặt lại mật khẩu (D10)
- Mời nhân viên Kaori, phát lại lời mời, gán và bỏ gán workspace (D9)
- Phát hành phiên bản chính sách bắt buộc
- Trang hàng đợi việc nền: số liệu, việc lỗi, giao lại, bỏ
- Chưa có, thuộc nền (BASE 12.2): danh sách người dùng (T-01), sửa và đình chỉ workspace (T-02), liệt kê chi nhánh và phòng ban (T-03), thư mục nhân viên (T-04), phiên (T-05), tra cứu kiểm toán (T-09), đặt lại MFA và khôi phục khi mất cả hai yếu tố (T-14, D19), lịch sử chính sách (T-16), xuất bằng chứng đồng ý (T-17), đình chỉ pháp nhân (T-20), phiên nhân viên ngắn hơn (T-21), chỉ mời người quản lý đầu tiên (T-22)

**Ngoài phạm vi**

- Đăng nhập, MFA, đồng ý chính sách của người dùng doanh nghiệp (thuộc phân hệ IDENTITY; nhân viên dùng chung cơ chế)
- Người quản lý doanh nghiệp mời, thu hồi người dùng (thuộc phân hệ ORG)
- Khoá kích hoạt (Hoãn, BASE D12)
- Billing, quota, gói cước, theo dõi pilot (Hoãn, BASE D17)
- Bảng số liệu nền tảng ngoài ô hàng đợi và /ready (Hoãn, BASE 12.3)
- Tinh chỉnh tham số AI, quản lý nhà cung cấp LLM (Hoãn: module AI dựng lại, D1, D3)
- Chặn `/api/v1/platform/*` theo mạng nội bộ ở ALB: làm ở tầng biên khi triển khai (B7)
## 2. Quy trình nghiệp vụ

| # | Tác nhân | Bước | Tham chiếu |
|---|---|---|---|
| 1 | Người dùng | Người vận hành tạo SUPER_ADMIN đầu tiên; SUPER_ADMIN nhận lời mời, bật MFA | UC-PLATFORM-10 |
| 2 | Người dùng | SUPER_ADMIN phát hành hai văn bản bắt buộc trong một request rồi tự đồng ý | UC-PLATFORM-11 |
| 3 | Người dùng | SUPER_ADMIN mời nhân viên và gán workspace | UC-PLATFORM-06 |
| 4 | Người dùng | SUPER_ADMIN hoặc ADMIN tạo workspace, pháp nhân, công ty con, chi nhánh, phòng ban cho khách mới | UC-PLATFORM-03 |
| 5 | Người dùng | Nhân viên mời người quản lý đầu tiên và chuyển token lời mời | UC-PLATFORM-05 |
| 6 | Hệ thống | Người quản lý nhận lời mời và tự mời đội của mình (phân hệ IDENTITY, ORG) | UC-ORG-10 |
| 7 | Người dùng | Khi người dùng quên mật khẩu, nhân viên phát token đặt lại sau khi xác minh danh tính | UC-PLATFORM-12 |
| 8 | Người dùng | SUPER_ADMIN theo dõi và xử lý việc lỗi của hàng đợi | UC-PLATFORM-13 |

```mermaid
flowchart TB
    s1["1. Người dùng: Người vận hành tạo SUPER_ADMIN đầu tiên  SUPER_ADMIN nhận "]
    s2["2. Người dùng: SUPER_ADMIN phát hành hai văn bản bắt buộc trong một reque"]
    s3["3. Người dùng: SUPER_ADMIN mời nhân viên và gán workspace"]
    s4["4. Người dùng: SUPER_ADMIN hoặc ADMIN tạo workspace, pháp nhân, công ty c"]
    s5["5. Người dùng: Nhân viên mời người quản lý đầu tiên và chuyển token lời m"]
    s6["6. Hệ thống: Người quản lý nhận lời mời và tự mời đội của mình  phân hệ I"]
    s7["7. Người dùng: Khi người dùng quên mật khẩu, nhân viên phát token đặt lại"]
    s8["8. Người dùng: SUPER_ADMIN theo dõi và xử lý việc lỗi của hàng đợi"]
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
| `SUPER_ADMIN` | Mọi việc ở cổng nền tảng, thấy mọi workspace; riêng vai này mời, gán nhân viên, phát hành chính sách, xử lý hàng đợi |
| `ADMIN` | Ở workspace được gán: dựng cơ cấu, mời người quản lý đầu tiên (D21, T-22), phát lại lời mời, đặt lại mật khẩu, duyệt yêu cầu khôi phục (khi có); tạo workspace mới thì tự được gán |
| `SUPPORT` | Ở workspace được gán: xem workspace và pháp nhân, đặt lại mật khẩu cho tài khoản đã bật MFA, tạo yêu cầu đặt lại MFA (khi có, T-14) |
| `CSM` | Ở workspace được gán: xem workspace và pháp nhân, mời người quản lý đầu tiên và phát lại lời mời đó (D21; mã hiện chưa giới hạn vào người quản lý đầu tiên, T-22) |
| `Người vận hành` | Chạy lệnh kaori-server bootstrap-admin, migrate, gen-secrets trên máy chủ |
| `Hệ thống (kaori-server)` | Kiểm vai, MFA và phân công workspace ở mỗi route quản trị; ghi nhật ký kiểm toán trong cùng giao dịch |
## 4. Phân rã chức năng

Cột "Hiện trạng" phản ánh mã nguồn của hệ thống hiện tại, là điểm xuất phát của bản xây lại ([REBUILD-RUST](REBUILD-RUST.md)).

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-PLATFORM-001 | **Đăng nhập riêng cho nhân viên Kaori** | Hệ thống phải cho nhân viên Kaori đăng nhập ở `POST /api/v1/auth/platform/login` bằng email và mật khẩu, cùng thuật toán, khoá tạm, giới hạn tần suất và mã lỗi với người dùng doanh nghiệp (FR-IDENTITY-001, 002). Tài khoản đã bật MFA nhận `status: mfa_required`; chưa bật thì nhận token nhưng không dùng được cổng quản trị cho tới khi bật MFA (FR-PLATFORM-004). Token nhân viên không mang pháp nhân, mang vai quản trị. API có (`POST /api/v1/auth/platform/login`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/routes.rs` |
| FR-PLATFORM-002 | **Bước hai MFA khi đăng nhập** | Hệ thống phải nhận mã TOTP kèm phiếu MFA ở `POST /api/v1/auth/mfa/verify` (dùng chung với người dùng doanh nghiệp). Phiếu sống 5 phút, `aud` `kaori-mfa`; mã sai hoặc đã dùng trả 401 `AUTH.MFA_INVALID` và tính vào bộ đếm khoá tạm. Thành công thì phiên được đánh dấu đã qua MFA. API có (`POST /api/v1/auth/mfa/verify`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-PLATFORM-003 | **Bật MFA TOTP cho nhân viên** | Hệ thống phải cho nhân viên bật MFA ở `POST /api/v1/auth/mfa/enroll` và `/confirm` (FR-IDENTITY-019). Hai route này dùng bộ trích `ActiveSession`, nên nhân viên chưa qua MFA vẫn gọi được để tự bật. Sau khi xác nhận, phiên được tính là đã qua MFA từ lần làm mới token kế tiếp. API có (`POST /api/v1/auth/mfa/enroll`, `POST /api/v1/auth/mfa/confirm`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-PLATFORM-004 | **Bắt buộc MFA với mọi nhân viên Kaori** | Hệ thống phải từ chối mọi route `/api/v1/platform/*` với 403 `AUTH.MFA_REQUIRED` khi token của nhân viên chưa qua MFA, áp cho cả bốn vai SUPER_ADMIN, ADMIN, SUPPORT, CSM (BASE D9). Token người dùng doanh nghiệp nhận 403 `AUTH.WRONG_PORTAL`. | Must | Đã có | `backend/crates/kaori-auth/src/extract.rs` |
| FR-PLATFORM-005 | **Xem và thu hồi phiên đăng nhập** | Hệ thống phải cho nhân viên xem, thu hồi phiên của mình (`GET /api/v1/auth/sessions`, `DELETE /api/v1/auth/sessions/{id}`, `POST /api/v1/auth/sessions/revoke-others`) và thu hồi phiên của người khác (`DELETE /api/v1/platform/{admins,users}/{id}/sessions`), lọc theo cả chủ thể lẫn phiên, chỉ qua dịch vụ xác thực (D8). Chưa làm: T-05 (BASE 12.2, nhóm P1). | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-006 | **Phiên tự hết hạn** | Hệ thống phải cho phiên hết hạn khi bỏ quên 3 ngày hoặc tới thời hạn tối đa (`KAORI_AUTH_SESSION_MAX_H`, mặc định 720 giờ, 1–2160), áp như nhau cho người dùng và nhân viên; access token sống 15 phút. Phiên ngắn hơn cho nhân viên là FR-PLATFORM-039. | Must | Đã có | `backend/crates/kaori-auth/src/service.rs` |
| FR-PLATFORM-007 | **Làm mới token có xoay vòng** | Hệ thống phải làm mới token nhân viên ở route riêng `POST /api/v1/auth/platform/refresh`, đọc cookie `__Host-kaori_prt`, chỉ nhận `Origin` của cổng nền tảng và kiểm `subject_kind` của phiên là nhân viên (BASE D18, 12.6 A), cùng cơ chế xoay vòng, ân hạn và thu hồi khi dùng lại như FR-IDENTITY-004; cờ đã qua MFA của phiên được giữ qua các lần làm mới. Một phần: hiện nhân viên làm mới qua `POST /api/v1/auth/refresh` dùng chung với người dùng doanh nghiệp, refresh token đi trong thân; route riêng và cookie chưa có (T-19, FR-IDENTITY-043); giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-PLATFORM-008 | **Chặn API quản trị theo vai** | Hệ thống phải kiểm vai ở từng route `/api/v1/platform/*` (`require_role`) theo ma trận BASE 12.4; vai không được phép nhận 403 `AUTH.PERMISSION_DENIED`. Đã có: tạo workspace, pháp nhân, chi nhánh, phòng ban chỉ SUPER_ADMIN, ADMIN; mời người dùng và phát lại lời mời SUPER_ADMIN, ADMIN, CSM; đặt lại mật khẩu SUPER_ADMIN, ADMIN, SUPPORT; quản lý nhân viên, phát hành chính sách, hàng đợi chỉ SUPER_ADMIN. Một phần: dòng "mời người quản lý đầu tiên, phát lại lời mời đó" của 12.4 mới kiểm vai người gọi. D21 chưa ép (T-22, lỗ hổng hiện tại): mã cho nhân viên mời người dùng với mọi vai, cả khi pháp nhân đã có MANAGER đang hoạt động, cấp thêm quyền cho tài khoản đang hoạt động, và trả token lời mời cho tài khoản đang chờ sẵn dù tài khoản đó có vai khác; nên SUPER_ADMIN, ADMIN, CSM có thể tự tạo tài khoản trong doanh nghiệp của khách và tự nhận token. Đích: chỉ mời được vai MANAGER khi pháp nhân chưa có MANAGER đang hoạt động (kiểm trong cùng giao dịch, khoá dòng), và chỉ phát lại lời mời của chính người quản lý đầu tiên đó. Các dòng khác của 12.4 (đình chỉ, đóng workspace, đổi vai, vô hiệu hoá, thu hồi phiên, khôi phục, tra cứu kiểm toán) chưa có route. | Must | Một phần | `backend/crates/kaori-admin/src/platform.rs` |
| FR-PLATFORM-009 | **Tạo và liệt kê workspace** | Hệ thống phải cho SUPER_ADMIN, ADMIN tạo workspace ở `POST /api/v1/platform/workspaces` (tên 1–200 ký tự, trạng thái khởi đầu `active`, 201, cần `Idempotency-Key`); ADMIN tạo thì tự được gán vào workspace đó. `GET /api/v1/platform/workspaces` trả workspace nhân viên được gán (SUPER_ADMIN thấy mọi workspace), phân trang theo con trỏ, xếp theo thời điểm tạo. Ghi nhật ký `platform.workspace_create`. API có (`POST`, `GET /api/v1/platform/workspaces`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/platform.rs` |
| FR-PLATFORM-010 | **Sửa, đình chỉ, đóng workspace** | Hệ thống phải cho xem chi tiết, sửa, đình chỉ, đóng workspace (`GET`, `PATCH /api/v1/platform/workspaces/{ws}`); chỉ SUPER_ADMIN, ADMIN đổi trạng thái; phiên của người dùng bị cắt ở request kế tiếp; đóng không xoá dữ liệu. Chưa làm: T-02 (BASE 12.2, nhóm P0). Bảng đã có trạng thái `active`, `suspended`, `closed`. | Must | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-011 | **Quản lý thành viên workspace** | Hệ thống phải cho nhân viên Kaori mời người quản lý đầu tiên của một pháp nhân (D21) và hỗ trợ người dùng của workspace. Một phần: đã có mời ở `POST /api/v1/platform/workspaces/{ws}/invitations` (SUPER_ADMIN, ADMIN, CSM: email, tên, vai, pháp nhân, chi nhánh và phòng ban tuỳ chọn; trả token lời mời một lần), phát lại lời mời (FR-PLATFORM-035), đặt lại mật khẩu (FR-PLATFORM-034). D21 chưa ép (T-22, lỗ hổng hiện tại): mã cho nhân viên mời người dùng với mọi vai, cả khi pháp nhân đã có MANAGER đang hoạt động, cấp thêm quyền cho tài khoản đang hoạt động, và trả token lời mời cho tài khoản đang chờ sẵn dù tài khoản đó có vai khác; nên SUPER_ADMIN, ADMIN, CSM có thể tự tạo tài khoản trong doanh nghiệp của khách và tự nhận token. Đích: chỉ mời được vai MANAGER khi pháp nhân chưa có MANAGER đang hoạt động (kiểm trong cùng giao dịch, khoá dòng), và chỉ phát lại lời mời của chính người quản lý đầu tiên đó. Chưa có danh sách, chi tiết (T-01), đổi vai (T-06), vô hiệu hoá (T-07) ở cổng nền tảng. Giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/platform.rs` |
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
| FR-PLATFORM-035 | **Phát lại lời mời** | Hệ thống phải cho phát lại lời mời cho người chưa nhận: người dùng doanh nghiệp ở `POST /api/v1/platform/users/{user}/invitation` (SUPER_ADMIN, ADMIN, CSM), nhân viên ở `POST /api/v1/platform/admins/{admin}/invitation` (SUPER_ADMIN). Token cũ hết hiệu lực. Tài khoản không ở trạng thái chờ (đã kích hoạt, bị vô hiệu hoá hay đã rút đồng ý) trả 409 `USER.ALREADY_ACTIVE`. Một phần: với người dùng doanh nghiệp, D21 chỉ cho phát lại lời mời của người quản lý đầu tiên; mã hiện phát lại cho mọi tài khoản đang chờ ở workspace được gán, bất kể vai (T-22, lỗ hổng hiện tại). Giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/platform.rs` |
| FR-PLATFORM-036 | **Đặt lại MFA khi mất điện thoại** | Hệ thống phải cho nhân viên đặt lại MFA của một tài khoản mất điện thoại (`POST /api/v1/platform/users/{user}/mfa-reset`, BASE D14, 12.6 C): bảng `account_recovery` là máy trạng thái (`requested`, `approved`, `rejected`, `expired`), loại `mfa_reset`; người tạo (SUPER_ADMIN, ADMIN, SUPPORT) chọn cách xác minh danh tính từ danh sách cố định kèm mã tham chiếu; người duyệt (chỉ SUPER_ADMIN, ADMIN) khác người tạo, tài khoản đã có ít nhất 7 ngày, không do người tạo mời trong 30 ngày, được gán workspace đó; cả hai bước đòi nhập mã TOTP mới; yêu cầu hết hạn sau 24 giờ. Không tạo hay duyệt được khi mật khẩu do nhân viên đặt mà người dùng chưa tự đổi (`users.password_origin`); tạo yêu cầu thì thu hồi mọi token đặt lại mật khẩu đang mở; mọi bước khoá dòng `users`. Kiểm toán ghi theo từng pháp nhân của người dùng (D20). Chưa làm: T-14 (BASE 12.2, nhóm P0). | Must | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-037 | **Lịch sử phiên bản chính sách** | Hệ thống phải cho SUPER_ADMIN xem các phiên bản chính sách đã phát hành (`GET /api/v1/platform/policies`). Chưa làm: T-16 (BASE 12.2, nhóm P1). | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-038 | **Hàng đợi việc nền** | Hệ thống phải cho SUPER_ADMIN xem số liệu hàng đợi (việc chờ, hẹn giờ, đang chạy, lỗi, tuổi việc chờ lâu nhất) và tối đa 200 việc lỗi cũ nhất ở `GET /api/v1/platform/queue`; giao lại một việc lỗi với lượt thử mới (`POST /api/v1/platform/queue/dead/{job}/requeue`) hoặc bỏ hẳn (`DELETE /api/v1/platform/queue/dead/{job}`). Không trả nội dung việc. Việc không có trả 404 `QUEUE.DEAD_JOB_NOT_FOUND`. API có (`GET /api/v1/platform/queue`, `POST .../dead/{job}/requeue`, `DELETE .../dead/{job}`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/queue.rs` |
| FR-PLATFORM-039 | **Phiên nhân viên ngắn hơn** | Hệ thống phải cho phiên của nhân viên Kaori hết khi không có lần làm mới nào trong 30 phút và tối đa 12 giờ, bằng biến cấu hình riêng cho `platform_admin` (BASE D16, Product Owner duyệt ngày 25/11/2026); giao diện cổng nền tảng ngừng làm mới khi người dùng không thao tác 30 phút. Chưa làm: T-21 (BASE 12.2, nhóm P1). Hiện nhân viên dùng cùng mức với người dùng doanh nghiệp (3 ngày, 30 ngày). | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-040 | **Đình chỉ pháp nhân** | Hệ thống phải cho SUPER_ADMIN, ADMIN đình chỉ một pháp nhân (`PATCH /api/v1/platform/enterprises/{ent}`). Chưa làm: T-20 (BASE 12.2, nhóm P2). Cơ chế đã sẵn: đổi trạng thái pháp nhân làm tăng phiên bản quyền, token cấp trước đó nhận `AUTH.TOKEN_STALE`; người còn quyền ở pháp nhân khác làm mới vẫn được (phản hồi có `enterprise_changed`), người hết quyền nhận 403 `AUTH.NO_ENTERPRISE_ACCESS` và mất phiên. | Could | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-PLATFORM-041 | **Đặc tả API đầy đủ cho nhân viên** | Hệ thống phải phục vụ đặc tả OpenAPI đầy đủ, kể cả vùng `/platform`, ở `GET /api/v1/platform/openapi.json` chỉ cho nhân viên đã qua MFA; đặc tả công khai `GET /api/v1/openapi.json` không có vùng quản trị. | Could | Đã có | `backend/crates/kaori-server/src/routes.rs` |
| FR-PLATFORM-042 | **Khôi phục khi mất cả hai yếu tố** | Hệ thống phải có quy trình ngoại lệ cho người dùng mất cả điện thoại lẫn mật khẩu khi chưa có kênh thư (BASE D19, 12.6 C): yêu cầu loại `full_reset` trong bảng `account_recovery`, chỉ SUPER_ADMIN mở, kèm mã tham chiếu xác nhận của người quản lý bên khách; một nhân viên khác (SUPER_ADMIN, ADMIN) duyệt, cùng điều kiện và cùng bước nhập lại TOTP như FR-PLATFORM-036; đặt lại cả mật khẩu lẫn MFA; `users.password_origin='staff_reset'` buộc người dùng tự đổi mật khẩu ngay ở lần đăng nhập đầu; ghi chú tự do để ở bảng riêng chỉ SUPER_ADMIN đọc, không vào kiểm toán (K-5). Chưa làm: cùng nhóm với T-14 (BASE 12.2, nhóm P0), làm ở B6.3. | Must | Chưa có | `docs/source/pages/architecture/BASE.md` |
## 5. Quy tắc nghiệp vụ

| Mã | Quy tắc | Nguồn |
|---|---|---|
| RULE-PLATFORM-01 | Mọi route `/api/v1/platform/*` dùng bộ trích `PlatformAuth`, kiểm theo thứ tự: token và phiên hợp lệ; đã đồng ý bản chính sách hiện hành (khác thì 403 `POLICY.CONSENT_REQUIRED`); token là của nhân viên Kaori (khác thì 403 `AUTH.WRONG_PORTAL`); phiên đã qua MFA (khác thì 403 `AUTH.MFA_REQUIRED`); rồi handler kiểm vai (khác thì 403 `AUTH.PERMISSION_DENIED`). | `backend/crates/kaori-auth/src/extract.rs` |
| RULE-PLATFORM-02 | Token lời mời và đặt lại mật khẩu chỉ trả cho người phát đúng một lần; hệ thống chỉ lưu băm nên không xem lại được. Phản hồi chứa token không được lưu vào kho chống gửi trùng: gửi lại cùng `Idempotency-Key` nhận 409 `IDEMPOTENCY.ALREADY_DONE`. | `backend/crates/kaori-auth/src/invitation.rs` |
| RULE-PLATFORM-04 | Workspace và pháp nhân có ba trạng thái `active`, `suspended`, `closed`; đóng không xoá dữ liệu (route đổi trạng thái chưa có, T-02, T-20). Workspace không còn `active` thì phiên của mọi người dùng trong đó bị cắt ở request kế tiếp (cổng phiên). Pháp nhân đổi trạng thái thì phiên bản quyền tăng: token cũ nhận `AUTH.TOKEN_STALE`; người còn quyền ở pháp nhân khác làm mới vẫn được, người hết quyền mới mất phiên (403 `AUTH.NO_ENTERPRISE_ACCESS`). | `backend/migrations/0153_core_org_identity.sql` |
| RULE-PLATFORM-06 | Mời người dùng cần một pháp nhân đang hoạt động thuộc đúng workspace (sai trả 404 `ENTERPRISE.NOT_FOUND`). Mỗi pháp nhân tự có trụ sở tạo cùng lúc, nên luôn có ít nhất một chi nhánh. | `backend/crates/kaori-admin/src/invite.rs` |
| RULE-PLATFORM-07 | Phiếu MFA sống 5 phút và chỉ dùng cho bước MFA. Mã sai được tính vào cùng bộ đếm khoá tạm với mật khẩu: 5 lần sai liên tiếp thì khoá 15 phút; hết hạn phiếu thì đăng nhập lại từ đầu. | `backend/crates/kaori-auth/src/service.rs` |
| RULE-PLATFORM-08 | Thao tác trên phiên luôn lọc theo cả chủ thể lẫn mã phiên: đăng xuất chỉ thu hồi phiên của token; đổi pháp nhân chỉ sửa phiên thuộc đúng chủ thể, không tin cặp (người, phiên) do người gọi đưa. | `backend/crates/kaori-auth/src/service.rs` |
| RULE-PLATFORM-11 | Phiên bản chính sách đã phát hành không sửa, không xoá được (trigger chặn); sửa nội dung là phát hành phiên bản mới. | `backend/migrations/0153_core_org_identity.sql` |
| RULE-PLATFORM-12 | D9: chỉ SUPER_ADMIN thấy mọi workspace. Vai khác chạm workspace không được gán nhận 404 `WORKSPACE.NOT_FOUND`, như thể không tồn tại. ADMIN tạo workspace thì tự được gán. Khi mời, SUPER_ADMIN không nhận danh sách workspace (422 `PLATFORM.ASSIGNMENT_INVALID`); route gán hiện chưa chặn gán cho SUPER_ADMIN. D9 giữ bằng quy ước mỗi handler gọi `ensure_workspace` cộng kiểm thử `d9_*`, chưa bằng RLS. | `backend/crates/kaori-admin/src/platform.rs` |
| RULE-PLATFORM-13 | D10: nhân viên chỉ phát token đặt lại mật khẩu cho tài khoản đang hoạt động và đã bật MFA. Nhận token xong thì mọi phiên cũ kết thúc và không đăng nhập luôn, nên người cầm token vẫn cần mã MFA trên điện thoại của chủ tài khoản. | `backend/crates/kaori-admin/src/platform.rs` |
| RULE-PLATFORM-14 | Lệnh tạo SUPER_ADMIN đầu tiên chỉ chạy khi chưa có SUPER_ADMIN đang hoạt động; hai lần chạy đồng thời xếp hàng bằng khoá advisory. Token chỉ in ra terminal, chạy như việc trên máy chủ phải dùng `--token-file` để token không lọt vào log. | `backend/crates/kaori-admin/src/lib.rs` |
| RULE-PLATFORM-15 | Các văn bản bắt buộc phải phát hành trong MỘT request: phát hành lần lượt thì sau văn bản đầu, chính người phát hành thành "chưa đồng ý" và bị chặn. | `backend/crates/kaori-admin/src/platform.rs` |
| RULE-PLATFORM-16 | Trang hàng đợi chỉ cho SUPER_ADMIN vì chứa việc của mọi tenant; không trả nội dung việc, lý do lỗi chỉ gồm mã lỗi và `error_id`. Giao lại hay bỏ một việc ghi kiểm toán (tenant, loại việc, số lần thử) trong cùng giao dịch với thao tác. | `backend/crates/kaori-admin/src/queue.rs` |
| RULE-PLATFORM-17 | Thao tác của nhân viên lên một người dùng (đặt lại mật khẩu, phát lại lời mời) ghi một dòng nhật ký cho mỗi pháp nhân người đó có quyền, để quản lý doanh nghiệp đọc được; đọc danh sách pháp nhân của khách cũng để lại dấu vết. | `backend/crates/kaori-admin/src/platform.rs` |
## 6. Dữ liệu

_Chưa có dữ liệu._

Chi tiết từng cột: [ENT-PLATFORM](ENT-PLATFORM.md).

## 7. Use case

| Mã | Use case | Tác nhân | Mục tiêu | Yêu cầu |
|---|---|---|---|---|
| UC-PLATFORM-01 | Đăng nhập cổng nền tảng | SUPER_ADMIN, ADMIN, SUPPORT, CSM | Vào cổng quản trị với một phiên đã qua MFA | FR-PLATFORM-001, FR-PLATFORM-002, FR-PLATFORM-004 |
| UC-PLATFORM-02 | Bật MFA cho tài khoản nhân viên | SUPER_ADMIN, ADMIN, SUPPORT, CSM | Dùng được cổng quản trị | FR-PLATFORM-003, FR-PLATFORM-004 |
| UC-PLATFORM-03 | Dựng cơ cấu doanh nghiệp | SUPER_ADMIN, ADMIN | Khách mới có workspace, pháp nhân, chi nhánh và phòng ban sẵn sàng trước khi mời người quản lý (D13) | FR-PLATFORM-009, FR-PLATFORM-030, FR-PLATFORM-031 |
| UC-PLATFORM-04 | Đình chỉ hoặc đóng workspace | SUPER_ADMIN, ADMIN | Trạng thái workspace khớp với hợp đồng hiện tại của khách | FR-PLATFORM-010 |
| UC-PLATFORM-05 | Mời người quản lý đầu tiên | SUPER_ADMIN, ADMIN, CSM | Pháp nhân có người quản lý đầu tiên để tự mời đội của mình (D21) | FR-PLATFORM-011, FR-PLATFORM-035 |
| UC-PLATFORM-06 | Mời và gán nhân viên Kaori | SUPER_ADMIN | Đúng người trong đội Kaori có tài khoản với đúng vai và đúng workspace | FR-PLATFORM-015, FR-PLATFORM-016, FR-PLATFORM-029 |
| UC-PLATFORM-08 | Thu hồi phiên đăng nhập | SUPER_ADMIN, ADMIN, SUPPORT, CSM | Chấm dứt phiên trên thiết bị không còn dùng hoặc đáng ngờ | FR-PLATFORM-005 |
| UC-PLATFORM-10 | Tạo SUPER_ADMIN đầu tiên | Người vận hành, SUPER_ADMIN đầu tiên | Hệ thống trống có người quản trị đầu tiên | FR-PLATFORM-028 |
| UC-PLATFORM-11 | Phát hành phiên bản chính sách | SUPER_ADMIN | Văn bản bắt buộc mới có hiệu lực và mọi tài khoản đồng ý lại khi cần | FR-PLATFORM-026, FR-PLATFORM-037 |
| UC-PLATFORM-12 | Đặt lại mật khẩu cho người dùng | SUPER_ADMIN, ADMIN, SUPPORT | Người dùng quên mật khẩu lấy lại được tài khoản khi chưa có kênh thư | FR-PLATFORM-034, FR-PLATFORM-033, FR-PLATFORM-042 |
| UC-PLATFORM-13 | Xử lý hàng đợi việc lỗi | SUPER_ADMIN | Không việc nền nào bị bỏ quên trong hàng đợi lỗi | FR-PLATFORM-038 |
Luồng chi tiết của từng use case: [PRD-PLATFORM](PRD-PLATFORM.md).

## 8. Bản đồ màn hình

_Chưa có màn hình._
_Chưa có dữ liệu._
## 9. Khoảng trống và giải pháp

Những chỗ phân hệ còn thiếu so với yêu cầu, mỗi chỗ kèm giải pháp đề xuất và lát cắt sẽ làm. Sổ đầy đủ: [GAPS](GAPS.md).

_Chưa ghi nhận khoảng trống nào cho phạm vi này._
## 10. Câu hỏi mở

- Nhân viên Kaori quên mật khẩu (còn điện thoại): route đặt lại mật khẩu chỉ nhận người dùng doanh nghiệp, còn phát lại lời mời không dùng được vì tài khoản đã active. Làm theo cách nào?
- Đóng workspace thì email người dùng bị giữ mãi và chưa có đường xoá dữ liệu theo Nghị định 13 (BASE 12.6 E). Cần quyết định riêng trước khách production: giữ bao lâu, ai yêu cầu xoá?
- T-17: thêm route xuất bằng chứng đồng ý cho nhân viên Kaori (`/api/v1/platform/users/{user}/policy-consents`) vào BASE 12.2, hay nhân viên dùng chung route phía doanh nghiệp?
