---
code: TEST-NFR
title: "Kiểm thử phi chức năng"
doc_type: test
section: 6
order: 15
parent: TEST
---
| Yêu cầu | Phép thử | Đạt khi |
|---|---|---|
| NFR-003 Scale ngang | Chạy hai và bốn bản của vai `api` sau bộ cân bằng tải, gửi cùng tải | Kết quả như nhau; thông lượng tăng theo số bản |
| NFR-003 Việc nặng | Nạp tệp lớn trong lúc gửi request thường | Thời gian phản hồi của request thường không đổi đáng kể |
| NFR-004 Di động | Cùng image chạy với bộ nối trong bộ nhớ, bộ nối hiện tại | Bộ kiểm thử chức năng đạt ở cả hai |
| NFR-005 Quan sát được | Gây một lỗi, lấy mã lỗi từ phản hồi | Tìm được đúng một dòng log bằng mã đó |
| NFR-013 Khôi phục | Khôi phục từ bản sao lưu vào máy sạch | Hệ thống chạy lại trong thời gian mục tiêu; dữ liệu mất không quá mức mục tiêu |
| Dừng êm | Triển khai bản mới trong lúc có request | Không request nào bị rơi |
| Giới hạn tài nguyên | Chạy vai `worker` với bộ nhớ giới hạn và tệp lớn | Việc thất bại có kiểm soát và được thử lại; tiến trình không bị hệ điều hành dừng |

Ngưỡng cụ thể của từng phép thử được ghi trước khi chạy (TR-04). Mục tiêu khôi phục do Product Owner đặt (quyết định A5 ở [[page:DEPLOY-AWS]]).
