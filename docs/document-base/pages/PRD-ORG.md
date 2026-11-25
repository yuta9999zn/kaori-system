---
code: PRD-ORG
title: "Yêu cầu sản phẩm: Tổ chức doanh nghiệp"
doc_type: prd
version: 0.4.0
status: in_review
updated: 2026-11-25
source: docs/source/templates/prd.md + docs/source/data/modules/ORG.json
hash: sha256:2a2287f8170ac63e72fd891a4fb5d664b006fbdc501465c34b043d594e1135e3
---

# Yêu cầu sản phẩm: Tổ chức doanh nghiệp

| Mục | Nội dung |
|---|---|
| Phân hệ | Tổ chức doanh nghiệp (ORG) |
| Tài liệu liên quan | [FDD-ORG](FDD-ORG.md) · [SRD-ORG](SRD-ORG.md) · [RTM](RTM.md) |

## 1. Mô tả

Phân hệ phía doanh nghiệp quản lý người dùng của pháp nhân (xem, mời, thu hồi quyền), danh mục quyền theo vai và onboarding phía khách sau khi Kaori dựng cơ cấu (BASE D13). Mã ở `kaori-admin` (`org.rs`, `invite.rs`) và `kaori-server` (danh mục quyền), route `/api/v1/org/*`; màn hình của khuôn mới dựng ở bước B6, giao diện hiện có còn gọi hệ Java đã gỡ nên chưa ghi màn nào.

## 2. Danh sách tính năng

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
## 3. User story

| Mã | User story | Use case |
|---|---|---|
| US-ORG-01 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Thấy mình được làm việc ở những pháp nhân nào và pháp nhân gồm chi nhánh, phòng ban nào. | UC-ORG-01 |
| US-ORG-04 | Là **MANAGER**, tôi muốn Đồng nghiệp có tài khoản với đúng vai ở đúng pháp nhân. | UC-ORG-04 |
| US-ORG-05 | Là **MANAGER**, tôi muốn Quyền của từng người khớp với công việc hiện tại của họ. | UC-ORG-05 |
| US-ORG-09 | Là **MANAGER**, tôi muốn Biết ai đang có quyền ở pháp nhân, với vai và trạng thái nào. | UC-ORG-09 |
| US-ORG-10 | Là **MANAGER đầu tiên**, tôi muốn Bắt đầu dùng hệ thống với cơ cấu Kaori đã dựng và mời đội của mình. | UC-ORG-10 |
| US-ORG-11 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Biết vai của mình ở pháp nhân đang làm việc được làm những gì. | UC-ORG-11 |
## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [TC-ORG](TC-ORG.md) sinh từ chính các luồng này.

### UC-ORG-01 · Xem cơ cấu pháp nhân

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Thấy mình được làm việc ở những pháp nhân nào và pháp nhân gồm chi nhánh, phòng ban nào |
| Kích hoạt | Người dùng mở trang cơ cấu tổ chức |
| Điều kiện trước | Người dùng đã đăng nhập; nhân viên Kaori đã dựng cơ cấu (UC-PLATFORM-03) |
| Kết quả sau | Không thay đổi dữ liệu |
| Yêu cầu | FR-ORG-001, FR-ORG-005 |
| Màn hình |  |

**Luồng chính**

1. Giao diện lấy các pháp nhân được cấp quyền từ GET /api/v1/auth/me
2. Người dùng chọn một pháp nhân
3. Giao diện lấy chi nhánh và phòng ban của pháp nhân (GET /api/v1/org/branches, /api/v1/org/departments; chưa có, T-03)
4. Giao diện hiện cây phòng ban theo chi nhánh

**Luồng phụ**

- AF-01: Người dùng chỉ có quyền ở một pháp nhân → giao diện mở thẳng pháp nhân đó

**Luồng ngoại lệ**

- EX-01: Pháp nhân ngoài phạm vi → 404 ENTERPRISE.NOT_FOUND

### UC-ORG-04 · Mời người dùng

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Đồng nghiệp có tài khoản với đúng vai ở đúng pháp nhân |
| Kích hoạt | MANAGER mở trang mời người dùng |
| Điều kiện trước | MANAGER có quyền ở cả pháp nhân đích |
| Kết quả sau | Người được mời có quyền ở pháp nhân; email mới có tài khoản chờ và một token lời mời sống 7 ngày; nhật ký có org.user_invite |
| Yêu cầu | FR-ORG-011, FR-ORG-028, FR-ORG-031 |
| Màn hình |  |

**Luồng chính**

1. MANAGER nhập email, tên hiển thị, chọn vai và có thể chọn pháp nhân, chi nhánh, phòng ban
2. Giao diện gọi POST /api/v1/org/invitations kèm Idempotency-Key
3. Hệ thống kiểm quyền ở pháp nhân đích, kiểm chi nhánh và phòng ban, tạo tài khoản chờ nếu email mới, cấp quyền
4. Hệ thống trả token lời mời một lần
5. Giao diện hiện token một lần để MANAGER chuyển cho người được mời (T-18)

**Luồng phụ**

- AF-01: Email đã có tài khoản trong workspace → chỉ cấp thêm quyền, không có token
- AF-02: Gửi lại cùng Idempotency-Key → 409 IDEMPOTENCY.ALREADY_DONE vì phản hồi chứa token không được lưu

**Luồng ngoại lệ**

- EX-01: Email thuộc workspace khác → 409 USER.EMAIL_UNAVAILABLE
- EX-02: Người đó đã có quyền ở pháp nhân này → 409 ORG.ALREADY_GRANTED
- EX-03: Chi nhánh hoặc phòng ban không khớp → 422 ORG.BRANCH_MISMATCH hoặc ORG.DEPARTMENT_MISMATCH
- EX-04: Quyền của MANAGER giới hạn ở chi nhánh → 403 ORG.SCOPE_LIMITED
- EX-05: Email sai định dạng hoặc tên rỗng → 422 VALIDATION.INVALID_FIELD
- EX-06: Người gọi không phải MANAGER → 403 AUTH.PERMISSION_DENIED
- EX-07: Pháp nhân đích ngoài phạm vi hoặc không hoạt động → 404 ENTERPRISE.NOT_FOUND
- EX-08: Thiếu Idempotency-Key → 400 IDEMPOTENCY.KEY_REQUIRED

### UC-ORG-05 · Thu hồi quyền hoặc đổi vai người dùng

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Quyền của từng người khớp với công việc hiện tại của họ |
| Kích hoạt | MANAGER chọn một người trong danh sách người dùng |
| Điều kiện trước | MANAGER có quyền ở cả pháp nhân |
| Kết quả sau | Quyền ở pháp nhân bị thu hồi; token của người đó nhận AUTH.TOKEN_STALE; nhật ký có org.grant_revoke |
| Yêu cầu | FR-ORG-012, FR-ORG-025, FR-ORG-028 |
| Màn hình |  |

**Luồng chính**

1. MANAGER chọn người và bấm thu hồi quyền
2. Giao diện gọi DELETE /api/v1/org/users/{user}/grants/{enterprise}
3. Hệ thống khoá các quyền MANAGER của pháp nhân, kiểm người quản lý cuối cùng, thu hồi quyền
4. Giao diện tải lại danh sách

**Luồng phụ**

- AF-01: Đổi vai → thu hồi rồi mời lại cùng email với vai mới, cho tới khi có T-06

**Luồng ngoại lệ**

- EX-01: Người quản lý cuối cùng đang hoạt động → 409 ORG.LAST_MANAGER
- EX-02: Người đó không có quyền ở pháp nhân → 404 ORG.GRANT_NOT_FOUND
- EX-03: Người gọi không phải MANAGER → 403 AUTH.PERMISSION_DENIED
- EX-04: Quyền của MANAGER giới hạn ở chi nhánh hoặc phòng ban → 403 ORG.SCOPE_LIMITED
- EX-05: Pháp nhân ngoài phạm vi → 404 ENTERPRISE.NOT_FOUND

### UC-ORG-09 · Xem danh sách người dùng

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Biết ai đang có quyền ở pháp nhân, với vai và trạng thái nào |
| Kích hoạt | MANAGER mở trang người dùng |
| Điều kiện trước | MANAGER có quyền ở cả pháp nhân đang làm việc |
| Kết quả sau | Không thay đổi dữ liệu |
| Yêu cầu | FR-ORG-010 |
| Màn hình |  |

**Luồng chính**

1. Giao diện gọi GET /api/v1/org/users
2. Hệ thống trả trang đầu, xếp theo tên, kèm meta.next_cursor
3. MANAGER cuộn để tải trang kế bằng cursor

**Luồng ngoại lệ**

- EX-01: Người gọi không phải MANAGER → 403 AUTH.PERMISSION_DENIED
- EX-02: Quyền của MANAGER giới hạn ở chi nhánh hoặc phòng ban → 403 ORG.SCOPE_LIMITED
- EX-03: Con trỏ hỏng → 422 PAGE.CURSOR_INVALID

### UC-ORG-10 · Nhận doanh nghiệp từ Kaori

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER đầu tiên |
| Mục tiêu | Bắt đầu dùng hệ thống với cơ cấu Kaori đã dựng và mời đội của mình |
| Kích hoạt | MANAGER đầu tiên nhận token lời mời từ nhân viên Kaori |
| Điều kiện trước | Nhân viên Kaori đã tạo workspace, pháp nhân, chi nhánh, phòng ban và mời người quản lý đầu tiên (UC-PLATFORM-03, UC-PLATFORM-05) |
| Kết quả sau | MANAGER đã kích hoạt tài khoản, đã đồng ý chính sách, đã mời ít nhất một thành viên |
| Yêu cầu | FR-ORG-030, FR-ORG-011 |
| Màn hình |  |

**Luồng chính**

1. MANAGER nhận lời mời, đặt mật khẩu và đồng ý chính sách (UC-IDENTITY-04, UC-IDENTITY-08)
2. MANAGER bật MFA (UC-IDENTITY-10)
3. MANAGER xem cơ cấu đã có (UC-ORG-01)
4. MANAGER mời các thành viên (UC-ORG-04)

**Luồng phụ**

- AF-01: Cơ cấu cần sửa → MANAGER liên hệ nhân viên Kaori; quản lý chưa tự sửa được (D13)

**Luồng ngoại lệ**

- EX-01: Lời mời quá 7 ngày → 404 AUTH.INVITATION_INVALID; nhân viên Kaori phát lại lời mời

### UC-ORG-11 · Xem quyền của vai mình

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Biết vai của mình ở pháp nhân đang làm việc được làm những gì |
| Kích hoạt | Giao diện dựng menu hoặc người dùng mở trang phân quyền |
| Điều kiện trước | Người dùng doanh nghiệp đã đăng nhập |
| Kết quả sau | Không thay đổi dữ liệu |
| Yêu cầu | FR-ORG-026 |
| Màn hình |  |

**Luồng chính**

1. Giao diện gọi GET /api/v1/org/permissions
2. Hệ thống trả quyền của nền và của mọi module kèm cờ granted theo vai của người gọi
3. Giao diện ẩn mục không có quyền; backend vẫn kiểm quyền ở mọi route

**Luồng ngoại lệ**

- EX-01: Nhân viên Kaori gọi → 403 AUTH.WRONG_PORTAL

## 5. Màn hình

_Chưa có dữ liệu._
Đặc tả từng màn hình: [SRD-ORG](SRD-ORG.md).

## 6. Truy vết

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-ORG-001 | Xem cơ cấu pháp nhân | Một phần | UC-ORG-01 | — | 3 |
| FR-ORG-002 | Quản lý tập đoàn | Hoãn | **chưa có use case** | — | — |
| FR-ORG-003 | Quản lý mảng kinh doanh | Hoãn | **chưa có use case** | — | — |
| FR-ORG-004 | Chuyển pháp nhân sang nút cha khác | Hoãn | **chưa có use case** | — | — |
| FR-ORG-005 | Xem chi nhánh và phòng ban | Chưa có | UC-ORG-01 | — | 3 |
| FR-ORG-006 | Quản lý chi nhánh | Hoãn | **chưa có use case** | — | — |
| FR-ORG-008 | Tạo phòng ban | Hoãn | **chưa có use case** | — | — |
| FR-ORG-009 | Sửa và ngừng phòng ban | Hoãn | **chưa có use case** | — | — |
| FR-ORG-010 | Liệt kê người dùng doanh nghiệp | Một phần | UC-ORG-09 | — | 4 |
| FR-ORG-011 | Mời người dùng | Một phần | UC-ORG-04, UC-ORG-10 | — | 14 |
| FR-ORG-012 | Đổi vai trò người dùng | Chưa có | UC-ORG-05 | — | 7 |
| FR-ORG-013 | Vô hiệu hoá và kích hoạt lại tài khoản | Chưa có | **chưa có use case** | — | — |
| FR-ORG-014 | Trang chi tiết người dùng | Chưa có | **chưa có use case** | — | — |
| FR-ORG-015 | Gợi ý vai trò theo phòng ban | Hoãn | **chưa có use case** | — | — |
| FR-ORG-016 | Onboard nhân viên từ CSV | Hoãn | **chưa có use case** | — | — |
| FR-ORG-017 | Xem và sửa cài đặt doanh nghiệp | Hoãn | **chưa có use case** | — | — |
| FR-ORG-018 | Thương hiệu doanh nghiệp | Hoãn | **chưa có use case** | — | — |
| FR-ORG-019 | Mẫu email theo thương hiệu | Hoãn | **chưa có use case** | — | — |
| FR-ORG-020 | Xem gói cước và mức dùng | Hoãn | **chưa có use case** | — | — |
| FR-ORG-021 | Gửi yêu cầu nâng cấp gói | Hoãn | **chưa có use case** | — | — |
| FR-ORG-022 | Danh mục mẫu ngành | Hoãn | **chưa có use case** | — | — |
| FR-ORG-023 | Khởi tạo tổ chức theo ngành | Hoãn | **chưa có use case** | — | — |
| FR-ORG-024 | Kiểm tra trạng thái bootstrap | Hoãn | **chưa có use case** | — | — |
| FR-ORG-025 | Thu hồi quyền ở một pháp nhân | Một phần | UC-ORG-05 | — | 7 |
| FR-ORG-026 | Danh mục quyền theo vai | Một phần | UC-ORG-11 | — | 2 |
| FR-ORG-027 | Tra cứu nhật ký kiểm toán doanh nghiệp | Chưa có | **chưa có use case** | — | — |
| FR-ORG-028 | Ghi kiểm toán thao tác tổ chức | Đã có | UC-ORG-04, UC-ORG-05 | — | 18 |
| FR-ORG-029 | Xuất bằng chứng đồng ý của người dùng | Chưa có | **chưa có use case** | — | — |
| FR-ORG-030 | Onboarding phía doanh nghiệp | Một phần | UC-ORG-10 | — | 3 |
| FR-ORG-031 | Giới hạn quyền theo chi nhánh, phòng ban | Một phần | UC-ORG-04 | — | 11 |
| FR-ORG-032 | Phát lại lời mời cho người do doanh nghiệp mời | Một phần | **chưa có use case** | — | — |
