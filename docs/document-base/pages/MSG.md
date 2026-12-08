---
code: MSG
title: "Thông báo dùng chung"
doc_type: spec
version: 0.5.0
status: in_review
updated: 2026-12-08
source: docs/source/pages/spec/MSG.md
hash: sha256:a15277d838da47bb34342dcc56281258212e4d66267939ea678ad62e1b51747d
---

# Thông báo dùng chung

Mỗi thông báo hiển thị cho người dùng được định nghĩa một lần ở đây và được nhắc tới bằng mã. Giao diện dịch thông báo theo mã lỗi của backend (xem [ERR-LOG](ERR-LOG.md) mục 3 và 7). Nguồn: `docs/source/data/messages.json`.

## Lỗi hệ thống

| Mã | Thông báo | Xuất hiện khi | Hiển thị | Mã lỗi backend | HTTP |
|---|---|---|---|---|---|
| SYS-ERR1 | Hệ thống đang trong quá trình bảo trì. Vui lòng quay lại sau ít phút. | Lỗi kết nối / mạng: không kết nối được máy chủ. | Toast |  |  |
| SYS-ERR2 | Hệ thống đang trong quá trình bảo trì. Vui lòng quay lại sau ít phút. | Không tìm thấy tài nguyên / máy chủ quá thời gian: hết thời gian chờ tới server. | Toast |  |  |
| SYS-ERR3 | Hệ thống đang trong quá trình bảo trì. Vui lòng quay lại sau ít phút. | Lỗi máy chủ nội bộ / timeout: máy chủ nội bộ gặp sự cố. Mã `SYSTEM.INTERNAL_ERROR` là của hệ cũ; nền Rust trả `INTERNAL.UNEXPECTED` (SYS-ERR16). | Toast | `SYSTEM.INTERNAL_ERROR` | 500 |
| SYS-ERR4 | Hệ thống đang trong quá trình bảo trì. Vui lòng quay lại sau ít phút. | Lỗi runtime: lỗi không xác định khi xử lý. | Toast |  |  |
| SYS-ERR5 | Hệ thống đang trong quá trình bảo trì. Vui lòng quay lại sau ít phút. | Lỗi bộ nhớ / tài nguyên: cạn kiệt bộ nhớ hoặc tài nguyên. | Toast |  |  |
| SYS-ERR6 | Có lỗi khi gửi yêu cầu. Vui lòng tải lại trang rồi thử lại. | POST thiếu header `Idempotency-Key` (lỗi của giao diện). | Toast: tải lại trang rồi thử lại. | `IDEMPOTENCY.KEY_REQUIRED` | 400 |
| SYS-ERR7 | Có lỗi khi gửi yêu cầu. Vui lòng tải lại trang rồi thử lại. | `Idempotency-Key` sai dạng (cần 8–200 ký tự chữ, số, `_`, `.`, `:`, `-`). | Toast: tải lại trang rồi thử lại. | `IDEMPOTENCY.KEY_INVALID` | 400 |
| SYS-ERR8 | Yêu cầu này trùng với một yêu cầu khác vừa gửi. Vui lòng tải lại trang rồi thử lại. | Khoá đã dùng cho một request khác nội dung hoặc ở pháp nhân làm việc khác. | Toast: tải lại trang rồi thử lại. | `IDEMPOTENCY.KEY_REUSED` | 422 |
| SYS-ERR9 | Kết nối bị gián đoạn khi gửi dữ liệu. Vui lòng thử lại. | Không đọc được thân request (khách ngắt kết nối giữa chừng). | Toast: thử lại. | `HTTP.BODY_READ_FAILED` | 400 |
| SYS-ERR10 | Có lỗi khi gửi yêu cầu. Vui lòng tải lại trang rồi thử lại. | Thân request không đọc được: 400 sai cú pháp JSON; 422 sai hình dạng (sai kiểu, thiếu trường, trường lạ); 415 thiếu `Content-Type: application/json`. Đây là lỗi của giao diện. | Toast: tải lại trang rồi thử lại. | `HTTP.INVALID_BODY` | 400 / 415 / 422 |
| SYS-ERR11 | Đường dẫn không hợp lệ. | Tham số trên đường dẫn sai kiểu (ví dụ mã không phải UUID). | Toast: quay lại trang trước. | `HTTP.INVALID_PATH` | 400 |
| SYS-ERR12 | Bộ lọc không hợp lệ. Vui lòng tải lại trang. | Tham số truy vấn sai kiểu. | Toast: tải lại trang. | `HTTP.INVALID_QUERY` | 400 |
| SYS-ERR13 | Không tìm thấy trang hoặc chức năng này. | Đường dẫn API không tồn tại (lỗi của giao diện hoặc bản cũ). | Toast: tải lại trang. | `HTTP.ROUTE_NOT_FOUND` | 404 |
| SYS-ERR14 | Chức năng này không thực hiện được theo cách vừa gọi. | Sai phương thức HTTP cho đường dẫn (lỗi của giao diện). | Toast: tải lại trang. | `HTTP.METHOD_NOT_ALLOWED` | 405 |
| SYS-ERR15 | Yêu cầu xử lý quá lâu và đã bị dừng. Vui lòng thử lại. | Request quá `KAORI_REQUEST_TIMEOUT_S`. | Toast: thử lại sau ít phút. | `HTTP.TIMEOUT` | 504 |
| SYS-ERR16 | Đã có lỗi xảy ra. Vui lòng thử lại; nếu vẫn lỗi, gửi mã lỗi cho bộ phận hỗ trợ. | Lỗi không lường trước của hệ thống; phản hồi kèm `error_id`, nguyên nhân chỉ vào log. | Toast: hiện kèm mã lỗi để sao chép. | `INTERNAL.UNEXPECTED` | 500 |
| SYS-ERR17 | Hệ thống đang bận. Vui lòng thử lại sau giây lát. | Cơ sở dữ liệu không sẵn sàng; có `Retry-After`. | Toast: thử lại sau vài giây. | `DB.UNAVAILABLE` | 503 |
| SYS-ERR18 | Thao tác bị trùng với thao tác khác. Vui lòng thử lại. | Xung đột giao dịch; có `Retry-After`. | Toast: thử lại. | `DB.RETRY` | 503 |
| SYS-ERR19 | Thao tác mất quá nhiều thời gian. Vui lòng thử lại. | Câu lệnh cơ sở dữ liệu quá thời hạn. | Toast: thử lại sau ít phút. | `DB.TIMEOUT` | 504 |
| SYS-ERR20 | Đã có lỗi xảy ra. Vui lòng gửi mã lỗi cho bộ phận hỗ trợ. | Việc nền do mã Kaori dựng bị sai (lớp internal, luôn báo động). | Toast: hiện kèm mã lỗi để sao chép. | `QUEUE.INVALID_JOB` | 500 |
| SYS-ERR21 | Đã có lỗi xảy ra. Vui lòng gửi mã lỗi cho bộ phận hỗ trợ. | Giao dịch tenant xếp việc cho pháp nhân khác (lỗi lập trình hoặc dấu hiệu bị khai thác; lớp internal). | Toast: hiện kèm mã lỗi để sao chép. | `QUEUE.TENANT_MISMATCH` | 500 |
| SYS-ERR22 | Đã có lỗi xảy ra. Vui lòng gửi mã lỗi cho bộ phận hỗ trợ. | Giao dịch tenant xếp việc của nền tảng `platform.*` (lớp internal). | Toast: hiện kèm mã lỗi để sao chép. | `QUEUE.KIND_NOT_ALLOWED` | 500 |
| SYS-ERR23 | Việc xử lý nền chạy quá thời hạn và sẽ được thử lại. | Người xử lý chạy quá thời hạn của worker; hiện ở lý do của việc lỗi trên trang hàng đợi. | Trang hàng đợi: tra error_id trong log, sửa nguyên nhân rồi giao lại. | `JOB.TIMEOUT` | 504 |
| SYS-ERR24 | Việc xử lý nền bị dừng giữa chừng. | Worker giữ việc ở lần thử cuối rồi không báo kết quả (tiến trình dừng); chỉ có trong lý do của việc lỗi. | Trang hàng đợi: kiểm tra tiến trình worker rồi giao lại. | `JOB.LEASE_EXPIRED` |  |
| SYS-ERR25 | Việc xử lý nền bị lỗi. | Mã sự kiện rỗng hoặc dài quá 200 ký tự (lớp internal). | Trang hàng đợi: tra error_id trong log. | `EVENT.INVALID_ID` | 500 |
| SYS-ERR26 | Việc xử lý nền có dữ liệu không đúng. | Nội dung việc không đúng hình dạng sự kiện; việc đi theo đường thử lại rồi hàng đợi lỗi. | Trang hàng đợi: tra error_id trong log, sửa rồi giao lại hoặc bỏ. | `EVENT.INVALID_PAYLOAD` | 422 |
| SYS-ERR27 | Việc xử lý nền có dữ liệu không đúng. | Loại sự kiện trong nội dung việc khác loại người nhận đã đăng ký. | Trang hàng đợi: tra error_id trong log, sửa rồi giao lại hoặc bỏ. | `EVENT.KIND_MISMATCH` | 422 |
| SYS-ERR28 | Đã có lỗi khi xử lý tệp. Vui lòng gửi mã lỗi cho bộ phận hỗ trợ. | Cổng kho tệp (`kaori-infra`): khoá tệp rỗng hoặc có ký tự, đoạn không cho phép. Mã trả lớp `validation`, nhưng khoá do mã Kaori dựng nên coi là lỗi lập trình (`internal`); chưa route nào trả mã này. | Toast: hiện kèm mã lỗi để sao chép. | `STORE.INVALID_KEY` | 422 |
| SYS-ERR29 | Đã có lỗi khi xử lý tệp. Vui lòng gửi mã lỗi cho bộ phận hỗ trợ. | Cổng kho tệp: ghi ở chế độ chỉ tạo mới vào tệp đã có (tầng chỉ ghi thêm, K-2). Mã trả lớp `conflict`; coi là `internal`; chưa route nào trả mã này. | Toast: hiện kèm mã lỗi để sao chép. | `STORE.ALREADY_EXISTS` | 409 |
| SYS-ERR30 | Đã có lỗi khi xử lý tệp. Vui lòng gửi mã lỗi cho bộ phận hỗ trợ. | Cổng kho tệp: đọc tệp không có. Mã trả lớp `not_found`; coi là `internal`; chưa route nào trả mã này. | Toast: hiện kèm mã lỗi để sao chép. | `STORE.NOT_FOUND` | 404 |
| SYS-ERR31 | Chưa lấy được thời tiết. Vui lòng thử lại sau ít phút. | Cổng `WeatherSource`: nguồn thời tiết lỗi mạng, trả 5xx hay 429, quá hạn, hoặc trả thân quá 2 MiB; có `Retry-After`. Số liệu đã có không bị đổi. | Toast: hiện kèm mã lỗi; cho thử lại sau `Retry-After`. | `WEATHER.UNAVAILABLE` | 503 |
## Lỗi của người dùng

| Mã | Thông báo | Xuất hiện khi | Hiển thị | Mã lỗi backend | HTTP |
|---|---|---|---|---|---|
| USR-ERR1 | Thông tin đăng nhập không chính xác | Lỗi xác thực: người dùng nhập sai thông tin đăng nhập. Hiện ở vùng báo lỗi của trang đăng nhập. Nền Rust trả mã này cho cả email không có, mật khẩu sai, tài khoản khoá tạm hay không còn hoạt động (RULE-IDENTITY-05). | Inline | `AUTH.INVALID_CREDENTIALS` | 401 |
| USR-ERR2 | Không tìm thấy dữ liệu phù hợp. | Không tìm thấy dữ liệu: truy vấn dữ liệu không tồn tại. Nguồn ghi errcode: data.invalid. | Inline |  | 400 |
| USR-ERR3 | Vui lòng nhập [Tên Field]. | Lỗi nhập liệu: bỏ trống trường bắt buộc. Mã `VALIDATION.MISSING_FIELD` là của hệ cũ; nền Rust trả 422 `HTTP.INVALID_BODY` khi thân thiếu trường bắt buộc, hoặc `VALIDATION.INVALID_FIELD` kèm lỗi theo trường. | Inline | `VALIDATION.MISSING_FIELD` | 400 |
| USR-ERR4 | [Tên Field] Định dạng dữ liệu không hợp lệ. | Lỗi nhập liệu: sai định dạng dữ liệu. Trong nền Rust, `USR-ERR4` là mã CẤP TRƯỜNG (sai định dạng) nằm trong `errors[].code` của lỗi 422 `VALIDATION.INVALID_FIELD`; thay cho mã cũ `VALIDATION.GENERIC` (400). | Inline | `VALIDATION.INVALID_FIELD` | 422 |
| USR-ERR5 | [Tên Field] phải có độ dài từ [min] đến [max] ký tự ∣ [Tên Field] không được vượt quá [max] ký tự | Độ dài ngoài phạm vi: số ký tự nằm ngoài giới hạn Min/Max. Dùng câu thứ nhất khi min > 0, câu thứ hai khi min = 0. Trong nền Rust, `USR-ERR5` là mã CẤP TRƯỜNG (sai độ dài) nằm trong `errors[].code` của lỗi 422 `VALIDATION.INVALID_FIELD`; thay cho mã cũ `VALIDATION.GENERIC` (400). | Inline | `VALIDATION.INVALID_FIELD` | 422 |
| USR-ERR6 | [Tên Field] đã tồn tại trong hệ thống | Nhập trùng: dữ liệu nhập vào đã có trong hệ thống. Mã `RESOURCE.CONFLICT` là của hệ cũ; nền Rust trả 409 `DB.DUPLICATE` (USR-ERR56). | Inline | `RESOURCE.CONFLICT` | 409 |
| USR-ERR7 | Giá trị nhập vào [Tên Field] nằm ngoài phạm vi cho phép. | Giá trị ngoài phạm vi cho phép. Mã `VALIDATION.GENERIC` là của hệ cũ; nền Rust trả 422 `VALIDATION.INVALID_FIELD` hoặc `DB.CONSTRAINT`. | Inline | `VALIDATION.GENERIC` | 400 |
| USR-ERR8 | [Tên field bắt đầu] phải diễn ra trước [Tên field kết thúc] | Lỗi khoảng ngày: ngày bắt đầu lớn hơn ngày kết thúc. | Inline |  |  |
| USR-ERR9 | [Tên Field] đã được cập nhật! | Dữ liệu đổi trong lúc sửa: thực thể đã thay đổi trước khi người dùng bấm Lưu. Buộc người dùng tải lại. | Inline |  |  |
| USR-ERR10 | Không được phép nhập khoảng trống | Chuỗi có khoảng trắng không được phép. | Inline |  |  |
| USR-ERR11 | Bạn chưa đăng nhập hoặc phiên đã kết thúc. | Request cần đăng nhập mà thiếu header `Authorization: Bearer`. | Trang: chuyển về trang đăng nhập, đăng nhập lại. | `AUTH.TOKEN_MISSING` | 401 |
| USR-ERR12 | Phiên đăng nhập không hợp lệ. Vui lòng đăng nhập lại. | Chữ ký sai, sai loại token hoặc token sai hình dạng. | Trang: chuyển về trang đăng nhập, đăng nhập lại. | `AUTH.TOKEN_INVALID` | 401 |
| USR-ERR13 | Phiên làm việc vừa hết hạn, hệ thống đang nối lại. | Access token hết hạn. Giao diện tự làm mới token rồi gửi lại request; chỉ hiện thông báo khi làm mới thất bại. | Không hiện: giao diện tự làm mới rồi gửi lại. | `AUTH.TOKEN_EXPIRED` | 401 |
| USR-ERR14 | Phiên đăng nhập đã kết thúc. Vui lòng đăng nhập lại. | Phiên đã đăng xuất, bị thu hồi, hoặc tài khoản, doanh nghiệp không còn hoạt động. | Trang: chuyển về trang đăng nhập, đăng nhập lại. | `AUTH.SESSION_REVOKED` | 401 |
| USR-ERR15 | Phiên đăng nhập đã tới thời hạn tối đa. Vui lòng đăng nhập lại. | Làm mới token trong 60 giây cuối trước thời hạn tối đa của phiên (mặc định 30 ngày). Sau hạn, làm mới trả `AUTH.REFRESH_INVALID`, còn access token của phiên nhận `AUTH.SESSION_REVOKED`. | Trang: chuyển về trang đăng nhập, đăng nhập lại. | `AUTH.SESSION_EXPIRED` | 401 |
| USR-ERR16 | Quyền của bạn vừa thay đổi, hệ thống đang cập nhật. | Quyền đổi sau khi cấp token (cấp, thu hồi, đổi vai, đổi trạng thái pháp nhân). Giao diện tự làm mới token để nhận quyền mới. | Không hiện: giao diện tự làm mới rồi tải lại dữ liệu. | `AUTH.TOKEN_STALE` | 401 |
| USR-ERR17 | Hệ thống đang nhận nhiều yêu cầu đăng nhập. Vui lòng thử lại sau giây lát. | Quá nhiều lần kiểm mật khẩu cùng lúc; có `Retry-After`. | Inline: chờ vài giây rồi thử lại. | `AUTH.BUSY` | 429 |
| USR-ERR18 | Mật khẩu hiện tại không đúng. | Nhập lại mật khẩu sai khi bật xác thực hai lớp; lần sai được tính vào bộ đếm khoá tạm. | Inline: nhập lại mật khẩu hiện tại. | `AUTH.PASSWORD_INCORRECT` | 403 |
| USR-ERR19 | Mã xác thực không đúng hoặc đã được dùng. Kiểm tra giờ trên điện thoại rồi thử lại. | Mã TOTP sai hoặc đã dùng: 401 ở bước hai của đăng nhập (tính vào bộ đếm khoá tạm), 422 khi xác nhận bật xác thực hai lớp (không tính vào bộ đếm). | Inline: chờ mã mới trên ứng dụng xác thực rồi nhập lại. | `AUTH.MFA_INVALID` | 401 / 422 |
| USR-ERR20 | Bạn cần bật xác thực hai lớp trước khi dùng trang quản trị. | Nhân viên Kaori chưa qua MFA gọi route quản trị (mọi vai, BASE D9). | Trang: chuyển tới trang bật xác thực hai lớp. | `AUTH.MFA_REQUIRED` | 403 |
| USR-ERR21 | Tài khoản đã bật xác thực hai lớp. | Gọi bắt đầu bật MFA khi tài khoản đã bật. | Toast: không cần làm gì thêm. | `AUTH.MFA_ALREADY_ENABLED` | 409 |
| USR-ERR22 | Chưa bắt đầu bật xác thực hai lớp. | Xác nhận MFA khi chưa gọi bước bắt đầu. | Inline: bắt đầu lại từ bước nhập mật khẩu. | `AUTH.MFA_NOT_STARTED` | 409 |
| USR-ERR23 | Phiên đăng nhập đã kết thúc. Vui lòng đăng nhập lại. | Refresh token không còn hiệu lực (đã thu hồi, hết hạn, tài khoản ngừng). | Trang: chuyển về trang đăng nhập, đăng nhập lại. | `AUTH.REFRESH_INVALID` | 401 |
| USR-ERR24 | Vì an toàn, phiên đăng nhập đã bị đóng. Vui lòng đăng nhập lại. | Refresh token đã đổi bị gửi lại sau khoảng ân hạn 30 giây; cả phiên bị thu hồi. | Trang: chuyển về trang đăng nhập, đăng nhập lại. | `AUTH.REFRESH_REUSED` | 401 |
| USR-ERR25 | Tài khoản chưa được cấp quyền ở công ty nào. Liên hệ người quản lý của doanh nghiệp. | Tài khoản không còn quyền ở pháp nhân nào đang hoạt động (đăng nhập, làm mới, nhận lời mời). | Inline: liên hệ người quản lý của doanh nghiệp. | `AUTH.NO_ENTERPRISE_ACCESS` | 403 |
| USR-ERR26 | Bạn không có quyền làm việc ở công ty đã chọn. | Chọn pháp nhân không được cấp quyền khi đăng nhập hoặc đổi pháp nhân. | Toast: chọn công ty khác trong danh sách. | `AUTH.ENTERPRISE_NOT_GRANTED` | 403 |
| USR-ERR27 | Tài khoản này không dùng được ở trang này. | Token người dùng doanh nghiệp ở cổng quản trị, hoặc token nhân viên Kaori ở cổng doanh nghiệp. | Trang: chuyển về cổng đúng với tài khoản. | `AUTH.WRONG_PORTAL` | 403 |
| USR-ERR28 | Bạn không có quyền làm việc này. | Vai không có quyền; `detail` nêu mã quyền. | Toast: liên hệ người quản lý nếu cần quyền này. | `AUTH.PERMISSION_DENIED` | 403 |
| USR-ERR29 | Lời mời hoặc đường dẫn đặt lại mật khẩu không còn dùng được. | Token lời mời hoặc đặt lại mật khẩu đã dùng, hết hạn (7 ngày, 1 giờ) hoặc bị thay bằng token mới. | Inline: xin người mời hoặc bộ phận hỗ trợ gửi lại. | `AUTH.INVITATION_INVALID` | 404 |
| USR-ERR30 | Bạn thao tác quá nhanh. Vui lòng thử lại sau một phút. | Một địa chỉ IP gửi quá nhiều request tới đăng nhập, MFA, làm mới token, nhận lời mời hoặc đọc chính sách; có `Retry-After`. | Inline: chờ theo thời gian hệ thống báo rồi thử lại. | `AUTH.RATE_LIMITED` | 429 |
| USR-ERR31 | Không tìm thấy công ty này. | Pháp nhân không có, không hoạt động hoặc ngoài phạm vi người gọi (không tiết lộ sự tồn tại). | Toast: tải lại trang và chọn lại công ty. | `ENTERPRISE.NOT_FOUND` | 404 |
| USR-ERR32 | Công ty mẹ phải thuộc cùng doanh nghiệp. | Pháp nhân mẹ không thuộc cùng workspace. | Inline: chọn công ty mẹ khác. | `ENTERPRISE.PARENT_INVALID` | 422 |
| USR-ERR33 | Vui lòng đồng ý từng văn bản bắt buộc. | Đồng ý thiếu văn bản bắt buộc; không ghi gì. | Inline: đánh dấu đồng ý tất cả văn bản. | `POLICY.CONSENT_MISSING` | 422 |
| USR-ERR34 | Văn bản này không áp dụng cho loại tài khoản của bạn. | Đồng ý một văn bản dành cho loại tài khoản khác. | Inline: tải lại danh sách văn bản cần đồng ý. | `POLICY.NOT_APPLICABLE` | 422 |
| USR-ERR35 | Không tải được văn bản chính sách. | Tham số `audience` không phải `enterprise` hoặc `platform` (lỗi của giao diện). | Toast: tải lại trang. | `POLICY.AUDIENCE_INVALID` | 422 |
| USR-ERR36 | Không tìm thấy văn bản này. | Không có phiên bản chính sách này, hoặc chưa tới ngày hiệu lực. | Toast: tải lại trang. | `POLICY.NOT_FOUND` | 404 |
| USR-ERR37 | Không có văn bản chính sách này. | Phát hành phiên bản cho mã văn bản không có. | Inline: kiểm tra lại mã văn bản. | `POLICY.DOCUMENT_NOT_FOUND` | 404 |
| USR-ERR38 | Cần ít nhất một văn bản để phát hành. | Phát hành với danh sách rỗng. | Inline: thêm văn bản rồi phát hành. | `POLICY.NOTHING_TO_PUBLISH` | 422 |
| USR-ERR39 | Không tìm thấy workspace này. | Workspace không có, hoặc nhân viên chưa được gán vào (D9). | Toast: quay lại danh sách workspace. | `WORKSPACE.NOT_FOUND` | 404 |
| USR-ERR40 | Chi nhánh không thuộc công ty đã chọn. | Mời với chi nhánh không thuộc pháp nhân. | Inline: chọn lại chi nhánh. | `ORG.BRANCH_MISMATCH` | 422 |
| USR-ERR41 | Phòng ban không thuộc công ty hoặc chi nhánh đã chọn. | Mời với phòng ban không thuộc pháp nhân hoặc chi nhánh đã chọn. | Inline: chọn lại phòng ban. | `ORG.DEPARTMENT_MISMATCH` | 422 |
| USR-ERR42 | Chi nhánh cần có mã và tên. | Thêm chi nhánh thiếu mã hoặc tên. | Inline: nhập mã và tên chi nhánh. | `ORG.BRANCH_INVALID` | 422 |
| USR-ERR43 | Chi nhánh hoặc phòng ban cha không thuộc công ty này. | Thêm phòng ban với chi nhánh hoặc phòng ban cha không thuộc pháp nhân. Phòng ban thiếu mã hay tên trả `DB.CONSTRAINT`. | Inline: chọn lại chi nhánh hoặc phòng ban cha. | `ORG.DEPARTMENT_INVALID` | 422 |
| USR-ERR44 | Người này không có quyền ở công ty này. | Thu hồi một quyền không có. | Toast: tải lại danh sách người dùng. | `ORG.GRANT_NOT_FOUND` | 404 |
| USR-ERR45 | Không tìm thấy người dùng này. | Người dùng không có hoặc ngoài workspace được gán. | Toast: tải lại danh sách. | `USER.NOT_FOUND` | 404 |
| USR-ERR46 | Nhân viên này chưa được gán vào workspace này. | Bỏ gán một gán không có. | Toast: tải lại trang. | `PLATFORM.ASSIGNMENT_NOT_FOUND` | 404 |
| USR-ERR47 | Không tìm thấy nhân viên này. | Phát lại lời mời hoặc gán workspace cho nhân viên không có. | Toast: tải lại trang. | `PLATFORM.ADMIN_NOT_FOUND` | 404 |
| USR-ERR48 | Yêu cầu trước đó đang được xử lý. Vui lòng chờ giây lát. | Request cùng khoá đang chạy; có `Retry-After`. | Toast: chờ rồi kiểm tra kết quả. | `IDEMPOTENCY.IN_PROGRESS` | 409 |
| USR-ERR49 | Thao tác này đã được thực hiện. | Gửi lại một thao tác đã xong mà kết quả chứa bí mật (ví dụ mã mời) nên không trả lại. | Toast: tải lại trang để xem kết quả; cần mã mới thì gửi lại lời mời. | `IDEMPOTENCY.ALREADY_DONE` | 409 |
| USR-ERR50 | Chưa rõ thao tác trước đã hoàn tất hay chưa. Vui lòng kiểm tra lại trước khi làm lại. | Lần gửi trước không rõ kết quả (tiến trình dừng giữa chừng); hệ thống không chạy lại. | Dialog: kiểm tra dữ liệu, cần thì làm lại như một thao tác mới. | `IDEMPOTENCY.OUTCOME_UNKNOWN` | 409 |
| USR-ERR51 | Dữ liệu gửi lên quá lớn. | Thân request vượt 64 KB ở đăng nhập, tài khoản, hoặc 1 MiB ở route ghi dữ liệu. | Inline: rút gọn nội dung rồi gửi lại. | `HTTP.BODY_TOO_LARGE` | 413 |
| USR-ERR52 | Danh sách đã thay đổi. Vui lòng tải lại. | Con trỏ phân trang hỏng. | Toast: tải lại danh sách từ đầu. | `PAGE.CURSOR_INVALID` | 422 |
| USR-ERR53 | Dữ liệu chưa hợp lệ. Vui lòng kiểm tra các ô được đánh dấu. | Lỗi kiểm dữ liệu kèm `errors[]` theo trường. Mã của từng trường là mã thông báo (USR-ERR4 sai định dạng, USR-ERR5 sai độ dài) ở kaori-core; riêng mời người dùng đang dùng `FORMAT`, `LENGTH`. | Inline: sửa từng ô theo thông báo của ô đó. | `VALIDATION.INVALID_FIELD` | 422 |
| USR-ERR54 | Bạn chưa thay đổi gì. | Yêu cầu sửa (PATCH) không có trường nào. | Inline: sửa ít nhất một ô rồi lưu. | `VALIDATION.EMPTY_CHANGE` | 422 |
| USR-ERR55 | Dữ liệu có ký tự không hợp lệ. | Ký tự Postgres không lưu được (byte NUL, mã hoá sai). | Inline: xoá ký tự lạ rồi gửi lại. | `DB.INVALID_TEXT` | 422 |
| USR-ERR56 | Dữ liệu này đã tồn tại. | Trùng khoá duy nhất. | Inline: đổi giá trị bị trùng. | `DB.DUPLICATE` | 409 |
| USR-ERR57 | Dữ liệu đang được dùng ở nơi khác, hoặc liên kết tới dữ liệu không còn. | Vi phạm khoá ngoại. | Toast: tải lại trang và kiểm tra dữ liệu liên quan. | `DB.REFERENCE` | 409 |
| USR-ERR58 | Dữ liệu chưa đúng quy định. | Vi phạm ràng buộc CHECK. | Inline: kiểm tra lại các ô vừa nhập. | `DB.CONSTRAINT` | 422 |
| USR-ERR59 | Không tìm thấy dữ liệu. | Không thấy dòng, kể cả khi bị RLS che (không tiết lộ dữ liệu của tenant khác). | Toast: tải lại trang. | `DB.NOT_FOUND` | 404 |
| USR-ERR60 | Không tìm thấy mục này. | Module mẫu: không có mục ở pháp nhân đang làm việc. Module sinh từ module mẫu có mã tương ứng `<MODULE>.<ENTITY>_NOT_FOUND`. | Toast: tải lại danh sách. | `SAMPLE.ITEM_NOT_FOUND` | 404 |
| USR-ERR61 | Việc này không còn trong danh sách lỗi. | Giao lại hoặc bỏ một việc không có trong hàng đợi lỗi (trang hàng đợi, SUPER_ADMIN). | Toast: tải lại trang hàng đợi. | `QUEUE.DEAD_JOB_NOT_FOUND` | 404 |
| BIZ-ERR1 | Quota LLM hôm nay đã dùng hết. Reset sau [X giờ]. Nâng plan để tăng quota? | Vượt quota LLM token theo ngày: tenant đã dùng hết quota LLM token hôm nay. Response kèm header Retry-After. RFC 7807 type: https://kaori.ai/errors/biz-quota-exceeded. Mã `LLM.QUOTA_EXCEEDED` là của hệ cũ (Python); nền Rust chưa có, dựng lại cùng module AI (BASE D1, D3). |  | `LLM.QUOTA_EXCEEDED` | 429 |
| BIZ-ERR2 | Quá nhiều workflow đang chạy. Đợi workflow hoàn tất hoặc upgrade plan. | Vượt quota workflow chạy đồng thời: quá 20 workflow chạy cùng lúc. RFC 7807 type: https://kaori.ai/errors/biz-concurrent-limit. |  |  | 429 |
| BIZ-ERR3 | Tính năng [Y] có sẵn từ plan [Z]. [Nâng plan] | Plan không có tính năng: tính năng cần plan ENT_MID trở lên. Nguồn ghi errcode: plan.gate. RFC 7807 type: https://kaori.ai/errors/biz-plan-gated. |  |  | 403 |
| BIZ-ERR4 | Hành động vượt ngưỡng [N] cần Manager duyệt. Đã gửi request to [Manager-name]. | Cần Manager duyệt: hành động vượt ngưỡng nên phải chờ Manager duyệt. Yêu cầu được đưa vào hàng đợi. RFC 7807 type: https://kaori.ai/errors/biz-approval-required. |  |  | 202 |
| BIZ-ERR5 | Hành động này cần CFO duyệt do giá trị lớn. SLA: 24 giờ. | Cần CFO duyệt: giảm giá trên 25% hoặc số tiền trên 100 triệu VNĐ. RFC 7807 type: https://kaori.ai/errors/biz-cfo-approval-required. |  |  | 202 |
| BIZ-ERR6 | Tenant chưa consent dùng AI bên ngoài. Liên hệ admin. | Vi phạm K-4: gọi LLM bên ngoài khi consent_external=false. Backend tự chuyển về Qwen local, UI hiện cảnh báo. RFC 7807 type: https://kaori.ai/errors/biz-consent-external-required. Mã `LLM.CONSENT_DENIED` là của hệ cũ (Python); nền Rust chưa có, dựng lại cùng module AI (BASE D1, D3). |  | `LLM.CONSENT_DENIED` | 403 |
| BIZ-ERR7 | Tenant này yêu cầu data residency. Mọi xử lý chạy local Qwen. | Chính sách data_residency_strict: tenant bật data_residency_strict=true nên chặn AI bên ngoài. RFC 7807 type: https://kaori.ai/errors/biz-data-residency-strict. |  |  |  |
| BIZ-ERR8 | Workflow đã active. Tạo version mới để thay đổi. | Xung đột trạng thái workflow: gọi POST /publish trên workflow đã active. RFC 7807 type: https://kaori.ai/errors/biz-workflow-already-active. |  |  | 409 |
| BIZ-ERR9 | Phiên bản workflow đã lưu (K-2). Tạo version mới. | Xung đột phiên bản workflow (K-2, bất biến): cố UPDATE một phiên bản snapshot. RFC 7807 type: https://kaori.ai/errors/biz-version-immutable. |  |  | 409 |
| BIZ-ERR10 | Workflow đang được [User B] chỉnh. Vui lòng đợi hoặc liên hệ. | Xung đột khoá ở trình sửa workflow: người dùng B đang khoá workflow, người dùng A cố sửa. RFC 7807 type: https://kaori.ai/errors/biz-edit-locked. |  |  | 423 |
| BIZ-ERR11 | Workspace đã được tạo từ ngành [X]. Để đổi: tạo Change Request hoặc force redo (destructive). | Đã bootstrap rồi: tenant đã bootstrap theo ngành và chạy lại mà không có force. RFC 7807 type: https://kaori.ai/errors/biz-already-bootstrapped. |  |  | 409 |
| BIZ-ERR13 | Mỗi công ty phải còn ít nhất một người quản lý có quyền ở cả công ty. Hãy mời người quản lý khác (không giới hạn chi nhánh) và chờ họ nhận lời mời trước. | Bảo vệ người quản lý cuối cùng: thu hồi quyền của người quản lý đầy đủ (không giới hạn chi nhánh hay phòng ban) cuối cùng có tài khoản đang hoạt động. Người quản lý còn chờ nhận lời mời, và người quản lý bị giới hạn chi nhánh, không được tính vì họ không quản được người dùng (PLAN-B63 mục 2). | Dialog: mời một người quản lý khác, chờ họ nhận lời mời rồi thử lại. | `ORG.LAST_MANAGER` | 409 |
| BIZ-ERR14 | Workflow YAML không hợp lệ: [chi tiết]. Xem CLAUDE.md §4 K-17. | Workflow YAML không hợp lệ: file YAML import không qua kiểm tra schema (ví dụ thiếu side_effect_class theo K-17). RFC 7807 type: https://kaori.ai/errors/biz-workflow-yaml-invalid. |  |  | 422 |
| BIZ-ERR16 | Doanh nghiệp này đang tạm ngừng. Liên hệ người quản lý của doanh nghiệp. | Nhận lời mời khi workspace không hoạt động; lời mời còn nguyên. | Inline: liên hệ người quản lý của doanh nghiệp. | `AUTH.WORKSPACE_INACTIVE` | 403 |
| BIZ-ERR17 | Bạn cần đồng ý điều khoản và chính sách hiện hành để tiếp tục. | Tài khoản chưa đồng ý bản chính sách hiện hành (SRS-CONSENT CS-08). | Trang: chuyển tới màn đồng ý chính sách. | `POLICY.CONSENT_REQUIRED` | 403 |
| BIZ-ERR18 | Văn bản vừa có phiên bản mới. Vui lòng đọc bản mới nhất. | Đồng ý một phiên bản không còn hiện hành. | Inline: tải lại văn bản, đọc và đồng ý lại. | `POLICY.VERSION_OUTDATED` | 409 |
| BIZ-ERR19 | Người này đã có quyền ở công ty này. | Mời người đã có quyền còn hiệu lực ở pháp nhân. Đổi vai thì thu hồi rồi mời lại. | Inline: đổi vai bằng cách thu hồi quyền rồi mời lại. | `ORG.ALREADY_GRANTED` | 409 |
| BIZ-ERR20 | Quyền của bạn chỉ ở một chi nhánh hoặc phòng ban; quản lý người dùng cần quyền ở cả công ty. | Quản lý có quyền giới hạn ở chi nhánh hoặc phòng ban muốn xem, mời, thu hồi người dùng. | Toast: nhờ người quản lý của cả công ty làm việc này. | `ORG.SCOPE_LIMITED` | 403 |
| BIZ-ERR21 | Tài khoản này không còn chờ nhận lời mời nên không gửi lại lời mời được. | Phát lại lời mời cho tài khoản không ở trạng thái `invited`: đã kích hoạt, bị vô hiệu hoá, hoặc đã rút đồng ý. | Toast: xem trạng thái tài khoản trước khi làm tiếp. | `USER.ALREADY_ACTIVE` | 409 |
| BIZ-ERR22 | Tài khoản chưa bật xác thực hai lớp nên không đặt lại mật khẩu được từ đây. | Nhân viên Kaori đặt lại mật khẩu cho tài khoản chưa bật MFA (D10). | Dialog: nhờ người quản lý của doanh nghiệp hỗ trợ trực tiếp. | `USER.MFA_REQUIRED_FOR_RESET` | 409 |
| BIZ-ERR23 | Không mời được email này. Nếu người này đã có tài khoản ở nơi khác, liên hệ bộ phận hỗ trợ. | Email đã thuộc workspace khác; câu trả lời không nói thêm. Mã này vẫn cho người mời biết email đã có tài khoản ở nơi khác: rủi ro đã chấp nhận, kèm giới hạn tần suất lời mời (BASE 12.6 E). | Inline: dùng email khác hoặc liên hệ bộ phận hỗ trợ. | `USER.EMAIL_UNAVAILABLE` | 409 |
| BIZ-ERR24 | Tài khoản này không ở trạng thái hoạt động nên không đặt lại mật khẩu được. Nếu người này chưa nhận lời mời, hãy gửi lại lời mời. | Đặt lại mật khẩu cho tài khoản không `active`: chưa nhận lời mời, bị vô hiệu hoá, hoặc đã rút đồng ý. | Dialog: xem trạng thái tài khoản; chưa nhận lời mời thì gửi lại lời mời. | `USER.NOT_ACTIVE` | 409 |
| BIZ-ERR25 | Quản trị viên cao nhất đã thấy mọi workspace nên không cần gán workspace. | Mời SUPER_ADMIN kèm danh sách workspace (vai này thấy mọi workspace). Route gán workspace hiện chưa chặn gán cho SUPER_ADMIN. | Inline: bỏ chọn workspace hoặc chọn vai khác. | `PLATFORM.ASSIGNMENT_INVALID` | 422 |
| BIZ-ERR26 | Hệ thống đã có quản trị viên cao nhất. Mời nhân viên mới qua trang quản trị. | Chạy lệnh tạo SUPER_ADMIN đầu tiên khi đã có SUPER_ADMIN hoạt động (chỉ ở dòng lệnh). | Dòng lệnh: mời nhân viên qua cổng quản trị. | `PLATFORM.ALREADY_BOOTSTRAPPED` | 409 |
| BIZ-ERR27 | Nhân viên Kaori chỉ mời người quản lý đầu tiên của công ty, với quyền ở cả công ty. | D21: lời mời của nhân viên Kaori phải có vai MANAGER (thân request không có chi nhánh hay phòng ban). Chỉ nhân viên Kaori thấy. | Inline: chọn vai người quản lý. Người dùng khác do người quản lý của công ty mời. | `PLATFORM.ROLE_NOT_ALLOWED` | 422 |
| BIZ-ERR28 | Công ty đã có người quản lý, hoặc email này đang chờ một lời mời khác. Người quản lý của công ty sẽ mời thêm người. | D21: pháp nhân đã có người quản lý đang hoạt động (kể cả quản lý chi nhánh); hoặc email thuộc tài khoản đang chờ, bị vô hiệu hoá hay đã rút đồng ý; hoặc phát lại lời mời cho tài khoản không còn là người quản lý đầu tiên thuần. Chỉ nhân viên Kaori thấy. | Dialog: liên hệ người quản lý của công ty. | `PLATFORM.FIRST_MANAGER_ONLY` | 409 |
| BIZ-ERR29 | Công ty đã có người quản lý nên lời mời này không còn hiệu lực. Hãy liên hệ người quản lý của công ty. | D21: lời mời người quản lý đầu tiên do Kaori phát được nhận sau khi pháp nhân đã có người quản lý đang hoạt động. Quyền quản lý ở pháp nhân đó và lời mời bị thu hồi. | Dialog: liên hệ người quản lý của công ty. | `AUTH.INVITATION_SUPERSEDED` | 409 |
| BIZ-ERR30 | Người này đang chờ nhận lời mời của Kaori. Hãy mời thêm sau khi họ đã nhận lời mời. | D26: người quản lý doanh nghiệp cấp thêm quyền hay phát lại lời mời cho tài khoản còn lời mời chưa dùng của nhân viên Kaori (kể cả đã hết hạn): từ chối, để token do nhân viên cầm không mở được quyền do khách cấp (PLAN-B63 mục 3). | Dialog: chờ người này nhận lời mời rồi mời lại. | `ORG.PENDING_STAFF_INVITATION` | 409 |
| BIZ-ERR31 | Người này có quyền ở công ty ngoài phạm vi quản lý của bạn. Người quản lý có quyền ở mọi công ty đó mới làm được việc này. | D26: tài khoản đang chờ có quyền ở pháp nhân ngoài các pháp nhân người gọi quản lý đầy đủ; cấp thêm quyền hay phát lại lời mời bị từ chối vì token sẽ mở cả các quyền đó. | Dialog: nhờ người quản lý có quyền ở mọi công ty của người này. | `ORG.OUTSIDE_SCOPE` | 403 |
| BIZ-ERR32 | Người này đang chờ một lời mời do người khác gửi. Hãy phát lại lời mời trước, rồi cấp thêm quyền. | D26: cấp thêm quyền cho tài khoản đang chờ khi lời mời đang mở do người khác phát; người cầm token phải luôn là người cấp quyền. | Dialog: bấm phát lại lời mời, rồi cấp thêm quyền. | `ORG.PENDING_FOREIGN_INVITATION` | 409 |
| USR-ERR62 | Không tìm thấy quán này. | Module rivals: không có quán ở pháp nhân đang làm việc (quán của khách khác cũng trả mã này). | Toast: tải lại danh sách quán. | `RIVALS.SHOP_NOT_FOUND` | 404 |
| USR-ERR63 | Quán chưa có số liệu ngày này. | Module rivals: xoá số liệu của một ngày chưa ghi. | Toast: tải lại bảng. | `RIVALS.ENTRY_NOT_FOUND` | 404 |
| USR-ERR64 | Không tìm thấy yếu tố này. | Module rivals: yếu tố không có, đã ẩn, hoặc thuộc khách khác. | Toast: tải lại danh sách yếu tố. | `RIVALS.FACTOR_NOT_FOUND` | 404 |
| USR-ERR65 | Chưa có thời tiết ngày này. | Module rivals: xoá thời tiết của một ngày chưa có. | Toast: tải lại bảng. | `RIVALS.WEATHER_NOT_FOUND` | 404 |
| USR-ERR66 | Đã có quán trùng tên. | Module rivals: tên quán trùng (không phân biệt hoa thường, bỏ khoảng trắng hai đầu) với quán khác của pháp nhân, kể cả quán đã lưu trữ. | Inline ở ô tên quán; nếu quán cũ đã lưu trữ, gợi ý khôi phục. | `RIVALS.SHOP_NAME_TAKEN` | 409 |
| USR-ERR67 | Ngày ngoài khoảng nhận ghi: số liệu từ năm 2000, thời tiết từ năm 1940, tới hôm nay. | Module rivals: ngày ghi hay xoá số liệu trước 2000-01-01, ngày thời tiết trước 1940-01-01, hoặc sau hôm nay. | Inline ở ô ngày. | `RIVALS.DAY_OUT_OF_RANGE` | 422 |
| USR-ERR68 | Khoảng ngày không hợp lệ. | Module rivals: `to` trước `from`, khoảng dài quá giới hạn của màn (bảng và tệp xuất 93 ngày; phân tích, yếu tố, thời tiết 366 ngày), ngoài 1940-01-01..2100-12-31, hoặc (lấy thời tiết) sau hôm nay theo giờ của vị trí. `detail` nêu giới hạn. | Inline ở bộ chọn khoảng ngày. | `RIVALS.RANGE_INVALID` | 422 |
| USR-ERR69 | Chỉ sinh được ngày lễ cho các năm 2016–2099. | Module rivals: năm sinh ngày lễ Nhật ngoài khoảng thuật toán được kiểm. | Inline ở ô năm. | `RIVALS.YEAR_UNSUPPORTED` | 422 |
| USR-ERR70 | Vừa làm mới thời tiết. Vui lòng thử lại sau ít giây. | Module rivals: làm mới thời tiết lần nữa trong 30 giây; có `Retry-After`. | Toast: tắt nút làm mới tới hết `Retry-After`. | `RIVALS.REFRESH_TOO_SOON` | 429 |
| USR-ERR71 | Đã tìm địa điểm nhiều lần. Vui lòng thử lại sau ít phút. | Module rivals: tìm địa điểm quá 20 lần trong 10 phút ở một pháp nhân; có `Retry-After`. | Inline ở ô tìm: tắt nút tìm tới hết `Retry-After`. | `RIVALS.PLACES_TOO_MANY` | 429 |
| BIZ-ERR33 | Chỉ ghi số khách thật cho quán của mình. | Module rivals: dòng số liệu có `customers` cho quán không đánh dấu quán mình. Số khách thật dùng để hiệu chỉnh tỉ lệ (RULE-RIVALS-01). | Inline ở ô số khách; ẩn ô số khách với quán đối thủ. | `RIVALS.CUSTOMERS_OWN_ONLY` | 422 |
| BIZ-ERR34 | Đã đến giới hạn số quán: 100 quán đang theo dõi, 500 quán kể cả quán đã lưu trữ. | Module rivals: thêm hoặc khôi phục quán khi pháp nhân đã có 100 quán chưa lưu trữ, hoặc thêm quán khi đã có 500 quán kể cả đã lưu trữ (quán không xoá được). `detail` nêu giới hạn nào. | Dialog: mở danh sách quán để lưu trữ, hoặc khôi phục một quán cũ thay vì thêm mới. | `RIVALS.SHOP_LIMIT` | 409 |
| BIZ-ERR35 | Quán đã lưu trữ không nhận số liệu mới. | Module rivals: ghi số liệu cho quán đã lưu trữ; `errors[]` nêu dòng. | Inline ở dòng của quán; gợi ý khôi phục quán. | `RIVALS.SHOP_ARCHIVED` | 409 |
| BIZ-ERR36 | Quán còn số khách thật đã ghi. Xoá các số khách đó trước khi bỏ đánh dấu quán mình. | Module rivals: bỏ `is_own` khi quán còn dòng có `customers`; nếu cho bỏ, số khách thật sẽ nằm ở quán đối thủ. | Dialog: giải thích và mở bảng của quán. | `RIVALS.SHOP_HAS_CUSTOMERS` | 409 |
| BIZ-ERR37 | Đã đủ 3000 yếu tố. Hãy xoá yếu tố cũ không còn dùng. | Module rivals: thêm hoặc sinh yếu tố khi pháp nhân đã có 3000 dòng (kể cả dòng đã ẩn). | Dialog. | `RIVALS.FACTOR_LIMIT` | 409 |
| BIZ-ERR41 | Một ngày trong khoảng này đã có 30 yếu tố. Hãy ẩn hoặc gộp bớt trước khi thêm. | Module rivals: thêm, thay hay sinh yếu tố làm một ngày có quá 30 yếu tố chưa ẩn chồng nhau. `detail` nêu ngày. | Dialog: mở danh sách yếu tố của ngày đó. | `RIVALS.FACTOR_OVERLAP_LIMIT` | 409 |
| BIZ-ERR38 | Nguồn thời tiết tự động chưa bật. Bạn vẫn nhập tay được thời tiết từng ngày. | Module rivals: tìm toạ độ hay lấy thời tiết khi máy chủ không cấu hình nguồn (`KAORI_WEATHER=off`, mặc định; PLAN-RIVALS D29). | Toast; giao diện ẩn nút lấy thời tiết khi `weather_enabled` là false. | `RIVALS.WEATHER_DISABLED` | 409 |
| BIZ-ERR39 | Chưa đặt vị trí lấy thời tiết. Hãy chọn thành phố trong cài đặt. | Module rivals: lấy thời tiết khi cài đặt chưa có vị trí, hoặc múi giờ của vị trí đã lưu không còn hợp lệ. | Dialog: mở cài đặt vị trí. | `RIVALS.PLACE_REQUIRED` | 409 |
| BIZ-ERR40 | Vị trí vừa được đổi trong lúc lấy thời tiết. Vui lòng làm mới lại. | Module rivals: người khác đổi vị trí giữa lúc gọi nguồn và lúc ghi; số liệu của vị trí cũ không được ghi. | Toast: tải lại cài đặt rồi làm mới. | `RIVALS.LOCATION_CHANGED` | 409 |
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