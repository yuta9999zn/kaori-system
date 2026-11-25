---
code: FDD-ORG
title: "Thiết kế chức năng: Tổ chức doanh nghiệp"
doc_type: fdd
version: 0.5.0
status: in_review
updated: 2026-11-25
source: docs/source/templates/fdd.md + docs/source/data/modules/ORG.json
hash: sha256:95ed4000177867a2f4356e0b350d448b0878299dd92117d7f51207ec1ce67a35
---

# Thiết kế chức năng: Tổ chức doanh nghiệp

| Mục | Nội dung |
|---|---|
| Phân hệ | Tổ chức doanh nghiệp (ORG) · Organization |
| Tài liệu liên quan | [BRD](BRD.md) · [PRINCIPLES](PRINCIPLES.md) · [PRD-ORG](PRD-ORG.md) · [SRD-ORG](SRD-ORG.md) · [ENT-ORG](ENT-ORG.md) · [API-ORG](API-ORG.md) · [TC-ORG](TC-ORG.md) |

## 1. Mục đích và phạm vi

Phân hệ phía doanh nghiệp quản lý người dùng của pháp nhân (xem, mời, thu hồi quyền), danh mục quyền theo vai và onboarding phía khách sau khi Kaori dựng cơ cấu (BASE D13). Mã ở `kaori-admin` (`org.rs`, `invite.rs`) và `kaori-server` (danh mục quyền), route `/api/v1/org/*`; màn hình của khuôn mới dựng ở bước B6, giao diện hiện có còn gọi hệ Java đã gỡ nên chưa ghi màn nào.

Sau khi nhân viên Kaori dựng workspace, pháp nhân, chi nhánh và phòng ban, người quản lý của doanh nghiệp cần tự đưa đội của mình vào hệ thống với đúng vai ở đúng pháp nhân. Phân hệ này cho người quản lý mời, xem và thu hồi quyền mà không cần nhân viên Kaori, trong khi RLS theo phạm vi pháp nhân bảo đảm họ không chạm được dữ liệu của pháp nhân hay doanh nghiệp khác. Một người có thể có quyền ở nhiều pháp nhân của cùng tập đoàn với vai khác nhau. Doanh nghiệp luôn còn ít nhất một người quản lý đang hoạt động, và mọi thay đổi quyền có hiệu lực ngay. Dữ liệu nằm ở các bảng `enterprises`, `branches`, `departments`, `users`, `user_enterprise_grants`, `invitations`, `audit_log` (migration 0153, 0156); ảnh chụp schema mà tài liệu ENT đọc vẫn là schema cũ nên mục bảng để trống.

**Trong phạm vi**

- Liệt kê người có quyền ở pháp nhân đang làm việc, phân trang theo con trỏ
- Mời người vào một pháp nhân trong phạm vi, kèm vai và giới hạn chi nhánh hoặc phòng ban
- Thu hồi quyền ở một pháp nhân, bảo vệ người quản lý cuối cùng
- Danh mục quyền của nền và các module, kèm quyền nào vai của người gọi đang có
- Onboarding phía khách theo D13: đồng ý chính sách, xem cơ cấu, mời thành viên
- Chưa có, thuộc nền (BASE 12.2): xem chi nhánh và phòng ban (T-03), đổi vai (T-06), vô hiệu hoá tài khoản (T-07), chi tiết người dùng (T-08), tra cứu kiểm toán (T-09), xuất bằng chứng đồng ý (T-17)

**Ngoài phạm vi**

- Tạo workspace, pháp nhân, chi nhánh, phòng ban (nhân viên Kaori làm ở phân hệ PLATFORM, D13)
- Đăng nhập, token, MFA, đồng ý chính sách (thuộc phân hệ IDENTITY)
- Tập đoàn, mảng kinh doanh, đổi pháp nhân mẹ: schema lõi dùng cây pháp nhân mẹ con (Hoãn)
- Cài đặt doanh nghiệp, thương hiệu, mẫu thư (Hoãn, D13, D17)
- Gói cước, mức dùng, yêu cầu nâng cấp (Hoãn, D17)
- Mẫu ngành và khởi tạo theo ngành (Hoãn, D13, D17)
- Gợi ý vai theo phòng ban, mời hàng loạt từ CSV (Hoãn, D1)
## 2. Quy trình nghiệp vụ

| # | Tác nhân | Bước | Tham chiếu |
|---|---|---|---|
| 1 | Người dùng | Nhân viên Kaori dựng cơ cấu và mời người quản lý đầu tiên (phân hệ PLATFORM) | UC-PLATFORM-03 |
| 2 | Người dùng | Người quản lý đầu tiên nhận lời mời, đồng ý chính sách, bật MFA | UC-ORG-10 |
| 3 | Người dùng | Người quản lý xem cơ cấu pháp nhân đã có | UC-ORG-01 |
| 4 | Người dùng | Người quản lý mời đồng nghiệp với vai và pháp nhân phù hợp | UC-ORG-04 |
| 5 | Hệ thống | Tạo tài khoản chờ, cấp quyền, trả token lời mời một lần cho người quản lý chuyển tay | UC-ORG-04 |
| 6 | Người dùng | Người quản lý theo dõi danh sách người dùng và trạng thái nhận lời mời | UC-ORG-09 |
| 7 | Người dùng | Khi một người đổi việc hoặc nghỉ, người quản lý thu hồi quyền | UC-ORG-05 |

```mermaid
flowchart TB
    s1["1. Người dùng: Nhân viên Kaori dựng cơ cấu và mời người quản lý đầu tiên "]
    s2["2. Người dùng: Người quản lý đầu tiên nhận lời mời, đồng ý chính sách, bậ"]
    s3["3. Người dùng: Người quản lý xem cơ cấu pháp nhân đã có"]
    s4["4. Người dùng: Người quản lý mời đồng nghiệp với vai và pháp nhân phù hợp"]
    s5["5. Hệ thống: Tạo tài khoản chờ, cấp quyền, trả token lời mời một lần cho "]
    s6["6. Người dùng: Người quản lý theo dõi danh sách người dùng và trạng thái "]
    s7["7. Người dùng: Khi một người đổi việc hoặc nghỉ, người quản lý thu hồi qu"]
    s1 --> s2
    s2 --> s3
    s3 --> s4
    s4 --> s5
    s5 --> s6
    s6 --> s7
```
## 3. Vai trò và quyền

| Vai trò | Làm được gì trong phân hệ |
|---|---|
| `MANAGER` | Có quyền ở cả pháp nhân: xem danh sách người dùng ở pháp nhân đang làm việc (đổi pháp nhân để xem nơi khác); mời, thu hồi quyền ở pháp nhân đang làm việc và ở pháp nhân khác trong phạm vi nếu cũng là MANAGER có quyền ở cả pháp nhân đó |
| `MANAGER giới hạn chi nhánh hoặc phòng ban` | Dùng các module theo vai; không quản được người dùng (ORG.SCOPE_LIMITED) |
| `OPERATOR, ANALYST, VIEWER` | Xem danh mục quyền và các pháp nhân được cấp quyền của mình; không xem được danh sách người dùng |
| `Hệ thống (kaori-server)` | Lọc dữ liệu theo workspace và phạm vi pháp nhân bằng RLS, tăng phiên bản quyền khi quyền đổi, ghi nhật ký kiểm toán |
## 4. Phân rã chức năng

Cột "Hiện trạng" phản ánh mã nguồn của hệ thống hiện tại, là điểm xuất phát của bản xây lại ([REBUILD-RUST](REBUILD-RUST.md)).

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-ORG-001 | **Xem cơ cấu pháp nhân** | Hệ thống phải cho người dùng doanh nghiệp xem cơ cấu đã được Kaori dựng: pháp nhân (cây mẹ con theo `parent_enterprise_id`), chi nhánh, phòng ban. Một phần: `GET /api/v1/auth/me` trả các pháp nhân được cấp quyền kèm tên và vai, nhưng không trả pháp nhân mẹ nên giao diện chưa dựng được cây; chi nhánh, phòng ban là FR-ORG-005 (T-03). Giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-auth/src/service.rs` |
| FR-ORG-002 | **Quản lý tập đoàn** | Nhóm các pháp nhân thành tập đoàn. Hoãn: schema lõi (BASE mục 4, D2) không có bảng tập đoàn; quan hệ tập đoàn được biểu diễn bằng cây pháp nhân mẹ con do nhân viên Kaori dựng (D13). | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-003 | **Quản lý mảng kinh doanh** | Nhóm pháp nhân theo mảng kinh doanh. Hoãn cùng FR-ORG-002 (BASE mục 4, D2, D13). | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-004 | **Chuyển pháp nhân sang nút cha khác** | Đổi pháp nhân mẹ của một pháp nhân sau khi tạo. Hoãn (D13): pháp nhân mẹ chỉ đặt lúc nhân viên Kaori tạo pháp nhân (`POST /api/v1/platform/workspaces/{ws}/enterprises`, FR-PLATFORM-030); nền chưa có route đổi cây. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-005 | **Xem chi nhánh và phòng ban** | Hệ thống phải cho người dùng doanh nghiệp liệt kê chi nhánh và cây phòng ban (phòng ban cha, chi nhánh) của pháp nhân trong phạm vi ở `GET /api/v1/org/branches`, `GET /api/v1/org/departments`, có RLS theo phạm vi pháp nhân và kiểm thử chéo tenant trả 404. Chưa làm: T-03 (BASE 12.2, nhóm P0). Gộp cả FR-ORG-007 cũ (liệt kê phòng ban). | Must | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-006 | **Quản lý chi nhánh** | Quản lý doanh nghiệp tự thêm, sửa chi nhánh. Hoãn (D13): nhân viên Kaori dựng chi nhánh ở cổng nền tảng (FR-PLATFORM-031); quản lý tự làm là việc của module tổ chức sau (BASE mục 8). | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-008 | **Tạo phòng ban** | Quản lý doanh nghiệp tự tạo phòng ban. Hoãn (D13): nhân viên Kaori tạo phòng ban ở `POST /api/v1/platform/enterprises/{ent}/departments` (FR-PLATFORM-031). | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-009 | **Sửa và ngừng phòng ban** | Sửa tên hoặc đóng phòng ban. Hoãn (D13): bảng phòng ban có trạng thái `active`, `closed` nhưng nền chưa có route sửa; quản lý tự làm là module tổ chức sau. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-010 | **Liệt kê người dùng doanh nghiệp** | Hệ thống phải trả ở `GET /api/v1/org/users` người có quyền còn hiệu lực ở pháp nhân đang làm việc: mã, email, tên hiển thị, trạng thái (`invited`, `active`, `disabled`, `withdrawn`), vai, chi nhánh, phòng ban; phân trang theo con trỏ (`?cursor=&limit=`, mặc định 50, tối đa 500) xếp theo tên. Cần quyền `org.users.read` (MANAGER) ở cả pháp nhân; chạy trong giao dịch tenant, RLS lọc theo workspace và phạm vi pháp nhân. API có (`GET /api/v1/org/users`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/org.rs` |
| FR-ORG-011 | **Mời người dùng** | Hệ thống phải cho MANAGER mời người vào một pháp nhân trong phạm vi ở `POST /api/v1/org/invitations` (cần `Idempotency-Key`): email, tên hiển thị, vai, pháp nhân (bỏ trống là pháp nhân đang làm việc), chi nhánh và phòng ban tuỳ chọn. Email mới thì tạo tài khoản chờ, cấp quyền và trả token lời mời một lần (201, sống 7 ngày); email đã có trong workspace thì chỉ cấp thêm quyền. Một phần: chưa có kênh gửi thư, token trả cho người mời để chuyển tay; hiện token một lần trên giao diện là T-18. Giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/org.rs` |
| FR-ORG-012 | **Đổi vai trò người dùng** | Hệ thống phải cho MANAGER đổi vai của một người ở một pháp nhân (`PATCH /api/v1/org/users/{user}/grants/{enterprise}`), chặn hạ vai người quản lý cuối cùng và tự nâng vai, ghi kiểm toán vai cũ và vai mới; token cũ của người đó nhận `AUTH.TOKEN_STALE`. Chưa làm: T-06 (BASE 12.2, nhóm P0). Hiện đổi vai bằng thu hồi rồi mời lại (FR-ORG-025). | Must | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-013 | **Vô hiệu hoá và kích hoạt lại tài khoản** | Hệ thống phải cho MANAGER vô hiệu hoá và kích hoạt lại tài khoản (`POST /api/v1/org/users/{user}/disable`, `.../enable`), thu hồi mọi phiên; người dùng nhiều pháp nhân chỉ bị vô hiệu hoá khi người gọi có quyền ở mọi pháp nhân của người đó. Không xoá dữ liệu. Chưa làm: T-07 (BASE 12.2, nhóm P1). Bảng người dùng đã có trạng thái `disabled`. | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-014 | **Trang chi tiết người dùng** | Hệ thống phải trả chi tiết một người dùng phía doanh nghiệp ở `GET /api/v1/org/users/{user}`, chỉ hiện quyền trong phạm vi người gọi. Chưa làm: T-08 (BASE 12.2, nhóm P1). | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-015 | **Gợi ý vai trò theo phòng ban** | Gợi ý vai theo loại phòng ban và cấp bậc. Hoãn (BASE D1, mục 3): ngoài nền, là module khi khách cần. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-016 | **Onboard nhân viên từ CSV** | Mời nhiều người một lần từ tệp CSV. Hoãn (BASE D1, mục 3): ngoài nền; nền mời từng người. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-017 | **Xem và sửa cài đặt doanh nghiệp** | Cài đặt cấp doanh nghiệp (giao diện, nhận thư thông báo, đồng ý dùng AI bên ngoài). Hoãn: ngoài nền (BASE mục 3, D1); đồng ý dùng AI bên ngoài (K-4) thuộc phân hệ AI khi dựng lại; thương hiệu theo D13, D17. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-018 | **Thương hiệu doanh nghiệp** | Logo, màu nhấn của doanh nghiệp. Hoãn (BASE D13, D17): thương hiệu là module sau; Branding Editor của khuôn ẩn ở B6. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-019 | **Mẫu email theo thương hiệu** | Mẫu thư theo thương hiệu doanh nghiệp. Hoãn (BASE D13, D17); nền cũng chưa có kênh gửi thư. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-020 | **Xem gói cước và mức dùng** | Gói cước, hạn mức, mức dùng trong tháng. Hoãn (BASE D17, mục 3): gói cước và thanh toán nằm ngoài nền; màn Subscription của khuôn ẩn ở B6. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-021 | **Gửi yêu cầu nâng cấp gói** | Yêu cầu nâng cấp gói cước. Hoãn (BASE D17). | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-022 | **Danh mục mẫu ngành** | Thư viện mẫu ngành. Hoãn (BASE D17): ngành của workspace nằm ngoài nền; bước chọn wedge của onboarding là module sau (D13). | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-023 | **Khởi tạo tổ chức theo ngành** | Tạo sẵn phòng ban và workflow theo mẫu ngành. Hoãn (BASE D13, D17): cơ cấu do nhân viên Kaori dựng; workflow là module nghiệp vụ sau (D1, D3). | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-024 | **Kiểm tra trạng thái bootstrap** | Cho biết doanh nghiệp đã khởi tạo theo ngành chưa. Hoãn cùng FR-ORG-023. | Could | Hoãn | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-025 | **Thu hồi quyền ở một pháp nhân** | Hệ thống phải cho MANAGER thu hồi quyền của một người ở một pháp nhân trong phạm vi ở `DELETE /api/v1/org/users/{user}/grants/{enterprise}` (204), ghi nhật ký `org.grant_revoke` kèm vai. Token của người bị thu hồi nhận `AUTH.TOKEN_STALE` ngay ở request kế tiếp. Không có quyền để thu hồi trả 404 `ORG.GRANT_NOT_FOUND`; người quản lý cuối cùng đang hoạt động trả 409 `ORG.LAST_MANAGER`. API có (`DELETE /api/v1/org/users/{user}/grants/{enterprise}`), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/org.rs` |
| FR-ORG-026 | **Danh mục quyền theo vai** | Hệ thống phải trả ở `GET /api/v1/org/permissions` mọi quyền của nền và của các module: module, mã quyền, tên hiển thị, các vai có quyền, và `granted` cho biết vai của người gọi ở pháp nhân đang làm việc có quyền đó không; nhân viên Kaori nhận 403 `AUTH.WRONG_PORTAL`. Một phần: để dựng menu theo quyền còn thiếu tên hiển thị và đường dẫn trang của module: T-15 (BASE 12.2, nhóm P0). Giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-server/src/routes.rs` |
| FR-ORG-027 | **Tra cứu nhật ký kiểm toán doanh nghiệp** | Hệ thống phải cho MANAGER có quyền ở cả pháp nhân tra cứu nhật ký kiểm toán của pháp nhân ở `GET /api/v1/org/audit`, `GET /api/v1/org/audit/{id}`: bắt buộc khoảng thời gian, tối đa 31 ngày, mỗi trang tối đa 200 dòng; `details` chỉ chứa các khoá trong danh sách cho phép, không có dữ liệu cá nhân. Theo D20, nhật ký hiện cả việc nhân viên Kaori đã làm trên dữ liệu của khách (kể cả việc đọc, `platform.<đối tượng>_read`), kèm vai của nhân viên và mã tham chiếu để hỏi Kaori, không hiện tên hay email nhân viên (BASE 12.6 D). Chưa làm: T-09 (BASE 12.2, nhóm P1). Nhật ký đã được ghi (FR-ORG-028). | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-028 | **Ghi kiểm toán thao tác tổ chức** | Hệ thống phải ghi nhật ký kiểm toán (K-6) trong cùng giao dịch: `org.user_invite` (vai, có phát lời mời mới không), `org.grant_revoke` (vai). Thao tác của nhân viên Kaori lên một người dùng ghi một dòng cho mỗi pháp nhân người đó có quyền, để quản lý doanh nghiệp đọc được. Bảng nhật ký chỉ ghi thêm. | Must | Đã có | `backend/crates/kaori-admin/src/invite.rs` |
| FR-ORG-029 | **Xuất bằng chứng đồng ý của người dùng** | Hệ thống phải cho MANAGER xuất bằng chứng đồng ý chính sách của một người dùng ở `GET /api/v1/org/users/{user}/policy-consents` (SRS-CONSENT CS-10), ghi kiểm toán vì là dữ liệu cá nhân. Chưa làm: T-17 (BASE 12.2, nhóm P2). | Should | Chưa có | `docs/source/pages/architecture/BASE.md` |
| FR-ORG-030 | **Onboarding phía doanh nghiệp** | Hệ thống phải cho người quản lý đầu tiên đi trọn ba bước sau khi Kaori dựng cơ cấu (BASE D13): đồng ý chính sách khi nhận lời mời, xem cơ cấu đã có, mời thành viên. Một phần: đồng ý và mời đã có; xem chi nhánh, phòng ban chưa có (T-03). Thương hiệu và bước chọn wedge ẩn ở B6. Giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/org.rs` |
| FR-ORG-031 | **Giới hạn quyền theo chi nhánh, phòng ban** | Hệ thống phải cho quyền của một người ở pháp nhân giới hạn vào một chi nhánh hoặc phòng ban (`branch_id`, `department_id` của quyền, kiểm thuộc đúng pháp nhân khi mời). Một phần: giới hạn đã lưu và đi trong token; người quản lý bị giới hạn không quản được người dùng (`ORG.SCOPE_LIMITED`); RLS chưa lọc dữ liệu theo chi nhánh (BASE mục 7, làm khi module đầu tiên cần). | Should | Một phần | `backend/crates/kaori-admin/src/org.rs` |
| FR-ORG-032 | **Phát lại lời mời cho người do doanh nghiệp mời** | Hệ thống phải cho người quản lý doanh nghiệp phát lại lời mời cho người chưa nhận ở `POST /api/v1/org/users/{user}/invitation`; token cũ hết hiệu lực, token mới trả một lần. Chỉ khi người gọi quản lý đầy đủ (vai MANAGER, không giới hạn chi nhánh hay phòng ban) ở mọi pháp nhân mà tài khoản có quyền (D26): ngoài phạm vi thì 403 `ORG.OUTSIDE_SCOPE`, không thấy người này thì 404 `USER.NOT_FOUND`; tài khoản còn lời mời của nhân viên Kaori thì 409 `ORG.PENDING_STAFF_INVITATION` (nhân viên phát lại); tài khoản đã nhận lời mời thì 409 `USER.ALREADY_ACTIVE`. Nhật ký `org.invitation_resend`, một dòng cho mỗi pháp nhân của người đó. Một phần: API có (B6.3a), giao diện chưa nối, làm ở B6. | Must | Một phần | `backend/crates/kaori-admin/src/org.rs` |
## 5. Quy tắc nghiệp vụ

| Mã | Quy tắc | Nguồn |
|---|---|---|
| RULE-ORG-01 | Mỗi pháp nhân luôn còn ít nhất một MANAGER có tài khoản đang hoạt động. Thu hồi người quản lý cuối cùng bị từ chối với 409 `ORG.LAST_MANAGER`; người quản lý đã mời mà chưa nhận lời mời không được tính. Hai người quản lý thu hồi lẫn nhau cùng lúc thì một người phải chờ (khoá dòng). | `backend/crates/kaori-admin/src/org.rs` |
| RULE-ORG-02 | Chỉ MANAGER mới xem danh sách, mời, thu hồi người dùng (`org.users.read`, `org.users.manage`), và phải có quyền ở CẢ pháp nhân đích: quyền giới hạn ở một chi nhánh hay phòng ban trả 403 `ORG.SCOPE_LIMITED`. Vai khác nhận 403 `AUTH.PERMISSION_DENIED`. | `backend/crates/kaori-admin/src/org.rs` |
| RULE-ORG-03 | Route `/api/v1/org/*` lấy workspace và phạm vi pháp nhân từ token, chạy trong giao dịch tenant (không cầm quyền quản trị); RLS lọc theo `enterprise_id = ANY(phạm vi)`. Pháp nhân ngoài phạm vi trả 404 `ENTERPRISE.NOT_FOUND` như không tồn tại. | `backend/crates/kaori-admin/src/lib.rs` |
| RULE-ORG-04 | Email là định danh duy nhất toàn hệ thống, chuẩn hoá chữ thường. Mời một email đã thuộc workspace khác trả 409 `USER.EMAIL_UNAVAILABLE` và không nói thêm. Người đã có quyền ở pháp nhân đó trả 409 `ORG.ALREADY_GRANTED`. | `backend/crates/kaori-admin/src/invite.rs` |
| RULE-ORG-05 | Cơ cấu do nhân viên Kaori dựng (phân hệ PLATFORM) phải thoả: pháp nhân mẹ thuộc cùng workspace (sai trả 422 `ENTERPRISE.PARENT_INVALID`) và không là chính nó; mỗi pháp nhân có mã quốc gia hai chữ cái, đồng tiền gốc ba chữ cái, và tự có một trụ sở (chi nhánh `HQ`) tạo cùng lúc. Doanh nghiệp đọc cơ cấu này, chưa tự sửa được (D13). | `backend/crates/kaori-admin/src/platform.rs` |
| RULE-ORG-07 | Chi nhánh và phòng ban do nhân viên Kaori tạo có mã theo khuôn `^[A-Za-z0-9_.-]{1,40}$`, duy nhất trong pháp nhân, tên 1–200 ký tự, trạng thái `active` hoặc `closed`. Phòng ban có thể thuộc một chi nhánh và có phòng ban cha, cả hai phải cùng pháp nhân (sai trả 422 `ORG.DEPARTMENT_INVALID`). Chi nhánh thiếu mã hoặc tên trả 422 `ORG.BRANCH_INVALID`; phòng ban có mã sai khuôn hay tên rỗng, hoặc chi nhánh có mã sai khuôn, trả 422 `DB.CONSTRAINT`; mã trùng trong pháp nhân trả 409 `DB.DUPLICATE`. | `backend/migrations/0153_core_org_identity.sql` |
| RULE-ORG-11 | Quản lý doanh nghiệp mời một email đang chờ sẵn trong workspace thì chỉ cấp thêm quyền, KHÔNG nhận token lời mời. Token của tài khoản đang chờ kích hoạt mọi quyền của nó, nên (D26) chỉ người quản lý đầy đủ ở mọi pháp nhân mà tài khoản có quyền mới được cấp thêm quyền hay phát lại lời mời (403 `ORG.OUTSIDE_SCOPE`), và tài khoản còn lời mời của nhân viên Kaori, kể cả đã hết hạn, thì khách không đụng được (409 `ORG.PENDING_STAFF_INVITATION`). Lời mời đang mở do người khác phát thì phải phát lại trước rồi mới cấp thêm quyền (409 `ORG.PENDING_FOREIGN_INVITATION`): người cầm token luôn là người cấp quyền. Lời mời người quản lý đầu tiên còn chờ do nhân viên Kaori phát lại (D21). | `backend/crates/kaori-admin/src/invite.rs` |
| RULE-ORG-12 | Khi mời, chi nhánh phải thuộc pháp nhân đã chọn (sai trả 422 `ORG.BRANCH_MISMATCH`); phòng ban phải thuộc pháp nhân và, nếu có cả chi nhánh, thuộc chi nhánh đó hoặc không gắn chi nhánh (sai trả 422 `ORG.DEPARTMENT_MISMATCH`). Pháp nhân phải đang hoạt động. | `backend/crates/kaori-admin/src/invite.rs` |
| RULE-ORG-13 | Cấp, thu hồi, đổi vai ở pháp nhân hay đổi trạng thái pháp nhân làm tăng phiên bản quyền của người dùng; token cấp trước đó nhận 401 `AUTH.TOKEN_STALE` và phải làm mới. | `backend/migrations/0154_auth_sessions_gate.sql` |
| RULE-ORG-14 | Mời hay thu hồi ở một pháp nhân khác pháp nhân đang làm việc phải có quyền ở chính pháp nhân đích (`require_in`): RLS chỉ kiểm phạm vi, không kiểm vai. | `backend/crates/kaori-admin/src/org.rs` |
## 6. Dữ liệu

_Chưa có dữ liệu._

Chi tiết từng cột: [ENT-ORG](ENT-ORG.md).

## 7. Use case

| Mã | Use case | Tác nhân | Mục tiêu | Yêu cầu |
|---|---|---|---|---|
| UC-ORG-01 | Xem cơ cấu pháp nhân | MANAGER, OPERATOR, ANALYST, VIEWER | Thấy mình được làm việc ở những pháp nhân nào và pháp nhân gồm chi nhánh, phòng ban nào | FR-ORG-001, FR-ORG-005 |
| UC-ORG-04 | Mời người dùng | MANAGER | Đồng nghiệp có tài khoản với đúng vai ở đúng pháp nhân | FR-ORG-011, FR-ORG-028, FR-ORG-031 |
| UC-ORG-05 | Thu hồi quyền hoặc đổi vai người dùng | MANAGER | Quyền của từng người khớp với công việc hiện tại của họ | FR-ORG-012, FR-ORG-025, FR-ORG-028 |
| UC-ORG-09 | Xem danh sách người dùng | MANAGER | Biết ai đang có quyền ở pháp nhân, với vai và trạng thái nào | FR-ORG-010 |
| UC-ORG-10 | Nhận doanh nghiệp từ Kaori | MANAGER đầu tiên | Bắt đầu dùng hệ thống với cơ cấu Kaori đã dựng và mời đội của mình | FR-ORG-030, FR-ORG-011 |
| UC-ORG-11 | Xem quyền của vai mình | MANAGER, OPERATOR, ANALYST, VIEWER | Biết vai của mình ở pháp nhân đang làm việc được làm những gì | FR-ORG-026 |
Luồng chi tiết của từng use case: [PRD-ORG](PRD-ORG.md).

## 8. Bản đồ màn hình

_Chưa có màn hình._
_Chưa có dữ liệu._
## 9. Khoảng trống và giải pháp

Những chỗ phân hệ còn thiếu so với yêu cầu, mỗi chỗ kèm giải pháp đề xuất và lát cắt sẽ làm. Sổ đầy đủ: [GAPS](GAPS.md).

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-009 | **Chưa mô hình hoá được doanh nghiệp ở nhiều nước**<br>Pháp nhân chưa có cột quốc gia, tiền tệ hạch toán, nơi lưu dữ liệu. Quyền chỉ có hai mức: một pháp nhân, hoặc quản trị toàn hệ thống. | Cao | Thêm `country_code`, `base_currency`, `locale`, `home_cell` cho pháp nhân; bảng tỉ giá theo ngày. Phiên làm việc mang phạm vi pháp nhân lấy từ quyền đã cấp; policy RLS so với phạm vi đó. Báo cáo hợp nhất chỉ đọc số liệu tổng hợp. | S1 (phạm vi trong token) · S3 (cột và quyền) | Đề xuất | Đã kiểm trong mã |
## 10. Câu hỏi mở

- Gửi lời mời qua thư: chọn nhà cung cấp gửi thư nào và khi nào? Cho tới lúc đó token lời mời phải chuyển tay.
- Tài khoản chờ không ai nhận giữ email đó mãi, nên khách khác không mời được (BASE mục 8). Giữ email của tài khoản chờ tối đa bao lâu?
- T-15 menu theo quyền: thêm tên hiển thị và đường dẫn trang vào danh mục quyền, hay thêm route `GET /api/v1/org/modules` riêng?
- T-09 tra cứu kiểm toán: MANAGER được xem `details` nào của dòng nhật ký (ví dụ địa chỉ IP, trình duyệt của người khác), phần nào phải che?
