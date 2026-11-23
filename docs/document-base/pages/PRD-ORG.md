---
code: PRD-ORG
title: "Yêu cầu sản phẩm: Tổ chức doanh nghiệp"
doc_type: prd
version: 0.2.0
status: in_review
updated: 2026-11-23
source: docs/source/templates/prd.md + docs/source/data/modules/ORG.json
hash: sha256:631a59a92cf312376478f177cba595bb15a4748c699205dc1cb2746680ee5696
---

# Yêu cầu sản phẩm: Tổ chức doanh nghiệp

| Mục | Nội dung |
|---|---|
| Phân hệ | Tổ chức doanh nghiệp (ORG) |
| Tài liệu liên quan | [FDD-ORG](FDD-ORG.md) · [SRD-ORG](SRD-ORG.md) · [RTM](RTM.md) |

## 1. Mô tả

Phân hệ mô tả cấu trúc của doanh nghiệp trong Kaori (tập đoàn, mảng kinh doanh, doanh nghiệp, chi nhánh, phòng ban), quản lý người dùng của doanh nghiệp, cài đặt, thương hiệu, gói cước và bước khởi tạo tổ chức theo mẫu ngành.

## 2. Danh sách tính năng

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-ORG-001 | **Xem cây tổ chức nhiều cấp** | Hệ thống phải trả cây tập đoàn, mảng kinh doanh, doanh nghiệp trong cùng workspace với người gọi ở dạng lồng nhau. | Must | Đã có | `GET /corporate-tree/nested` |
| FR-ORG-002 | **Quản lý tập đoàn** | Hệ thống phải cho tạo, xem, sửa và lưu trữ tập đoàn trong workspace của người gọi; API đã có, màn hình /p2/org-tree chưa có biểu mẫu tạo hay sửa. | Should | Một phần | `POST /corporate-groups` |
| FR-ORG-003 | **Quản lý mảng kinh doanh** | Hệ thống phải cho tạo, sửa và xoá mảng kinh doanh thuộc một tập đoàn; API đã có, màn hình /p2/org-tree chưa có biểu mẫu tạo hay sửa. | Should | Một phần | `POST /business-divisions` |
| FR-ORG-004 | **Chuyển doanh nghiệp sang nút cha khác** | Hệ thống phải cho gắn một doanh nghiệp vào một tập đoàn, một mảng kinh doanh hoặc một doanh nghiệp cha trong cùng workspace; màn hình hiện chỉ cho chuyển sang một mảng kinh doanh. | Should | Đã có | `PUT /enterprises/{enterprise_id}/parent` |
| FR-ORG-005 | **Xem chi nhánh và phòng ban** | Hệ thống phải trả danh sách chi nhánh và phòng ban của một doanh nghiệp cùng workspace với người gọi. | Must | Đã có | `GET /enterprises/{enterprise_id}/org-detail` |
| FR-ORG-006 | **Quản lý chi nhánh** | Hệ thống phải cho tạo và sửa chi nhánh của doanh nghiệp; hiện chỉ có bảng branches và chi nhánh mặc định do migration tạo, chưa có API hay màn hình. | Could | Chưa có | `infrastructure/postgres/migrations/046_org_hierarchy.sql` |
| FR-ORG-007 | **Liệt kê phòng ban** | Hệ thống phải liệt kê phòng ban của doanh nghiệp kèm loại phòng ban, mức nhạy cảm dữ liệu cá nhân và số workflow. | Must | Đã có | `GET /departments` |
| FR-ORG-008 | **Tạo phòng ban** | Hệ thống phải cho tạo phòng ban với tên, loại, mô tả, mức nhạy cảm dữ liệu cá nhân, và tự tạo nguồn dữ liệu Manual upload cho phòng ban đó. | Must | Đã có | `POST /departments` |
| FR-ORG-009 | **Sửa và ngừng phòng ban** | Hệ thống phải cho đổi tên, đổi loại hoặc ngừng một phòng ban; hiện router chỉ có liệt kê, xem và tạo. | Should | Chưa có | `services/ai-orchestrator/routers/workflow_builder.py` |
| FR-ORG-010 | **Liệt kê người dùng doanh nghiệp** | Hệ thống phải liệt kê người dùng của doanh nghiệp theo trang (tối đa 200 dòng mỗi trang), lọc được theo vai trò và trạng thái, cho mọi vai trò doanh nghiệp. | Must | Đã có | `backend/crates/kaori-admin/src/org.rs` |
| FR-ORG-011 | **Mời người dùng qua email** | Hệ thống phải tạo người dùng với mật khẩu ngẫu nhiên, bật cờ must_change_password và gửi email mời chứa liên kết đặt mật khẩu khi MANAGER mời bằng email và vai trò. | Must | Một phần | `backend/crates/kaori-admin/src/org.rs` |
| FR-ORG-012 | **Đổi vai trò và trạng thái** | Hệ thống phải cho MANAGER đổi vai trò của người dùng trong bốn vai trò và đổi trạng thái giữa active và inactive. | Must | Một phần | `backend/crates/kaori-admin/src/org.rs` |
| FR-ORG-013 | **Xoá mềm người dùng** | Hệ thống phải xử lý lệnh xoá người dùng bằng cách đặt trạng thái deleted, và gọi lại lệnh xoá trên người dùng đã xoá không gây lỗi. | Must | Chưa có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/EnterpriseUserService.java` (đã gỡ, xem commit `20003d49d6e3`) |
| FR-ORG-014 | **Trang chi tiết người dùng** | Hệ thống phải hiện hồ sơ, lịch sử hoạt động và nút gửi lại email đặt mật khẩu của một người dùng; màn hình gọi GET /api/v1/enterprises/users/{id}, /activity và /reset-password, cả ba chưa có ở backend. | Could | Chưa có | `frontend/components/p2/templates/13-user-id-detail.tsx` |
| FR-ORG-015 | **Gợi ý vai trò theo phòng ban** | Hệ thống phải gợi ý vai trò mặc định theo loại phòng ban và cấp bậc, và cho MANAGER áp dụng gợi ý hoặc ghi đè, có ghi audit; API đã có, giao diện /p2 chưa dùng. | Should | Một phần | `GET /departments/{department_id}/role-template` |
| FR-ORG-016 | **Onboard nhân viên từ CSV** | Hệ thống phải tạo hàng loạt người dùng trạng thái pending từ tệp CSV nhân sự đã tải lên, không tạo trùng email trong cùng doanh nghiệp; API đã có, giao diện /p2 chưa dùng. | Could | Một phần | `POST /enterprise-users/onboard-from-csv` |
| FR-ORG-017 | **Xem và sửa cài đặt doanh nghiệp** | Hệ thống phải trả cài đặt của doanh nghiệp cho mọi vai trò và chỉ cho MANAGER sửa theme, consent_external_ai, notification_email, branding_logo_url, branding_accent_color. | Must | Chưa có | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/EnterpriseSettingsController.java` (đã gỡ, xem commit `20003d49d6e3`) |
| FR-ORG-018 | **Thương hiệu doanh nghiệp** | Hệ thống phải cho doanh nghiệp đặt logo, màu, khẩu hiệu trang đăng nhập và tên người gửi email; backend mới lưu URL logo và màu nhấn qua cài đặt, còn màn hình /p2/branding gọi /api/v1/branding chưa tồn tại. | Should | Chưa có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/TenantSettingsService.java` (đã gỡ, xem commit `20003d49d6e3`) |
| FR-ORG-019 | **Mẫu email theo thương hiệu** | Hệ thống phải cho sửa tiêu đề, nội dung các mẫu email và gửi thử; hiện chỉ có màn hình khung với danh sách mẫu viết cứng, chưa có backend. | Could | Chưa có | `frontend/components/p2/templates/74-branding-email.tsx` |
| FR-ORG-020 | **Xem gói cước và mức dùng** | Hệ thống phải trả gói hiện tại, mức dùng tháng này, dự báo cuối tháng, cờ cảnh báo 80% và 95%, và yêu cầu nâng cấp đang chờ; backend đã có, màn hình /p2/subscription/quota-screen gọi /api/v1/subscription/* chưa tồn tại. | Must | Chưa có | `services/auth-service/src/main/java/com/kaorisystem/auth/service/SubscriptionService.java` (đã gỡ, xem commit `20003d49d6e3`) |
| FR-ORG-021 | **Gửi yêu cầu nâng cấp gói** | Hệ thống phải ghi nhận yêu cầu nâng cấp của MANAGER khi gói đích tồn tại, khác gói hiện tại và chưa có yêu cầu nào đang chờ; backend đã có, màn hình /p2/subscription/upgrade gọi /api/v1/subscription/upgrade chưa tồn tại. | Should | Chưa có | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/EnterpriseSubscriptionController.java` (đã gỡ, xem commit `20003d49d6e3`) |
| FR-ORG-022 | **Danh mục mẫu ngành** | Hệ thống phải liệt kê các mẫu ngành và trả chi tiết một ngành gồm phòng ban mẫu, workflow gợi ý, KPI, lược đồ dữ liệu và quyền theo vai trò. | Should | Đã có | `GET /industries/{industry_id}` |
| FR-ORG-023 | **Khởi tạo tổ chức theo ngành** | Hệ thống phải tạo phòng ban và workflow lõi của mẫu ngành cho doanh nghiệp, hỗ trợ chạy thử không ghi dữ liệu và bỏ qua phòng ban không bắt buộc. | Should | Đã có | `POST /enterprises/{enterprise_id}/bootstrap-from-industry` |
| FR-ORG-024 | **Kiểm tra trạng thái bootstrap** | Hệ thống phải cho biết doanh nghiệp đã bootstrap chưa và theo ngành nào; endpoint đã có ở ai-orchestrator nhưng gateway chưa định tuyến đường dẫn này và chưa có màn hình dùng. | Could | Một phần | `GET /enterprises/{enterprise_id}/bootstrap-status` |
## 3. User story

| Mã | User story | Use case |
|---|---|---|
| US-ORG-01 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Thấy doanh nghiệp của mình nằm ở đâu trong tập đoàn và gồm những chi nhánh, phòng ban nào. | UC-ORG-01 |
| US-ORG-02 | Là **MANAGER**, tôi muốn Đặt một công ty con về đúng mảng kinh doanh. | UC-ORG-02 |
| US-ORG-03 | Là **MANAGER**, tôi muốn Có phòng ban để gắn dữ liệu tải lên và workflow. | UC-ORG-03 |
| US-ORG-04 | Là **MANAGER**, tôi muốn Đồng nghiệp có tài khoản với đúng vai trò. | UC-ORG-04 |
| US-ORG-05 | Là **MANAGER**, tôi muốn Quyền của từng người khớp với công việc hiện tại của họ. | UC-ORG-05 |
| US-ORG-06 | Là **MANAGER**, tôi muốn Có sẵn bộ phòng ban và workflow phù hợp với ngành mà không phải dựng từ đầu. | UC-ORG-06 |
| US-ORG-07 | Là **MANAGER**, tôi muốn Các lựa chọn cấp doanh nghiệp, nhất là việc dùng AI bên ngoài, đúng với chính sách của công ty. | UC-ORG-07 |
| US-ORG-08 | Là **MANAGER**, tôi muốn Báo cho Kaori biết doanh nghiệp muốn chuyển sang gói cao hơn. | UC-ORG-08 |
## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [TC-ORG](TC-ORG.md) sinh từ chính các luồng này.

### UC-ORG-01 · Xem cây tổ chức

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Thấy doanh nghiệp của mình nằm ở đâu trong tập đoàn và gồm những chi nhánh, phòng ban nào |
| Kích hoạt | Người dùng mở /p2/org-tree |
| Điều kiện trước | Người dùng đã đăng nhập; doanh nghiệp thuộc một workspace |
| Kết quả sau | Không thay đổi dữ liệu |
| Yêu cầu | FR-ORG-001, FR-ORG-005 |
| Màn hình | `/p2/org-tree`, `/p2/departments/[deptId]/workflows` |

**Luồng chính**

1. Hệ thống tải cây tập đoàn, mảng kinh doanh, doanh nghiệp của workspace
2. Người dùng mở rộng các nút và chọn một doanh nghiệp
3. Hệ thống tải chi nhánh và phòng ban của doanh nghiệp được chọn
4. Người dùng bấm vào một phòng ban để sang trang workflow của phòng ban đó

**Luồng phụ**

- AF-01: Doanh nghiệp chưa thuộc tập đoàn nào → cây chỉ có nút doanh nghiệp

**Luồng ngoại lệ**

- EX-01: Doanh nghiệp được chọn thuộc workspace khác → 403 enterprise in different workspace
- EX-02: Doanh nghiệp không tồn tại → 404 enterprise not found

### UC-ORG-02 · Chuyển doanh nghiệp trong cây tổ chức

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Đặt một công ty con về đúng mảng kinh doanh |
| Kích hoạt | MANAGER chọn một doanh nghiệp trên /p2/org-tree và chọn mảng kinh doanh đích trong ô Di chuyển |
| Điều kiện trước | Workspace có ít nhất một mảng kinh doanh |
| Kết quả sau | Doanh nghiệp gắn với nút cha mới; cây được tải lại |
| Yêu cầu | FR-ORG-004 |
| Màn hình | `/p2/org-tree` |

**Luồng chính**

1. MANAGER chọn doanh nghiệp cần chuyển
2. MANAGER chọn mảng kinh doanh đích
3. Hệ thống kiểm tra nút cha cùng workspace và cập nhật liên kết cha
4. Giao diện báo thành công và tải lại cây

**Luồng phụ**

- AF-01: Qua API, có thể gắn doanh nghiệp trực tiếp dưới tập đoàn hoặc dưới một doanh nghiệp cha; giao diện chưa hỗ trợ hai lựa chọn này

**Luồng ngoại lệ**

- EX-01: Truyền không đúng một nút cha → 400
- EX-02: Nút cha thuộc workspace khác → 400 target parent is in a different workspace
- EX-03: Doanh nghiệp cha tạo vòng lặp → 400 would create a cycle
- EX-04: Nút cha không tồn tại → 404 target parent not found

### UC-ORG-03 · Tạo phòng ban

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Có phòng ban để gắn dữ liệu tải lên và workflow |
| Kích hoạt | MANAGER mở /p2/departments và bấm tạo phòng ban |
| Điều kiện trước | Người dùng đã đăng nhập |
| Kết quả sau | Có phòng ban mới trạng thái active và một nguồn dữ liệu Manual upload gắn với phòng ban |
| Yêu cầu | FR-ORG-007, FR-ORG-008 |
| Màn hình | `/p2/departments` |

**Luồng chính**

1. Hệ thống liệt kê các phòng ban hiện có
2. MANAGER nhập tên, chọn loại phòng ban, mức nhạy cảm dữ liệu cá nhân và mô tả
3. Hệ thống tạo phòng ban dưới doanh nghiệp của người gọi và tạo nguồn dữ liệu Manual upload
4. Giao diện tải lại danh sách

**Luồng phụ**

- AF-01: Từ một dòng phòng ban, MANAGER mở trang workflow của phòng ban đó

**Luồng ngoại lệ**

- EX-01: Loại phòng ban hoặc mức nhạy cảm ngoài danh sách cho phép → 422
- EX-02: Tên trống hoặc dài quá 200 ký tự → 422

### UC-ORG-04 · Mời người dùng

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Đồng nghiệp có tài khoản với đúng vai trò |
| Kích hoạt | MANAGER mở /p2/users/invite |
| Điều kiện trước | Người dùng đăng nhập với vai trò MANAGER |
| Kết quả sau | Mỗi email hợp lệ có một tài khoản mới với cờ must_change_password bật; email mời đã được gửi đi theo cơ chế cố gắng tối đa |
| Yêu cầu | FR-ORG-011 |
| Màn hình | `/p2/users/invite` |

**Luồng chính**

1. MANAGER nhập một hoặc nhiều email và chọn vai trò
2. Giao diện gửi từng email một tới POST /api/v1/enterprises/users
3. Hệ thống tạo người dùng với mật khẩu ngẫu nhiên và tạo token đặt mật khẩu
4. Hệ thống gửi email mời qua notification-service
5. Giao diện hiện kết quả từng email

**Luồng phụ**

- AF-01: Gửi email thất bại không huỷ việc tạo người dùng; MANAGER có thể tạm ngừng rồi kích hoạt lại người dùng sau

**Luồng ngoại lệ**

- EX-01: Người gọi không phải MANAGER → 403
- EX-02: Email đã tồn tại trong doanh nghiệp → 409 user-already-exists
- EX-03: Email sai định dạng → 400 invalid-email
- EX-04: Vai trò ngoài bốn vai trò cho phép → 400 invalid-role

### UC-ORG-05 · Đổi vai trò hoặc tạm ngừng người dùng

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Quyền của từng người khớp với công việc hiện tại của họ |
| Kích hoạt | MANAGER mở /p2/users/manager |
| Điều kiện trước | Người dùng đăng nhập với vai trò MANAGER |
| Kết quả sau | Vai trò hoặc trạng thái của người dùng được cập nhật |
| Yêu cầu | FR-ORG-010, FR-ORG-012, FR-ORG-013, FR-ORG-015 |
| Màn hình | `/p2/users/manager` |

**Luồng chính**

1. Hệ thống tải danh sách người dùng của doanh nghiệp
2. MANAGER tìm theo tên, email hoặc lọc theo vai trò
3. MANAGER đổi vai trò hoặc trạng thái của một người dùng
4. Hệ thống kiểm tra quy tắc MANAGER cuối cùng rồi lưu

**Luồng phụ**

- AF-01: MANAGER xoá người dùng; hệ thống đặt trạng thái deleted
- AF-02: MANAGER áp dụng vai trò gợi ý theo phòng ban và cấp bậc qua PATCH /enterprise-users/{user_id}/role; giao diện /p2 chưa có thao tác này

**Luồng ngoại lệ**

- EX-01: Thay đổi làm mất MANAGER active cuối cùng → 409 last-manager
- EX-02: Người dùng không thuộc doanh nghiệp của người gọi → 404 user-not-found
- EX-03: Request không có vai trò lẫn trạng thái → 400 Empty update

### UC-ORG-06 · Khởi tạo tổ chức theo mẫu ngành

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Có sẵn bộ phòng ban và workflow phù hợp với ngành mà không phải dựng từ đầu |
| Kích hoạt | MANAGER chọn một ngành trong thư viện mẫu ngành và mở /p2/onboarding/bootstrap-preview |
| Điều kiện trước | Doanh nghiệp chưa bootstrap; mẫu ngành đang được kích hoạt |
| Kết quả sau | Phòng ban và workflow lõi của ngành được tạo; có một dòng enterprise_industry_bootstrap cho doanh nghiệp |
| Yêu cầu | FR-ORG-022, FR-ORG-023, FR-ORG-024 |
| Màn hình | `/p2/onboarding/bootstrap-preview` |

**Luồng chính**

1. Hệ thống tải chi tiết mẫu ngành
2. Hệ thống chạy thử bootstrap và hiện phòng ban, workflow sẽ được tạo
3. MANAGER bỏ chọn các phòng ban không bắt buộc
4. MANAGER xác nhận áp dụng
5. Hệ thống tạo phòng ban, workflow lõi và ghi nhận lần bootstrap

**Luồng phụ**

- AF-01: MANAGER chỉ xem trước rồi rời trang → không có dữ liệu nào được ghi
- AF-02: Gọi lại với force=true → lần bootstrap cũ bị thay thế

**Luồng ngoại lệ**

- EX-01: Doanh nghiệp đã bootstrap và không truyền force → 409
- EX-02: Mẫu ngành không tồn tại hoặc không kích hoạt → 404 industry not found or inactive
- EX-03: enterprise_id trên đường dẫn khác doanh nghiệp của người gọi → 403

### UC-ORG-07 · Cập nhật cài đặt doanh nghiệp

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Các lựa chọn cấp doanh nghiệp, nhất là việc dùng AI bên ngoài, đúng với chính sách của công ty |
| Kích hoạt | MANAGER mở /p2/settings |
| Điều kiện trước | Người dùng đã đăng nhập |
| Kết quả sau | Bản ghi tenant_settings của doanh nghiệp được cập nhật |
| Yêu cầu | FR-ORG-017, FR-ORG-018 |
| Màn hình | `/p2/settings` |

**Luồng chính**

1. Hệ thống tải cài đặt; nếu chưa có bản ghi thì tạo với giá trị mặc định
2. MANAGER bật hoặc tắt đồng ý dùng AI bên ngoài, nhận email thông báo, hoặc đổi giao diện sáng tối
3. Hệ thống kiểm tra người gọi là MANAGER và lưu thay đổi

**Luồng phụ**

- AF-01: Vai trò khác mở trang → chỉ xem, không lưu được

**Luồng ngoại lệ**

- EX-01: Người gọi không phải MANAGER → 403
- EX-02: theme khác light và dark → 400 invalid-theme
- EX-03: Request không có trường nào → 400 Empty update

### UC-ORG-08 · Gửi yêu cầu nâng cấp gói cước

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Báo cho Kaori biết doanh nghiệp muốn chuyển sang gói cao hơn |
| Kích hoạt | MANAGER thấy mức dùng gần hạn mức và mở /p2/subscription/upgrade |
| Điều kiện trước | Người dùng đăng nhập với vai trò MANAGER; chưa có yêu cầu nâng cấp đang chờ |
| Kết quả sau | Có một dòng subscription_change_requests ở trạng thái chờ; gói hiện tại chưa thay đổi |
| Yêu cầu | FR-ORG-020, FR-ORG-021 |
| Màn hình | `/p2/subscription/quota-screen`, `/p2/subscription/upgrade` |

**Luồng chính**

1. Hệ thống hiện gói hiện tại và các gói có thể chọn
2. MANAGER chọn gói đích và gửi yêu cầu
3. Hệ thống kiểm tra gói đích tồn tại, khác gói hiện tại và chưa có yêu cầu đang chờ
4. Hệ thống ghi nhận yêu cầu

**Luồng phụ**

- AF-01: MANAGER xem mức dùng, dự báo cuối tháng và cờ cảnh báo trước khi quyết định

**Luồng ngoại lệ**

- EX-01: Đã có yêu cầu đang chờ → 409 upgrade-pending
- EX-02: Gói đích không tồn tại hoặc trùng gói hiện tại → 400 invalid-plan
- EX-03: Người gọi không phải MANAGER → 403
- EX-04: Màn hình /p2 hiện gọi đường dẫn chưa tồn tại nên bước tải và gửi báo lỗi

## 5. Màn hình

| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-ORG-1 | `/p2/org-tree` | Cơ cấu tổ chức | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 3 |
| SRD-ORG-2 | `/p2/departments` | Phòng ban | MANAGER | Đã nối API | 2 |
| SRD-ORG-3 | `/p2/departments/[deptId]/workflows` | Workflow của phòng ban | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 3 |
| SRD-ORG-4 | `/p2/users/manager` | Danh sách người dùng | MANAGER | Đã nối API | 3 |
| SRD-ORG-5 | `/p2/users/invite` | Mời người dùng | MANAGER | Đã nối API | 1 |
| SRD-ORG-6 | `/p2/users/id-detail` | Chi tiết người dùng | MANAGER | Bản dựng tĩnh | 0 |
| SRD-ORG-7 | `/p2/branding` | Thương hiệu | MANAGER | Bản dựng tĩnh | 0 |
| SRD-ORG-8 | `/p2/branding/email` | Mẫu email thương hiệu | MANAGER | Bản dựng tĩnh | 0 |
| SRD-ORG-9 | `/p2/subscription/quota-screen` | Gói cước và hạn mức | MANAGER, OPERATOR, ANALYST, VIEWER | Bản dựng tĩnh | 0 |
| SRD-ORG-10 | `/p2/subscription/upgrade` | Nâng cấp gói cước | MANAGER | Bản dựng tĩnh | 0 |
| SRD-ORG-11 | `/p2/onboarding/bootstrap-preview` | Xem trước bootstrap theo ngành | MANAGER | Đã nối API | 2 |
| SRD-ORG-12 | `/p2/settings` | Cài đặt doanh nghiệp | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 2 |
Đặc tả từng màn hình: [SRD-ORG](SRD-ORG.md).

## 6. Truy vết

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-ORG-001 | Xem cây tổ chức nhiều cấp | Đã có | UC-ORG-01 | `/p2/departments/[deptId]/workflows`<br>`/p2/org-tree` | 4 |
| FR-ORG-002 | Quản lý tập đoàn | Một phần | **chưa có use case** | — | — |
| FR-ORG-003 | Quản lý mảng kinh doanh | Một phần | **chưa có use case** | — | — |
| FR-ORG-004 | Chuyển doanh nghiệp sang nút cha khác | Đã có | UC-ORG-02 | `/p2/org-tree` | 6 |
| FR-ORG-005 | Xem chi nhánh và phòng ban | Đã có | UC-ORG-01 | `/p2/departments/[deptId]/workflows`<br>`/p2/org-tree` | 4 |
| FR-ORG-006 | Quản lý chi nhánh | Chưa có | **chưa có use case** | — | — |
| FR-ORG-007 | Liệt kê phòng ban | Đã có | UC-ORG-03 | `/p2/departments` | 4 |
| FR-ORG-008 | Tạo phòng ban | Đã có | UC-ORG-03 | `/p2/departments` | 4 |
| FR-ORG-009 | Sửa và ngừng phòng ban | Chưa có | **chưa có use case** | — | — |
| FR-ORG-010 | Liệt kê người dùng doanh nghiệp | Đã có | UC-ORG-05 | `/p2/users/manager` | 6 |
| FR-ORG-011 | Mời người dùng qua email | Một phần | UC-ORG-04 | `/p2/users/invite` | 6 |
| FR-ORG-012 | Đổi vai trò và trạng thái | Một phần | UC-ORG-05 | `/p2/users/manager` | 6 |
| FR-ORG-013 | Xoá mềm người dùng | Chưa có | UC-ORG-05 | `/p2/users/manager` | 6 |
| FR-ORG-014 | Trang chi tiết người dùng | Chưa có | **chưa có use case** | — | — |
| FR-ORG-015 | Gợi ý vai trò theo phòng ban | Một phần | UC-ORG-05 | `/p2/users/manager` | 6 |
| FR-ORG-016 | Onboard nhân viên từ CSV | Một phần | **chưa có use case** | — | — |
| FR-ORG-017 | Xem và sửa cài đặt doanh nghiệp | Chưa có | UC-ORG-07 | `/p2/settings` | 5 |
| FR-ORG-018 | Thương hiệu doanh nghiệp | Chưa có | UC-ORG-07 | `/p2/settings` | 5 |
| FR-ORG-019 | Mẫu email theo thương hiệu | Chưa có | **chưa có use case** | — | — |
| FR-ORG-020 | Xem gói cước và mức dùng | Chưa có | UC-ORG-08 | `/p2/subscription/quota-screen`<br>`/p2/subscription/upgrade` | 6 |
| FR-ORG-021 | Gửi yêu cầu nâng cấp gói | Chưa có | UC-ORG-08 | `/p2/subscription/quota-screen`<br>`/p2/subscription/upgrade` | 6 |
| FR-ORG-022 | Danh mục mẫu ngành | Đã có | UC-ORG-06 | `/p2/onboarding/bootstrap-preview` | 6 |
| FR-ORG-023 | Khởi tạo tổ chức theo ngành | Đã có | UC-ORG-06 | `/p2/onboarding/bootstrap-preview` | 6 |
| FR-ORG-024 | Kiểm tra trạng thái bootstrap | Một phần | UC-ORG-06 | `/p2/onboarding/bootstrap-preview` | 6 |
