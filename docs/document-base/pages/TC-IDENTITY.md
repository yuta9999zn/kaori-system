---
code: TC-IDENTITY
title: "Ca kiểm thử: Định danh và truy cập"
doc_type: test
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/tc.md + docs/source/data/modules/IDENTITY.json
hash: sha256:f37e7122d3752bea8b39c4508396fbca7941ed409856206dc1a29d60446e4f6a
---

# Ca kiểm thử: Định danh và truy cập

| Mục | Nội dung |
|---|---|
| Phân hệ | Định danh và truy cập (IDENTITY) |
| Tài liệu liên quan | [TEST](TEST.md) · [PRD-IDENTITY](PRD-IDENTITY.md) · [RTM](RTM.md) |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

### UC-IDENTITY-01 · Đăng nhập bằng email và mật khẩu

Điều kiện trước: Tài khoản đã tồn tại trong enterprise_users với trạng thái active

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-01-MAIN | Luồng chính | Người dùng nhập email và mật khẩu → Hệ thống kiểm tra email không đang bị khoá → Hệ thống đối chiếu mật khẩu với băm đã lưu và kiểm tra trạng thái tài khoản → Hệ thống cấp access token, refresh token và trả vai trò, enterprise_id, user_id → Giao diện lưu token và chuyển tới /p2/dashboard | Trình duyệt giữ access token và refresh token; thời điểm đăng nhập gần nhất được cập nhật; bộ đếm lần sai bị xoá |
| TC-IDENTITY-01-AF01 | Luồng phụ | Người dùng chọn nút tiếp tục với Google, luồng chuyển sang UC-IDENTITY-02 | Theo mô tả của nhánh |
| TC-IDENTITY-01-AF02 | Luồng phụ | Tài khoản mới được mời, backend trả mustChangePassword=true; giao diện hiện chưa xử lý cờ này và vẫn vào dashboard | Theo mô tả của nhánh |
| TC-IDENTITY-01-EX01 | Ngoại lệ | Sai email hoặc mật khẩu | hệ thống trả 401 INVALID_CREDENTIALS và tăng bộ đếm lần sai |
| TC-IDENTITY-01-EX02 | Ngoại lệ | Đủ 5 lần sai | hệ thống trả 423 LOCKED kèm số giây còn lại, giao diện hiện số phút phải chờ |
| TC-IDENTITY-01-EX03 | Ngoại lệ | Tài khoản không ở trạng thái active | hệ thống trả 401 với thông báo tài khoản không hoạt động |

### UC-IDENTITY-02 · Đăng nhập bằng Google SSO

Điều kiện trước: GOOGLE_CLIENT_ID và secret đã cấu hình; email Google của người dùng đã được mời vào doanh nghiệp

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-02-MAIN | Luồng chính | Giao diện gọi endpoint start kèm return_url trỏ về /sso-callback → Hệ thống lưu state và trả URL uỷ quyền của Google → Người dùng xác nhận trên trang Google và được chuyển về endpoint callback → Hệ thống kiểm tra state, đổi code lấy thông tin người dùng, tìm tài khoản theo email đã xác minh → Hệ thống phát hành sso_code và chuyển trình duyệt về /sso-callback → Giao diện đổi sso_code lấy JWT qua auth-service và vào ứng dụng | Liên kết sso_identities được tạo hoặc cập nhật; người dùng có cặp JWT như đăng nhập mật khẩu; cờ must_change_password bị xoá |
| TC-IDENTITY-02-AF01 | Luồng phụ | Người dùng chọn Microsoft | hệ thống trả 503 vì nhà cung cấp chưa cấu hình, giao diện báo SSO chưa sẵn sàng |
| TC-IDENTITY-02-EX01 | Ngoại lệ | Email chưa được xác minh ở nhà cung cấp hoặc không khớp tài khoản nào | callback trả 403 |
| TC-IDENTITY-02-EX02 | Ngoại lệ | sso_code đã dùng hoặc quá 60 giây | auth-service trả 410, giao diện báo mã đã hết hạn |
| TC-IDENTITY-02-EX03 | Ngoại lệ | sso_code không tồn tại | auth-service trả 404 |
| TC-IDENTITY-02-EX04 | Ngoại lệ | auth-service không gọi được ai-orchestrator hoặc thiếu token nội bộ | trả 502 hoặc 503 |

### UC-IDENTITY-03 · Khôi phục mật khẩu

Điều kiện trước: Người dùng truy cập được hộp thư của email đã đăng ký

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-03-MAIN | Luồng chính | Người dùng nhập email trên /forgot-password → Hệ thống tạo token đặt lại, lưu băm SHA-256 của token và gửi email chứa liên kết /reset-password → Người dùng mở liên kết và nhập mật khẩu mới → Hệ thống kiểm tra token, lưu mật khẩu mới và vô hiệu token → Giao diện chuyển về /login kèm thông báo thành công | Mật khẩu mới có hiệu lực; token đặt lại bị đánh dấu đã dùng; refresh token cũ bị xoá |
| TC-IDENTITY-03-AF01 | Luồng phụ | Người dùng được mời dùng cùng liên kết đặt lại để đặt mật khẩu lần đầu | Theo mô tả của nhánh |
| TC-IDENTITY-03-EX01 | Ngoại lệ | Email không tồn tại | hệ thống vẫn trả 200 và không gửi email |
| TC-IDENTITY-03-EX02 | Ngoại lệ | Token hết hạn, đã dùng hoặc sai | hệ thống trả 400 INVALID_TOKEN |
| TC-IDENTITY-03-EX03 | Ngoại lệ | Mật khẩu mới ngắn hơn 8 ký tự | hệ thống từ chối do vi phạm ràng buộc dữ liệu |

### UC-IDENTITY-04 · Kích hoạt workspace bằng activation key

Điều kiện trước: Workspace đã được tạo và có bản ghi doanh nghiệp; key chưa bị thu hồi

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-04-MAIN | Luồng chính | Người dùng dán activation key ở bước 1 → Người dùng nhập email, mật khẩu và tên hiển thị ở bước 2 → Hệ thống kiểm tra key còn hiệu lực và tìm doanh nghiệp gắn với workspace của key → Hệ thống tạo tài khoản MANAGER, thu hồi key, cấp cặp JWT → Giao diện lưu token và chuyển tới /p2/dashboard | Có một tài khoản MANAGER active; key bị thu hồi; người dùng đã đăng nhập |
| TC-IDENTITY-04-AF01 | Luồng phụ | Người dùng mở địa chỉ cũ /onboarding | giao diện chuyển hướng sang /register |
| TC-IDENTITY-04-EX01 | Ngoại lệ | Key sai, đã thu hồi hoặc đã dùng | hệ thống trả 400 INVALID_KEY |
| TC-IDENTITY-04-EX02 | Ngoại lệ | Workspace của key chưa có bản ghi doanh nghiệp | hệ thống cũng trả 400 INVALID_KEY |

### UC-IDENTITY-05 · Duy trì và kết thúc phiên làm việc

Điều kiện trước: Người dùng đã đăng nhập và trình duyệt còn refresh token

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-05-MAIN | Luồng chính | Một request nhận mã 401 vì access token hết hạn → Giao diện gọi POST /auth/refresh với refresh token đang giữ → Hệ thống kiểm tra refresh token khớp bản đang lưu và chưa từng dùng → Hệ thống cấp cặp token mới và thay refresh token đang lưu → Giao diện gửi lại request ban đầu với access token mới | Cặp token mới thay cặp cũ, hoặc token bị xoá khỏi trình duyệt sau khi đăng xuất |
| TC-IDENTITY-05-AF01 | Luồng phụ | Người dùng bấm đăng xuất | giao diện xoá token ở trình duyệt và chuyển về /login; endpoint POST /auth/logout hiện chưa được giao diện gọi |
| TC-IDENTITY-05-EX01 | Ngoại lệ | Refresh token hết hạn, đã bị thay hoặc đã dùng | hệ thống trả 401 INVALID_TOKEN, giao diện xoá token và chuyển về /login |
| TC-IDENTITY-05-EX02 | Ngoại lệ | Access token nằm trong danh sách thu hồi | gateway trả 401 AUTH.TOKEN_REVOKED |

### UC-IDENTITY-06 · Quản lý vai trò thành viên

Điều kiện trước: Người dùng đăng nhập với vai trò MANAGER

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-06-MAIN | Luồng chính | Hệ thống tải danh sách thành viên của doanh nghiệp → MANAGER chọn một thành viên và chọn vai trò mới trong bốn vai trò → Hệ thống kiểm tra người gọi là MANAGER và thay đổi không làm mất MANAGER cuối cùng → Hệ thống lưu vai trò mới và giao diện cập nhật danh sách | Vai trò hoặc trạng thái của thành viên được cập nhật trong enterprise_users và có hiệu lực từ lần cấp token kế tiếp |
| TC-IDENTITY-06-AF01 | Luồng phụ | MANAGER mời thành viên mới bằng email và vai trò ngay trên màn hình này | Theo mô tả của nhánh |
| TC-IDENTITY-06-AF02 | Luồng phụ | MANAGER tạm ngừng hoặc kích hoạt lại một thành viên | Theo mô tả của nhánh |
| TC-IDENTITY-06-AF03 | Luồng phụ | MANAGER xoá một thành viên; hệ thống xoá mềm bằng cách đặt trạng thái deleted | Theo mô tả của nhánh |
| TC-IDENTITY-06-EX01 | Ngoại lệ | Người gọi không phải MANAGER | hệ thống trả 403 |
| TC-IDENTITY-06-EX02 | Ngoại lệ | Thay đổi làm doanh nghiệp không còn MANAGER active | hệ thống trả 409 last-manager |
| TC-IDENTITY-06-EX03 | Ngoại lệ | Email mời đã tồn tại trong doanh nghiệp | hệ thống trả 409 user-already-exists |

### UC-IDENTITY-07 · Đổi mật khẩu khi đang đăng nhập

Điều kiện trước: Người dùng đã đăng nhập và biết mật khẩu hiện tại

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-07-MAIN | Luồng chính | Client gửi mật khẩu hiện tại và mật khẩu mới → Gateway kiểm tra JWT và chuyển X-User-ID xuống auth-service → Hệ thống đối chiếu mật khẩu hiện tại → Hệ thống lưu mật khẩu mới và trả 204 | Mật khẩu mới có hiệu lực; cờ must_change_password bị tắt; refresh token bị xoá nên các phiên khác phải đăng nhập lại |
| TC-IDENTITY-07-AF01 | Luồng phụ | Người dùng được mời đổi mật khẩu ngay lần đăng nhập đầu; luồng này cần màn hình riêng, hiện chưa có | Theo mô tả của nhánh |
| TC-IDENTITY-07-EX01 | Ngoại lệ | Mật khẩu hiện tại sai | hệ thống trả 400 INVALID_PASSWORD |
| TC-IDENTITY-07-EX02 | Ngoại lệ | Request không đi qua gateway nên thiếu X-User-ID | hệ thống trả 401 UNAUTHENTICATED |

### UC-IDENTITY-08 · Đồng ý chính sách khi đăng ký

Điều kiện trước: Có khoá kích hoạt hợp lệ; hai văn bản đã có phiên bản hiện hành

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-08-MAIN | Luồng chính | Người dùng điền thông tin đăng ký → Người dùng mở và đọc toàn văn từng văn bản → Người dùng tự đánh dấu hai ô đồng ý → Người dùng bấm đăng ký → Hệ thống kiểm phiên bản đã đồng ý là bản hiện hành → Hệ thống tạo tài khoản và hai bản ghi đồng ý trong cùng một giao dịch | Tài khoản được tạo cùng hai bản ghi đồng ý |
| TC-IDENTITY-08-AF01 | Luồng phụ | Người dùng đổi ngôn ngữ giao diện | toàn văn hiển thị bằng ngôn ngữ mới, các ô đồng ý trở về chưa đánh dấu |
| TC-IDENTITY-08-EX01 | Ngoại lệ | Thiếu một trong hai ô | nút đăng ký không bật; gọi thẳng API thì nhận lỗi POLICY.CONSENT_MISSING, không tài khoản nào được tạo |
| TC-IDENTITY-08-EX02 | Ngoại lệ | Chính sách vừa có phiên bản mới trong lúc người dùng điền form | hệ thống trả POLICY.VERSION_OUTDATED, giao diện tải bản mới và yêu cầu đồng ý lại |

### UC-IDENTITY-09 · Đồng ý lại khi đăng nhập

Điều kiện trước: Tài khoản hợp lệ

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-IDENTITY-09-MAIN | Luồng chính | Người dùng đăng nhập → Hệ thống báo còn thiếu sự đồng ý và danh sách phiên bản → Giao diện hiện điều đã thay đổi và toàn văn → Người dùng đánh dấu và bấm đồng ý → Hệ thống ghi bản ghi đồng ý → Người dùng vào hệ thống | Có bản ghi đồng ý cho bản hiện hành; người dùng vào được hệ thống |
| TC-IDENTITY-09-AF01 | Luồng phụ | Người dùng được mời hoặc đăng nhập một lần lần đầu | cùng màn hình, không có phần điều đã thay đổi |
| TC-IDENTITY-09-EX01 | Ngoại lệ | Người dùng không đồng ý | hệ thống đăng xuất; tài khoản giữ nguyên nhưng chưa dùng được |
| TC-IDENTITY-09-EX02 | Ngoại lệ | Token chưa đồng ý gọi một endpoint nghiệp vụ | lỗi 403 POLICY.CONSENT_REQUIRED |
