---
code: LEGAL
title: "Căn cứ pháp lý về dữ liệu và chuyển đổi số"
doc_type: foundation
version: 0.3.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/product/LEGAL.md
hash: sha256:6a0afda8c021cea7fc57ba120d88086df295a6df035edb57cc5f7563ef47bab5
---

# Căn cứ pháp lý về dữ liệu và chuyển đổi số

> Trang này liệt kê các văn bản mà thiết kế của Kaori phải bám theo, và hệ quả của từng văn bản đối với sản phẩm. Nội dung là **tóm lược để định hướng thiết kế**, lấy từ văn bản công bố và các bản phân tích công khai (mục 4); đây không phải ý kiến pháp lý. Số điều khoản và yêu cầu cụ thể phải được bộ phận pháp chế đối chiếu với văn bản gốc trước khi áp dụng với khách hàng.

## 1. Văn bản áp dụng tại Việt Nam

| Văn bản | Hiệu lực | Nội dung liên quan tới Kaori |
|---|---|---|
| Luật Bảo vệ dữ liệu cá nhân, số 91/2025/QH15 (thông qua 26/6/2025) | 01/01/2026 | Quyền của chủ thể dữ liệu: được biết, đồng ý hoặc không đồng ý, rút lại sự đồng ý. Cấm mua bán dữ liệu cá nhân. Có các trường hợp xử lý không cần sự đồng ý, kèm nghĩa vụ giám sát |
| Nghị định 356/2025/NĐ-CP quy định chi tiết Luật Bảo vệ dữ liệu cá nhân | 01/01/2026 | Thay Nghị định 13/2023/NĐ-CP. Sự đồng ý phải rõ ràng và kiểm chứng được; phải lưu được thời điểm và nội dung đã đồng ý |
| Nghị định 13/2023/NĐ-CP về bảo vệ dữ liệu cá nhân | 01/7/2023, đã được thay thế | Nguồn của nguyên tắc "im lặng không phải là đồng ý" và quyền rút lại sự đồng ý; dùng để hiểu bối cảnh |
| Nghị định 330/2026/NĐ-CP về xử phạt vi phạm hành chính trong lĩnh vực an ninh mạng và bảo vệ dữ liệu cá nhân | 19/8/2026 | Vi phạm về dữ liệu cá nhân bị xử phạt; cần đối chiếu mức phạt và hành vi cụ thể |
| Luật Dữ liệu, số 60/2024/QH15 (thông qua 30/11/2024) | 01/7/2025 | Khung quản trị, xử lý, bảo vệ dữ liệu số. Theo bản tóm tắt công khai, luật khuyến khích lưu và xử lý dữ liệu tại Việt Nam; chưa dẫn được điều khoản cụ thể |
| Nghị định 165/2025/NĐ-CP hướng dẫn Luật Dữ liệu | 01/7/2025 | Chi tiết thi hành, trong đó có phân loại dữ liệu và chuyển dữ liệu qua biên giới (cần đối chiếu văn bản gốc) |
| Nghị quyết 57-NQ/TW của Bộ Chính trị (22/12/2024) | — | Định hướng đột phá khoa học, công nghệ, đổi mới sáng tạo và chuyển đổi số quốc gia; doanh nghiệp là trung tâm của đổi mới sáng tạo; mục tiêu kinh tế số chiếm tối thiểu 30% GDP |
| Quyết định 1970/QĐ-BTTTT (13/12/2021) và Quyết định 2158/QĐ-BTTTT (07/11/2023) | — | Bộ chỉ số đánh giá mức độ chuyển đổi số doanh nghiệp (DBI) |

## 2. Văn bản ngoài Việt Nam

| Văn bản | Khi nào áp dụng | Nội dung liên quan |
|---|---|---|
| Đạo luật AI của Liên minh châu Âu (EU AI Act) | Khi khách hàng có hoạt động tại Liên minh châu Âu | Phân loại rủi ro, giám sát của con người, minh bạch, hồ sơ kỹ thuật, giám sát sau khi đưa vào dùng. Kaori đã có các bất biến K-22 tới K-26 |
| Luật bảo vệ thông tin cá nhân của nước nơi pháp nhân của khách hàng đặt trụ sở | Khi khách hàng có pháp nhân ở nước đó | Xác định khi ký với khách hàng; thiết kế cell theo vùng ở [DEPLOY-AWS](DEPLOY-AWS.md) cho phép đáp ứng yêu cầu lưu dữ liệu trong nước |

## 3. Hệ quả đối với sản phẩm

| # | Yêu cầu rút ra | Kaori thực hiện bằng | Trạng thái |
|---|---|---|---|
| 1 | Sự đồng ý phải rõ ràng, tự nguyện, kiểm chứng được; im lặng hoặc ô đánh dấu sẵn không phải là đồng ý (nguyên tắc im lặng có ở Nghị định 13/2023; cần đối chiếu Nghị định 356/2025) | Mọi tài khoản phải đồng ý Điều khoản sử dụng và Chính sách bảo vệ dữ liệu cá nhân trước khi dùng hệ thống; lưu phiên bản, thời điểm và cách đồng ý | CR-007, [SRS-CONSENT](SRS-CONSENT.md); chưa cài đặt |
| 2 | Người dùng biết dữ liệu nào được xử lý, để làm gì, ai nhận | Chính sách công khai, có phiên bản, xem được trước khi đăng ký | [POLICY-PRIVACY](POLICY-PRIVACY.md) (bản nháp) |
| 3 | Rút lại sự đồng ý được, và được báo trước hệ quả | Màn hình rút lại sự đồng ý; tài khoản ngừng dùng được hệ thống sau khi rút | [SRS-CONSENT](SRS-CONSENT.md) mục 5 |
| 4 | Giảm tối đa dữ liệu cá nhân rời hệ thống | Mô hình AI nội bộ là mặc định; che dữ liệu cá nhân trước khi gọi nhà cung cấp ngoài; nhận dạng ký tự và embedding chỉ chạy nội bộ | K-4, K-5; một phần: chọn mô hình chưa đọc cờ lưu trong nước, che dữ liệu chưa gồm họ tên (GAP-013, GAP-016) |
| 5 | Chứng minh được ai đã làm gì với dữ liệu | Nhật ký kiểm toán chỉ ghi thêm cho quyết định tự động, lượt gọi AI, thao tác quản trị | K-6, K-15 |
| 6 | Dữ liệu ở đúng nơi pháp luật yêu cầu | Mỗi pháp nhân có một cell nhà; dữ liệu gốc không rời cell | NFR-002; thiết kế ở [DEPLOY-AWS](DEPLOY-AWS.md) |
| 7 | Bảo vệ dữ liệu khỏi truy cập trái phép | Cách ly tenant ở tầng cơ sở dữ liệu; mã hoá trường nhạy cảm; một kho bí mật | K-1, K-12, K-18; [SEC](SEC.md) |
| 8 | Doanh nghiệp tự đánh giá mức độ chuyển đổi số theo chuẩn quốc gia | Đối chiếu đánh giá mức trưởng thành của Kaori với bộ chỉ số DBI | Chưa làm; [BA-REVIEW](BA-REVIEW.md) mục 4 |

## 4. Việc cần bộ phận pháp chế xác nhận

| # | Câu hỏi |
|---|---|
| 1 | Kaori là bên kiểm soát hay bên xử lý dữ liệu cá nhân đối với dữ liệu khách hàng tải lên? Thiết kế hiện giả định: khách hàng doanh nghiệp là bên kiểm soát, Kaori là bên xử lý; với dữ liệu tài khoản người dùng thì Kaori là bên kiểm soát |
| 2 | Vùng AWS chính đã chốt là Tokyo (CR-008). Hồ sơ đánh giá tác động xử lý dữ liệu cá nhân và hồ sơ chuyển dữ liệu cá nhân ra nước ngoài gồm những gì, nộp cho ai, trước thời điểm nào; dữ liệu nào bắt buộc phải lưu tại Việt Nam (GAP-033) |
| 3 | Thời hạn lưu bằng chứng đồng ý và dữ liệu tài khoản sau khi người dùng rút lại sự đồng ý |
| 4 | Người dùng do doanh nghiệp mời vào (không tự đăng ký): doanh nghiệp hay từng người phải đồng ý? Thiết kế hiện yêu cầu từng người đồng ý ở lần đăng nhập đầu |
| 5 | Nội dung bắt buộc của hai văn bản chính sách theo Nghị định 356/2025/NĐ-CP |

## 5. Nguồn

- Luật Bảo vệ dữ liệu cá nhân 2025: https://thuvienphapluat.vn/van-ban/Bo-may-hanh-chinh/Luat-Bao-ve-du-lieu-ca-nhan-2025-so-91-2025-QH15-625628.aspx
- Nghị định 356/2025/NĐ-CP, bản tóm tắt: https://www.ey.com/vi_vn/technical/tax/tax-and-law-updates/nghi-dinh-so-356-2025-nd-cp-quy-dinh-chi-tiet-mot-so-dieu-va-bien-phap-thi-hanh-luat-bao-ve-du-lieu-ca-nhan
- Nghị định 13/2023/NĐ-CP: https://thuvienphapluat.vn/van-ban/cong-nghe-thong-tin/Nghi-dinh-13-2023-ND-CP-bao-ve-du-lieu-ca-nhan-465185.aspx
- Luật Dữ liệu 2024: https://thuvienphapluat.vn/van-ban/Bo-may-hanh-chinh/Luat-Du-lieu-2024-so-60-2024-QH15-621343.aspx
- Nghị định 165/2025/NĐ-CP: https://thuvienphapluat.vn/van-ban/Cong-nghe-thong-tin/Nghi-dinh-165-2025-ND-CP-huong-dan-Luat-Du-lieu-663547.aspx
- Nghị quyết 57-NQ/TW, toàn văn: https://hatinh.gov.vn/vi/bai-viet/toan-van-nghi-quyet-57-nqtw-ve-dot-pha-phat-trien-khoa-hoc-cong-nghe-doi-moi-sang-tao-va-chuyen-doi-so-quoc-gia
- Quyết định 1970/QĐ-BTTTT: https://luatvietnam.vn/thong-tin/quyet-dinh-1970-qd-btttt-214058-d1.html
- Bộ chỉ số DBI và Quyết định 2158/QĐ-BTTTT, bản tổng quan: https://vneconomy.vn/danh-gia-tien-trinh-chuyen-doi-so-cua-doanh-nghiep-thong-qua-bo-chi-so-dbi.htm
- Nghị định 330/2026/NĐ-CP, bản tóm tắt: https://www.ey.com/content/dam/ey-unified-site/ey-com/vi-vn/technical/tax/documents/ey-vn-decree-330-providing-sanctions-for-personal-data-protection.pdf
- Đạo luật AI của Liên minh châu Âu: khung tuân thủ của Kaori ở ADR-0041
