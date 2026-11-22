---
code: GAPS
title: "Sổ khoảng trống và giải pháp"
doc_type: business
section: 2
order: 65
---
Mỗi chỗ hệ thống còn thiếu so với yêu cầu được ghi một mã GAP, theo cùng một cấu trúc: **hiện trạng** (kèm căn cứ), **tác động**, **giải pháp đề xuất**, **làm ở lát cắt nào**, và **trạng thái**. Không có khoảng trống nào được ghi mà thiếu giải pháp; công cụ từ chối dựng tài liệu nếu thiếu.

Khác với câu hỏi mở ở [[page:BA-REVIEW]]: câu hỏi mở chờ Product Owner trả lời; khoảng trống đã có hướng giải quyết và chờ được làm.

## 1. Tổng hợp

{{macro:gaps summary=1}}

Cột "Căn cứ" ở các bảng dưới cho biết mức chắc chắn của hiện trạng:

| Căn cứ | Nghĩa |
|---|---|
| Đã gặp khi chạy thật | Lỗi đã xảy ra trên hệ thống đang chạy và đã được tái hiện |
| Đã kiểm trong mã | Đã tìm trong mã nguồn và xác nhận |
| Agent báo, chưa kiểm lại | Agent rà mã báo; cần một người hoặc agent rà soát xác nhận trước khi làm |
| Theo tài liệu | Suy ra từ tài liệu và kế hoạch; chưa có trong mã để kiểm |

## 2. Dùng chung cho mọi phân hệ

{{macro:gaps area=CHUNG}}

## 3. Định danh và truy cập

{{macro:gaps module=IDENTITY}}

## 4. Tổ chức doanh nghiệp

{{macro:gaps module=ORG}}

## 5. Dữ liệu và pipeline

{{macro:gaps module=DATA}}

## 6. Phân tích và insight

{{macro:gaps module=ANALYSIS}}

## 7. Trợ lý AI và cửa LLM

{{macro:gaps module=AI}}

## 8. Tài liệu, hợp đồng và phê duyệt

{{macro:gaps module=DOCS}}

## 9. Quy trình

{{macro:gaps module=WORKFLOW}}

## 10. Quyết định, rủi ro, chiến lược

{{macro:gaps module=DECISION}}

## 11. Cách thêm một khoảng trống

1. Thêm một mục vào `docs/source/data/gaps.json` với mã kế tiếp và đủ các trường: `area` (mã phân hệ hoặc `CHUNG`), `title`, `current`, `verified`, `impact`, `solution`, `where`, `related`, `status`.
2. Chạy `kdocs sync`. Khoảng trống hiện ở trang này và ở mục "Khoảng trống và giải pháp" trong FDD của phân hệ.
3. Khi giải pháp đã chạy được, đổi `status` và ghi PR hoặc lát cắt đã làm.
