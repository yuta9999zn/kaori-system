---
code: BA-REVIEW
title: "Rà soát nghiệp vụ và câu hỏi mở"
doc_type: business
section: 2
order: 70
---
Nơi gom những chỗ nghiệp vụ còn chưa rõ, mâu thuẫn giữa tài liệu và mã, và câu hỏi cần Product Owner trả lời. Một câu hỏi được trả lời thì chuyển thành change request hoặc thành sửa đổi ở dữ liệu phân hệ, rồi gỡ khỏi đây.

## 1. Câu hỏi mở theo phân hệ

{{macro:open-questions}}

## 2. Câu hỏi mở cấp dự án

{{macro:raid type=Question}}

## 3. Phát hiện khi chuyển sổ thông báo và quy tắc ràng buộc

| # | Phát hiện | Cần quyết định |
|---|---|---|
| 1 | Mật khẩu, số điện thoại và ngày giờ mỗi thứ được định nghĩa hai lần với giới hạn khác nhau trong tài liệu cũ | Chọn một định nghĩa cho mỗi trường |
| 2 | Một số quy tắc dẫn tới mã thông báo không tồn tại | Bổ sung thông báo hoặc sửa dẫn chiếu |
| 3 | Biểu thức kiểm UUID trong tài liệu cũ chỉ nhận UUIDv4, trái với K-21 (UUIDv7) | Sửa quy tắc để nhận UUIDv7 |
| 4 | Không thông báo nào có bản tiếng Anh trong sổ; bản dịch nằm rải trong mã frontend | Đưa bản dịch về sổ thông báo |
| 5 | Hai mã lỗi của cửa LLM có trong danh mục nhưng mã nguồn không bao giờ phát ra | Bỏ khỏi danh mục hoặc cài đặt |
| 6 | Backend dùng một mã lỗi nghiệp vụ cho trạng thái 503 | Theo [[page:ERR-LOG]], 503 thuộc lớp `unavailable` |

## 4. Khoảng trống so với mục tiêu chuyển đổi số

| # | Khoảng trống | Liên quan |
|---|---|---|
| 1 | Đánh giá mức trưởng thành chưa đối chiếu được với bộ chỉ số DBI | [[page:PRINCIPLES]] mục 2, BR-008 |
| 2 | Chưa có kết nối trực tiếp tới phần mềm kế toán và bán hàng; dữ liệu vào bằng tệp | BR-001 |
| 3 | Vòng "quyết định rồi đo kết quả" mới ghi được quyết định, chưa tự đo kết quả sau đó | PRN-01, BR-004 |
| 4 | Cờ tin cậy của dự đoán chỉ dựa vào khả năng xếp hạng | PRN-03, I-02 |
| 5 | Chưa có cột quốc gia, tiền tệ, nơi lưu dữ liệu cho pháp nhân | PRN-08, [[page:DEPLOY-AWS]] |

## 5. Độ phủ của bộ tài liệu

Nhóm API, bảng và trang chưa được phân hệ nào nhận là dấu hiệu của tính năng chưa có tài liệu nghiệp vụ.

{{macro:coverage kind=tags}}

{{macro:coverage kind=tables}}

{{macro:coverage kind=routes}}
