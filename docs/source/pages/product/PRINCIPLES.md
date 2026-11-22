---
code: PRINCIPLES
title: "Nền móng sản phẩm: Kaori giúp doanh nghiệp chuyển đổi số thế nào"
doc_type: foundation
section: 1
order: 10
---
> Tài liệu này giữ ổn định qua các phiên bản. Mọi yêu cầu, thiết kế và quyết định kiến trúc phải truy được về một nguyên tắc ở đây. Muốn đổi một nguyên tắc cần change request do Product Owner duyệt.

## 1. Kaori là gì

Kaori là nền tảng SaaS B2B giúp một doanh nghiệp chuyển đổi số theo một vòng khép kín: đưa dữ liệu rời rạc về một nơi, làm sạch và chuẩn hoá, số hoá quy trình và tài liệu, để AI cùng người quản lý ra quyết định dựa trên dữ liệu, rồi đo giá trị thu được. Doanh nghiệp không cần đội kỹ sư dữ liệu riêng.

## 2. Vì sao chuyển đổi số hay thất bại

Các khảo sát lớn cho kết quả gần nhau: phần nhiều chương trình chuyển đổi số không đạt mục tiêu.

| Nguồn | Phát hiện |
|---|---|
| BCG, 2020 | Khoảng 70% chương trình chuyển đổi số không đạt mục tiêu. Làm đúng sáu yếu tố thì khả năng thành công tăng từ 30% lên 80% |
| McKinsey | Chỉ 16% người trả lời cho biết chuyển đổi số vừa cải thiện kết quả vừa giữ được cải thiện đó lâu dài |
| OECD, 2021 | Rào cản của doanh nghiệp vừa và nhỏ: hạ tầng, hệ thống không nối được với nhau, thiếu văn hoá dữ liệu và nhận thức số, thiếu kỹ năng, thiếu vốn cho chi phí ban đầu. Khoảng cách với doanh nghiệp lớn rộng hơn ở công cụ phức tạp như phân tích dữ liệu |

Hai tổ chức định nghĩa "thành công" khác nhau nên các con số không so trực tiếp được; điểm chung là thành công hiếm, và nguyên nhân nằm ở tổ chức nhiều hơn ở công nghệ.

Sáu yếu tố thành công theo BCG (tóm lược) và việc Kaori làm cho từng yếu tố:

| Yếu tố | Kaori đáp ứng bằng |
|---|---|
| Chiến lược gắn với mục tiêu kinh doanh rõ ràng | Đánh giá mức trưởng thành số có điểm và lộ trình; mục tiêu OKR; mỗi phát hiện gắn với một hành động (PRN-01, PRN-07) |
| Cam kết của lãnh đạo từ cấp cao tới cấp trung | Dashboard và báo cáo giá trị viết cho người quản lý; phân quyền theo cấp tổ chức (PRN-06, PRN-08) |
| Nhân sự có năng lực | Không đòi hỏi kỹ sư dữ liệu; giao diện bằng ngôn ngữ nghiệp vụ; trợ lý AI giải thích (PRN-06) |
| Quản trị linh hoạt, mở rộng dần | Bắt đầu từ một phòng ban hoặc một quy trình; mẫu theo ngành (PRN-07) |
| Theo dõi tiến độ theo kết quả | Ghi nhận quyết định và kết quả; đo giá trị ròng theo kỳ (PRN-01) |
| Nền tảng công nghệ và dữ liệu theo mô-đun, do nghiệp vụ dẫn dắt | Dữ liệu ba tầng có kiểm chất lượng; phân hệ độc lập bật dần (PRN-02) |

Tại Việt Nam, Bộ Thông tin và Truyền thông ban hành bộ chỉ số đánh giá mức độ chuyển đổi số doanh nghiệp (DBI) theo Quyết định 1970/QĐ-BTTTT năm 2021, sau đó cập nhật bằng Quyết định 2158/QĐ-BTTTT năm 2023. Bộ chỉ số ban đầu gồm sáu trụ cột: trải nghiệm số cho khách hàng, chiến lược, hạ tầng và công nghệ số, vận hành, văn hoá chuyển đổi số, dữ liệu và tài sản thông tin. Phân hệ đánh giá mức trưởng thành của Kaori nên đối chiếu được với bộ chỉ số này để doanh nghiệp dùng một kết quả cho cả hai mục đích; đây là việc chưa làm, ghi ở [[page:BA-REVIEW]].

:::note Về số liệu trích dẫn
Các con số trên lấy từ bản tóm tắt công khai của từng nguồn (mục 5). Khi dùng trong tài liệu gửi khách hàng cần đối chiếu lại với văn bản gốc.
:::

## 3. Vòng chuyển đổi số của Kaori

```mermaid
flowchart LR
    A["1. Biết mình ở đâu<br/>đánh giá mức trưởng thành"] --> B["2. Gom dữ liệu<br/>tải lên, chuẩn hoá, kiểm chất lượng"]
    B --> C["3. Số hoá cách làm<br/>quy trình, tài liệu, phê duyệt"]
    C --> D["4. Thấy điều cần thấy<br/>phân tích, cảnh báo, trợ lý AI"]
    D --> E["5. Quyết định và hành động<br/>có người chịu trách nhiệm"]
    E --> F["6. Đo giá trị<br/>doanh thu giữ được, chi phí tiết kiệm"]
    F --> A
```

| Bước | Phân hệ | Kết quả cho doanh nghiệp |
|---|---|---|
| 1 | Phân tích (đánh giá mức trưởng thành) | Điểm theo từng trục, khoảng cách so với ngành, lộ trình |
| 2 | Dữ liệu và pipeline | Một nguồn dữ liệu sạch, có nguồn gốc |
| 3 | Quy trình; Tài liệu, hợp đồng và phê duyệt | Cách làm được ghi lại, chạy được, theo dõi được |
| 4 | Phân tích; Trợ lý AI; Khách hàng | Điều đáng chú ý được chỉ ra kèm mức tin cậy |
| 5 | Quyết định, rủi ro, chiến lược | Quyết định có người chịu trách nhiệm và có dấu vết |
| 6 | Phân tích (giá trị AI); Báo cáo | Con số chứng minh giá trị của việc chuyển đổi |

Xuyên suốt cả vòng là Định danh, Tổ chức doanh nghiệp và Tuân thủ. Danh sách phân hệ: [[page:FDD]].

Xu hướng tới 2030 và năm nguyên tắc cho tầm xa được phân tích riêng ở [[page:TRENDS]].

## 4. Chín nguyên tắc

{{macro:principles}}

## 5. Nguồn tham khảo

- BCG, "Flipping the Odds of Digital Transformation Success" (2020): https://www.bcg.com/en-us/publications/2020/increasing-odds-of-success-in-digital-transformation
- McKinsey, "Unlocking success in digital transformations": https://www.mckinsey.com/capabilities/organization/our-insights/unlocking-success-in-digital-transformations/
- OECD, "The Digital Transformation of SMEs" (2021): https://www.oecd.org/en/publications/the-digital-transformation-of-smes_bdb9256a-en.html
- OECD, "Data Analytics in SMEs" (2019): https://www.oecd.org/en/publications/data-analytics-in-smes_1de6c6a7-en.html
- Quyết định 1970/QĐ-BTTTT ngày 13/12/2021 về chỉ số đánh giá mức độ chuyển đổi số doanh nghiệp: https://luatvietnam.vn/thong-tin/quyet-dinh-1970-qd-btttt-214058-d1.html
- Bộ chỉ số DBI, tổng quan: https://vneconomy.vn/danh-gia-tien-trinh-chuyen-doi-so-cua-doanh-nghiep-thong-qua-bo-chi-so-dbi.htm
