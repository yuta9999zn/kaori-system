---
code: CR
title: "Sổ change request"
doc_type: business
version: 0.8.0
status: in_review
updated: 2026-12-08
source: docs/source/pages/business/CR.md
hash: sha256:2b6ea27f7dde3d0690fe6f837121e96967c6b1fa728f1e0dd6621d3dc3b5e8b1
---

# Sổ change request

Mỗi thay đổi về phạm vi, nghiệp vụ hoặc kiến trúc được ghi một mã CR: thay đổi gì, vì sao, ai quyết định. Tài liệu khác nhắc tới thay đổi bằng mã.

| Mã | Ngày | Thay đổi | Nội dung và lý do | Người quyết định | Trạng thái |
|---|---|---|---|---|---|
| CR-001 | 2026-11-22 | **Chỉ giữ giao diện doanh nghiệp ver 2** | Xoá giao diện ver 1; /p2 là cổng doanh nghiệp duy nhất. Bốn nhóm trang chỉ ver 1 có được chuyển sang /p2. Lý do: hai cổng trùng tính năng gây nhầm lẫn. | Product Owner | Đã làm (PR #458) |
| CR-002 | 2026-11-22 | **Xây lại backend bằng Rust, frontend Next.js** | Bỏ toàn bộ mã Java và Python của sáu service. Lý do: một ngôn ngữ, một tiến trình, bất biến ép bằng trình biên dịch. | Product Owner | Đang làm (lát S0) |
| CR-003 | 2026-11-22 | **Hoãn phần phân tích** | Các động cơ phân tích viết bằng Python được xây sau. Trong lúc hoãn, endpoint phân tích trả lỗi có mã rõ ràng. | Product Owner | Thay một phần bởi CR-009 |
| CR-004 | 2026-11-22 | **Bộ tài liệu một nguồn, hai bản đọc** | Dựng hệ tài liệu kdocs theo chuẩn của dự án Social Learning: tiếng Việt, giữ thuật ngữ tiếng Anh, có chú giải khi rê chuột; đủ các loại tài liệu từ BRD tới kiểm thử. | Product Owner | Đang làm |
| CR-005 | 2026-11-22 | **Chốt năm lựa chọn của bản Rust** | Cùng repo trong backend/; một tiến trình; bỏ Kafka; gộp migration; phân tích bằng Rust khi tới lượt. | Product Owner | Đã chốt |
| CR-006 | 2026-11-22 | **Kiến trúc sẵn sàng cho cloud, chưa cần cloud** | Chưa triển khai AWS. Kiến trúc phải để khi có AWS thì triển khai nhanh: scale lớn, phục vụ doanh nghiệp có trụ sở và chi nhánh trong và ngoài nước; có hệ thống log và xử lý exception. | Product Owner | Đang làm |
| CR-007 | 2026-11-22 | **Đồng ý chính sách trước khi có tài khoản** | Mọi tài khoản đăng ký vào hệ thống phải có bản chính sách, và người dùng phải đồng ý thì mới đăng ký và đăng nhập được. Áp dụng cho tài khoản tự đăng ký, được mời, đăng nhập một lần và nhân viên Kaori. Lý do: yêu cầu của pháp luật về bảo vệ dữ liệu cá nhân và để khách tin giao dữ liệu. | Product Owner | Đã có đặc tả, chưa cài đặt |
| CR-008 | 2026-11-22 | **Chốt năm quyết định về hạ tầng AWS** | A1: vùng chính Tokyo, vùng dự phòng Osaka. A2: ECS Fargate. A3: Qwen tự chạy trên GPU là mặc định, Bedrock khi có consent. A4: Secrets Manager và KMS thay Vault. A5: Product Owner yêu cầu khôi phục nhanh nhất có thể; mục tiêu đặt theo từng loại sự cố, theo khả năng dịch vụ AWS công bố (RPO 0 và RTO dưới 5 phút khi hỏng một vùng sẵn sàng; RPO dưới 1 phút và RTO dưới 1 giờ khi mất cả vùng). Hệ quả cần pháp chế xác nhận: lưu dữ liệu cá nhân của khách Việt Nam tại Nhật nhiều khả năng là chuyển dữ liệu ra nước ngoài và cần thủ tục trước khi đưa dữ liệu thật lên. | Product Owner | Đã chốt |
| CR-009 | 2026-11-22 | **Kế hoạch ba khoảng trống từng chờ quyết định** | GAP-022: giữ động cơ phân tích hiện tại chạy sau lớp cửa vào cho tới khi bản Rust thay xong theo bốn lát A1 tới A4, thay cho cách trả lỗi ANALYSIS.NOT_AVAILABLE của CR-003. GAP-020: cờ tin cậy cần năm điều kiện, trong đó nhóm nguy cơ cao phải hơn đoán bừa ít nhất 1,2 lần; khoảng thời gian định nghĩa rời bỏ suy ra từ dữ liệu. GAP-031: mỗi trường một định nghĩa theo OWASP ASVS, E.164, RFC 3339, RFC 9562. | Product Owner giao, đội sản phẩm đề xuất | Có kế hoạch; phần chuyển tiếp phân tích đề xuất bỏ ở CR-011 (D3) |
| CR-010 | 2026-11-22 | **BRD đối chiếu với xu hướng chuyển đổi số tới 2030, tầm nhìn 2045** | Đối chiếu yêu cầu nghiệp vụ với mười một xu hướng có căn cứ (TRENDS). Sửa BR-008, BR-009, BR-012; thêm BR-016 quản trị dữ liệu, BR-017 tác tử AI có giám sát, BR-018 nhập hoá đơn điện tử, BR-019 số liệu ESG, BR-020 khả chuyển dữ liệu; mỗi yêu cầu mới có khoảng trống kèm giải pháp. Thêm năm nguyên tắc cho tầm xa. | Product Owner yêu cầu, đội sản phẩm đề xuất | Đã duyệt (Product Owner, 22/11/2026); đang thực hiện |
| CR-011 | 2026-11-23 | **Dựng nền và bộ dựng module trước, module nghiệp vụ theo nhu cầu khách** | Dữ liệu thử (Kaori Partners, Đồng Xanh) đã xoá; không còn khách trên hệ thống cũ. Thay vì chép lại hệ thống cũ theo tám lát, dựng một nền hoàn chỉnh (xác thực, đồng ý chính sách, tổ chức nhiều pháp nhân, kiểm toán, chống gửi trùng, OpenAPI) và bộ dựng module; module nghiệp vụ dựng khi có khách cần. Kèm theo: schema mới từ DB trống thay cho gộp 151 migration cũ (thay R4), không chuyển tiếp phân tích tới động cơ Python cũ (thay một phần CR-009). Chi tiết ở BASE. | Product Owner yêu cầu và xác nhận D2, D3 (23/11/2026); D7–D9 Product Owner chọn theo đề xuất cùng ngày | Đang thực hiện; B1, B2 xong; D2, D3 đã xác nhận |
| CR-012 | 2026-12-08 | **Module nghiệp vụ đầu tiên: phân tích đối thủ qua số túi đá cho Amusement RJ** | Khách đầu tiên của nền Rust là Amusement RJ (quán bar RJ và Mini ở Hà Nội). Product Owner yêu cầu làm trước luồng kiểm soát đá: ghi số túi đá của quán mình và quán đối thủ theo ngày, ước tính số khách, xem bảng, xuất Excel (PDF là trang in), phân tích ảnh hưởng của thời tiết, ngày lễ Nhật, khuyến mãi. Thêm module `rivals` (5 bảng, 17 route), cổng `WeatherSource` (Open-Meteo, mặc định tắt) ở `kaori-infra`, và cách giao dịch vụ hạ tầng cho module theo từng module, có khai kiểu (BASE mục 10). Thứ tự B6 đổi theo D32: B6.3b, B6.3d, B6.4, B6.5 trước; B6.3c, B6.3e, B6.3f, B6.6 sau. Chi tiết ở PLAN-RIVALS. | Product Owner yêu cầu ngày 08/12/2026; chọn D28 (cả hai cách tính tỉ lệ), D29 (Open-Meteo), D33 (mỗi quán một cách nhận đá) cùng ngày; D30, D31, D32, D34–D37 đội sản phẩm đề xuất | Đang thực hiện; backend module rivals xong (PR R1), giao diện ở R5 |
## Cách ghi một change request

1. Thêm một mục vào `docs/source/data/changes.json` với mã kế tiếp.
2. Sửa các tài liệu và dữ liệu bị ảnh hưởng.
3. Chạy `kdocs sync` với thông điệp nêu mã CR.
4. Product Owner duyệt các tài liệu đã đổi phiên bản.
