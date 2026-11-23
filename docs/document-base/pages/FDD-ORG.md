---
code: FDD-ORG
title: "Thiết kế chức năng: Tổ chức doanh nghiệp"
doc_type: fdd
version: 0.3.0
status: in_review
updated: 2026-11-23
source: docs/source/templates/fdd.md + docs/source/data/modules/ORG.json
hash: sha256:bf1b974171bb143ebe7b1c9c3841bcac8b3b86a1c55828697837195c4d8553f6
---

# Thiết kế chức năng: Tổ chức doanh nghiệp

| Mục | Nội dung |
|---|---|
| Phân hệ | Tổ chức doanh nghiệp (ORG) · Enterprise Organization |
| Tài liệu liên quan | [BRD](BRD.md) · [PRINCIPLES](PRINCIPLES.md) · [PRD-ORG](PRD-ORG.md) · [SRD-ORG](SRD-ORG.md) · [ENT-ORG](ENT-ORG.md) · [API-ORG](API-ORG.md) · [TC-ORG](TC-ORG.md) |

## 1. Mục đích và phạm vi

Phân hệ mô tả cấu trúc của doanh nghiệp trong Kaori (tập đoàn, mảng kinh doanh, doanh nghiệp, chi nhánh, phòng ban), quản lý người dùng của doanh nghiệp, cài đặt, thương hiệu, gói cước và bước khởi tạo tổ chức theo mẫu ngành.

Dữ liệu, workflow và quyền truy cập trong Kaori đều gắn với một doanh nghiệp và một phòng ban, nên trước khi đưa dữ liệu lên, doanh nghiệp phải khai báo được mình gồm những đơn vị nào và ai làm việc ở đó. Phân hệ này cho MANAGER dựng cấu trúc đó nhanh bằng mẫu ngành thay vì nhập tay từng phòng ban, rồi mời đồng nghiệp với vai trò phù hợp. Cây tổ chức nhiều cấp phục vụ khách hàng dạng tập đoàn có nhiều công ty con dùng chung một workspace. Phần cài đặt giữ các lựa chọn cấp doanh nghiệp, trong đó có việc đồng ý dùng AI bên ngoài. Phần gói cước cho doanh nghiệp thấy mức dùng so với hạn mức và gửi yêu cầu nâng cấp.

**Trong phạm vi**

- Cây tổ chức: tập đoàn, mảng kinh doanh, doanh nghiệp, doanh nghiệp con; xem chi nhánh và phòng ban của từng doanh nghiệp
- Tạo, sửa, lưu trữ tập đoàn và mảng kinh doanh; chuyển doanh nghiệp sang nút cha khác
- Liệt kê và tạo phòng ban của doanh nghiệp
- Liệt kê, mời, đổi vai trò, tạm ngừng, xoá mềm người dùng doanh nghiệp
- Gợi ý vai trò theo loại phòng ban và cấp bậc; onboard nhân viên hàng loạt từ CSV
- Cài đặt doanh nghiệp: giao diện sáng tối, đồng ý dùng AI bên ngoài, nhận email thông báo, logo và màu nhấn
- Xem gói cước, mức dùng trong tháng, dự báo cuối tháng và gửi yêu cầu nâng cấp
- Danh mục mẫu ngành và khởi tạo phòng ban, workflow từ mẫu ngành (bootstrap)

**Ngoài phạm vi**

- Tạo workspace, gán gói cước và cấp activation key (thuộc phân hệ PLATFORM)
- Đăng nhập, JWT, SSO và màn hình phân quyền /p2/authz/* (thuộc phân hệ IDENTITY)
- Soạn và chạy workflow của phòng ban (thuộc phân hệ workflow; màn hình /p2/departments/[deptId]/workflows chỉ là điểm vào)
- Quản lý chi nhánh: bảng branches đã có nhưng chưa có API tạo hay sửa
- Thanh toán trực tuyến và hoá đơn: yêu cầu nâng cấp hiện chỉ ghi nhận ý định, chưa có bước thanh toán
- Tên miền riêng và trình soạn mẫu email theo thương hiệu: kế hoạch Phase 2, chưa có backend
- Cài đặt AI theo doanh nghiệp tại /p2/settings/ai (thuộc phân hệ AI)
## 2. Quy trình nghiệp vụ

| # | Tác nhân | Bước | Tham chiếu |
|---|---|---|---|
| 1 | Người dùng | MANAGER chọn một mẫu ngành và mở trang xem trước để thấy các phòng ban và workflow sẽ được tạo | `/p2/onboarding/bootstrap-preview` |
| 2 | Hệ thống | Chạy thử (dry_run) và trả danh sách phòng ban, workflow dự kiến mà không ghi dữ liệu | UC-ORG-06 |
| 3 | Người dùng | MANAGER bỏ chọn các phòng ban không bắt buộc rồi xác nhận áp dụng | UC-ORG-06 |
| 4 | Hệ thống | Tạo phòng ban và workflow lõi của ngành cho doanh nghiệp, ghi nhận doanh nghiệp đã bootstrap | UC-ORG-06 |
| 5 | Người dùng | MANAGER thêm các phòng ban còn thiếu và đặt mức nhạy cảm dữ liệu cá nhân cho từng phòng ban | `/p2/departments` |
| 6 | Người dùng | MANAGER mời đồng nghiệp bằng email và gán vai trò | `/p2/users/invite` |
| 7 | Hệ thống | Tạo tài khoản với mật khẩu ngẫu nhiên, bật cờ phải đổi mật khẩu và gửi email mời kèm liên kết đặt mật khẩu | UC-ORG-04 |
| 8 | Người dùng | Với khách hàng dạng tập đoàn, MANAGER xem cây tổ chức và chuyển doanh nghiệp về đúng mảng kinh doanh | `/p2/org-tree` |
| 9 | Người dùng | MANAGER rà cài đặt doanh nghiệp và theo dõi mức dùng so với hạn mức của gói | `/p2/settings` |

```mermaid
flowchart TB
    s1["1. Người dùng: MANAGER chọn một mẫu ngành và mở trang xem trước để thấy c"]
    s2["2. Hệ thống: Chạy thử  dry_run  và trả danh sách phòng ban, workflow dự k"]
    s3["3. Người dùng: MANAGER bỏ chọn các phòng ban không bắt buộc rồi xác nhận "]
    s4["4. Hệ thống: Tạo phòng ban và workflow lõi của ngành cho doanh nghiệp, gh"]
    s5["5. Người dùng: MANAGER thêm các phòng ban còn thiếu và đặt mức nhạy cảm d"]
    s6["6. Người dùng: MANAGER mời đồng nghiệp bằng email và gán vai trò"]
    s7["7. Hệ thống: Tạo tài khoản với mật khẩu ngẫu nhiên, bật cờ phải đổi mật k"]
    s8["8. Người dùng: Với khách hàng dạng tập đoàn, MANAGER xem cây tổ chức và c"]
    s9["9. Người dùng: MANAGER rà cài đặt doanh nghiệp và theo dõi mức dùng so vớ"]
    s1 --> s2
    s2 --> s3
    s3 --> s4
    s4 --> s5
    s5 --> s6
    s6 --> s7
    s7 --> s8
    s8 --> s9
```
## 3. Vai trò và quyền

| Vai trò | Làm được gì trong phân hệ |
|---|---|
| `MANAGER` | Dựng cây tổ chức, tạo phòng ban, chạy bootstrap theo ngành, mời và quản lý người dùng, sửa cài đặt doanh nghiệp, gửi yêu cầu nâng cấp gói |
| `OPERATOR` | Xem cây tổ chức, phòng ban, danh sách người dùng, cài đặt và gói cước; không sửa được người dùng, cài đặt hay gói cước |
| `ANALYST` | Xem cây tổ chức, phòng ban, danh sách người dùng, cài đặt và gói cước |
| `VIEWER` | Xem cây tổ chức, phòng ban, danh sách người dùng, cài đặt và gói cước |
| `Hệ thống` | Giới hạn dữ liệu theo doanh nghiệp bằng RLS, gửi email mời, tính dự báo mức dùng cuối tháng |
## 4. Phân rã chức năng

Cột "Hiện trạng" phản ánh mã nguồn của hệ thống hiện tại, là điểm xuất phát của bản xây lại ([REBUILD-RUST](REBUILD-RUST.md)).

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
## 5. Quy tắc nghiệp vụ

| Mã | Quy tắc | Nguồn |
|---|---|---|
| RULE-ORG-01 | Mỗi doanh nghiệp luôn có ít nhất một MANAGER đang active. Hạ vai trò, tạm ngừng hoặc xoá MANAGER cuối cùng bị từ chối với mã 409 last-manager. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/EnterpriseUserService.java` (đã gỡ, xem commit `20003d49d6e3`) |
| RULE-ORG-02 | Chỉ MANAGER được mời, sửa, xoá người dùng, sửa cài đặt doanh nghiệp và gửi yêu cầu nâng cấp. Các vai trò khác chỉ đọc và nhận 403 khi ghi. | `services/auth-service/src/main/java/com/kaorisystem/auth/controller/EnterpriseSettingsController.java` (đã gỡ, xem commit `20003d49d6e3`) |
| RULE-ORG-03 | Doanh nghiệp của người gọi lấy từ header X-Enterprise-ID do gateway ghi từ JWT, không nhận từ query hay body. Với bootstrap, enterprise_id trên đường dẫn phải trùng header, sai thì 403. | `services/ai-orchestrator/routers/industry_bootstrap.py` |
| RULE-ORG-04 | Email người dùng là duy nhất trong một doanh nghiệp; mời trùng email trả 409 user-already-exists. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/EnterpriseUserService.java` (đã gỡ, xem commit `20003d49d6e3`) |
| RULE-ORG-05 | Khi chuyển doanh nghiệp, phải chỉ định đúng một trong ba nút cha (tập đoàn, mảng kinh doanh, doanh nghiệp cha); nút cha phải cùng workspace, không tạo vòng lặp và chuỗi cha không sâu quá 16 cấp. | `services/ai-orchestrator/routers/corporate_tree.py` |
| RULE-ORG-06 | Không xoá được mảng kinh doanh còn doanh nghiệp đang hoạt động; hệ thống trả 409 kèm số doanh nghiệp còn gắn. | `services/ai-orchestrator/routers/corporate_tree.py` |
| RULE-ORG-07 | Loại phòng ban thuộc một trong bảy giá trị marketing, sales, customer_service, warehouse, hr, finance, custom. Mức nhạy cảm dữ liệu cá nhân thuộc low, normal, high, restricted và mặc định là normal. | `services/ai-orchestrator/routers/workflow_builder.py` |
| RULE-ORG-08 | Mỗi doanh nghiệp chỉ bootstrap theo ngành một lần; gọi lại trả 409 trừ khi truyền force=true, khi đó lần bootstrap cũ bị thay thế. Phòng ban bắt buộc của mẫu ngành không bỏ qua được. | `services/ai-orchestrator/routers/industry_bootstrap.py` |
| RULE-ORG-09 | Mỗi doanh nghiệp chỉ có một yêu cầu nâng cấp đang chờ; gói đích phải có trong subscription_plans và khác gói hiện tại. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/SubscriptionService.java` (đã gỡ, xem commit `20003d49d6e3`) |
| RULE-ORG-10 | Cài đặt đồng ý dùng AI bên ngoài (consent_external_ai) mặc định là tắt; bản ghi cài đặt được tạo với giá trị mặc định ở lần đọc đầu tiên. | `services/auth-service/src/main/java/com/kaorisystem/auth/service/TenantSettingsService.java` (đã gỡ, xem commit `20003d49d6e3`) |
## 6. Dữ liệu

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `enterprises` | 12 | Có | enterprise_id | `business_divisions`, `corporate_groups`, `workspaces` |
| `corporate_groups` | 13 | Có | corporate_group_id | `workspaces` |
| `business_divisions` | 11 | Có | division_id | `corporate_groups` |
| `branches` | 10 | Có | branch_id | `enterprises` |
| `departments` | 11 | Có | department_id | `branches`, `enterprises` |
| `department_role_templates` | 10 | Không | template_id | `enterprises` |
| `tenant_settings` | 8 | Có | enterprise_id | `enterprises` |
| `subscription_change_requests` | 10 | Có | request_id | `enterprise_users`, `enterprises`, `subscription_plans` |
| `industry_templates` | 15 | Không | industry_id | — |
| `industry_department_templates` | 11 | Không | template_id | `industry_templates` |
| `industry_workflow_links` | 7 | Không | link_id | `industry_department_templates`, `industry_templates`, `workflow_templates` |
| `industry_kpi_templates` | 15 | Không | kpi_template_id | `industry_department_templates`, `industry_templates` |
| `industry_data_schema_templates` | 12 | Không | schema_template_id | `industry_department_templates`, `industry_templates` |
| `industry_role_permission_templates` | 8 | Không | permission_template_id | `industry_templates` |
| `enterprise_industry_bootstrap` | 11 | Có | bootstrap_id | `enterprises`, `industry_templates` |
```mermaid
erDiagram
    enterprises ||--o{ branches : ""
    corporate_groups ||--o{ business_divisions : ""
    workspaces ||--o{ corporate_groups : ""
    enterprises ||--o{ department_role_templates : ""
    branches ||--o{ departments : ""
    enterprises ||--o{ departments : ""
    enterprises ||--o{ enterprise_industry_bootstrap : ""
    industry_templates ||--o{ enterprise_industry_bootstrap : ""
    business_divisions ||--o{ enterprises : ""
    corporate_groups ||--o{ enterprises : ""
    workspaces ||--o{ enterprises : ""
    industry_department_templates ||--o{ industry_data_schema_templates : ""
    industry_templates ||--o{ industry_data_schema_templates : ""
    industry_templates ||--o{ industry_department_templates : ""
    industry_department_templates ||--o{ industry_kpi_templates : ""
    industry_templates ||--o{ industry_kpi_templates : ""
    industry_templates ||--o{ industry_role_permission_templates : ""
    industry_department_templates ||--o{ industry_workflow_links : ""
    industry_templates ||--o{ industry_workflow_links : ""
    workflow_templates ||--o{ industry_workflow_links : ""
    enterprise_users ||--o{ subscription_change_requests : ""
    enterprises ||--o{ subscription_change_requests : ""
    subscription_plans ||--o{ subscription_change_requests : ""
    enterprises ||--o{ tenant_settings : ""
```
Chi tiết từng cột: [ENT-ORG](ENT-ORG.md).

## 7. Use case

| Mã | Use case | Tác nhân | Mục tiêu | Yêu cầu |
|---|---|---|---|---|
| UC-ORG-01 | Xem cây tổ chức | MANAGER, OPERATOR, ANALYST, VIEWER | Thấy doanh nghiệp của mình nằm ở đâu trong tập đoàn và gồm những chi nhánh, phòng ban nào | FR-ORG-001, FR-ORG-005 |
| UC-ORG-02 | Chuyển doanh nghiệp trong cây tổ chức | MANAGER | Đặt một công ty con về đúng mảng kinh doanh | FR-ORG-004 |
| UC-ORG-03 | Tạo phòng ban | MANAGER | Có phòng ban để gắn dữ liệu tải lên và workflow | FR-ORG-007, FR-ORG-008 |
| UC-ORG-04 | Mời người dùng | MANAGER | Đồng nghiệp có tài khoản với đúng vai trò | FR-ORG-011 |
| UC-ORG-05 | Đổi vai trò hoặc tạm ngừng người dùng | MANAGER | Quyền của từng người khớp với công việc hiện tại của họ | FR-ORG-010, FR-ORG-012, FR-ORG-013, FR-ORG-015 |
| UC-ORG-06 | Khởi tạo tổ chức theo mẫu ngành | MANAGER | Có sẵn bộ phòng ban và workflow phù hợp với ngành mà không phải dựng từ đầu | FR-ORG-022, FR-ORG-023, FR-ORG-024 |
| UC-ORG-07 | Cập nhật cài đặt doanh nghiệp | MANAGER | Các lựa chọn cấp doanh nghiệp, nhất là việc dùng AI bên ngoài, đúng với chính sách của công ty | FR-ORG-017, FR-ORG-018 |
| UC-ORG-08 | Gửi yêu cầu nâng cấp gói cước | MANAGER | Báo cho Kaori biết doanh nghiệp muốn chuyển sang gói cao hơn | FR-ORG-020, FR-ORG-021 |
Luồng chi tiết của từng use case: [PRD-ORG](PRD-ORG.md).

## 8. Bản đồ màn hình

```mermaid
flowchart LR
    n0["Thương hiệu"]
    n1["Mẫu email thương hiệu"]
    n2["Phòng ban"]
    n3["Workflow của phòng ban"]
    n4["Xem trước bootstrap theo ngành"]
    n5["Cơ cấu tổ chức"]
    n6["Cài đặt doanh nghiệp"]
    n7["Gói cước và hạn mức"]
    n8["Nâng cấp gói cước"]
    n9["Chi tiết người dùng"]
    n10["Mời người dùng"]
    n11["Danh sách người dùng"]
    n0 --> n1
    n2 --> n3
```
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
## 9. Khoảng trống và giải pháp

Những chỗ phân hệ còn thiếu so với yêu cầu, mỗi chỗ kèm giải pháp đề xuất và lát cắt sẽ làm. Sổ đầy đủ: [GAPS](GAPS.md).

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-009 | **Chưa mô hình hoá được doanh nghiệp ở nhiều nước**<br>Pháp nhân chưa có cột quốc gia, tiền tệ hạch toán, nơi lưu dữ liệu. Quyền chỉ có hai mức: một pháp nhân, hoặc quản trị toàn hệ thống. | Cao | Thêm `country_code`, `base_currency`, `locale`, `home_cell` cho pháp nhân; bảng tỉ giá theo ngày. Phiên làm việc mang phạm vi pháp nhân lấy từ quyền đã cấp; policy RLS so với phạm vi đó. Báo cáo hợp nhất chỉ đọc số liệu tổng hợp. | S1 (phạm vi trong token) · S3 (cột và quyền) | Đề xuất | Đã kiểm trong mã |
## 10. Câu hỏi mở

- Sidebar trỏ tới /p2/users và /p2/subscription nhưng hai địa chỉ này không có trang; trang thật là /p2/users/manager và /p2/subscription/quota-screen. Địa chỉ chính thức của hai màn hình này là gì?
- Hai màn hình gói cước /p2 gọi /api/v1/subscription/* chưa tồn tại, trong khi backend phục vụ ở /api/v1/enterprises/me/subscription. Sửa giao diện theo backend hay thêm đường dẫn mới?
- Yêu cầu nâng cấp gói được ghi vào subscription_change_requests nhưng chưa có API nào để nhân viên Kaori duyệt hay đổi gói. Ai xử lý yêu cầu và bằng công cụ nào?
- Phạm vi thương hiệu doanh nghiệp: tài liệu và màn hình nói tới logo tải lên, khẩu hiệu, tên người gửi email và giới hạn theo gói, còn backend chỉ lưu URL logo và màu nhấn. Phần nào thuộc bản phát hành hiện tại?
- Các API tập đoàn, mảng kinh doanh, chuyển doanh nghiệp và tạo phòng ban không kiểm tra vai trò người gọi. Có giới hạn các thao tác ghi này cho MANAGER không?
- Phòng ban tạo rồi không sửa, ngừng hay xoá được; chi nhánh không có API quản lý. Có cần các thao tác này trước khi mở cho khách hàng nhiều chi nhánh?
- GET /enterprises/{enterprise_id}/bootstrap-status và các endpoint workflow-mode có ở ai-orchestrator nhưng gateway không định tuyến. Có cần mở để giao diện biết doanh nghiệp đã bootstrap chưa?
- Màn hình chi tiết người dùng gọi ba endpoint chưa có và nằm ở route tĩnh /p2/users/id-detail. Có làm tiếp màn hình này với route động, hay bỏ?
