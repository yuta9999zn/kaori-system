---
code: TC-ORG
title: "Ca kiểm thử: Tổ chức doanh nghiệp"
doc_type: test
version: 0.2.0
status: in_review
updated: 2026-11-24
source: docs/source/templates/tc.md + docs/source/data/modules/ORG.json
hash: sha256:a721cf553183bf8f1e1397b0627f686d860420a2ff782f28e4c25d933825b59b
---

# Ca kiểm thử: Tổ chức doanh nghiệp

| Mục | Nội dung |
|---|---|
| Phân hệ | Tổ chức doanh nghiệp (ORG) |
| Tài liệu liên quan | [TEST](TEST.md) · [PRD-ORG](PRD-ORG.md) · [RTM](RTM.md) |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

### UC-ORG-01 · Xem cơ cấu pháp nhân

Điều kiện trước: Người dùng đã đăng nhập; nhân viên Kaori đã dựng cơ cấu (UC-PLATFORM-03)

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ORG-01-MAIN | Luồng chính | Giao diện lấy các pháp nhân được cấp quyền từ GET /api/v1/auth/me → Người dùng chọn một pháp nhân → Giao diện lấy chi nhánh và phòng ban của pháp nhân (GET /api/v1/org/branches, /api/v1/org/departments; chưa có, T-03) → Giao diện hiện cây phòng ban theo chi nhánh | Không thay đổi dữ liệu |
| TC-ORG-01-AF01 | Luồng phụ | Người dùng chỉ có quyền ở một pháp nhân | giao diện mở thẳng pháp nhân đó |
| TC-ORG-01-EX01 | Ngoại lệ | Pháp nhân ngoài phạm vi | 404 ENTERPRISE.NOT_FOUND |

### UC-ORG-04 · Mời người dùng

Điều kiện trước: MANAGER có quyền ở cả pháp nhân đích

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ORG-04-MAIN | Luồng chính | MANAGER nhập email, tên hiển thị, chọn vai và có thể chọn pháp nhân, chi nhánh, phòng ban → Giao diện gọi POST /api/v1/org/invitations kèm Idempotency-Key → Hệ thống kiểm quyền ở pháp nhân đích, kiểm chi nhánh và phòng ban, tạo tài khoản chờ nếu email mới, cấp quyền → Hệ thống trả token lời mời một lần → Giao diện hiện token một lần để MANAGER chuyển cho người được mời (T-18) | Người được mời có quyền ở pháp nhân; email mới có tài khoản chờ và một token lời mời sống 7 ngày; nhật ký có org.user_invite |
| TC-ORG-04-AF01 | Luồng phụ | Email đã có tài khoản trong workspace | chỉ cấp thêm quyền, không có token |
| TC-ORG-04-AF02 | Luồng phụ | Gửi lại cùng Idempotency-Key | 409 IDEMPOTENCY.ALREADY_DONE vì phản hồi chứa token không được lưu |
| TC-ORG-04-EX01 | Ngoại lệ | Email thuộc workspace khác | 409 USER.EMAIL_UNAVAILABLE |
| TC-ORG-04-EX02 | Ngoại lệ | Người đó đã có quyền ở pháp nhân này | 409 ORG.ALREADY_GRANTED |
| TC-ORG-04-EX03 | Ngoại lệ | Chi nhánh hoặc phòng ban không khớp | 422 ORG.BRANCH_MISMATCH hoặc ORG.DEPARTMENT_MISMATCH |
| TC-ORG-04-EX04 | Ngoại lệ | Quyền của MANAGER giới hạn ở chi nhánh | 403 ORG.SCOPE_LIMITED |
| TC-ORG-04-EX05 | Ngoại lệ | Email sai định dạng hoặc tên rỗng | 422 VALIDATION.INVALID_FIELD |
| TC-ORG-04-EX06 | Ngoại lệ | Người gọi không phải MANAGER | 403 AUTH.PERMISSION_DENIED |
| TC-ORG-04-EX07 | Ngoại lệ | Pháp nhân đích ngoài phạm vi hoặc không hoạt động | 404 ENTERPRISE.NOT_FOUND |
| TC-ORG-04-EX08 | Ngoại lệ | Thiếu Idempotency-Key | 400 IDEMPOTENCY.KEY_REQUIRED |

### UC-ORG-05 · Thu hồi quyền hoặc đổi vai người dùng

Điều kiện trước: MANAGER có quyền ở cả pháp nhân

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ORG-05-MAIN | Luồng chính | MANAGER chọn người và bấm thu hồi quyền → Giao diện gọi DELETE /api/v1/org/users/{user}/grants/{enterprise} → Hệ thống khoá các quyền MANAGER của pháp nhân, kiểm người quản lý cuối cùng, thu hồi quyền → Giao diện tải lại danh sách | Quyền ở pháp nhân bị thu hồi; token của người đó nhận AUTH.TOKEN_STALE; nhật ký có org.grant_revoke |
| TC-ORG-05-AF01 | Luồng phụ | Đổi vai | thu hồi rồi mời lại cùng email với vai mới, cho tới khi có T-06 |
| TC-ORG-05-EX01 | Ngoại lệ | Người quản lý cuối cùng đang hoạt động | 409 ORG.LAST_MANAGER |
| TC-ORG-05-EX02 | Ngoại lệ | Người đó không có quyền ở pháp nhân | 404 ORG.GRANT_NOT_FOUND |
| TC-ORG-05-EX03 | Ngoại lệ | Người gọi không phải MANAGER | 403 AUTH.PERMISSION_DENIED |
| TC-ORG-05-EX04 | Ngoại lệ | Quyền của MANAGER giới hạn ở chi nhánh hoặc phòng ban | 403 ORG.SCOPE_LIMITED |
| TC-ORG-05-EX05 | Ngoại lệ | Pháp nhân ngoài phạm vi | 404 ENTERPRISE.NOT_FOUND |

### UC-ORG-09 · Xem danh sách người dùng

Điều kiện trước: MANAGER có quyền ở cả pháp nhân đang làm việc

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ORG-09-MAIN | Luồng chính | Giao diện gọi GET /api/v1/org/users → Hệ thống trả trang đầu, xếp theo tên, kèm meta.next_cursor → MANAGER cuộn để tải trang kế bằng cursor | Không thay đổi dữ liệu |
| TC-ORG-09-EX01 | Ngoại lệ | Người gọi không phải MANAGER | 403 AUTH.PERMISSION_DENIED |
| TC-ORG-09-EX02 | Ngoại lệ | Quyền của MANAGER giới hạn ở chi nhánh hoặc phòng ban | 403 ORG.SCOPE_LIMITED |
| TC-ORG-09-EX03 | Ngoại lệ | Con trỏ hỏng | 422 PAGE.CURSOR_INVALID |

### UC-ORG-10 · Nhận doanh nghiệp từ Kaori

Điều kiện trước: Nhân viên Kaori đã tạo workspace, pháp nhân, chi nhánh, phòng ban và mời người quản lý đầu tiên (UC-PLATFORM-03, UC-PLATFORM-05)

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ORG-10-MAIN | Luồng chính | MANAGER nhận lời mời, đặt mật khẩu và đồng ý chính sách (UC-IDENTITY-04, UC-IDENTITY-08) → MANAGER bật MFA (UC-IDENTITY-10) → MANAGER xem cơ cấu đã có (UC-ORG-01) → MANAGER mời các thành viên (UC-ORG-04) | MANAGER đã kích hoạt tài khoản, đã đồng ý chính sách, đã mời ít nhất một thành viên |
| TC-ORG-10-AF01 | Luồng phụ | Cơ cấu cần sửa | MANAGER liên hệ nhân viên Kaori; quản lý chưa tự sửa được (D13) |
| TC-ORG-10-EX01 | Ngoại lệ | Lời mời quá 7 ngày | 404 AUTH.INVITATION_INVALID; nhân viên Kaori phát lại lời mời |

### UC-ORG-11 · Xem quyền của vai mình

Điều kiện trước: Người dùng doanh nghiệp đã đăng nhập

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-ORG-11-MAIN | Luồng chính | Giao diện gọi GET /api/v1/org/permissions → Hệ thống trả quyền của nền và của mọi module kèm cờ granted theo vai của người gọi → Giao diện ẩn mục không có quyền; backend vẫn kiểm quyền ở mọi route | Không thay đổi dữ liệu |
| TC-ORG-11-EX01 | Ngoại lệ | Nhân viên Kaori gọi | 403 AUTH.WRONG_PORTAL |
