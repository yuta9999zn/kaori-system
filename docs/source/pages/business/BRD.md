---
code: BRD
title: "Yêu cầu nghiệp vụ (BRD)"
doc_type: brd
section: 2
order: 10
---
| Mục | Nội dung |
|---|---|
| Sản phẩm | Kaori: nền tảng chuyển đổi số bằng dữ liệu và AI cho doanh nghiệp |
| Căn cứ | [[page:PRINCIPLES]]; các tài liệu BA phiên bản trước ở `docs/ba/`; mã nguồn hiện tại |
| Tài liệu con | [[page:FDD]] · [[page:UC]] · [[page:STAKEHOLDERS]] · [[page:RAID]] · [[page:CR]] · [[page:BA-REVIEW]] |

## 1. Bối cảnh và mục tiêu

Doanh nghiệp có dữ liệu ở nhiều nơi (bảng tính, phần mềm kế toán, tài liệu giấy và tệp) nhưng không biến được thành quyết định: dữ liệu không sạch, không ai chịu trách nhiệm phân tích, và kết quả phân tích không dẫn tới hành động. [[page:PRINCIPLES]] mục 2 nêu các nguyên nhân thất bại phổ biến của chuyển đổi số và cách Kaori đáp ứng.

Yêu cầu nghiệp vụ dưới đây đã được đối chiếu với mười một xu hướng chuyển đổi số tới 2030 và tầm nhìn 2045 ở [[page:TRENDS]] (CR-010). Mỗi yêu cầu ghi xu hướng làm căn cứ ở cột Nguồn.

**Mục tiêu kinh doanh**

| # | Mục tiêu | Đo bằng |
|---|---|---|
| 1 | Doanh nghiệp ra quyết định dựa trên dữ liệu | Doanh thu có nguy cơ mất đã được xử lý (chỉ số North Star) |
| 2 | Rút ngắn thời gian từ dữ liệu thô tới phát hiện dùng được | Thời gian từ lúc tải tệp lên tới lúc có kết quả phân tích |
| 3 | Doanh nghiệp thấy rõ giá trị của chuyển đổi số | Giá trị ròng theo kỳ so với chi phí |
| 4 | Một nền tảng phục vụ được từ doanh nghiệp nhỏ tới tập đoàn nhiều pháp nhân | Số pháp nhân và chi nhánh trên cùng một workspace |
| 5 | Khách tin giao dữ liệu | Không có sự cố lộ dữ liệu giữa các tenant |

## 2. Phạm vi

**Trong phạm vi:** mười một phân hệ ở mục 5; hai cổng web (`/p2` cho doanh nghiệp, `/platform` cho nhân viên Kaori); giao diện năm ngôn ngữ.

**Ngoài phạm vi ở giai đoạn này:** ứng dụng di động; chợ ứng dụng; kết nối trực tiếp tới phần mềm kế toán và bán hàng của bên thứ ba (GAP-024 đề xuất cách làm sau lát dữ liệu).

Các động cơ phân tích vẫn trong phạm vi: chúng phục vụ tiếp trong lúc được xây lại theo bốn lát A1–A4 (CR-009).

## 3. Các bên liên quan

{{macro:stakeholders}}

## 4. Tổng quan quy trình nghiệp vụ

Vòng chuyển đổi số sáu bước ở [[page:PRINCIPLES]] mục 3 là quy trình nghiệp vụ cấp cao nhất. Quy trình chi tiết của từng phân hệ nằm ở tài liệu FDD của phân hệ đó.

## 5. Các phân hệ

{{macro:modules}}

## 6. Yêu cầu nghiệp vụ

{{macro:requirements type=BR}}

Yêu cầu chức năng chi tiết (mã `FR-<PHÂN HỆ>-nnn`) nằm ở FDD của từng phân hệ; ma trận truy vết ở [[page:RTM]].

## 7. Quy tắc nghiệp vụ

Hai mươi sáu bất biến hệ thống ở [[page:INV]] áp dụng cho mọi phân hệ. Quy tắc riêng của từng phân hệ:

{{macro:rules}}

## 8. Yêu cầu phi chức năng và ràng buộc

{{macro:requirements type=NFR}}

{{macro:requirements type=CON}}

## 9. Tiêu chí chấp nhận

{{macro:acceptance}}

## 10. Use case

Danh mục đầy đủ ở [[page:UC]].

## 11. Hiện trạng so với yêu cầu

Bảng dưới đếm yêu cầu chức năng theo hiện trạng trong mã nguồn hiện tại, và màn hình theo mức độ đã nối API thật. Đây là điểm xuất phát của bản xây lại ([[page:REBUILD-RUST]]).

{{macro:status-summary}}

## 12. Rủi ro, giả định, phụ thuộc

{{macro:raid type=Risk}}

Danh sách đầy đủ: [[page:RAID]].

## 13. Tiêu chí thành công

| Tiêu chí | Cách kiểm |
|---|---|
| Một doanh nghiệp mới đi hết vòng sáu bước trên dữ liệu thật của mình | Kịch bản nghiệm thu với khách đầu tiên |
| Không có lộ dữ liệu giữa các tenant | Bộ kiểm thử bất biến; kiểm thử xâm nhập |
| Mọi phát hiện hiển thị kèm mức tin cậy đúng | Kiểm thử AI ở [[page:TEST-AI]] |
| Cùng một image chạy ở mọi môi trường | AC-005 |
| Bộ tài liệu khớp mã nguồn | Lệnh kiểm của bộ tài liệu đạt trong CI |

## 14. Định nghĩa "xong" của một lát cắt

1. Tài liệu của lát cắt (FDD, PRD, SRD liên quan) ở trạng thái Đã duyệt.
2. Màn hình của lát cắt chạy với backend mới, trên dữ liệu thật.
3. Kiểm thử hợp đồng API và kiểm thử bất biến liên quan đều đạt.
4. Ca kiểm thử chức năng của các use case trong lát cắt đều đạt.
5. Service cũ tương ứng đã xoá; bộ tài liệu đã cập nhật.
