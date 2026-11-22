---
code: ROLLOUT
title: "Kế hoạch triển khai theo vòng"
doc_type: runbook
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/ops/ROLLOUT.md
hash: sha256:0f72151777d1071a61f106fb45342ca40792c3c1809de94520ec766afdd396bd
---

# Kế hoạch triển khai theo vòng

Cách đưa một phiên bản tới người dùng mà không làm gián đoạn, và cách chuyển từ hệ thống cũ sang bản xây lại.

## 1. Môi trường

| Môi trường | Mục đích | Dữ liệu |
|---|---|---|
| Máy lập trình | Phát triển | Dữ liệu mẫu |
| Thử nghiệm | Nghiệm thu từng lát cắt | Bản sao đã ẩn danh hoặc dữ liệu mẫu lớn |
| Production | Khách dùng | Dữ liệu thật |

Cả ba chạy cùng một image ([ARCH](ARCH.md) mục 3).

## 2. Một lần phát hành

1. CI đạt: định dạng, phân tích tĩnh, kiểm thử, kiểm thử bất biến, lệnh kiểm của bộ tài liệu.
2. Dựng image, gắn nhãn bằng mã commit.
3. Chạy migration như một bước riêng. Migration phải tương thích với phiên bản đang chạy.
4. Triển khai lên môi trường thử nghiệm; chạy kịch bản nghiệm thu.
5. Triển khai lên production theo cách thay dần: bản mới nhận một phần request, theo dõi tỉ lệ lỗi, rồi nhận toàn bộ.
6. Giữ image trước đó để quay lại. Quay lại là triển khai lại image cũ; vì migration tương thích ngược nên không cần hoàn tác cơ sở dữ liệu.

## 3. Chuyển từ hệ thống cũ sang bản Rust

Mỗi lát cắt ở [REBUILD-RUST](REBUILD-RUST.md) đi qua bốn vòng:

| Vòng | Việc | Điều kiện sang vòng sau |
|---|---|---|
| 1. Song song | Backend Rust chạy ở cổng riêng trên bản sao cơ sở dữ liệu | Kiểm thử hợp đồng API đạt |
| 2. Nội bộ | Frontend của đội trỏ sang backend Rust cho các màn hình của lát cắt | Ca kiểm thử chức năng đạt trên dữ liệu thật |
| 3. Một phần khách | Một workspace thử nghiệm dùng backend Rust | Không có lỗi `internal` trong thời gian theo dõi |
| 4. Toàn bộ | Mọi request của lát cắt đi backend Rust; xoá service cũ | Bộ tài liệu cập nhật |

## 4. Sự cố

| Mức | Dấu hiệu | Phản ứng |
|---|---|---|
| Nghiêm trọng | Lộ dữ liệu giữa tenant; mất dữ liệu; hệ thống ngừng | Dừng triển khai, quay lại bản trước, báo Product Owner ngay; ghi vào sổ sự cố |
| Cao | Một phân hệ không dùng được | Quay lại bản trước nếu do bản mới |
| Trung bình | Lỗi có cách đi vòng | Sửa trong bản kế tiếp |

Mỗi sự cố có bản ghi: điều đã xảy ra, phát hiện bằng cách nào, nguyên nhân gốc, đã sửa gì, kiểm thử nào được thêm để không tái diễn.
