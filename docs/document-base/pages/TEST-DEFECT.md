---
code: TEST-DEFECT
title: "Quản lý lỗi"
doc_type: test
version: 0.2.0
status: in_review
updated: 2026-11-23
source: docs/source/pages/test/TEST-DEFECT.md
hash: sha256:4ab9789efb8e2cfc79d4400e95caed2f096429c6ee722b43cacd590950f56f16
---

# Quản lý lỗi

Quy trình chia ba lớp: **tiếp nhận** (ghi nhận, xác minh), **xử lý** (phân công, sửa) và **xác nhận** (kiểm thử, đóng). Hai điều không được đánh đồng:

- **Có PR** không có nghĩa là **đã sửa**. Người khác người sửa mới xác nhận được.
- **Không tái hiện được** không có nghĩa là **không phải lỗi**.

Công cụ: mỗi lỗi là một issue GitHub tạo từ mẫu "Báo lỗi". Trạng thái, mức độ và độ ưu tiên là nhãn `status:`, `severity:`, `priority:`.

## 1. Vòng đời một lỗi

```mermaid
stateDiagram-v2
    [*] --> NEW: Phát hiện
    NEW --> TRIAGED: Bắt đầu xác minh
    TRIAGED --> CONFIRMED: Hợp lệ, đủ thông tin
    TRIAGED --> NEED_INFO: Thiếu thông tin
    TRIAGED --> CANNOT_REPRODUCE: Đủ thông tin nhưng không tái hiện được
    TRIAGED --> REJECTED: Đúng thiết kế
    TRIAGED --> DUPLICATE: Trùng lỗi đã có
    NEED_INFO --> TRIAGED: Có thêm thông tin
    NEED_INFO --> CANNOT_REPRODUCE: Quá 14 ngày không có thông tin
    CANNOT_REPRODUCE --> TRIAGED: Xuất hiện lại hoặc có dữ liệu mới
    CONFIRMED --> IN_PROGRESS: Nhận việc
    CONFIRMED --> DEFERRED: Hoãn có chủ
    DEFERRED --> CONFIRMED: Tới hạn xem lại
    IN_PROGRESS --> READY_FOR_TEST: Đủ điều kiện bàn giao
    READY_FOR_TEST --> TESTING: Bắt đầu kiểm
    TESTING --> CLOSED: Đạt
    TESTING --> REOPENED: Không đạt
    CLOSED --> REOPENED: Tái phát cùng gốc rễ
    REOPENED --> IN_PROGRESS
```

| Trạng thái | Nghĩa | Ai chuyển tới |
|---|---|---|
| `NEW` — Mới | Vừa ghi nhận | Người báo lỗi |
| `TRIAGED` — Đang xác minh | Kiểm tính hợp lệ, mức độ, độ ưu tiên, thông tin tái hiện | Product Owner |
| `NEED_INFO` — Chờ thông tin | Thiếu bước tái hiện, dữ liệu, ảnh hoặc video. Ghi rõ còn thiếu gì và hỏi ai | Người xác minh |
| `CANNOT_REPRODUCE` — Chưa tái hiện được | Đã đủ thông tin mà vẫn không tái hiện được. Ghi lý do: thiếu dữ liệu, môi trường khác, hay chỉ xảy ra trong điều kiện hiếm. Lỗi vẫn mở để theo dõi, không bị coi là "không phải lỗi" | Người xác minh |
| `REJECTED` — Không phải lỗi | Hệ thống chạy đúng thiết kế, có dẫn chiếu tới yêu cầu hoặc quy tắc. Nếu chính thiết kế cần đổi thì mở yêu cầu thay đổi ([CR](CR.md)) và gắn đường dẫn | Product Owner |
| `DUPLICATE` — Trùng | Gắn số issue gốc | Người xác minh |
| `CONFIRMED` — Đã xác nhận | Hợp lệ, có mức độ và độ ưu tiên, vào danh sách xử lý | Product Owner |
| `DEFERRED` — Hoãn có chủ | Lỗi thật nhưng chấp nhận chưa sửa. Bắt buộc ghi lý do, người chịu và ngày xem lại. Không được hoãn lỗi mức Chặn | Product Owner |
| `IN_PROGRESS` — Đang sửa | Người sửa đã nhận, đang tìm gốc rễ và sửa | Người sửa |
| `READY_FOR_TEST` — Chờ kiểm | Người sửa xong phần mình (điều kiện ở mục 2) | Người sửa |
| `TESTING` — Đang kiểm | Người kiểm làm việc trên đúng phiên bản và môi trường | Người kiểm |
| `CLOSED` — Đã đóng | Đủ điều kiện đóng (mục 2) | Người kiểm |
| `REOPENED` — Mở lại | Kiểm không đạt, hoặc lỗi tái phát sau khi đóng. Tái phát với gốc rễ khác thì mở lỗi mới, gắn đường dẫn tới lỗi cũ | Người kiểm |

## 2. Điều kiện chuyển trạng thái

| Chuyển | Điều kiện |
|---|---|
| `NEW` → `CONFIRMED` | Có bước tái hiện, kết quả mong đợi (khớp yêu cầu, có dẫn chiếu), kết quả thật, mức độ, độ ưu tiên |
| `IN_PROGRESS` → `READY_FOR_TEST` | PR có kiểm thử tái hiện lỗi; đã thấy kiểm thử đó **đỏ trên mã cũ và xanh trên mã mới** (TR-05). Gốc rễ ghi trong issue, kèm kết quả dò "cùng lỗi ở chỗ khác". CI xanh. Lỗi chạm xác thực, phân quyền hay dữ liệu tenant thì đã qua rà soát độc lập. Ghi rõ phiên bản nào chứa bản sửa và cách kiểm |
| `TESTING` → `CLOSED` | Bản sửa đã gộp và chạy trên môi trường kiểm thử, đúng phiên bản ghi trong issue. Kiểm trên **dữ liệu thật và màn hình thật**, không chỉ chạy kiểm thử tự động. Kiểm hồi quy các chức năng lân cận. Người kiểm khác người sửa với lỗi mức Chặn và Cao. Ghi phiên bản đã kiểm và kết quả |

## 3. Mức độ và độ ưu tiên

Hai trục khác nhau. **Mức độ** là lỗi gây hại tới đâu; **độ ưu tiên** là phải sửa lúc nào. Một lỗi chính tả có mức độ Thấp, nhưng có độ ưu tiên P1 nếu nằm trên trang đăng nhập đúng tuần đưa khách mới vào dùng.

| Mức độ | Nghĩa |
|---|---|
| Chặn | Lộ dữ liệu (nhất là chéo tenant), mất dữ liệu, không dùng được hệ thống, vi phạm một bất biến K-1..K-26 ([INV](INV.md)) |
| Cao | Một tính năng chính sai kết quả hoặc không dùng được |
| Trung bình | Có cách đi vòng |
| Thấp | Trình bày, diễn đạt |

| Độ ưu tiên | Xử lý |
|---|---|
| P0 | Dừng mọi việc khác. Mặc định cho lỗi mức Chặn |
| P1 | Trong lát cắt hiện tại |
| P2 | Xếp lịch |
| P3 | Gom lại, làm khi tiện |

Lỗi lộ hoặc mất dữ liệu khách còn kích hoạt xử lý sự cố: khoanh vùng tenant bị ảnh hưởng, giữ bằng chứng (log theo `error_id`, `trace_id`), đánh giá nghĩa vụ báo cáo theo [LEGAL](LEGAL.md). Lỗi của tính năng AI ghi thêm vào sổ sự cố AI (K-26).

## 4. Một báo cáo lỗi gồm

| Nhóm | Trường |
|---|---|
| Nhận diện | Số issue, tiêu đề, mô tả |
| Phân loại | Phân hệ, tính năng, loại lỗi (chức năng, dữ liệu, bảo mật, hiệu năng, giao diện) |
| Mức độ | Mức độ, độ ưu tiên |
| Tái hiện | Bước tái hiện, kết quả mong đợi (dẫn chiếu yêu cầu), kết quả thật |
| Môi trường | Môi trường, phiên bản, trình duyệt hoặc thiết bị |
| Dấu vết | `error_id` và `trace_id` từ phản hồi lỗi ([ERR-LOG](ERR-LOG.md)); mã doanh nghiệp bị ảnh hưởng; bất biến bị vi phạm nếu có |
| Phân công | Người báo, người sửa, người rà soát, người kiểm |
| Kỹ thuật | Gốc rễ, cùng lỗi ở chỗ khác, PR, commit |
| Kiểm thử | Kết quả, người kiểm, phiên bản đã kiểm |
| Theo dõi | Thời điểm tạo, cập nhật, đóng (GitHub tự ghi) |

## 5. Vai trò

| Vai | Trách nhiệm |
|---|---|
| Người báo lỗi (khách, người kiểm, nhân viên hỗ trợ) | Ghi nhận, cung cấp dữ liệu tái hiện |
| Product Owner (kiêm phân tích nghiệp vụ và quản lý dự án) | Xác minh nghiệp vụ, chốt kết quả mong đợi, mức độ, độ ưu tiên, phân công; quyết định hoãn và từ chối |
| Người sửa | Tìm gốc rễ, viết kiểm thử tái hiện, sửa, mở PR |
| Người rà soát | Rà PR. Lỗi chạm xác thực, phân quyền, dữ liệu tenant thì thêm rà soát bất biến (agent `invariant-auditor`) |
| Người kiểm | Kiểm trên môi trường kiểm thử, kiểm hồi quy, đóng hoặc mở lại |

Một người có thể giữ nhiều vai khi đội nhỏ. Có một ràng buộc không đổi: với lỗi mức Chặn và Cao, người sửa không tự đóng lỗi của mình.

## 6. Quy tắc sửa

1. Viết kiểm thử tái hiện lỗi và thấy nó đỏ trên mã cũ (TR-05).
2. Tìm gốc rễ trước khi vá; dò xem cùng lỗi có ở chỗ khác không.
3. Mỗi lỗi một PR.
4. Lỗi tìm thấy ngoài phạm vi việc đang làm thì mở issue riêng và báo, không tự mở rộng phạm vi.
5. Thử đột biến cho chốt quan trọng: gỡ chốt thì kiểm thử phải đỏ. Mỗi lần thử phải build lại thật (khôi phục tệp xong thì cập nhật thời điểm sửa tệp), nếu không binary còn mang đột biến cũ và kết quả sai.

Bước 2 là bài học: lỗi biến phiên rỗng được tìm thấy ở một service, và khi dò thì có ở cả ba. Bước 5 cũng là bài học: ngày 23/11/2026 một đợt thử đột biến cho kết quả lẫn lộn vì cargo không build lại sau khi khôi phục tệp.
