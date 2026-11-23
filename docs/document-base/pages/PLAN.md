---
code: PLAN
title: "Kế hoạch tổng thể"
doc_type: plan
version: 0.4.0
status: in_review
updated: 2026-11-23
source: docs/source/pages/product/PLAN.md
hash: sha256:6e9963a09dfd41679501ae9855ed16eeb691175d82ed6977a9a1b50fda41bb29
---

# Kế hoạch tổng thể

Thứ tự làm từ nay tới khi bản xây lại thay hết hệ thống cũ. Nguyên tắc sắp thứ tự: tài liệu của một lát cắt được duyệt trước khi viết mã của lát đó (CON-007); mỗi lát cắt kết thúc bằng nghiệm thu trên màn hình thật.

## 1. Ba luồng việc song song

| Luồng | Nội dung | Tài liệu |
|---|---|---|
| A. Tài liệu | Hoàn thiện bộ tài liệu, duyệt thành mốc gốc 1.0, chuyển tài liệu cũ vào lưu trữ | [DOC-CONTROL](DOC-CONTROL.md) |
| B. Backend Rust | Tám lát cắt, mỗi lát thay một phần hệ thống cũ | [REBUILD-RUST](REBUILD-RUST.md) |
| C. Frontend | Dọn dẹp, nối màn hình còn là bản dựng tĩnh theo từng lát cắt | [WEB](WEB.md) |

## 2. Các mốc

| Mốc | Điều kiện đạt | Trạng thái |
|---|---|---|
| M0. Ổn định hệ thống cũ | Sửa lỗi cách ly tenant ở việc nền và trang admin; chỉ còn giao diện ver 2 | Đã đạt: PR #457 và #458 gộp ngày 22/11/2026 |
| M1. Bộ tài liệu bản đầu | Đủ các loại tài liệu; công cụ đối chiếu với mã; CI kiểm | Đang làm |
| M2. Mốc gốc tài liệu 1.0 | Product Owner duyệt PRN, BRD, ARCH, INV và FDD của các phân hệ thuộc lát S1 tới S3 | Chưa |
| M3. Nền backend (S0) | Lỗi, log, cấu hình, các cổng, `TenantTx`, bộ kiểm thử bất biến, image chạy trên máy chủ đơn | Đang làm |
| M4. Đăng nhập và quản trị (S1, S2) | `/login` và toàn bộ `/platform` chạy với backend Rust; xoá api-gateway và auth-service | Chưa. api-gateway và auth-service đã xoá ngày 23/11/2026 ([BASE](BASE.md) D11); đăng nhập và quản trị có ở backend Rust, chờ giao diện (B6) |
| M5. Doanh nghiệp và dữ liệu (S3, S4) | Người dùng, tổ chức, pipeline dữ liệu chạy với backend Rust; xoá data-pipeline | Chưa |
| M6. AI, tài liệu, quy trình (S5, S6) | Trợ lý AI, kho tài liệu, quy trình chạy với backend Rust; xoá llm-gateway và notification-service | Chưa |
| M7. Quyết định và tuân thủ (S7) | Xoá ai-orchestrator trừ phần phân tích | Chưa |
| M8. Phân tích (A1–A4) | Bốn lát bắt đầu ngay sau M5; mỗi lát qua phép so tương đương rồi mới tắt phần tương ứng của động cơ cũ ([PLAN-GAPS](PLAN-GAPS.md) mục 2) | Có kế hoạch |
| M9. Lên AWS | Khi có hạ tầng; danh sách việc ở [ARCH](ARCH.md) mục 7 | Chưa |

## 3. Thứ tự duyệt tài liệu

1. [PRINCIPLES](PRINCIPLES.md), [BRD](BRD.md), [INV](INV.md), [ARCH](ARCH.md), [ERR-LOG](ERR-LOG.md).
2. FDD, PRD và SRD của phân hệ IDENTITY, PLATFORM, ORG (phục vụ S1 tới S3).
3. FDD, PRD và SRD của DATA (S4).
4. Các phân hệ còn lại theo thứ tự lát cắt.

## 4. Kế hoạch con

| Mã | Tài liệu | Phiên bản | Trạng thái |
|---|---|---|---|
| [PLAN-GAPS](PLAN-GAPS.md) | Kế hoạch triển khai GAP-020, GAP-022, GAP-031 | 0.4.0 | Đang duyệt |
## 5. Quyết định đã chốt và đang chờ

Quyết định về hạ tầng A1 tới A5 đã chốt (CR-008, [DEPLOY-AWS](DEPLOY-AWS.md) mục 7 và 8). Ba khoảng trống từng chờ quyết định đã có kế hoạch (CR-009, [PLAN-GAPS](PLAN-GAPS.md)). Câu hỏi còn mở ở [BA-REVIEW](BA-REVIEW.md), [RAID](RAID.md) và câu hỏi pháp lý ở [LEGAL](LEGAL.md) mục 4.
