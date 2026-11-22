---
code: TEST-DEFECT
title: "Quản lý lỗi"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/test/TEST-DEFECT.md
hash: sha256:6f04490577ec498e59e978d549fcfa131a891a8c72dd34cec46d90d1544fb82f
---

# Quản lý lỗi

## 1. Vòng đời một lỗi

```mermaid
stateDiagram-v2
    [*] --> Mới: Phát hiện
    Mới --> Đã_xác_nhận: Tái hiện được
    Mới --> Không_phải_lỗi: Không tái hiện, hoặc đúng thiết kế
    Đã_xác_nhận --> Đang_sửa
    Đang_sửa --> Chờ_kiểm: Có PR kèm kiểm thử tái hiện
    Chờ_kiểm --> Đã_đóng: Kiểm trên dữ liệu thật và màn hình thật
    Chờ_kiểm --> Đang_sửa: Chưa hết
```

## 2. Mức độ

| Mức | Nghĩa | Xử lý |
|---|---|---|
| Chặn | Lộ dữ liệu, mất dữ liệu, không dùng được hệ thống | Dừng mọi việc khác |
| Cao | Một tính năng chính sai kết quả hoặc không dùng được | Trong lát cắt hiện tại |
| Trung bình | Có cách đi vòng | Xếp lịch |
| Thấp | Trình bày, diễn đạt | Gom lại |

## 3. Một báo cáo lỗi gồm

Bước tái hiện; kết quả mong đợi và kết quả thật; mã lỗi và mã dấu vết nếu có ([ERR-LOG](ERR-LOG.md)); môi trường và phiên bản; mức độ.

## 4. Quy tắc sửa

1. Viết kiểm thử tái hiện lỗi và thấy nó đỏ trên mã cũ (TR-05).
2. Tìm gốc rễ trước khi vá; dò xem cùng lỗi có ở chỗ khác không.
3. Mỗi lỗi một PR.
4. Lỗi tìm thấy ngoài phạm vi việc đang làm thì ghi lại và báo, không tự mở rộng phạm vi.

Bước 2 là bài học: lỗi biến phiên rỗng được tìm thấy ở một service, và khi dò thì có ở cả ba.
