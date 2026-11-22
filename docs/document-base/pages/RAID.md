---
code: RAID
title: "Rủi ro, giả định, vấn đề, phụ thuộc (RAID)"
doc_type: business
version: 0.4.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/business/RAID.md
hash: sha256:e7a7cdc3124697c229613af19944442b7e61ea4a27d35728cbe874a2f0989f0b
---

# Rủi ro, giả định, vấn đề, phụ thuộc (RAID)

Sổ theo dõi những thứ có thể làm lệch kế hoạch. Mã: `R` rủi ro, `A` giả định, `D` phụ thuộc, `Q` câu hỏi mở cấp dự án, `I` vấn đề đang có.

## Rủi ro

| Mã | Nội dung | Mô tả | Tác động | Cách xử lý | Chủ trì |
|---|---|---|---|---|---|
| R-01 | **Viết lại mất hành vi nghiệp vụ** | Hành vi nằm trong khoảng 90 nghìn dòng kiểm thử của hệ thống cũ có thể không được chuyển sang. | Cao | Mỗi lát cắt chuyển ca kiểm thử nghiệp vụ của phần đó trước khi xoá service cũ; hợp đồng API là thước đo | Đội phát triển |
| R-02 | **Khách mất tính năng phân tích trong lúc xây lại** | Khách mất tính năng đang dùng (dự đoán rời bỏ, phân nhóm). | Cao | Động cơ cũ tiếp tục phục vụ sau lớp cửa vào cho tới khi bản Rust thay xong và qua phép so tương đương (CR-009) | Product Owner |
| R-03 | **Tài liệu lệch mã** | Tài liệu viết tay lệch dần khỏi mã nguồn. | Trung bình | Sổ sinh từ mã; công cụ đối chiếu mọi dẫn chiếu; cổng kiểm trong CI | Đội phát triển |
| R-04 | **Yêu cầu pháp lý về dữ liệu ở từng nước** | Mỗi nước có quy định riêng về lưu và chuyển dữ liệu cá nhân. | Cao | Thiết kế cell theo vùng; yêu cầu cụ thể do bộ phận pháp lý xác nhận | Product Owner |
| R-05 | **Nhiều màn hình còn là bản dựng tĩnh** | Một phần màn hình ver 2 chưa nối API thật; khách có thể hiểu nhầm là tính năng đã có. | Trung bình | Tài liệu SRD ghi rõ hiện trạng từng màn hình; mỗi lát cắt nối màn hình của lát đó | Đội phát triển |
| R-06 | **Kết quả làm sạch khác giữa hai hệ** | Thư viện xử lý bảng của Rust có thể cho kết quả khác thư viện Python ở trường hợp biên. | Trung bình | Bộ tệp mẫu chạy qua cả hai và so từng dòng trước khi thay | Đội phát triển |
| R-07 | **Một người, nhiều việc** | Khối lượng xây lại lớn so với nhân lực. | Cao | Làm theo lát cắt có nghiệm thu; một tiến trình thay vì sáu; tài liệu và agent hỗ trợ | Product Owner |
| R-08 | **Lưu dữ liệu khách Việt Nam tại Nhật** | Vùng chính là Tokyo; theo cách hiểu của đội sản phẩm, lưu dữ liệu cá nhân của khách Việt Nam tại đó nhiều khả năng là chuyển dữ liệu ra nước ngoài. | Cao | Hoàn thành thủ tục trước khi đưa dữ liệu thật lên (GAP-033); có thể thêm cell tại Việt Nam cho khách bắt buộc lưu trong nước | Product Owner |
## Giả định

| Mã | Nội dung | Mô tả | Tác động | Cách xử lý | Chủ trì |
|---|---|---|---|---|---|
| A-01 | **Schema hiện tại đủ dùng cho bản mới** | Bản Rust dùng lại schema Postgres, chỉ thêm cột cho nhiều pháp nhân. | Cao | Kiểm lại ở lát S0 khi dựng lớp truy cập dữ liệu | Đội phát triển |
| A-02 | **Frontend không phải đổi khi backend đổi** | Giữ nguyên hợp đồng API thì màn hình đã nối chạy tiếp. | Cao | Kiểm thử hợp đồng cho từng lát cắt | Đội phát triển |
| A-03 | **Mô hình AI nội bộ đủ chất lượng cho tiếng Việt** | Mô hình chạy nội bộ đáp ứng được các tác vụ tóm tắt, hỏi đáp, trích xuất. | Trung bình | Bộ kiểm thử AI đo trên dữ liệu tiếng Việt | Đội phát triển |
## Phụ thuộc

| Mã | Nội dung | Mô tả | Tác động | Cách xử lý | Chủ trì |
|---|---|---|---|---|---|
| D-01 | **Hạ tầng AWS** | Chưa có tài khoản và hạ tầng AWS cho production. | Trung bình | Kiến trúc chạy đầy đủ không cần cloud; vùng và mục tiêu khôi phục đã chốt (CR-008); danh sách việc ở ARCH mục 7 | Product Owner |
| D-02 | **Phần cứng chạy mô hình AI** | Tự chạy mô hình cần GPU. | Trung bình | Quyết định A3 (CR-008): Qwen tự chạy trên máy GPU trong cell; Bedrock chỉ khi tenant có consent | Product Owner |
| D-03 | **Tư vấn pháp lý** | Cần xác nhận yêu cầu về dữ liệu cá nhân và AI ở từng thị trường. | Cao | Lấy ý kiến trước khi ký với khách ở nước mới | Product Owner |
## Câu hỏi mở cấp dự án

| Mã | Nội dung | Mô tả | Tác động | Cách xử lý | Chủ trì |
|---|---|---|---|---|---|
| Q-03 | **Thứ tự ưu tiên giữa các phân hệ sau lát dữ liệu** | Quy trình, tài liệu hay trợ lý AI làm trước. | Trung bình | Product Owner chốt theo nhu cầu của khách đầu tiên | Product Owner |
## Vấn đề đang có

| Mã | Nội dung | Mô tả | Tác động | Cách xử lý | Chủ trì |
|---|---|---|---|---|---|
| I-01 | **Hai cổng dùng chung bộ nhớ đăng nhập** | Đăng nhập admin ở một tab làm tab doanh nghiệp bị đăng xuất. | Thấp | Tách kho đăng nhập ở lát xác thực | Đội phát triển |
| I-02 | **Cờ tin cậy tự mâu thuẫn** | Giao diện báo đủ tin trong khi mô hình không hơn đoán bừa trên dữ liệu thử. | Cao | Năm điều kiện của cờ tin cậy ở PLAN-GAPS mục 3, làm ở lát A1 | Đội phát triển |
| I-03 | **Tiến trình bị dừng khi nạp dữ liệu lớn** | Việc nặng chạy trong tiến trình phục vụ request và hết bộ nhớ. | Cao | Bản mới tách vai worker và hàng đợi | Đội phát triển |