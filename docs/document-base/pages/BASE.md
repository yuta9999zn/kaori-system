---
code: BASE
title: "Nền dựng module: vào doanh nghiệp là xây được ngay"
doc_type: plan
version: 0.2.0
status: in_review
updated: 2026-11-23
source: docs/source/pages/architecture/BASE.md
hash: sha256:868329160c1e3367ed1174e1d06a2893dab17daa7cc79d6aadb7ba08e73c3e5a
---

# Nền dựng module: vào doanh nghiệp là xây được ngay

> Yêu cầu của Product Owner ngày 23/11/2026: dữ liệu thử (Kaori Partners từ Kaggle, Đồng Xanh) đã xoá; cần **một nền hoàn chỉnh** để khi bắt đầu triển khai cho một doanh nghiệp thật thì bắt tay xây module được ngay. Trang này là kế hoạch của nền đó (CR-011). Nó thay thứ tự lát cắt ở [REBUILD-RUST](REBUILD-RUST.md) mục 4 cho phần nền; các lát nghiệp vụ S4–S7 trở thành module dựng trên nền.

## 1. "Nền hoàn chỉnh" nghĩa là gì

Nền xong khi đạt cả bốn điều sau, đo được, không phải cảm nhận:

| # | Tiêu chí | Cách đo |
|---|---|---|
| N1 | Đưa một doanh nghiệp thật vào dùng trong **dưới 1 giờ**: tạo workspace, pháp nhân, chi nhánh, phòng ban, người quản lý đầu tiên; người đó nhận lời mời, đặt mật khẩu, đồng ý chính sách, đăng nhập | Chạy kịch bản nghiệm thu trên môi trường sạch, bấm giờ |
| N2 | Dựng một module mới có bảng riêng, quyền riêng, API, màn hình danh sách và chi tiết trong **dưới 1 ngày làm việc** | Sinh khung bằng `tools/new-module`, rồi viết phần nghiệp vụ |
| N3 | Module mới **tự có** cách ly tenant, nhật ký kiểm toán, chống gửi trùng, lỗi RFC 7807, log có `tenant_id`, đặc tả OpenAPI và kiểu TypeScript, mà người viết module không phải nhớ | Kiểm thử bất biến chạy trên module mẫu và trên module sinh ra |
| N4 | Một lệnh dựng cả hệ ở máy lập trình; một image chạy được trên AWS khi có hạ tầng | `docker compose up` và CI build image |

## 2. Vì sao đổi hướng (CR-011)

Kế hoạch cũ chép lại hệ thống Python và Java theo tám lát, lát nào cũng phải bằng tính năng cũ rồi mới tắt service cũ. Cách đó đúng khi có khách đang dùng hệ thống cũ. Nay không còn khách nào: dữ liệu trên hệ thống cũ là dữ liệu thử và đã xoá. Chép lại trước rồi mới phục vụ khách là làm ngược: tốn nhiều tháng cho tính năng chưa ai yêu cầu.

Hướng mới:

1. Dựng **nền** (mục 3) một lần, kỹ.
2. Vào doanh nghiệp nào thì dựng **module** cho đúng nghiệp vụ của họ trên nền, bằng bộ dựng module (mục 5).
3. Hệ thống cũ đóng băng, giữ làm tài liệu tham khảo: thuật toán làm sạch, nhận diện cột, phân tích được đọc lại khi dựng module tương ứng, không chạy song song.

## 3. Nền gồm những gì

| Bước | Việc | Tiêu chí xong |
|---|---|---|
| B1 | Bộ chạy migration trong `kaori-server` và **schema lõi** (mục 4): workspace, pháp nhân, chi nhánh, phòng ban, người dùng, vai trò, phạm vi pháp nhân, chính sách và sự đồng ý, phiên, nhật ký kiểm toán, khoá chống gửi trùng. `TenantTx` nhận **phạm vi pháp nhân** (danh sách), đúng [DEPLOY-AWS](DEPLOY-AWS.md) mục 5.2 | Migration chạy từ DB trống; kiểm thử RLS theo phạm vi trên Postgres thật. **Xong 23/11/2026**: migration 0153, lệnh `kaori-server migrate`, 6 kiểm thử schema lõi (đã thử đột biến) |
| B2 | `kaori-auth`: băm mật khẩu argon2id, đăng nhập, refresh xoay vòng, đăng xuất, MFA TOTP, chặn token chưa đồng ý chính sách ([SRS-CONSENT](SRS-CONSENT.md)). Bộ trích `Auth` trong handler dựng `TenantContext` từ token đã kiểm, không có cách nào khác (GAP-039 mục 1). Quyền kiểm bằng `require(Permission::…)` | Kiểm thử luồng đăng nhập, refresh, token bị thu hồi, token chưa đồng ý |
| B3 | Quản trị nền tảng tối thiểu: lệnh tạo admin đầu tiên, tạo workspace và pháp nhân, mời người quản lý đầu tiên, phát hành phiên bản chính sách | Kịch bản N1 chạy bằng API |
| B4 | Lớp dùng chung cho mọi module: chống gửi trùng (K-13), ghi nhật ký kiểm toán (K-6), phân trang theo con trỏ, phong bì phản hồi, sinh OpenAPI tại `/openapi.json` và kiểu TypeScript | Module mẫu dùng được cả bốn mà không tự viết |
| B5 | **Bộ dựng module**: trait `Module`, sổ đăng ký module trong `kaori-server`, lệnh `tools/new-module <tên>` sinh crate, migration, route CRUD, kiểm thử cách ly, trang tài liệu và trang frontend. Một **module mẫu** chạy trọn từ màn hình tới bảng | Tiêu chí N2, N3 |
| B6 | Frontend nối với nền Rust: đăng nhập, màn hình đồng ý, giữ phiên, menu theo quyền, trang của module mẫu | Kịch bản N1 chạy trên giao diện |
| B7 | Môi trường: `docker compose` cho Postgres, Redis, `kaori-server` hai vai, frontend; dữ liệu khởi tạo chỉ gồm chính sách và admin đầu tiên, không có doanh nghiệp ảo | Tiêu chí N4 |

Ngoài nền, chưa làm: thanh toán và gói cước, SSO, khoá kích hoạt, các module nghiệp vụ. Mỗi thứ là một module khi có khách cần.

## 4. Schema lõi

Hệ thống mới dùng schema mới, bắt đầu từ cơ sở dữ liệu trống. Migration nằm ở `backend/migrations/`, đánh số tiếp từ 0152.

| Bảng | Nội dung | Cách ly |
|---|---|---|
| `workspaces` | Khách hàng ký hợp đồng với Kaori | Quản trị nền tảng |
| `enterprises` | Pháp nhân: `parent_enterprise_id`, `country_code`, `home_cell`, `base_currency`, `locale`, `timezone` | Theo phạm vi pháp nhân |
| `branches`, `departments` | Chi nhánh (có múi giờ, ngôn ngữ), phòng ban (cây) | Theo phạm vi pháp nhân |
| `users` | Danh tính một người: email, băm mật khẩu, trạng thái, MFA | Theo workspace |
| `user_enterprise_grants` | Người dùng được làm việc ở pháp nhân nào, với vai trò gì | Theo phạm vi pháp nhân |
| `platform_admins` | Nhân viên Kaori | Chỉ quản trị nền tảng |
| `policy_documents`, `policy_versions`, `user_policy_consents` | Theo [SRS-CONSENT](SRS-CONSENT.md) mục 4 | Văn bản dùng chung; sự đồng ý chỉ ghi thêm |
| `auth_sessions` | Phiên và refresh token (chỉ lưu băm), xoay vòng theo họ token | Theo người dùng |
| `audit_log` | Ai làm gì, trên dữ liệu nào, kết quả; chỉ ghi thêm (K-6) | Theo phạm vi pháp nhân |
| `idempotency_keys` | Khoá chống gửi trùng và phản hồi đã trả (K-13) | Theo phạm vi pháp nhân |

Chính sách RLS của bảng mới đọc một biến phiên duy nhất: `app.enterprise_scope`, danh sách mã pháp nhân phân cách bằng dấu phẩy, so bằng `enterprise_id = ANY(...)`. Danh sách rỗng hoặc không đặt thì không thấy dòng nào và không ném lỗi, nên bẫy chuỗi rỗng ép kiểu `uuid` của hệ thống cũ không còn chỗ xảy ra.

## 5. Một module trông thế nào

```text
backend/modules/<tên>/
├── Cargo.toml
├── migrations/      bảng của module, có RLS theo phạm vi pháp nhân
├── src/lib.rs       impl Module: tên, quyền, route, việc nền
├── src/routes.rs    handler nhận Auth + TenantTx, trả ApiResult
├── src/repo.rs      câu SQL của module
└── tests/           kiểm thử cách ly và hợp đồng API (sinh sẵn)
docs/source/data/modules/<MÃ>.json   yêu cầu, quy tắc, màn hình (sinh sẵn khung)
frontend/app/(app)/p2/<tên>/          trang danh sách và chi tiết (sinh sẵn khung)
```

Quy tắc của module: chỉ chạm cơ sở dữ liệu qua `TenantTx`; không gọi module khác trực tiếp mà qua trait công khai của module đó; quyền khai báo trong `Module::permissions()` và hiện ra ở trang phân quyền; mọi route ghi dữ liệu có chống gửi trùng và ghi nhật ký kiểm toán do nền làm sẵn.

## 6. Quyết định kèm theo

| Mã | Quyết định | Thay cho | Trạng thái |
|---|---|---|---|
| D1 | Dựng nền và bộ dựng module trước; module nghiệp vụ dựng theo nhu cầu khách | Thứ tự S1–S7 chép lại hệ thống cũ ([REBUILD-RUST](REBUILD-RUST.md) mục 4) | Theo yêu cầu của Product Owner ngày 23/11/2026 |
| D2 | Schema mới từ cơ sở dữ liệu trống; 151 migration cũ vào lưu trữ, không gộp | R4 (gộp thành bản gốc tại MIG-151) | Đề xuất, chờ Product Owner xác nhận |
| D3 | Không chuyển tiếp endpoint phân tích tới động cơ Python cũ; phân tích là module dựng khi khách cần | Một phần CR-009 và GAP-022 | Đề xuất, chờ Product Owner xác nhận |
| D4 | Đăng nhập bằng email, mật khẩu và MFA TOTP trong nền; SSO là module sau | — | Đề xuất |

D2 và D3 hợp lý vì lý do của R4 và CR-009 là không làm gián đoạn khách đang dùng hệ thống cũ; lý do đó không còn.
