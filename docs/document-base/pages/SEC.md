---
code: SEC
title: "An ninh"
doc_type: security
version: 0.5.0
status: in_review
updated: 2026-11-24
source: docs/source/pages/ops/SEC.md
hash: sha256:bd79333cb6635dda4973bbe8257078368f054a3b27d9922b9fe8147020d73c86
---

# An ninh

Cấu hình và quy tắc an ninh của hệ thống. Danh mục lỗ hổng theo lớp tấn công ở [VULN](VULN.md); kiểm thử an ninh ở [TEST-SEC](TEST-SEC.md); phiên bản thư viện và quy trình vá lỗ hổng đã công bố ở [VERSIONS](VERSIONS.md).

## 1. Mô hình tin cậy

| Ranh giới | Tin gì | Không tin gì |
|---|---|---|
| Trình duyệt tới backend | Không gì cả | Mọi dữ liệu gửi lên, kể cả mã tenant, vai trò, mã người dùng |
| Lớp cửa vào tới mã nghiệp vụ | Ngữ cảnh do lớp cửa vào dựng từ token đã kiểm chữ ký | Header do client tự đặt |
| Mã nghiệp vụ tới cơ sở dữ liệu | Chỉ kết nối đã gắn ngữ cảnh tenant | Kết nối trần |
| Hệ thống tới mô hình AI | Không gì cả | Mọi đầu ra của mô hình: được kiểm theo lược đồ, không được tự cấp danh tính hay quyền |
| Hệ thống tới nhà cung cấp ngoài | Chỉ sau khi che dữ liệu cá nhân và có consent | Dữ liệu thô |

## 2. Kiểm soát theo lớp

| Lớp | Kiểm soát | Bất biến |
|---|---|---|
| Danh tính | Token có chữ ký, thời hạn ngắn, làm mới được; xác thực nhiều lớp cho mọi nhân viên Kaori ([BASE](BASE.md) D9); đăng nhập một lần | K-7 |
| Phân quyền | Vai trò, thuộc tính (chi nhánh, phòng ban) và phạm vi pháp nhân | K-12, K-16 |
| Cách ly dữ liệu | RLS trên mọi bảng có dữ liệu tenant; không có đường lấy kết nối trần; đọc xuyên tenant qua tài khoản cơ sở dữ liệu riêng ([BASE](BASE.md) D8) | K-1 |
| Dữ liệu cá nhân | Che trước khi gọi ra ngoài; không ghi vào log; mã hoá trường nhạy cảm bằng khoá riêng của tenant; bí mật xác thực (TOTP) dùng khoá nền tảng ([BASE](BASE.md) D7) | K-5 |
| AI | Mặc định mô hình nội bộ; consent hai tầng; công bố nội dung AI; ghim phiên bản mô hình | K-3, K-4, K-20, K-24 |
| Bí mật | Một kho bí mật; không bí mật trong image, mã, log | K-18 |
| Kiểm toán | Bản ghi chỉ ghi thêm cho quyết định, lượt gọi AI, thao tác quản trị, lần thử truy cập chéo tenant | K-6, K-15 |
| Giao tiếp | Thử lại an toàn (`Idempotency-Key` cho mọi POST nghiệp vụ; `/auth/*` là ngoại lệ có chủ ý vì phản hồi chứa token, xem [BASE](BASE.md) mục 9); lỗi không lộ nội bộ; giới hạn tần suất theo IP ở route xác thực và header bảo mật trên mọi phản hồi ([BASE](BASE.md) mục 9.2); đặc tả công khai không mô tả vùng quản trị | K-13, K-14 |

## 3. Quy tắc cho người và agent viết mã

1. Không nhận mã tenant, mã người dùng hay vai trò từ request, từ tham số của công cụ AI, hay từ đầu ra của mô hình.
2. Không ghép chuỗi để tạo câu SQL; dùng tham số.
3. Không ghi thân request, token, mật khẩu hay dữ liệu cá nhân vào log.
4. Không thêm đường gọi mô hình ngoài cửa LLM.
5. Không đưa bí mật vào repo; có nghi ngờ thì chạy bộ quét bí mật trước khi đẩy.
6. Tệp do người dùng tải lên là dữ liệu không tin cậy: kiểm kiểu, kích thước, và không bao giờ thực thi.
7. Thay đổi chạm xác thực, phân quyền, RLS hay cửa LLM phải có kiểm thử bất biến tương ứng.

## 4. Bài học đã ghi nhận

| Sự cố | Bài học |
|---|---|
| Việc nền và trang quản trị hỏng vì biến phiên rỗng bị ép kiểu, ở ba service chép tay cùng một đoạn | Ngữ cảnh tenant phải được đặt ở một chỗ duy nhất và ép bằng kiểu dữ liệu |
| Lỗi cơ sở dữ liệu hiện ra thành mã 403 rỗng | Mọi lỗi đi qua một kiểu duy nhất; không có đường xử lý lỗi thứ hai |
| Bộ quét bí mật báo nhầm mã băm của tệp sinh ra | Tệp sinh ra không đặt chuỗi ngẫu nhiên dài cạnh từ khoá như key, token |
