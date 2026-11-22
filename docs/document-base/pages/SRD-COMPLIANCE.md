---
code: SRD-COMPLIANCE
title: "Đặc tả màn hình: Tuân thủ và kiểm toán"
doc_type: srd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/srd.md + docs/source/data/modules/COMPLIANCE.json
hash: sha256:4d269ca717bcbef4faf411b4e43fcc2e07de6bb2f01cae4cc52fac4215a7da0d
---

# Đặc tả màn hình: Tuân thủ và kiểm toán

| Mục | Nội dung |
|---|---|
| Phân hệ | Tuân thủ và kiểm toán (COMPLIANCE) |
| Tài liệu liên quan | [PRD-COMPLIANCE](PRD-COMPLIANCE.md) · [WEB](WEB.md) · [MSG](MSG.md) · [VR](VR.md) |

Mỗi mục dưới đây là một màn hình: địa chỉ, ai dùng, để làm gì, đã nối API thật hay còn là bản dựng tĩnh, gọi API nào, phục vụ use case nào. Bảng trường, khung dây và hành vi chi tiết của từng màn hình được bổ sung khi lát cắt tương ứng của bản xây lại bắt đầu; lúc đó màn hình được tách thành tài liệu riêng.

## Danh sách màn hình

| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-COMPLIANCE-1 | `/p2/compliance` | Tuân thủ EU AI Act | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 2 |
| SRD-COMPLIANCE-2 | `/p2/authz/audits` | Nhật ký phân quyền | MANAGER | Bản dựng tĩnh | 0 |
## Đặc tả từng màn hình

### SRD-COMPLIANCE-1 · Tuân thủ EU AI Act

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/compliance` |
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Xem bốn mức rủi ro, phân loại một AI-use mới và xem sổ đăng ký AI-use của tenant kèm kiểm soát bắt buộc. |
| Hiện trạng | Đã nối API |
| API dùng | `GET /compliance/ai-uses/register`<br>`POST /compliance/ai-uses` |
| Use case | UC-COMPLIANCE-01, UC-COMPLIANCE-02, UC-COMPLIANCE-03 |
| Ghi chú | Trang frontend/app/(app)/p2/compliance/page.tsx qua hook frontend/lib/hooks/use-compliance.ts. Chưa có tab model card và sổ sự cố dù backend đã có. |

### SRD-COMPLIANCE-2 · Nhật ký phân quyền

| Mục | Nội dung |
|---|---|
| Địa chỉ | `/p2/authz/audits` |
| Tác nhân | MANAGER |
| Mục tiêu | Xem và xuất các sự kiện phân quyền RBAC/ABAC. |
| Hiện trạng | Bản dựng tĩnh |
| API dùng | — |
| Use case | _chưa gắn use case_ |
| Ghi chú | Component 72-authz-audits.tsx gọi /api/v2/enterprise/authz/audit — endpoint chưa tồn tại ở backend nên màn hình chỉ hiển thị lỗi. Đã ẩn khỏi sidebar. |
