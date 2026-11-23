---
code: VULN
title: "Danh mục lỗ hổng theo lớp tấn công"
doc_type: security
version: 0.2.0
status: in_review
updated: 2026-11-24
source: docs/source/pages/ops/VULN.md
hash: sha256:ca0bd6f92e0737a1b7582340cf060fe8c5caf1714c5b2f827d20c3e6c32c919d
---

# Danh mục lỗ hổng theo lớp tấn công

Mỗi lớp nêu cách tấn công, kiểm soát hiện có, và phần phải dựng vào nền của bản xây lại. Đọc trước khi viết mã chạm xác thực, quyền, tệp tải lên, đầu ra của AI hay cấu hình cửa vào.

| Mã | Lớp | Cách tấn công | Kiểm soát | Dựng vào nền |
|---|---|---|---|---|
| VC-01 | Đọc dữ liệu tenant khác | Đổi mã trên địa chỉ hoặc trong thân request | RLS; tenant chỉ lấy từ token | `TenantTx` là đường duy nhất tới dữ liệu |
| VC-02 | Leo quyền qua header | Tự đặt header vai trò hoặc tenant | Lớp cửa vào bỏ header do client gửi rồi tự đặt lại | Ngữ cảnh là kiểu dữ liệu, không phải header |
| VC-03 | Chiếm phiên | Dùng lại token bị lộ | Thời hạn ngắn; thu hồi phiên; xác thực nhiều lớp cho quản trị | Kho phiên cho cổng quản trị |
| VC-04 | Tiêm lệnh vào AI | Chèn chỉ dẫn vào tài liệu hoặc dữ liệu để AI làm theo | Đầu ra được kiểm theo lược đồ; công cụ AI không nhận danh tính từ tham số | `ToolContext` tách khỏi tham số của mô hình |
| VC-05 | Rò dữ liệu cá nhân ra nhà cung cấp | Gửi dữ liệu thô tới mô hình ngoài | Che trước khi gửi; consent hai tầng; OCR và embedding chỉ chạy nội bộ | Chỉ một crate có quyền gọi ra ngoài |
| VC-06 | Rò dữ liệu qua log và lỗi | Thông điệp lỗi chứa câu SQL, đường dẫn, bí mật | Nguyên nhân gốc chỉ vào log; bộ ghi log che thông tin nhạy cảm | Đã có ở lát S0 |
| VC-07 | Tệp tải lên độc hại | Tệp quá lớn, sai kiểu, bảng tính chứa công thức | Giới hạn kích thước; kiểm kiểu; không thực thi; xử lý ở vai `worker` | Hàng đợi và giới hạn tài nguyên cho `worker` |
| VC-08 | Tiêm SQL | Chuỗi nhập đi thẳng vào câu SQL | Tham số hoá | Câu SQL được kiểm lúc biên dịch |
| VC-09 | Gửi lại request | Gửi lặp một lệnh ghi | Idempotency-Key | Tham số bắt buộc của handler ghi dữ liệu |
| VC-10 | Lạm dụng tài nguyên | Gọi dồn dập, dùng hết hạn mức AI | Giới hạn tần suất; hạn mức theo tenant | Lớp cửa vào và `Cache` |
| VC-11 | Chèn nội dung vào log | Ký tự xuống dòng trong mã yêu cầu hoặc header | Chỉ nhận mã yêu cầu đúng khuôn; log là JSON | Đã có ở lát S0 |
| VC-12 | Lộ bí mật trong repo | Đưa nhầm khoá vào commit | Bộ quét bí mật trong CI | Giữ nguyên |
| VC-13 | Bỏ qua giám sát của con người | Chạy thẳng bước có tác động không đảo ngược | Cổng duyệt trong bộ chạy quy trình | `SideEffectClass` bắt buộc ở mỗi node |

## Khoảng trống đã biết

| Khoảng trống | Ghi chú |
|---|---|
| Chưa có kiểm thử xâm nhập do bên độc lập thực hiện | Cần trước khi có khách production |
| Giới hạn tần suất đăng nhập đếm trong bộ nhớ từng tiến trình (VC-10): chạy N bản thì ngưỡng gấp N, đặt lại khi triển khai | Chuyển sang cổng `Cache` (Redis) trước khi chạy nhiều bản ở production ([BASE](BASE.md) mục 9.2) |
| Kẻ biết email khoá tạm được tài khoản người khác (khoá sau 5 lần sai) | Cần khoá theo cặp IP và tài khoản hoặc khoá tăng dần ([BASE](BASE.md) mục 7) |
| Chưa có quy trình ứng phó sự cố an ninh bằng văn bản | Bổ sung vào [ROLLOUT](ROLLOUT.md) |
| Xác thực nhiều lớp cho người dùng doanh nghiệp là tuỳ chọn | Product Owner quyết định có bắt buộc với vai `MANAGER` không |
