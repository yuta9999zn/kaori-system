---
code: AGENT-OPS
title: "Quy tắc làm việc cho agent AI viết mã"
doc_type: guide
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/ops/AGENT-OPS.md
hash: sha256:cfe4c733471249271e5ba052ebd2da6959e714696b404e5e20f5c2df75e534c4
---

# Quy tắc làm việc cho agent AI viết mã

Agent AI tham gia viết mã và tài liệu của dự án. Tài liệu này quy định agent được làm gì, phải kiểm gì, và khi nào phải dừng để hỏi người.

## 1. Căn cứ làm việc

1. Nghiệp vụ lấy từ bộ tài liệu này. Agent không tự đặt thêm yêu cầu, quy tắc, API hay bảng. Thiếu thì ghi vào [BA-REVIEW](BA-REVIEW.md).
2. Chỉ tài liệu Đã duyệt là căn cứ viết mã. Tài liệu Đang duyệt đọc được nhưng có thể còn đổi.
3. Trích dẫn kèm mã, ví dụ `FR-DATA-003` hoặc `K-13`.

## 2. Vòng làm việc và cổng kiểm

| Vòng | Việc | Cổng bắt buộc |
|---|---|---|
| Tìm hiểu | Đọc tài liệu của phân hệ, bất biến liên quan, mã hiện có | — |
| Lập kế hoạch | Nêu phạm vi, tệp sẽ đổi, cách kiểm | Tài liệu căn cứ ở trạng thái Đã duyệt |
| Thực hiện | Một nhánh một việc; kiểm thử viết trước | — |
| Kiểm chứng | Ba tầng: kiểm thử tự động; chạy trên dữ liệu thật; mở màn hình thật | Mọi kiểm thử đạt; `kdocs check` đạt |
| Bàn giao | Mở PR, mô tả đã làm gì, đã kiểm gì, chưa kiểm gì | CI đạt |

Ba tầng kiểm chứng là bắt buộc: kiểm thử tự động đạt chưa nói được màn hình chạy đúng.

## 3. Việc agent không tự làm

- Duyệt tài liệu; gộp PR vào nhánh chính; ghi đè lịch sử nhánh.
- Xoá dữ liệu; chạy lệnh trên cơ sở dữ liệu production.
- Thêm nhà cung cấp AI ngoài hoặc thêm khoá của nhà cung cấp.
- Nới một ngưỡng kiểm thử cho kiểm thử đạt.
- Đổi một bất biến ở [INV](INV.md).

## 4. Khi nào dừng và hỏi

- Yêu cầu mâu thuẫn với một bất biến hoặc một nguyên tắc ở [PRINCIPLES](PRINCIPLES.md).
- Tài liệu và mã nói khác nhau về nghiệp vụ.
- Việc cần một quyết định về chi phí, pháp lý, hoặc phạm vi.
- Một kiểm thử đang đạt bị hỏng mà không rõ vì sao.

## 5. Báo cáo trung thực

- Không báo "đạt" khi chưa có kết quả của một lần chạy thật.
- Nêu rõ phần chưa kiểm, phần chưa làm, và phần bị bỏ qua.
- Kết quả xấu được báo thẳng; không sửa phép đo cho đẹp.

## 6. Bộ agent rà soát

Năm agent nằm ở `.claude/agents/`, đi cùng repo. Mỗi agent chỉ đọc và báo cáo theo một khuôn cố định; không agent nào sửa tệp. Người viết không tự rà phần của mình: việc rà giao cho agent tương ứng.

| Agent | Rà gì | Dùng khi |
|---|---|---|
| `ba-module-reviewer` | Nội dung tài liệu nghiệp vụ của một phân hệ (yêu cầu, quy tắc, use case, màn hình) so với mã nguồn | Trước khi Product Owner duyệt FDD, PRD, SRD của phân hệ; sau khi mã của phân hệ đổi nhiều |
| `doc-consistency-reviewer` | Mâu thuẫn giữa các tài liệu, số liệu lệch mã, quyết định chưa được phản ánh, thuật ngữ, văn phong | Trước mỗi đợt duyệt; trước khi phát hành một bản của bộ tài liệu |
| `invariant-auditor` | Một thay đổi mã có phá bất biến K-1 tới K-26 hoặc mở lỗ hổng VC-01 tới VC-13 không; dò cùng mẫu lỗi ở chỗ khác | Mọi PR chạm xác thực, phân quyền, truy cập dữ liệu, cửa LLM, tệp tải lên, việc nền |
| `rust-backend-reviewer` | Mã trong `backend/`: lỗi đúng sai, quy tắc kiến trúc (cổng, một kiểu lỗi, log, cấu hình), kiểm thử | Mọi PR chạm `backend/` |
| `screen-flow-verifier` | Một màn hình hoặc use case từ trang tới bảng dữ liệu: đã nối thật chưa, luồng có chạy không | Trước khi nghiệm thu một lát cắt; khi nghi một màn hình là bản dựng tĩnh |

Cách gọi trong Claude Code: nêu tên agent và phạm vi, ví dụ "dùng ba-module-reviewer rà phân hệ DATA". Các agent rà phân hệ có thể chạy song song, mỗi agent một phân hệ.

Phát hiện của agent là căn cứ "Agent báo, chưa kiểm lại" cho tới khi được xác nhận. Phát hiện đã xác nhận được ghi vào nơi đúng của bộ tài liệu: sai lệch thì sửa dữ liệu phân hệ; thiếu sót có giải pháp thì thêm vào [GAPS](GAPS.md); câu hỏi cần quyết định thì thêm vào câu hỏi mở của phân hệ.

## 7. Sau mỗi việc

Cập nhật bộ tài liệu trong cùng PR với thay đổi; chạy `kdocs sync`; ghi vào sổ việc đang làm những gì còn dở và đang chờ ai.
