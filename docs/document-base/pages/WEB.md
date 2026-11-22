---
code: WEB
title: "Quy ước frontend"
doc_type: spec
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/spec/WEB.md
hash: sha256:904448d8afdc29ca5733839b5d5b76de5d925a04a98dc436645271582b723d16
---

# Quy ước frontend

Quy ước chung cho mọi màn hình. Đặc tả của từng màn hình (SRD) chỉ ghi phần riêng của màn hình đó.

## 1. Hai cổng

| Cổng | Địa chỉ | Khung giao diện | Người dùng |
|---|---|---|---|
| Doanh nghiệp | `/p2/...` | `components/p2/shell` | Người dùng của doanh nghiệp khách hàng |
| Quản trị nền tảng | `/platform/...` | `components/platform/shell` | Nhân viên Kaori |

Đăng nhập doanh nghiệp ở `/login`; đăng nhập quản trị ở `/platform/login`. Giao diện ver 1 đã bị xoá (CR-001); địa chỉ cũ chuyển hướng sang `/p2`.

## 2. Công nghệ

Next.js 16, TypeScript, TanStack Query cho dữ liệu từ máy chủ. Kiểu dữ liệu của API sinh từ đặc tả OpenAPI, không viết tay.

## 3. Gọi API

- Một client duy nhất (`lib/api`); không gọi `fetch` trực tiếp trong component.
- Token đăng nhập gắn tự động; hết hạn thì làm mới một lần rồi thử lại; làm mới thất bại thì xoá phiên và về trang đăng nhập.
- Mọi request ghi dữ liệu gửi `Idempotency-Key` (K-13).
- Mọi request gửi header `traceparent` để nối dấu vết với backend ([ERR-LOG](ERR-LOG.md) mục 7).
- Không bao giờ gửi mã tenant trong request; backend lấy từ token (K-12).

## 4. Hiển thị lỗi

Theo [ERR-LOG](ERR-LOG.md) mục 7: thông báo dịch theo mã lỗi; lỗi của hệ thống hiện kèm mã lỗi để người dùng sao chép; lỗi theo trường gắn vào đúng ô nhập; chỉ tự thử lại khi backend cho biết thử lại được. Nội dung thông báo lấy từ [MSG](MSG.md); quy tắc nhập liệu từ [VR](VR.md).

## 5. Trạng thái của một màn hình

Mỗi màn hình có đủ bốn trạng thái: đang tải, không có dữ liệu (kèm hướng dẫn bước tiếp theo), có dữ liệu, lỗi. Không màn hình nào được trắng trang.

## 6. Ngôn ngữ và định dạng

- Năm ngôn ngữ: Việt, Anh, Nhật, Hàn, Trung. Chuỗi hiển thị nằm trong từ điển, không viết cứng trong component.
- Tiền Việt viết dạng `1.000.000₫`. Ngày giờ theo múi giờ của chi nhánh.
- Không hiện thuật ngữ kỹ thuật ở màn hình của khách (PRN-06).

## 7. Nội dung do AI sinh

Mọi nội dung do AI sinh có nhãn cho biết đó là AI (K-24). Dự đoán hiển thị kèm kết quả kiểm chứng và mức tin cậy; khi chưa kiểm chứng được thì nói rõ (PRN-03).

## 8. Việc dọn dẹp đang chờ

| Việc | Lý do |
|---|---|
| Tách kho đăng nhập của hai cổng | Đăng nhập admin làm tab doanh nghiệp bị đăng xuất (I-01) |
| Xoá khoảng 30 tệp mẫu của cổng quản trị không còn được dùng | Mã chết |
| Nối các màn hình còn là bản dựng tĩnh | Xem cột "Hiện trạng" ở từng SRD; làm theo lát cắt |
| Trang chi tiết động mà một số màn hình liên kết tới nhưng chưa có | Xem [PRD](PRD.md) |
