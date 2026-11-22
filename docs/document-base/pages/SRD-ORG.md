---
code: SRD-ORG
title: "Đặc tả màn hình: Tổ chức doanh nghiệp"
doc_type: srd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/srd.md + docs/source/data/modules/ORG.json
hash: sha256:9ee867ae7116e010d9bc42b75366e58823362dd4744074e605cb4353dbf78526
---

# Đặc tả màn hình: Tổ chức doanh nghiệp

| Mục | Nội dung |
|---|---|
| Phân hệ | Tổ chức doanh nghiệp (ORG) |
| Tài liệu liên quan | [PRD-ORG](PRD-ORG.md) · [WEB](WEB.md) · [MSG](MSG.md) · [VR](VR.md) |

Mỗi mục dưới đây là một màn hình: địa chỉ, ai dùng, để làm gì, đã nối API thật hay còn là bản dựng tĩnh, gọi API nào, phục vụ use case nào. Bảng trường, khung dây và hành vi chi tiết của từng màn hình được bổ sung khi lát cắt tương ứng của bản xây lại bắt đầu; lúc đó màn hình được tách thành tài liệu riêng.

## Danh sách màn hình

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
## Đặc tả từng màn hình

### SRD-ORG-1 · Cơ cấu tổ chức

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/org-tree` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem cây tập đoàn, mảng kinh doanh, doanh nghiệp và chuyển doanh nghiệp sang mảng khác |
| Hiện trạng | Đã nối API |
| API dùng | `GET /corporate-tree/nested`<br>`GET /enterprises/{enterprise_id}/org-detail`<br>`PUT /enterprises/{enterprise_id}/parent` |
| Use case | UC-ORG-01, UC-ORG-02 |
| Ghi chú | Chuyển doanh nghiệp bằng ô chọn, chưa có kéo thả. Chưa có biểu mẫu tạo tập đoàn hay mảng kinh doanh. |

### SRD-ORG-2 · Phòng ban

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/departments` |
| Tác nhân | MANAGER |
| Mục tiêu | Liệt kê và tạo phòng ban của doanh nghiệp |
| Hiện trạng | Đã nối API |
| API dùng | `GET /departments`<br>`POST /departments` |
| Use case | UC-ORG-03 |
| Ghi chú | — |

### SRD-ORG-3 · Workflow của phòng ban

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/departments/[deptId]/workflows` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem thông tin phòng ban và các workflow thuộc phòng ban |
| Hiện trạng | Đã nối API |
| API dùng | `GET /departments/{department_id}`<br>`GET /workflows`<br>`GET /workflow-cross-links` |
| Use case | UC-ORG-01 |
| Ghi chú | Nội dung chính là workflow; liệt kê ở đây vì route nằm dưới /p2/departments. |

### SRD-ORG-4 · Danh sách người dùng

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/users/manager` |
| Tác nhân | MANAGER |
| Mục tiêu | Tìm, lọc, đổi vai trò, tạm ngừng, xoá người dùng |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/enterprises/users`<br>`PATCH /api/v1/enterprises/users/{userId}`<br>`DELETE /api/v1/enterprises/users/{userId}` |
| Use case | UC-ORG-05 |
| Ghi chú | Sidebar trỏ tới /p2/users, địa chỉ đó không có trang. Nút xuất danh sách chưa có xử lý. |

### SRD-ORG-5 · Mời người dùng

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/users/invite` |
| Tác nhân | MANAGER |
| Mục tiêu | Mời một hoặc nhiều người bằng email và vai trò |
| Hiện trạng | Đã nối API |
| API dùng | `POST /api/v1/enterprises/users` |
| Use case | UC-ORG-04 |
| Ghi chú | Giao diện gửi thêm trường welcome_message nhưng backend không dùng trường này. |

### SRD-ORG-6 · Chi tiết người dùng

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/users/id-detail` |
| Tác nhân | MANAGER |
| Mục tiêu | Xem hồ sơ và lịch sử hoạt động của một người dùng |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Route tĩnh tên id-detail, không phải route động. Component gọi GET /api/v1/enterprises/users/{id}, /activity và POST /reset-password, cả ba không tồn tại ở backend nên màn hình báo lỗi tải. |

### SRD-ORG-7 · Thương hiệu

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/branding` |
| Tác nhân | MANAGER |
| Mục tiêu | Đặt logo, màu, khẩu hiệu và tên người gửi email |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component gọi /api/v1/me, /api/v1/branding và /api/v1/branding/logo, không tồn tại ở backend nên màn hình báo lỗi tải. Backend chỉ lưu URL logo và màu nhấn qua PATCH /api/v1/enterprises/me/settings. |

### SRD-ORG-8 · Mẫu email thương hiệu

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/branding/email` |
| Tác nhân | MANAGER |
| Mục tiêu | Sửa mẫu email và gửi thử |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Danh sách mẫu viết cứng trong component. Nút gửi thử gọi /api/v2/enterprise/branding/email/test, không tồn tại ở backend. |

### SRD-ORG-9 · Gói cước và hạn mức

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/subscription/quota-screen` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem gói hiện tại, mức dùng tháng này và lịch sử |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | UC-ORG-08 |
| Ghi chú | Component gọi /api/v1/subscription/current, /quota, /history, không tồn tại ở backend; endpoint thật là GET /api/v1/enterprises/me/subscription. Sidebar trỏ tới /p2/subscription, địa chỉ đó không có trang. |

### SRD-ORG-10 · Nâng cấp gói cước

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/subscription/upgrade` |
| Tác nhân | MANAGER |
| Mục tiêu | So sánh các gói và gửi yêu cầu nâng cấp |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | UC-ORG-08 |
| Ghi chú | Bảng giá các gói viết cứng trong component. Component gọi /api/v1/subscription/current, /upgrade-eligibility, /upgrade, không tồn tại ở backend; endpoint thật là POST /api/v1/enterprises/me/subscription/upgrade. |

### SRD-ORG-11 · Xem trước bootstrap theo ngành

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/onboarding/bootstrap-preview` |
| Tác nhân | MANAGER |
| Mục tiêu | Xem phòng ban, workflow sẽ được tạo từ mẫu ngành rồi áp dụng |
| Hiện trạng | Đã nối API |
| API dùng | `GET /industries/{industry_id}`<br>`POST /enterprises/{enterprise_id}/bootstrap-from-industry` |
| Use case | UC-ORG-06 |
| Ghi chú | Mở từ thư viện mẫu ngành với tham số industry_id; không có trên sidebar. |

### SRD-ORG-12 · Cài đặt doanh nghiệp

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/settings` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem và sửa cài đặt cấp doanh nghiệp |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/enterprises/me/settings`<br>`PATCH /api/v1/enterprises/me/settings` |
| Use case | UC-ORG-07 |
| Ghi chú | Route ghi theo quy ước đã chuyển sang /p2/settings; trong cây mã nguồn hiện tại trang vẫn nằm ở frontend/app/(app)/settings/page.tsx (địa chỉ /settings) và sidebar vẫn trỏ /settings. |
