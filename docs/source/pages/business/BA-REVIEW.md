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

## 3. Khoảng trống đã có giải pháp

Những chỗ còn thiếu đã có hướng giải quyết được ghi ở [[page:GAPS]], mỗi chỗ một mã, kèm hiện trạng, giải pháp và lát cắt sẽ làm. Ba khoảng trống đang chờ quyết định của Product Owner: GAP-020 (ngưỡng tin cậy của dự đoán), GAP-022 (thời điểm xây lại phần phân tích), GAP-031 (chọn một định nghĩa cho các trường bị định nghĩa hai lần).

{{macro:gaps summary=1}}

## 4. Quyết định về hạ tầng đang chờ

Năm quyết định A1 tới A5 ở [[page:DEPLOY-AWS]] mục 7, và các câu hỏi pháp lý ở [[page:LEGAL]] mục 4.

## 5. Độ phủ của bộ tài liệu

Nhóm API, bảng và trang chưa được phân hệ nào nhận là dấu hiệu của tính năng chưa có tài liệu nghiệp vụ.

{{macro:coverage kind=tags}}

{{macro:coverage kind=tables}}

{{macro:coverage kind=routes}}
