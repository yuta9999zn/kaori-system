---
code: MSG
title: "Thông báo dùng chung"
doc_type: spec
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/spec/MSG.md
hash: sha256:00a3c46b8607065ae80909f711444892d4f559dc93fc6f1d602c4d314a084c9a
---

# Thông báo dùng chung

Mỗi thông báo hiển thị cho người dùng được định nghĩa một lần ở đây và được nhắc tới bằng mã. Giao diện dịch thông báo theo mã lỗi của backend (xem [ERR-LOG](ERR-LOG.md) mục 3 và 7). Nguồn: `docs/source/data/messages.json`.

## Lỗi hệ thống

| Mã | Thông báo | Xuất hiện khi | Hiển thị | Mã lỗi backend | HTTP |
|---|---|---|---|---|---|
| SYS-ERR1 | Hệ thống đang trong quá trình bảo trì. Vui lòng quay lại sau ít phút. | Lỗi kết nối / mạng: không kết nối được máy chủ. | Toast |  |  |
| SYS-ERR2 | Hệ thống đang trong quá trình bảo trì. Vui lòng quay lại sau ít phút. | Không tìm thấy tài nguyên / máy chủ quá thời gian: hết thời gian chờ tới server. | Toast |  |  |
| SYS-ERR3 | Hệ thống đang trong quá trình bảo trì. Vui lòng quay lại sau ít phút. | Lỗi máy chủ nội bộ / timeout: máy chủ nội bộ gặp sự cố. | Toast | `SYSTEM.INTERNAL_ERROR` | 500 |
| SYS-ERR4 | Hệ thống đang trong quá trình bảo trì. Vui lòng quay lại sau ít phút. | Lỗi runtime: lỗi không xác định khi xử lý. | Toast |  |  |
| SYS-ERR5 | Hệ thống đang trong quá trình bảo trì. Vui lòng quay lại sau ít phút. | Lỗi bộ nhớ / tài nguyên: cạn kiệt bộ nhớ hoặc tài nguyên. | Toast |  |  |
## Lỗi của người dùng

| Mã | Thông báo | Xuất hiện khi | Hiển thị | Mã lỗi backend | HTTP |
|---|---|---|---|---|---|
| USR-ERR1 | Thông tin đăng nhập không chính xác | Lỗi xác thực: người dùng nhập sai thông tin đăng nhập. Hiện ở vùng báo lỗi của trang đăng nhập. | Inline | `AUTH.INVALID_CREDENTIALS` | 401 |
| USR-ERR2 | Không tìm thấy dữ liệu phù hợp. | Không tìm thấy dữ liệu: truy vấn dữ liệu không tồn tại. Nguồn ghi errcode: data.invalid. | Inline |  | 400 |
| USR-ERR3 | Vui lòng nhập [Tên Field]. | Lỗi nhập liệu: bỏ trống trường bắt buộc. | Inline | `VALIDATION.MISSING_FIELD` | 400 |
| USR-ERR4 | [Tên Field] Định dạng dữ liệu không hợp lệ. | Lỗi nhập liệu: sai định dạng dữ liệu. | Inline | `VALIDATION.GENERIC` | 400 |
| USR-ERR5 | [Tên Field] phải có độ dài từ [min] đến [max] ký tự ∣ [Tên Field] không được vượt quá [max] ký tự | Độ dài ngoài phạm vi: số ký tự nằm ngoài giới hạn Min/Max. Dùng câu thứ nhất khi min > 0, câu thứ hai khi min = 0. | Inline | `VALIDATION.GENERIC` | 400 |
| USR-ERR6 | [Tên Field] đã tồn tại trong hệ thống | Nhập trùng: dữ liệu nhập vào đã có trong hệ thống. | Inline | `RESOURCE.CONFLICT` | 409 |
| USR-ERR7 | Giá trị nhập vào [Tên Field] nằm ngoài phạm vi cho phép. | Giá trị ngoài phạm vi cho phép. | Inline | `VALIDATION.GENERIC` | 400 |
| USR-ERR8 | [Tên field bắt đầu] phải diễn ra trước [Tên field kết thúc] | Lỗi khoảng ngày: ngày bắt đầu lớn hơn ngày kết thúc. | Inline |  |  |
| USR-ERR9 | [Tên Field] đã được cập nhật! | Dữ liệu đổi trong lúc sửa: thực thể đã thay đổi trước khi người dùng bấm Lưu. Buộc người dùng tải lại. | Inline |  |  |
| USR-ERR10 | Không được phép nhập khoảng trống | Chuỗi có khoảng trắng không được phép. | Inline |  |  |
| BIZ-ERR1 | Quota LLM hôm nay đã dùng hết. Reset sau [X giờ]. Nâng plan để tăng quota? | Vượt quota LLM token theo ngày: tenant đã dùng hết quota LLM token hôm nay. Response kèm header Retry-After. RFC 7807 type: https://kaori.ai/errors/biz-quota-exceeded. |  | `LLM.QUOTA_EXCEEDED` | 429 |
| BIZ-ERR2 | Quá nhiều workflow đang chạy. Đợi workflow hoàn tất hoặc upgrade plan. | Vượt quota workflow chạy đồng thời: quá 20 workflow chạy cùng lúc. RFC 7807 type: https://kaori.ai/errors/biz-concurrent-limit. |  |  | 429 |
| BIZ-ERR3 | Tính năng [Y] có sẵn từ plan [Z]. [Nâng plan] | Plan không có tính năng: tính năng cần plan ENT_MID trở lên. Nguồn ghi errcode: plan.gate. RFC 7807 type: https://kaori.ai/errors/biz-plan-gated. |  |  | 403 |
| BIZ-ERR4 | Hành động vượt ngưỡng [N] cần Manager duyệt. Đã gửi request to [Manager-name]. | Cần Manager duyệt: hành động vượt ngưỡng nên phải chờ Manager duyệt. Yêu cầu được đưa vào hàng đợi. RFC 7807 type: https://kaori.ai/errors/biz-approval-required. |  |  | 202 |
| BIZ-ERR5 | Hành động này cần CFO duyệt do giá trị lớn. SLA: 24 giờ. | Cần CFO duyệt: giảm giá trên 25% hoặc số tiền trên 100 triệu VNĐ. RFC 7807 type: https://kaori.ai/errors/biz-cfo-approval-required. |  |  | 202 |
| BIZ-ERR6 | Tenant chưa consent dùng AI bên ngoài. Liên hệ admin. | Vi phạm K-4: gọi LLM bên ngoài khi consent_external=false. Backend tự chuyển về Qwen local, UI hiện cảnh báo. RFC 7807 type: https://kaori.ai/errors/biz-consent-external-required. |  | `LLM.CONSENT_DENIED` | 403 |
| BIZ-ERR7 | Tenant này yêu cầu data residency. Mọi xử lý chạy local Qwen. | Chính sách data_residency_strict: tenant bật data_residency_strict=true nên chặn AI bên ngoài. RFC 7807 type: https://kaori.ai/errors/biz-data-residency-strict. |  |  |  |
| BIZ-ERR8 | Workflow đã active. Tạo version mới để thay đổi. | Xung đột trạng thái workflow: gọi POST /publish trên workflow đã active. RFC 7807 type: https://kaori.ai/errors/biz-workflow-already-active. |  |  | 409 |
| BIZ-ERR9 | Phiên bản workflow đã lưu (K-2). Tạo version mới. | Xung đột phiên bản workflow (K-2, bất biến): cố UPDATE một phiên bản snapshot. RFC 7807 type: https://kaori.ai/errors/biz-version-immutable. |  |  | 409 |
| BIZ-ERR10 | Workflow đang được [User B] chỉnh. Vui lòng đợi hoặc liên hệ. | Xung đột khoá ở trình sửa workflow: người dùng B đang khoá workflow, người dùng A cố sửa. RFC 7807 type: https://kaori.ai/errors/biz-edit-locked. |  |  | 423 |
| BIZ-ERR11 | Workspace đã được tạo từ ngành [X]. Để đổi: tạo Change Request hoặc force redo (destructive). | Đã bootstrap rồi: tenant đã bootstrap theo ngành và chạy lại mà không có force. RFC 7807 type: https://kaori.ai/errors/biz-already-bootstrapped. |  |  | 409 |
| BIZ-ERR13 | Phải có ≥1 MANAGER active. Cấp role mới cho user khác trước. | Bảo vệ MANAGER cuối cùng: cố hạ quyền hoặc vô hiệu hoá user MANAGER cuối cùng. RFC 7807 type: https://kaori.ai/errors/biz-last-manager-protection. |  |  | 409 |
| BIZ-ERR14 | Workflow YAML không hợp lệ: [chi tiết]. Xem CLAUDE.md §4 K-17. | Workflow YAML không hợp lệ: file YAML import không qua kiểm tra schema (ví dụ thiếu side_effect_class theo K-17). RFC 7807 type: https://kaori.ai/errors/biz-workflow-yaml-invalid. |  |  | 422 |
## Xác nhận

| Mã | Thông báo | Xuất hiện khi | Hiển thị | Mã lỗi backend | HTTP |
|---|---|---|---|---|---|
| CFM-1 | Xoá vĩnh viễn [Name]? Không thể hoàn tác. | Xác nhận xoá vĩnh viễn. Nút: [Hủy] và [Xác nhận xoá]. | Dialog |  |  |
| CFM-2 | Force re-bootstrap sẽ XOÁ TOÀN BỘ config hiện tại và tạo lại. Tiếp tục? | Xác nhận ép chạy lại bootstrap (force re-bootstrap). | Dialog |  |  |
| CFM-3 | Có thay đổi chưa lưu. Rời trang sẽ mất các thay đổi này. Tiếp tục? | Xác nhận bỏ các thay đổi chưa lưu. | Dialog |  |  |
| CFM-4 | Promote workflow B làm baseline mới? Workflow A sẽ archive. | Xác nhận promote workflow B trong A/B test. | Dialog |  |  |
| CFM-5 | Xoá [N] item đã chọn? Không thể hoàn tác. | Xác nhận xoá hàng loạt. | Dialog |  |  |
| CFM-6 | Vô hiệu hoá user [name]? User sẽ không login được nhưng dữ liệu giữ lại. | Xác nhận vô hiệu hoá user. | Dialog |  |  |
| CFM-7 | Huỷ subscription? Tenant sẽ chuyển sang plan PILOT sau [X ngày]. | Xác nhận huỷ subscription. | Dialog |  |  |
## Thành công

| Mã | Thông báo | Xuất hiện khi | Hiển thị | Mã lỗi backend | HTTP |
|---|---|---|---|---|---|
| SUC-1 | Đã lưu thay đổi [Name]. | Lưu thành công. |  |  |  |
| SUC-2 | Đã upload [N] file thành công. | Upload hoàn tất. |  |  |  |
| SUC-3 | Workflow [Name] đã active từ [time]. | Workflow đã được publish. |  |  |  |
| SUC-4 | Workflow run [Run-ID] hoàn tất sau [X phút]. | Lượt chạy workflow hoàn tất. |  |  |  |
| SUC-5 | Đã approve. Workflow tiếp tục step kế. | Yêu cầu duyệt đã được chấp thuận. |  |  |  |
| SUC-6 | Đã tạo workspace cho ngành [X]. Click 'Đi tới Dashboard' để bắt đầu. | Bootstrap hoàn tất. |  |  |  |
| SUC-7 | Đã gửi email mời tới [email]. Link hết hạn sau 72 giờ. | Đã mời người dùng. |  |  |  |
| SUC-8 | Export [filename] sẵn sàng download. Hết hạn sau 7 ngày. | File export đã sẵn sàng. |  |  |  |
## Thông tin

| Mã | Thông báo | Xuất hiện khi | Hiển thị | Mã lỗi backend | HTTP |
|---|---|---|---|---|---|
| BIZ-ERR12 | (Không hiển thị thông báo — trả lại response đã lưu, HTTP 200) | Lặp lại idempotency: gửi cùng Idempotency-Key nên hệ thống trả lại response đã lưu. Người dùng không thấy gì. |  |  | 200 |
| BIZ-ERR15 | AI tin cậy thấp. Vui lòng review thủ công trước action. | Độ tin cậy AI quá thấp: confidence của insight dưới 0.40 nên chặn hành động. Nguồn ghi: mang tính thông tin, không phải lỗi. |  |  |  |
| INF-1 | Pipeline đang chạy. ETA: [X phút]. Bạn sẽ nhận notification khi xong. | Pipeline đang chạy. |  |  |  |
| INF-2 | Task đã queue. Vị trí: [N]. | Tác vụ nền đã vào hàng đợi. |  |  |  |
| INF-3 | Đang tải [N] thêm… | Đang tải thêm kết quả. |  |  |  |
| INF-4 | Bạn đang xem version [X]. Chỉ đọc — không sửa được. | Chế độ chỉ đọc. |  |  |  |
| INF-5 | Đang replay workflow run [Run-ID] từ event store. | Chế độ replay. |  |  |  |
| INF-6 | Phiên bản mới của workflow [Name] đã được publish. [Switch] | Có phiên bản mới. |  |  |  |
| HLP-1 | Nhập email cá nhân, ví dụ: nguyen.an@company.com | Gợi ý nhập (tooltip / placeholder) cho trường Email. | Inline |  |  |
| HLP-2 | Nhập SĐT VN, có thể có +84 hoặc 0 đầu, ví dụ: 0912345678 | Gợi ý nhập (tooltip / placeholder) cho trường số điện thoại. | Inline |  |  |
| HLP-3 | Mã số thuế 10 số (hoặc 10-3 số cho chi nhánh) | Gợi ý nhập (tooltip / placeholder) cho trường mã số thuế. | Inline |  |  |
| HLP-4 | Nhập số VND, dấu phẩy phân cách hàng nghìn tự động | Gợi ý nhập (tooltip / placeholder) cho trường số tiền VND. | Inline |  |  |
| HLP-5 | Nhập % giảm giá (0-50). >25% sẽ cần CFO duyệt. | Gợi ý nhập (tooltip / placeholder) cho trường phần trăm giảm giá. | Inline |  |  |
| HLP-6 | Tên workflow ngắn gọn, dễ nhận biết. Không quá 50 ký tự. | Gợi ý nhập (tooltip / placeholder) cho trường tên workflow. | Inline |  |  |
| HLP-7 | Chọn ngành phù hợp nhất. Có thể đổi sau qua Change Request. | Gợi ý nhập (tooltip / placeholder) cho ô chọn ngành. | Inline |  |  |
| HLP-8 | AI confidence dưới ngưỡng này sẽ chuyển sang human review. | Gợi ý nhập (tooltip / placeholder) cho trường ngưỡng confidence. | Inline |  |  |
## Cảnh báo

| Mã | Thông báo | Xuất hiện khi | Hiển thị | Mã lỗi backend | HTTP |
|---|---|---|---|---|---|
| WRN-1 | Giá trị '[X]' đã deprecated, dùng '[Y]' thay thế. Sẽ remove ở Phase 3. | Dùng giá trị đã deprecated. Vẫn cho phép tiếp tục. |  |  |  |
| WRN-2 | Đã dùng 80% quota [Y]. Cân nhắc upgrade plan. | Cảnh báo mềm về quota: đã dùng trên 80%. Vẫn cho phép tiếp tục. |  |  |  |
| WRN-3 | AI tin cậy [X]% — review trước khi action. | Độ tin cậy của AI thấp. Vẫn cho phép tiếp tục. |  |  |  |
| WRN-4 | Pipeline chậm hơn baseline 20% — kiểm tra dependency hoặc data size. | Pipeline chạy chậm. Vẫn cho phép tiếp tục. |  |  |  |
| WRN-5 | [N]/[M] cards completed. [M-N] cards skipped với reason: [...]. | Lượt chạy workflow chỉ thành công một phần. |  |  |  |
| WRN-6 | OCR confidence [X]% (threshold 60%). Verify text trước khi promote. | Độ tin cậy OCR ở sát ngưỡng. |  |  |  |
| WRN-7 | Phát hiện PII chưa mask trong input. K-5 redact step recommended. | Báo động PII: phát hiện PII chưa che trong dữ liệu đầu vào. |  |  |  |
| WRN-8 | Snapshot cập nhật lúc [HH:MM hôm qua]. Cron lỗi — kiểm tra ops. | Snapshot đã cũ. |  |  |  |