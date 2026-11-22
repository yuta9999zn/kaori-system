---
code: SRD-PLATFORM
title: "Đặc tả màn hình: Quản trị nền tảng"
doc_type: srd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/srd.md + docs/source/data/modules/PLATFORM.json
hash: sha256:fadda5cd2279107da6a6382232386d67dc03b29cf5f22594e18517df3b659b61
---

# Đặc tả màn hình: Quản trị nền tảng

| Mục | Nội dung |
|---|---|
| Phân hệ | Quản trị nền tảng (PLATFORM) |
| Tài liệu liên quan | [PRD-PLATFORM](PRD-PLATFORM.md) · [WEB](WEB.md) · [MSG](MSG.md) · [VR](VR.md) |

Mỗi mục dưới đây là một màn hình: địa chỉ, ai dùng, để làm gì, đã nối API thật hay còn là bản dựng tĩnh, gọi API nào, phục vụ use case nào. Bảng trường, khung dây và hành vi chi tiết của từng màn hình được bổ sung khi lát cắt tương ứng của bản xây lại bắt đầu; lúc đó màn hình được tách thành tài liệu riêng.

## Danh sách màn hình

| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-PLATFORM-1 | `/platform/login` | Đăng nhập platform | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-2 | `/platform/login/mfa` | Xác minh MFA khi đăng nhập | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-3 | `/platform` | Bảng điều khiển nền tảng | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-4 | `/platform/workspaces` | Danh sách workspace | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-5 | `/platform/workspaces/new` | Tạo workspace | SUPER_ADMIN | Đã nối API | 1 |
| SRD-PLATFORM-6 | `/platform/workspaces/[id]` | Tổng quan workspace | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-7 | `/platform/workspaces/[id]/edit` | Sửa workspace | SUPER_ADMIN, ADMIN | Đã nối API | 3 |
| SRD-PLATFORM-8 | `/platform/workspaces/[id]/members` | Thành viên workspace | SUPER_ADMIN, ADMIN | Đã nối API | 3 |
| SRD-PLATFORM-9 | `/platform/workspaces/[id]/keys` | Activation key của workspace | SUPER_ADMIN, ADMIN | Đã nối API | 3 |
| SRD-PLATFORM-10 | `/platform/workspaces/[id]/billing` | Billing của workspace | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-11 | `/platform/workspaces/[id]/audit` | Nhật ký audit của workspace | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-12 | `/platform/admins` | Danh sách platform admin | SUPER_ADMIN | Đã nối API | 1 |
| SRD-PLATFORM-13 | `/platform/admins/invite` | Mời platform admin | SUPER_ADMIN | Đã nối API | 1 |
| SRD-PLATFORM-14 | `/platform/admins/[id]` | Chi tiết platform admin | SUPER_ADMIN | Đã nối API | 2 |
| SRD-PLATFORM-15 | `/platform/admins/[id]/reset-password` | Đặt lại mật khẩu admin | SUPER_ADMIN | Đã nối API | 2 |
| SRD-PLATFORM-16 | `/platform/billing/overview` | Tổng quan billing | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-17 | `/platform/billing/quota` | Hạn mức theo doanh nghiệp | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-18 | `/platform/billing/enterprises/[id]` | Billing của một doanh nghiệp | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-19 | `/platform/billing/export` | Xuất CSV billing | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 1 |
| SRD-PLATFORM-20 | `/platform/security/mfa` | Thiết lập MFA | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 2 |
| SRD-PLATFORM-21 | `/platform/security/sessions` | Phiên đăng nhập | SUPER_ADMIN, ADMIN, SUPPORT | Đã nối API | 3 |
| SRD-PLATFORM-22 | `/platform/llm-config` | Tinh chỉnh AI | SUPER_ADMIN, ADMIN | Đã nối API | 2 |
## Đặc tả từng màn hình

### SRD-PLATFORM-1 · Đăng nhập platform

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/login` |
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Đăng nhập bằng email và mật khẩu |
| Hiện trạng | Đã nối API |
| API dùng | `POST /auth/platform/login` |
| Use case | UC-PLATFORM-01 |
| Ghi chú | — |

### SRD-PLATFORM-2 · Xác minh MFA khi đăng nhập

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/login/mfa` |
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Nhập mã TOTP 6 chữ số để hoàn tất đăng nhập |
| Hiện trạng | Đã nối API |
| API dùng | `POST /auth/platform/mfa/verify` |
| Use case | UC-PLATFORM-01 |
| Ghi chú | — |

### SRD-PLATFORM-3 · Bảng điều khiển nền tảng

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform` |
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Xem số liệu tổng hợp của nền tảng |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/stats` |
| Use case | _chưa gắn use case_ |
| Ghi chú | kafka_lag và p95_latency_ms do backend trả là giá trị cố định. |

### SRD-PLATFORM-4 · Danh sách workspace

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/workspaces` |
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Tìm và mở một workspace |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/workspaces` |
| Use case | UC-PLATFORM-04 |
| Ghi chú | — |

### SRD-PLATFORM-5 · Tạo workspace

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/workspaces/new` |
| Tác nhân | SUPER_ADMIN |
| Mục tiêu | Tạo workspace cho khách hàng mới |
| Hiện trạng | Đã nối API |
| API dùng | `POST /api/v1/platform/workspaces` |
| Use case | UC-PLATFORM-03 |
| Ghi chú | Mục sidebar chỉ hiện với SUPER_ADMIN; backend không kiểm tra riêng vai trò này. |

### SRD-PLATFORM-6 · Tổng quan workspace

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/workspaces/[id]` |
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Xem thông tin chung của workspace |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/workspaces/{id}` |
| Use case | UC-PLATFORM-03 |
| Ghi chú | — |

### SRD-PLATFORM-7 · Sửa workspace

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/workspaces/[id]/edit` |
| Tác nhân | SUPER_ADMIN, ADMIN |
| Mục tiêu | Đổi tên, gói cước, trạng thái hoặc ngừng workspace |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/workspaces/{id}`<br>`PATCH /api/v1/platform/workspaces/{id}`<br>`DELETE /api/v1/platform/workspaces/{id}` |
| Use case | UC-PLATFORM-04 |
| Ghi chú | — |

### SRD-PLATFORM-8 · Thành viên workspace

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/workspaces/[id]/members` |
| Tác nhân | SUPER_ADMIN, ADMIN |
| Mục tiêu | Xem, mời và gỡ thành viên |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/workspaces/{id}/members`<br>`POST /api/v1/platform/workspaces/{id}/members`<br>`DELETE /api/v1/platform/workspaces/{id}/members/{userId}` |
| Use case | UC-PLATFORM-05 |
| Ghi chú | Chưa có thao tác đổi vai trò dù backend có PATCH. |

### SRD-PLATFORM-9 · Activation key của workspace

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/workspaces/[id]/keys` |
| Tác nhân | SUPER_ADMIN, ADMIN |
| Mục tiêu | Sinh, xem và thu hồi activation key |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/workspaces/{id}/keys`<br>`POST /api/v1/platform/workspaces/{id}/keys`<br>`DELETE /api/v1/platform/workspaces/{id}/keys/{keyId}` |
| Use case | UC-PLATFORM-03 |
| Ghi chú | — |

### SRD-PLATFORM-10 · Billing của workspace

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/workspaces/[id]/billing` |
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Xem mức dùng và hạn mức của workspace |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/workspaces/{id}/billing` |
| Use case | UC-PLATFORM-07 |
| Ghi chú | — |

### SRD-PLATFORM-11 · Nhật ký audit của workspace

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/workspaces/[id]/audit` |
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Xem các sự kiện thành viên và key |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/workspaces/{id}/audit` |
| Use case | UC-PLATFORM-05 |
| Ghi chú | — |

### SRD-PLATFORM-12 · Danh sách platform admin

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/admins` |
| Tác nhân | SUPER_ADMIN |
| Mục tiêu | Xem các tài khoản admin, vai trò và trạng thái MFA |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/admins` |
| Use case | UC-PLATFORM-06 |
| Ghi chú | — |

### SRD-PLATFORM-13 · Mời platform admin

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/admins/invite` |
| Tác nhân | SUPER_ADMIN |
| Mục tiêu | Tạo tài khoản admin mới và gửi email mời |
| Hiện trạng | Đã nối API |
| API dùng | `POST /api/v1/platform/admins` |
| Use case | UC-PLATFORM-06 |
| Ghi chú | — |

### SRD-PLATFORM-14 · Chi tiết platform admin

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/admins/[id]` |
| Tác nhân | SUPER_ADMIN |
| Mục tiêu | Xem và sửa họ tên, vai trò, trạng thái hoạt động |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/admins/{id}`<br>`PATCH /api/v1/platform/admins/{id}` |
| Use case | UC-PLATFORM-06 |
| Ghi chú | — |

### SRD-PLATFORM-15 · Đặt lại mật khẩu admin

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/admins/[id]/reset-password` |
| Tác nhân | SUPER_ADMIN |
| Mục tiêu | Gửi email đặt lại mật khẩu cho một admin |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/admins/{id}`<br>`POST /api/v1/platform/admins/{id}/reset-password` |
| Use case | UC-PLATFORM-06 |
| Ghi chú | Email được gửi nhưng liên kết trong email chưa có endpoint xử lý token của admin. |

### SRD-PLATFORM-16 · Tổng quan billing

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/billing/overview` |
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Xem số liệu billing tổng hợp của tháng |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/billing/overview` |
| Use case | UC-PLATFORM-07 |
| Ghi chú | Địa chỉ /platform/billing chuyển hướng về đây. |

### SRD-PLATFORM-17 · Hạn mức theo doanh nghiệp

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/billing/quota` |
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Liệt kê và lọc doanh nghiệp theo gói và trạng thái mức dùng |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/billing/quota` |
| Use case | UC-PLATFORM-07 |
| Ghi chú | — |

### SRD-PLATFORM-18 · Billing của một doanh nghiệp

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/billing/enterprises/[id]` |
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Xem chi tiết mức dùng của một doanh nghiệp |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/billing/enterprises/{id}` |
| Use case | UC-PLATFORM-07 |
| Ghi chú | — |

### SRD-PLATFORM-19 · Xuất CSV billing

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/billing/export` |
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Tải tệp CSV billing theo tháng và bộ lọc |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/billing/export` |
| Use case | UC-PLATFORM-07 |
| Ghi chú | — |

### SRD-PLATFORM-20 · Thiết lập MFA

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/security/mfa` |
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Bật MFA TOTP cho tài khoản của mình |
| Hiện trạng | Đã nối API |
| API dùng | `POST /api/v1/platform/security/mfa/enable`<br>`POST /api/v1/platform/security/mfa/verify` |
| Use case | UC-PLATFORM-02 |
| Ghi chú | Địa chỉ /platform/security chuyển hướng về đây. |

### SRD-PLATFORM-21 · Phiên đăng nhập

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/security/sessions` |
| Tác nhân | SUPER_ADMIN, ADMIN, SUPPORT |
| Mục tiêu | Xem và thu hồi phiên đăng nhập của mình |
| Hiện trạng | Đã nối API |
| API dùng | `GET /api/v1/platform/security/sessions`<br>`DELETE /api/v1/platform/security/sessions/{sessionId}`<br>`POST /api/v1/platform/security/sessions/revoke-others` |
| Use case | UC-PLATFORM-08 |
| Ghi chú | — |

### SRD-PLATFORM-22 · Tinh chỉnh AI

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/platform/llm-config` |
| Tác nhân | SUPER_ADMIN, ADMIN |
| Mục tiêu | Xem và sửa tham số AI dùng chung |
| Hiện trạng | Đã nối API |
| API dùng | `GET /platform/llm/config`<br>`PATCH /platform/llm/config/{config_key}` |
| Use case | UC-PLATFORM-09 |
| Ghi chú | Mục sidebar chỉ hiện với SUPER_ADMIN; backend nhận cả ADMIN. |
