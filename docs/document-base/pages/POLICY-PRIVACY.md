---
code: POLICY-PRIVACY
title: "Chính sách bảo vệ dữ liệu cá nhân (bản nháp)"
doc_type: policy
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/business/POLICY-PRIVACY.md
hash: sha256:d1e1536cef8182db93ec5f14250396efd40f1102e6006418f7f4564832e6198b
---

# Chính sách bảo vệ dữ liệu cá nhân (bản nháp)

:::warning Bản nháp, chưa có hiệu lực
Văn bản này do đội sản phẩm soạn để làm rõ yêu cầu của hệ thống. Nó phải được luật sư rà soát và Product Owner duyệt trước khi phát hành cho người dùng. Các chỗ trong ngoặc vuông là thông tin cần điền.
:::

Phiên bản nháp 0.1 · Ngôn ngữ gốc: tiếng Việt · Căn cứ: [LEGAL](LEGAL.md)

## 1. Chính sách này nói về điều gì

Chính sách này cho Người dùng biết Kaori xử lý dữ liệu cá nhân nào của Người dùng, để làm gì, trong bao lâu, chia sẻ với ai, và Người dùng có quyền gì.

Chính sách này áp dụng cho dữ liệu tài khoản của Người dùng. Với dữ liệu mà doanh nghiệp tải lên nền tảng (ví dụ danh sách khách hàng của doanh nghiệp), doanh nghiệp là bên quyết định mục đích xử lý; Kaori xử lý theo chỉ dẫn của doanh nghiệp.

## 2. Dữ liệu Kaori xử lý

| Loại dữ liệu | Ví dụ | Nguồn |
|---|---|---|
| Thông tin tài khoản | Họ tên, thư điện tử công việc, số điện thoại, tên doanh nghiệp, vai trò | Người dùng hoặc doanh nghiệp cung cấp |
| Thông tin đăng nhập | Mật khẩu ở dạng đã băm, thiết lập xác thực nhiều lớp, phiên đăng nhập | Phát sinh khi sử dụng |
| Nhật ký sử dụng | Thời điểm đăng nhập, địa chỉ mạng, trình duyệt, thao tác đã thực hiện | Phát sinh khi sử dụng |
| Nội dung trao đổi với trợ lý AI | Câu hỏi và câu trả lời | Người dùng nhập |
| Bằng chứng đồng ý | Phiên bản văn bản đã đồng ý, thời điểm, cách đồng ý | Phát sinh khi đồng ý |

Kaori không yêu cầu Người dùng cung cấp dữ liệu cá nhân nhạy cảm để dùng tài khoản.

## 3. Mục đích xử lý

| Mục đích | Dữ liệu dùng |
|---|---|
| Tạo và quản lý tài khoản, xác thực, phân quyền | Thông tin tài khoản, thông tin đăng nhập |
| Cung cấp các tính năng của nền tảng | Thông tin tài khoản, nội dung trao đổi với trợ lý AI |
| Bảo đảm an toàn, phát hiện truy cập trái phép, điều tra sự cố | Nhật ký sử dụng |
| Kiểm toán và tuân thủ pháp luật | Nhật ký sử dụng, bằng chứng đồng ý |
| Thông báo liên quan tới dịch vụ | Thư điện tử |
| Tính cước và hỗ trợ khách hàng | Thông tin tài khoản |

Kaori không bán dữ liệu cá nhân. Kaori không dùng dữ liệu của doanh nghiệp này để phục vụ doanh nghiệp khác.

## 4. Trí tuệ nhân tạo

1. Mặc định, mô hình AI chạy trong hạ tầng của Kaori; dữ liệu không được gửi cho bên thứ ba.
2. Khi doanh nghiệp bật tuỳ chọn dùng nhà cung cấp mô hình bên ngoài, dữ liệu cá nhân (thư điện tử, số điện thoại, số giấy tờ, họ tên) được che trước khi gửi. [Việc che họ tên đang được hoàn thiện (GAP-016); văn bản chỉ được phát hành khi tính năng này chạy.]
3. Nhận dạng ký tự từ ảnh và tạo chỉ mục tìm kiếm luôn chạy trong hạ tầng của Kaori.
4. Mỗi lượt gọi mô hình được ghi nhật ký để kiểm toán.

## 5. Chia sẻ dữ liệu

| Bên nhận | Lý do |
|---|---|
| Doanh nghiệp của Người dùng | Quản lý của doanh nghiệp thấy tài khoản và hoạt động của người dùng thuộc doanh nghiệp mình |
| Nhà cung cấp hạ tầng: Amazon Web Services, vùng Tokyo và Osaka (dự kiến) | Lưu trữ và vận hành hệ thống, theo hợp đồng xử lý dữ liệu |
| Nhà cung cấp mô hình AI bên ngoài, ví dụ Amazon Bedrock, chỉ khi doanh nghiệp bật | Xử lý yêu cầu AI; dữ liệu cá nhân đã được che |
| Cơ quan nhà nước có thẩm quyền | Khi pháp luật yêu cầu |

## 6. Nơi lưu và chuyển dữ liệu

Dữ liệu dự kiến được lưu tại Nhật Bản: vùng chính Tokyo, vùng dự phòng Osaka. Đây là chuyển dữ liệu ra ngoài Việt Nam; [căn cứ và thủ tục do pháp chế điền]. Dữ liệu của mỗi pháp nhân được lưu tại vùng được chỉ định cho pháp nhân đó; doanh nghiệp có yêu cầu lưu tại Việt Nam được phục vụ tại vùng ở Việt Nam [khi có].

## 7. Thời hạn lưu

| Dữ liệu | Thời hạn |
|---|---|
| Thông tin tài khoản | Trong thời gian tài khoản hoạt động, và [số] ngày sau khi tài khoản bị đóng |
| Nhật ký sử dụng | [số] tháng |
| Bằng chứng đồng ý | [thời hạn do pháp chế xác nhận] |
| Nhật ký kiểm toán | [thời hạn theo quy định] |

## 8. Quyền của Người dùng

Người dùng có quyền: được biết việc xử lý dữ liệu của mình; đồng ý hoặc không đồng ý; rút lại sự đồng ý; xem, chỉnh sửa dữ liệu của mình; yêu cầu xoá, hạn chế xử lý, cung cấp dữ liệu; phản đối việc xử lý; khiếu nại. Người dùng thực hiện tại mục "Quyền riêng tư" trong cài đặt tài khoản, hoặc liên hệ theo mục 11. Kaori trả lời trong thời hạn pháp luật quy định.

## 9. Rút lại sự đồng ý

Người dùng rút lại sự đồng ý được bất cứ lúc nào. Khi rút: tài khoản ngừng dùng được nền tảng; dữ liệu của doanh nghiệp không bị xoá vì thuộc về doanh nghiệp; dữ liệu tài khoản được xoá sau thời hạn ở mục 7. Việc rút lại không ảnh hưởng tới tính hợp pháp của việc xử lý trước đó.

## 10. Bảo vệ dữ liệu

Dữ liệu của mỗi doanh nghiệp được tách biệt ở tầng cơ sở dữ liệu. Mật khẩu được băm. Trường nhạy cảm được mã hoá bằng khoá riêng của doanh nghiệp. Truy cập của nhân viên Kaori được ghi nhật ký. Khi có sự cố ảnh hưởng tới dữ liệu cá nhân, Kaori thông báo cho Người dùng, doanh nghiệp và cơ quan có thẩm quyền theo quy định.

## 11. Liên hệ

[Tên pháp nhân; người phụ trách bảo vệ dữ liệu cá nhân; địa chỉ; thư điện tử.]

## 12. Thay đổi chính sách

Mỗi lần thay đổi là một phiên bản mới, nêu rõ điều đã đổi. Thay đổi có ảnh hưởng tới quyền của Người dùng chỉ áp dụng sau khi Người dùng đồng ý phiên bản mới.
