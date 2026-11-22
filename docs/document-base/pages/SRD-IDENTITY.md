---
code: SRD-IDENTITY
title: "Đặc tả màn hình: Định danh và truy cập"
doc_type: srd
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/srd.md + docs/source/data/modules/IDENTITY.json
hash: sha256:0177c7cd2806f002ea9767775fef8ef7d8b2c91476d7f1f6330f168ec19f1c96
---

# Đặc tả màn hình: Định danh và truy cập

| Mục | Nội dung |
|---|---|
| Phân hệ | Định danh và truy cập (IDENTITY) |
| Tài liệu liên quan | [PRD-IDENTITY](PRD-IDENTITY.md) · [WEB](WEB.md) · [MSG](MSG.md) · [VR](VR.md) |

Mỗi mục dưới đây là một màn hình: địa chỉ, ai dùng, để làm gì, đã nối API thật hay còn là bản dựng tĩnh, gọi API nào, phục vụ use case nào. Bảng trường, khung dây và hành vi chi tiết của từng màn hình được bổ sung khi lát cắt tương ứng của bản xây lại bắt đầu; lúc đó màn hình được tách thành tài liệu riêng.

## Danh sách màn hình

| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-IDENTITY-1 | `/login` | Đăng nhập doanh nghiệp | Khách chưa đăng nhập | Đã nối API | 2 |
| SRD-IDENTITY-2 | `/forgot-password` | Quên mật khẩu | Khách chưa đăng nhập | Đã nối API | 1 |
| SRD-IDENTITY-3 | `/reset-password` | Đặt lại mật khẩu | Khách chưa đăng nhập | Đã nối API | 1 |
| SRD-IDENTITY-4 | `/sso-callback` | Hoàn tất đăng nhập SSO | Khách chưa đăng nhập | Đã nối API | 1 |
| SRD-IDENTITY-5 | `/register` | Kích hoạt workspace | Khách chưa đăng nhập | Đã nối API | 1 |
| SRD-IDENTITY-6 | `/p2/authz/rbac` | Phân quyền RBAC | MANAGER | Đã nối API | 4 |
| SRD-IDENTITY-7 | `/p2/authz/custom-role` | Vai trò tuỳ chỉnh | MANAGER | Bản dựng tĩnh | 0 |
| SRD-IDENTITY-8 | `/p2/authz/abac-builder` | Soạn chính sách ABAC | MANAGER | Bản dựng tĩnh | 0 |
| SRD-IDENTITY-9 | `/p2/authz/simulate` | Mô phỏng chính sách ABAC | MANAGER | Bản dựng tĩnh | 0 |
| SRD-IDENTITY-10 | `/p2/authz/audits` | Nhật ký phân quyền | MANAGER | Bản dựng tĩnh | 0 |
## Đặc tả từng màn hình

### SRD-IDENTITY-1 · Đăng nhập doanh nghiệp

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/login` |
| Tác nhân | Khách chưa đăng nhập |
| Mục tiêu | Đăng nhập bằng email và mật khẩu hoặc bắt đầu luồng SSO |
| Hiện trạng | Đã nối API |
| API dùng | `POST /auth/login`<br>`GET /p2/auth/sso/{provider}/start` |
| Use case | UC-IDENTITY-01, UC-IDENTITY-02, UC-IDENTITY-05, UC-IDENTITY-09 |
| Ghi chú | Hiện nút Google và Microsoft; có bộ chọn ngôn ngữ. Chưa xử lý cờ mustChangePassword. Địa chỉ /p2/login và /p2/auth/login được chuyển hướng về đây. |

### SRD-IDENTITY-2 · Quên mật khẩu

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/forgot-password` |
| Tác nhân | Khách chưa đăng nhập |
| Mục tiêu | Yêu cầu email đặt lại mật khẩu |
| Hiện trạng | Đã nối API |
| API dùng | `POST /auth/forgot-password` |
| Use case | UC-IDENTITY-03 |
| Ghi chú | — |

### SRD-IDENTITY-3 · Đặt lại mật khẩu

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/reset-password` |
| Tác nhân | Khách chưa đăng nhập |
| Mục tiêu | Đặt mật khẩu mới bằng token trong liên kết email |
| Hiện trạng | Đã nối API |
| API dùng | `POST /auth/reset-password` |
| Use case | UC-IDENTITY-03 |
| Ghi chú | Dùng chung cho người quên mật khẩu và người được mời. Không xử lý tham số platform=1 trong liên kết mời platform admin. |

### SRD-IDENTITY-4 · Hoàn tất đăng nhập SSO

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/sso-callback` |
| Tác nhân | Khách chưa đăng nhập |
| Mục tiêu | Đổi sso_code lấy JWT rồi vào ứng dụng |
| Hiện trạng | Đã nối API |
| API dùng | `POST /auth/sso/exchange` |
| Use case | UC-IDENTITY-02 |
| Ghi chú | Sau khi thành công, mã nguồn chuyển tới /dashboard (giao diện ver 1), khác với đăng nhập mật khẩu chuyển tới /p2/dashboard. |

### SRD-IDENTITY-5 · Kích hoạt workspace

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/register` |
| Tác nhân | Khách chưa đăng nhập |
| Mục tiêu | Nhập activation key và tạo tài khoản MANAGER đầu tiên |
| Hiện trạng | Đã nối API |
| API dùng | `POST /auth/workspace/activate` |
| Use case | UC-IDENTITY-04, UC-IDENTITY-08 |
| Ghi chú | Hai bước: nhập key, rồi nhập email, mật khẩu, tên. Địa chỉ /onboarding chỉ chuyển hướng về đây. |

### SRD-IDENTITY-6 · Phân quyền RBAC

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/authz/rbac` |
| Tác nhân | MANAGER |
| Mục tiêu | Xem thành viên, mời, đổi vai trò, tạm ngừng, xoá |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/enterprises/users`<br>`POST /api/v1/enterprises/users`<br>`PATCH /api/v1/enterprises/users/{userId}`<br>`DELETE /api/v1/enterprises/users/{userId}` |
| Use case | UC-IDENTITY-06 |
| Ghi chú | Là mục duy nhất của nhóm Phân quyền trên sidebar; bốn màn hình phân quyền còn lại không có trên sidebar vì chưa có backend. |

### SRD-IDENTITY-7 · Vai trò tuỳ chỉnh

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/authz/custom-role` |
| Tác nhân | MANAGER |
| Mục tiêu | Định nghĩa vai trò riêng của doanh nghiệp |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Màn hình khung Phase 2. Component gọi /api/v2/enterprise/authz/custom-roles, endpoint không tồn tại ở backend nên màn hình báo lỗi tải. Không có trên sidebar. |

### SRD-IDENTITY-8 · Soạn chính sách ABAC

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/authz/abac-builder` |
| Tác nhân | MANAGER |
| Mục tiêu | Soạn chính sách theo thuộc tính chủ thể, tài nguyên, hành động |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Màn hình khung Phase 2. Nút lưu gọi /api/v2/enterprise/authz/abac/policies, endpoint không tồn tại ở backend. Không có trên sidebar. |

### SRD-IDENTITY-9 · Mô phỏng chính sách ABAC

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/authz/simulate` |
| Tác nhân | MANAGER |
| Mục tiêu | Thử một yêu cầu truy cập và xem quyết định allow/deny |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Màn hình khung Phase 2 với các mẫu yêu cầu viết cứng. Gọi /api/v2/enterprise/authz/abac/simulate, endpoint không tồn tại ở backend. Không có trên sidebar. |

### SRD-IDENTITY-10 · Nhật ký phân quyền

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/authz/audits` |
| Tác nhân | MANAGER |
| Mục tiêu | Xem và xuất các sự kiện phân quyền |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Màn hình khung Phase 2. Gọi /api/v2/enterprise/authz/audit và /audit/export.csv, endpoint không tồn tại ở backend. Không có trên sidebar. |
