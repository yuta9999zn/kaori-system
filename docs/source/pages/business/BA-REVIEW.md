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

Những chỗ còn thiếu đã có hướng giải quyết được ghi ở [[page:GAPS]], mỗi chỗ một mã, kèm hiện trạng, giải pháp và lát cắt sẽ làm. Ba khoảng trống từng chờ quyết định (GAP-020, GAP-022, GAP-031) đã được quyết và có kế hoạch triển khai ở [[page:PLAN-GAPS]].

{{macro:gaps summary=1}}

## 4. Quyết định về hạ tầng

Năm quyết định A1 tới A5 đã chốt (CR-008, [[page:DEPLOY-AWS]] mục 7 và 8). Câu hỏi pháp lý còn mở ở [[page:LEGAL]] mục 4.

## 5. Độ phủ của bộ tài liệu

Nhóm API, bảng và trang chưa được phân hệ nào nhận là dấu hiệu của tính năng chưa có tài liệu nghiệp vụ.

{{macro:coverage kind=tags}}

{{macro:coverage kind=tables}}

{{macro:coverage kind=routes}}
