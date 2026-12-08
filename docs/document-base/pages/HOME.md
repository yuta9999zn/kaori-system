---
code: HOME
title: "Bộ tài liệu Kaori"
doc_type: home
version: 0.6.0
status: in_review
updated: 2026-11-23
source: docs/source/pages/HOME.md
hash: sha256:9b53ff81751cd0a52e2a2f4be7c692bdfacba6f98dcf9081ac14562c49615396
---

# Bộ tài liệu Kaori

Kaori là SaaS B2B dùng AI biến dữ liệu kinh doanh thành quyết định cho doanh nghiệp, không cần data engineer. Bộ tài liệu này là **nguồn sự thật duy nhất** của dự án: sản phẩm, nghiệp vụ, kiến trúc, hợp đồng API, vận hành.

> Tài liệu viết bằng tiếng Việt, giữ thuật ngữ kỹ thuật tiếng Anh. Rê chuột lên thuật ngữ có gạch chấm bên dưới để xem tên đầy đủ và nghĩa. Toàn bộ thuật ngữ nằm ở [GLOSSARY](GLOSSARY.md).

## Bắt đầu từ đâu

| Anh/chị cần | Đọc |
|---|---|
| Kaori là gì, giúp doanh nghiệp chuyển đổi số thế nào | [PRINCIPLES](PRINCIPLES.md) |
| Xu hướng chuyển đổi số tới 2030 và 2045; BRD được đo với xu hướng thế nào | [TRENDS](TRENDS.md) |
| Yêu cầu nghiệp vụ, phạm vi, các bên liên quan | [BRD](BRD.md) |
| Căn cứ pháp lý về dữ liệu; đồng ý chính sách khi đăng ký | [LEGAL](LEGAL.md), [SRS-CONSENT](SRS-CONSENT.md) |
| Làm gì trước, làm gì sau | [PLAN](PLAN.md) |
| Một phân hệ làm gì: quy trình, tính năng, quy tắc, dữ liệu | [FDD](FDD.md) |
| Người dùng làm gì qua màn hình nào | [PRD](PRD.md), [UC](UC.md) |
| Yêu cầu nào đã có use case, màn hình và ca kiểm thử | [RTM](RTM.md) |
| Hệ thống còn thiếu gì, giải pháp là gì, làm ở đâu | [GAPS](GAPS.md) |
| Chỗ nào nghiệp vụ còn chưa rõ | [BA-REVIEW](BA-REVIEW.md) |
| Kiến trúc để sau này lên cloud nhanh | [ARCH](ARCH.md) |
| Kế hoạch xây lại hệ thống bằng Rust và Next.js | [REBUILD-RUST](REBUILD-RUST.md) |
| Nền dựng module: vào doanh nghiệp là xây được ngay | [BASE](BASE.md) |
| Đưa lên AWS, scale, doanh nghiệp nhiều pháp nhân ở nhiều nước | [DEPLOY-AWS](DEPLOY-AWS.md) |
| Hệ thống xử lý exception và ghi log thế nào | [ERR-LOG](ERR-LOG.md) |
| Kiểm thử, an ninh, triển khai | [TEST](TEST.md), [SEC](SEC.md), [ROLLOUT](ROLLOUT.md) |
| Hiểu bộ tài liệu vận hành thế nào, sửa ở đâu | [DOC-CONTROL](DOC-CONTROL.md) |
| Những điều không bao giờ được phá | [INV](INV.md) |
| Vì sao kiến trúc như hiện nay | [ADR](ADR.md) |
| API có những gì | [API](API.md) |
| Cơ sở dữ liệu đã thay đổi qua những bước nào | [MIG](MIG.md) |
| Tham số cấu hình chỉnh được | [KNOB](KNOB.md) |
| Một thuật ngữ nghĩa là gì | [GLOSSARY](GLOSSARY.md) |
| Ai đã đổi gì trong tài liệu | [HISTORY](HISTORY.md) |

## Quy mô hiện tại

| Hạng mục | Số lượng |
|---|---|
| Tài liệu | 173 |
| Bất biến (K) | 26 |
| Thuật ngữ có chú giải | 164 |
| Migration | 148 |
| Endpoint API | 322 |
| Knob cấu hình | 69 |
| Mục trong sổ phiên bản | 225 |
## Hiện trạng theo phân hệ

| Phân hệ | Tên | Yêu cầu: Đã có | Yêu cầu: Một phần | Yêu cầu: Chưa có | Yêu cầu: Hoãn | Màn hình: đã nối API | Nối một phần | Bản dựng tĩnh |
|---|---|---|---|---|---|---|---|---|
| [FDD-IDENTITY](FDD-IDENTITY.md) | Định danh và truy cập | 13 | 12 | 10 | 8 | 0 | 0 | 0 |
| [FDD-ORG](FDD-ORG.md) | Tổ chức doanh nghiệp | 1 | 8 | 6 | 16 | 0 | 0 | 0 |
| [FDD-DATA](FDD-DATA.md) | Dữ liệu và pipeline | 19 | 3 | 3 | 0 | 12 | 1 | 5 |
| [FDD-ANALYSIS](FDD-ANALYSIS.md) | Phân tích và insight | 20 | 5 | 0 | 0 | 15 | 1 | 7 |
| [FDD-AI](FDD-AI.md) | Trợ lý AI và cửa LLM | 18 | 7 | 0 | 0 | 4 | 0 | 0 |
| [FDD-DOCS](FDD-DOCS.md) | Tài liệu, hợp đồng và phê duyệt | 20 | 3 | 1 | 0 | 6 | 0 | 0 |
| [FDD-WORKFLOW](FDD-WORKFLOW.md) | Quy trình | 16 | 9 | 0 | 0 | 9 | 0 | 1 |
| [FDD-DECISION](FDD-DECISION.md) | Quyết định, rủi ro, chiến lược và báo cáo | 13 | 3 | 9 | 0 | 11 | 1 | 6 |
| [FDD-CUSTOMER](FDD-CUSTOMER.md) | Khách hàng và đối tác | 11 | 0 | 5 | 1 | 6 | 0 | 5 |
| [FDD-COMPLIANCE](FDD-COMPLIANCE.md) | Tuân thủ và kiểm toán | 13 | 10 | 1 | 0 | 1 | 0 | 1 |
| [FDD-PLATFORM](FDD-PLATFORM.md) | Quản trị nền tảng | 5 | 16 | 11 | 10 | 0 | 0 | 0 |
| [FDD-RIVALS](FDD-RIVALS.md) | Phân tích đối thủ | 3 | 18 | 2 | 0 | 0 | 0 | 0 |
| **Tổng** |  | 152 | 94 | 48 | 35 | 64 | 3 | 25 |
Các số ở bảng trên và ở [MIG](MIG.md), [API](API.md), [KNOB](KNOB.md) được công cụ đọc thẳng từ mã nguồn mỗi lần dựng, không chép tay.

## Toàn bộ tài liệu

### Sản phẩm và chiến lược

| Mã | Tài liệu | Loại | Phiên bản | Trạng thái |
|---|---|---|---|---|
| [PRINCIPLES](PRINCIPLES.md) | Nền móng sản phẩm: Kaori giúp doanh nghiệp chuyển đổi số thế nào | Nền móng sản phẩm | 0.2.0 | Đang duyệt |
| [TRENDS](TRENDS.md) | Xu hướng chuyển đổi số doanh nghiệp tới 2030, tầm nhìn 2045, và đối chiếu với BRD | Chiến lược | 0.1.0 | Đang duyệt |
| [LEGAL](LEGAL.md) | Căn cứ pháp lý về dữ liệu và chuyển đổi số | Nền móng sản phẩm | 0.3.0 | Đang duyệt |
| [PLAN](PLAN.md) | Kế hoạch tổng thể (1 tài liệu con) | Kế hoạch | 0.4.0 | Đang duyệt |

### Nghiệp vụ

| Mã | Tài liệu | Loại | Phiên bản | Trạng thái |
|---|---|---|---|---|
| [BRD](BRD.md) | Yêu cầu nghiệp vụ (BRD) | Yêu cầu nghiệp vụ (BRD) | 0.10.0 | Đang duyệt |
| [STAKEHOLDERS](STAKEHOLDERS.md) | Các bên liên quan | Nghiệp vụ | 0.1.0 | Đang duyệt |
| [FDD](FDD.md) | Thiết kế chức năng theo phân hệ (FDD) (12 tài liệu con) | Thiết kế chức năng (FDD) | 0.1.0 | Đang duyệt |
| [UC](UC.md) | Danh mục use case | Nghiệp vụ | 0.4.0 | Đang duyệt |
| [RAID](RAID.md) | Rủi ro, giả định, vấn đề, phụ thuộc (RAID) | Nghiệp vụ | 0.4.0 | Đang duyệt |
| [CR](CR.md) | Sổ change request | Nghiệp vụ | 0.8.0 | Đang duyệt |
| [GAPS](GAPS.md) | Sổ khoảng trống và giải pháp | Nghiệp vụ | 0.5.0 | Đang duyệt |
| [BA-REVIEW](BA-REVIEW.md) | Rà soát nghiệp vụ và câu hỏi mở | Nghiệp vụ | 0.7.0 | Đang duyệt |
| [POLICY-TERMS](POLICY-TERMS.md) | Điều khoản sử dụng (bản nháp) | Chính sách (bản nháp) | 0.2.0 | Đang duyệt |
| [POLICY-PRIVACY](POLICY-PRIVACY.md) | Chính sách bảo vệ dữ liệu cá nhân (bản nháp) | Chính sách (bản nháp) | 0.2.0 | Đang duyệt |

### Kiến trúc

| Mã | Tài liệu | Loại | Phiên bản | Trạng thái |
|---|---|---|---|---|
| [ARCH](ARCH.md) | Kiến trúc hệ thống: sẵn sàng cho cloud khi chưa có cloud | Kiến trúc | 0.10.0 | Đang duyệt |
| [REBUILD-RUST](REBUILD-RUST.md) | Kế hoạch xây lại: backend Rust, frontend Next.js | Kế hoạch | 0.13.0 | Đang duyệt |
| [BASE](BASE.md) | Nền dựng module: vào doanh nghiệp là xây được ngay | Kế hoạch | 0.25.0 | Đang duyệt |
| [DEPLOY-AWS](DEPLOY-AWS.md) | Kiến trúc triển khai trên AWS: scale và doanh nghiệp nhiều pháp nhân | Kiến trúc | 0.3.0 | Đang duyệt |
| [ERR-LOG](ERR-LOG.md) | Xử lý exception và ghi log | Kiến trúc | 0.18.0 | Đang duyệt |
| [PLAN-B63](PLAN-B63.md) | Kế hoạch B6.3: API nhóm P0 của nền | Kế hoạch | 0.2.0 | Đang duyệt |
| [PLAN-RIVALS](PLAN-RIVALS.md) | Kế hoạch module rivals: phân tích đối thủ qua số túi đá | Kế hoạch | 0.2.0 | Đang duyệt |
| [INV](INV.md) | Bất biến hệ thống (K-1 tới K-26) | Kiến trúc | 0.1.0 | Đang duyệt |
| [ADR](ADR.md) | Quyết định kiến trúc (ADR) (43 tài liệu con) | Kiến trúc | 0.1.0 | Đang duyệt |

### Hợp đồng kỹ thuật

| Mã | Tài liệu | Loại | Phiên bản | Trạng thái |
|---|---|---|---|---|
| [DOMAIN](DOMAIN.md) | Mô hình dữ liệu (12 tài liệu con) | Thực thể dữ liệu | 0.2.0 | Đang duyệt |
| [API](API.md) | Danh mục API (12 tài liệu con) | Sổ đăng ký (sinh tự động) | 0.4.0 | Đang duyệt |
| [MIG](MIG.md) | Sổ migration cơ sở dữ liệu | Sổ đăng ký (sinh tự động) | 0.1.0 | Đang duyệt |
| [KNOB](KNOB.md) | Sổ knob cấu hình | Sổ đăng ký (sinh tự động) | 0.1.0 | Đang duyệt |

### Đặc tả tính năng

| Mã | Tài liệu | Loại | Phiên bản | Trạng thái |
|---|---|---|---|---|
| [SRS](SRS.md) | Đặc tả phần mềm tổng hợp (SRS) | Đặc tả phần mềm (SRS) | 0.1.1 | Đang duyệt |
| [SRS-CONSENT](SRS-CONSENT.md) | Đặc tả: đồng ý chính sách trước khi có tài khoản | Đặc tả phần mềm (SRS) | 0.4.0 | Đang duyệt |
| [WEB](WEB.md) | Quy ước frontend | Đặc tả tính năng | 0.1.0 | Đang duyệt |
| [PRD](PRD.md) | Yêu cầu sản phẩm theo phân hệ (PRD) (12 tài liệu con) | Yêu cầu sản phẩm (PRD) | 0.2.0 | Đang duyệt |
| [MSG](MSG.md) | Thông báo dùng chung | Đặc tả tính năng | 0.5.0 | Đang duyệt |
| [VR](VR.md) | Quy tắc ràng buộc dữ liệu nhập | Đặc tả tính năng | 0.3.0 | Đang duyệt |

### Kiểm thử và chất lượng

| Mã | Tài liệu | Loại | Phiên bản | Trạng thái |
|---|---|---|---|---|
| [TEST](TEST.md) | Chiến lược kiểm thử (10 tài liệu con) | Kiểm thử | 0.1.0 | Đang duyệt |
| [RTM](RTM.md) | Ma trận truy vết yêu cầu | Kiểm thử | 0.8.0 | Đang duyệt |
| [TC](TC.md) | Ca kiểm thử chức năng theo phân hệ (12 tài liệu con) | Kiểm thử | 0.1.0 | Đang duyệt |

### Vận hành

| Mã | Tài liệu | Loại | Phiên bản | Trạng thái |
|---|---|---|---|---|
| [SEC](SEC.md) | An ninh | An ninh | 0.5.0 | Đang duyệt |
| [VERSIONS](VERSIONS.md) | Phiên bản ngôn ngữ, công cụ và thư viện | An ninh | 0.13.0 | Đang duyệt |
| [VULN](VULN.md) | Danh mục lỗ hổng theo lớp tấn công | An ninh | 0.2.0 | Đang duyệt |
| [ROLLOUT](ROLLOUT.md) | Kế hoạch triển khai theo vòng | Hướng dẫn vận hành | 0.1.0 | Đang duyệt |
| [AGENT-OPS](AGENT-OPS.md) | Quy tắc làm việc cho agent AI viết mã | Hướng dẫn | 0.2.0 | Đang duyệt |

### Quản trị tài liệu

| Mã | Tài liệu | Loại | Phiên bản | Trạng thái |
|---|---|---|---|---|
| [DOC-CONTROL](DOC-CONTROL.md) | Quy trình tài liệu: nguồn, phiên bản, duyệt, cập nhật | Quản trị tài liệu | 0.2.0 | Đang duyệt |
| [GLOSSARY](GLOSSARY.md) | Thuật ngữ và chú giải | Thuật ngữ | 0.6.0 | Đang duyệt |
| [HISTORY](HISTORY.md) | Nhật ký thay đổi | Quản trị tài liệu | 0.1.0 | Đang duyệt |
| [RELEASES](RELEASES.md) | Các bản phát hành của bộ tài liệu | Quản trị tài liệu | 0.1.0 | Đang duyệt |
| [ARCH-DOCS-PROPOSAL](ARCH-DOCS-PROPOSAL.md) | Đề xuất: hệ thống tài liệu một nguồn hai bản và cấu hình cho AI | Đề xuất | 0.1.0 | Đang duyệt |
