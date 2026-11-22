---
code: TRENDS
title: "Xu hướng chuyển đổi số doanh nghiệp tới 2030, tầm nhìn 2045, và đối chiếu với BRD"
doc_type: strategy
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/product/TRENDS.md
hash: sha256:a89253f6e3c8606b617b135e09f9e9e1af6ef939b55844ff8a091ba71ec3773c
---

# Xu hướng chuyển đổi số doanh nghiệp tới 2030, tầm nhìn 2045, và đối chiếu với BRD

> Yêu cầu của Product Owner ngày 22/11/2026: BRD phải được đo với xu hướng chuyển đổi số của doanh nghiệp trong nhiều năm tới, và yêu cầu nghiệp vụ phải đúng với xu hướng đó. Tài liệu này dùng hai mốc của chiến lược quốc gia: **2030** (mục tiêu cụ thể, đủ căn cứ để đặt yêu cầu) và **2045** (tầm nhìn, chỉ đủ căn cứ để đặt nguyên tắc thiết kế). Xa hơn 2030, mọi dự báo công nghệ đều không chắc chắn; mục 4 vì vậy nêu nguyên tắc chứ không nêu tính năng.

## 1. Cách đọc

Mỗi xu hướng có một mã XH, kèm bằng chứng, mức chắc chắn, hệ quả với doanh nghiệp, và điều Kaori phải có. Cột cuối cho biết BRD trước ngày 22/11/2026 đã đáp ứng chưa; chỗ chưa đáp ứng được bổ sung thành yêu cầu nghiệp vụ mới (BR-016 tới BR-020) và khoảng trống có giải pháp ([GAPS](GAPS.md)).

Mức chắc chắn:

| Mức | Nghĩa |
|---|---|
| Cao | Có văn bản pháp luật hoặc chiến lược quốc gia đã ban hành |
| Trung bình | Có khảo sát lớn hoặc dự báo của tổ chức nghiên cứu uy tín, nhiều nguồn cùng hướng |
| Thấp | Một nguồn, hoặc lộ trình còn dự thảo |

## 2. Xu hướng tới 2030

| Mã | Xu hướng | Bằng chứng | Chắc chắn | Hệ quả với doanh nghiệp | Kaori phải có | BRD cũ |
|---|---|---|---|---|---|---|
| XH-01 | Kinh tế số tối thiểu 30% GDP năm 2030 và 50% năm 2045; ít nhất 500.000 doanh nghiệp nhỏ và vừa được hỗ trợ chuyển đổi số | Quyết định 1266/QĐ-TTg (14/7/2026), Chiến lược quốc gia về chuyển đổi số 2026–2030, định hướng 2045; Nghị quyết 57-NQ/TW | Cao | Rất nhiều doanh nghiệp nhỏ và vừa bắt đầu chuyển đổi số, ít người có chuyên môn, cần lộ trình có hướng dẫn và chi phí thấp | Đánh giá mức trưởng thành đối chiếu được với bộ chỉ số quốc gia, lộ trình từng bước, mẫu theo ngành, giá theo mức dùng | Một phần: có đánh giá năm trục nhưng chưa khớp DBI → sửa BR-008 |
| XH-02 | Dữ liệu là tài nguyên chiến lược; chủ quyền dữ liệu; sàn dữ liệu; khung trưởng thành quản trị dữ liệu | Quyết định 1266/QĐ-TTg (tối thiểu 5 sàn dữ liệu năm 2030; bộ chỉ số và khung trưởng thành quản trị dữ liệu trong danh mục nhiệm vụ); Luật Dữ liệu 60/2024/QH15 | Cao | Doanh nghiệp phải biết mình có dữ liệu gì, ai chịu trách nhiệm, mức nhạy cảm, chất lượng, dùng vào đâu | Quản trị dữ liệu: danh mục dữ liệu, chủ sở hữu, phân loại, chất lượng theo thời gian, nguồn gốc, thời hạn lưu | Chưa: BRD chỉ có nạp và làm sạch → thêm BR-016 |
| XH-03 | AI chuyển từ trả lời sang hành động: tác tử AI làm việc nhiều bước, nhiều tác tử phối hợp | Gartner, xu hướng công nghệ chiến lược 2026 (Multiagent Systems); Gartner, xu hướng công nghệ trong chính phủ 9/2026 (agentic AI đứng đầu) | Trung bình | Doanh nghiệp giao cho AI các việc lặp lại trong quy trình, người giữ vai duyệt và chịu trách nhiệm | Tác tử AI chạy trong quy trình với quyền hạn, ngân sách, danh tính riêng, cổng duyệt của người, nhật ký từng hành động | Một phần: có trợ lý trả lời và quy trình, chưa có tác tử hành động → thêm BR-017 |
| XH-04 | Giá trị của AI đến từ thiết kế lại quy trình, không từ việc thêm công cụ; phần lớn tổ chức chưa thấy tác động lên lợi nhuận | McKinsey, State of AI 2025: 23% đang mở rộng tác tử AI ở đâu đó trong tổ chức, không quá 10% trong một chức năng bất kỳ; thiết kế lại quy trình là yếu tố đóng góp mạnh nhất. Bản 2026: khoảng 37% thấy AI đóng góp tích cực vào lợi nhuận | Trung bình | Mua công cụ AI mà không đổi cách làm thì không thu được giá trị | Mỗi phát hiện và mỗi tác tử gắn với một quy trình cụ thể và đo giá trị theo quy trình đó | Có: PRN-01, BR-004, BR-009 → làm rõ BR-009 đo theo từng quy trình |
| XH-05 | Quản trị và an ninh AI thành yêu cầu bắt buộc | Gartner 2026 (AI Security Platforms); Đạo luật AI của Liên minh châu Âu | Cao với khách tại Liên minh châu Âu; Trung bình với khách khác | Doanh nghiệp phải biết đang dùng AI ở đâu, rủi ro mức nào, ai giám sát | Sổ đăng ký cách dùng AI, phân loại rủi ro, giám sát của người, công bố nội dung AI, nhật ký; mở rộng cho tác tử AI | Có: BR-012, K-22 tới K-26 → mở rộng cho tác tử ở BR-017 |
| XH-06 | Bảo vệ dữ liệu cá nhân có luật riêng và chế tài | Luật Bảo vệ dữ liệu cá nhân 91/2025/QH15 (hiệu lực 01/01/2026); Nghị định 356/2025/NĐ-CP; Nghị định 330/2026/NĐ-CP | Cao | Doanh nghiệp chỉ dùng nền tảng chứng minh được sự đồng ý, che dữ liệu, nơi lưu | Đồng ý có bằng chứng, che dữ liệu cá nhân ở mọi tầng, nơi lưu theo pháp nhân | Có sau CR-007: BR-015, NFR-008, NFR-002 |
| XH-07 | Dữ liệu giao dịch được số hoá theo chuẩn nhà nước | Nghị định 70/2025/NĐ-CP sửa Nghị định 123/2020/NĐ-CP về hoá đơn, chứng từ (hiệu lực 01/6/2025) | Cao | Hoá đơn điện tử là nguồn dữ liệu doanh thu đã chuẩn hoá mà mọi doanh nghiệp đều có | Nhập trực tiếp hoá đơn điện tử, không bắt doanh nghiệp xuất bảng tính | Chưa: dữ liệu chỉ vào bằng tệp → thêm BR-018 |
| XH-08 | Báo cáo phát triển bền vững dần thành chuẩn | Bộ Tài chính dự kiến xây 42 chuẩn mực báo cáo tài chính Việt Nam theo IFRS, ban hành 2026–2029, áp dụng bắt buộc từ 01/01/2031 (theo bản tóm tắt; thời điểm chưa thống nhất giữa các nguồn); IFRS S1, S2 nằm trong danh sách dự thảo 2026–2027; kiểm kê khí nhà kính bắt buộc với cơ sở phát thải từ 2026; doanh nghiệp có vốn nước ngoài bị công ty mẹ yêu cầu số liệu theo IFRS S1, S2 | Thấp tới Trung bình | Doanh nghiệp, nhất là nhà cung cấp của tập đoàn nước ngoài, cần gom số liệu môi trường, xã hội, quản trị | Gom và kiểm chất lượng số liệu ESG bằng chính pipeline dữ liệu; mẫu báo cáo khi chuẩn trong nước ban hành | Chưa → thêm BR-019, ưu tiên thấp, theo dõi lộ trình |
| XH-09 | Doanh nghiệp tránh bị khoá vào một nhà cung cấp; dữ liệu phải trao đổi được | Quyết định 1266/QĐ-TTg (sàn dữ liệu, chủ quyền dữ liệu); Luật Dữ liệu | Trung bình | Doanh nghiệp đòi xuất được toàn bộ dữ liệu và kết nối qua API mở | Xuất toàn bộ dữ liệu theo định dạng mở, API có tài liệu, webhook; sẵn sàng nối sàn dữ liệu khi có chuẩn | Chưa → thêm BR-020 |
| XH-10 | Doanh nghiệp hoạt động nhiều nước; dữ liệu theo luật từng nước | Các luật về dữ liệu cá nhân ở từng thị trường; yêu cầu của Product Owner về doanh nghiệp có chi nhánh trong và ngoài nước | Cao | Cùng một nền tảng phục vụ pháp nhân ở nhiều nước với nơi lưu khác nhau | Mô hình tổ chức nhiều cấp, cell theo vùng, xem hợp nhất theo phạm vi | Có: BR-010, BR-011, NFR-002 |
| XH-11 | Doanh nghiệp là trung tâm của đổi mới sáng tạo; mục tiêu trên 40% doanh nghiệp có hoạt động đổi mới sáng tạo | Nghị quyết 57-NQ/TW | Cao (định hướng), Thấp (đo lường) | Doanh nghiệp cần đặt mục tiêu, thử nghiệm, đo kết quả cải tiến | Mục tiêu và kết quả then chốt, theo dõi sáng kiến, đo trước và sau | Có một phần: phân hệ chiến lược và OKR; giữ nguyên |

## 3. Kết quả đối chiếu với BRD

| Loại | Nội dung |
|---|---|
| Giữ nguyên | BR-001 tới BR-007, BR-010, BR-011, BR-013, BR-014, BR-015; mọi yêu cầu phi chức năng và ràng buộc |
| Sửa | BR-008: đánh giá mức trưởng thành đối chiếu với bộ chỉ số DBI và khung quản trị dữ liệu quốc gia (XH-01, XH-02). BR-009: đo giá trị theo từng quy trình (XH-04). BR-012: phủ cả tác tử AI (XH-05) |
| Thêm | BR-016 quản trị dữ liệu (XH-02). BR-017 tác tử AI có giám sát (XH-03, XH-05). BR-018 nhập hoá đơn điện tử và nguồn dữ liệu chuẩn (XH-07). BR-019 số liệu ESG (XH-08). BR-020 khả chuyển dữ liệu (XH-09) |
| Thứ tự ưu tiên | Must: BR-016. Should: BR-017, BR-018, BR-020. Could: BR-019, theo dõi lộ trình chuẩn mực trong nước |

Mỗi yêu cầu mới có một khoảng trống ở [GAPS](GAPS.md) kèm giải pháp và lát cắt sẽ làm.

## 4. Nguyên tắc cho tầm xa (2031–2045)

Không ai dự báo đúng công nghệ hai mươi năm tới. Kaori không đặt tính năng cho giai đoạn đó, mà giữ năm nguyên tắc để thay đổi được với chi phí thấp:

| # | Nguyên tắc | Kaori đang làm bằng |
|---|---|---|
| 1 | **Không phụ thuộc một mô hình AI.** Mô hình thay đổi vài tháng một lần | Mọi lượt gọi qua cửa LLM; bộ nối theo nhà cung cấp; ghim phiên bản (K-3, K-20) |
| 2 | **Dữ liệu của doanh nghiệp tồn tại lâu hơn phần mềm.** | Tầng Bronze chỉ ghi thêm; xuất được toàn bộ theo định dạng mở (BR-020); tài liệu dữ liệu là nguồn sự thật |
| 3 | **Không phụ thuộc nơi chạy.** | Tám cổng hạ tầng, một image cho mọi môi trường ([ARCH](ARCH.md)) |
| 4 | **Con người chịu trách nhiệm, máy làm việc.** Mức tự động tăng dần, trách nhiệm không chuyển sang máy | Cổng duyệt của người, nhật ký mọi quyết định, phân loại rủi ro (K-6, K-22, K-23) |
| 5 | **Luật đổi, nền không đổi.** Thêm yêu cầu pháp lý mới không phải viết lại | Sự đồng ý, nơi lưu, kiểm toán, che dữ liệu là cơ chế chung; yêu cầu mới thêm dưới dạng chính sách và cấu hình |

Bộ tài liệu này được rà lại với xu hướng mỗi năm một lần, hoặc khi có văn bản pháp luật hay chiến lược quốc gia mới liên quan.

## 5. Nguồn

- Quyết định 1266/QĐ-TTg, văn bản gốc: https://datafiles.chinhphu.vn/cpp/files/vbpq/2026/7/1266_qd-ttg_1-signed.signed.pdf
- Bản tin về Quyết định 1266/QĐ-TTg: https://tapchicongthuong.vn/phe-duyet-chien-luoc-quoc-gia-ve-chuyen-doi-so-giai-doan-2026-2030--dinh-huong-den-nam-2045-535642.htm
- Nghị quyết 57-NQ/TW, toàn văn: https://hatinh.gov.vn/vi/bai-viet/toan-van-nghi-quyet-57-nqtw-ve-dot-pha-phat-trien-khoa-hoc-cong-nghe-doi-moi-sang-tao-va-chuyen-doi-so-quoc-gia
- Gartner, Top 10 Strategic Technology Trends for 2026: https://www.gartner.com/en/articles/top-technology-trends-2026
- Gartner, xu hướng công nghệ trong chính phủ (14/9/2026): https://www.gartner.com/en/newsroom/press-releases/2026-09-14-gartner-reveals-top-technology-trends-in-government
- McKinsey, The state of AI: https://www.mckinsey.com/capabilities/quantumblack/our-insights/the-state-of-ai
- Nghị định 70/2025/NĐ-CP, bản tóm tắt: https://www.ey.com/vi_vn/technical/tax/tax-and-law-updates/tin-nhanh-ve-thue-thang-4-nam-2025-nhung-thay-doi-ve-hoa-don-chung-tu-ap-dung-tu-ngay-1-thang-6-nam-2025
- Lộ trình chuẩn mực báo cáo tài chính Việt Nam theo IFRS: https://www.crowe.com/vn/news/ministry-of-finance-officially-launches-development-of-42-vfrs
- ESG tại Việt Nam năm 2026: https://www.slaughterandmay.com/services/practices/environmental-social-and-governance/esg-in-apac-2026/vietnam/
- Pháp luật về dữ liệu cá nhân và dữ liệu: xem nguồn ở [LEGAL](LEGAL.md)

Các con số lấy từ văn bản và bản tóm tắt công khai; khi dùng trong tài liệu gửi khách cần đối chiếu văn bản gốc.
