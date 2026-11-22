---
code: TEST-REG
title: "Kiểm thử hồi quy và nâng cấp"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/test/TEST-REG.md
hash: sha256:e8c7f5bb2c4e81b551759773aa5df2a28da2e6d7b2171ace0ecca2d40d59dff5
---

# Kiểm thử hồi quy và nâng cấp

## 1. Hồi quy

Toàn bộ kiểm thử tự động chạy trên mỗi PR. Một PR không được gộp khi có kiểm thử đang đạt bị hỏng.

Tập hồi quy thủ công trước mỗi lần phát hành gồm các ca luồng chính của mọi use case thuộc các phân hệ đã chuyển sang backend Rust ([TC](TC.md)).

## 2. Nâng cấp phiên bản

| Thứ được nâng | Phải kiểm |
|---|---|
| Migration | Chạy được trên bản sao dữ liệu production; phiên bản đang chạy vẫn hoạt động sau migration |
| Phiên bản mô hình AI | Toàn bộ [TEST-AI](TEST-AI.md) |
| Thư viện | Bộ kiểm thử đầy đủ; đọc ghi chú thay đổi của thư viện |
| Đặc tả API | Thay đổi chỉ được thêm; bỏ hoặc đổi nghĩa một trường cần change request |

## 3. Tài liệu

Thay đổi ở dữ liệu của một phân hệ làm đổi băm của FDD, PRD, SRD và ca kiểm thử của phân hệ đó. Lệnh `kdocs sync --dry-run` liệt kê đúng những tài liệu bị ảnh hưởng, tức là những ca kiểm thử cần xem lại.
