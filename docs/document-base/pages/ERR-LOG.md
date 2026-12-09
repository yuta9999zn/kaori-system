---
code: ERR-LOG
title: "Xử lý exception và ghi log"
doc_type: architecture
version: 0.18.0
status: in_review
updated: 2026-12-08
source: docs/source/pages/architecture/ERR-LOG.md
hash: sha256:a5fb1adb9e990ca7aa14f288796310c83fc9dba9726a9954f20e3f029c99e15b
---

# Xử lý exception và ghi log

> Đặc tả cho bản Rust. Phần nền đã viết ở lát S0 (`backend/crates/kaori-core`, `kaori-infra`, `kaori-server`), có kiểm thử, nằm ở PR #461 chưa gộp vào nhánh chính; mục 8 ghi rõ phần nào đã có và phần nào chưa.

## 1. Vì sao phải làm lại

Ba sự cố thật của hệ thống cũ, cùng một kiểu sai: lỗi xảy ra nhưng không ai biết.

| Sự cố | Điều đã xảy ra | Gốc rễ |
|---|---|---|
| Watchdog hỏng | Việc quét định kỳ lỗi ở mọi lượt; riêng một service ghi 91 dòng log lỗi mà không ai thấy | Lỗi ghi ở mức cảnh báo, không có báo động, không có số đo "việc định kỳ còn chạy không" |
| Trang admin báo "Có lỗi xảy ra" | Lỗi cơ sở dữ liệu bị chuyển thành mã 403 với thân rỗng | Exception đi qua một đường xử lý chung và bị quy tắc bảo mật trả lời thay; người dùng không có mã lỗi để báo |
| Phân tích kẹt "đang chạy" | Tiến trình bị dừng vì hết bộ nhớ; trạng thái không bao giờ được cập nhật | Việc nặng chạy trong tiến trình phục vụ request, không có hàng đợi và thử lại |

Từ đó rút ra bốn yêu cầu:

1. Mọi lỗi tới tay người gọi có **cùng một hình dạng** và một **mã lỗi tra cứu được**.
2. Nguyên nhân gốc **luôn vào log**, **không bao giờ vào phản hồi**.
3. Mỗi lỗi được ghi **đúng một lần**, kèm đủ ngữ cảnh để tìm ra request.
4. Việc chạy nền có **nhịp tim**: im lặng cũng là một báo động.

## 2. Chín lớp lỗi

Lớp lỗi quyết định mã HTTP, có thử lại được không, ghi log ở mức nào và có báo động không. Mã lỗi cụ thể chỉ để phân biệt trong một lớp.

| Lớp | HTTP | Thử lại | Lỗi của ai | Mức log | Báo động |
|---|---|---|---|---|---|
| `validation` | 422 | Không | Người gọi | info | Không |
| `unauthenticated` | 401 | Không | Người gọi | info | Khi tăng đột biến |
| `forbidden` | 403 | Không | Người gọi | info | Khi tăng đột biến |
| `not_found` | 404 | Không | Người gọi | info | Không |
| `conflict` | 409 | Không | Người gọi | info | Không |
| `rate_limited` | 429 | Có, sau thời gian chờ | Người gọi | info | Không |
| `unavailable` | 503 | Có | Phụ thuộc ngoài | warn | Khi kéo dài |
| `timeout` | 504 | Có | Hệ thống hoặc phụ thuộc | warn | Khi kéo dài |
| `internal` | 500 | Không | Hệ thống | error | Luôn luôn |

Hai trường hợp của giao thức dùng mã HTTP riêng nhưng vẫn thuộc lớp `validation`: sai phương thức (405) và thân request không đọc được (400).

`not_found` còn dùng khi tài nguyên có tồn tại nhưng thuộc tenant khác: không tiết lộ sự tồn tại (K-1, K-12).

## 3. Hình dạng của một lỗi

Mọi lỗi trả `application/problem+json` theo RFC 7807 (K-14):

```json
{
  "type": "/docs/errors/user-invalid",
  "title": "Validation failed",
  "status": 422,
  "code": "USER.INVALID",
  "detail": "Dữ liệu chưa hợp lệ.",
  "instance": "/api/v1/users",
  "error_id": "01a203065d0b7003a4732f055b4b2c3c",
  "trace_id": "01a203065d0a7064b383bdc2f04651fe",
  "retryable": false,
  "errors": [{"field": "email", "code": "FORMAT", "message": "Email không đúng định dạng."}]
}
```

| Trường | Nghĩa | Ai dùng |
|---|---|---|
| `code` | Mã ổn định dạng `MIỀN.LÝ_DO` | Giao diện dịch thông báo theo mã này |
| `detail` | Câu giải thích, an toàn để hiển thị | Người dùng |
| `error_id` | Mã duy nhất của lần lỗi này | Người dùng đọc cho bộ phận hỗ trợ; bộ phận hỗ trợ tìm trong log |
| `trace_id` | Mã dấu vết của request qua các thành phần | Người vận hành |
| `retryable`, `retry_after_s` | Gửi lại có ích không, nên chờ bao lâu | Giao diện và client tự động |
| `errors` | Lỗi của từng trường | Giao diện tô đỏ đúng ô |
| `instance` | Đường dẫn của request, không kèm tham số | Người vận hành |

Với lớp `internal`, `detail` luôn là một câu chung kèm lời dặn gửi mã lỗi. Thông điệp của cơ sở dữ liệu, tên máy, đường dẫn tệp, câu SQL không bao giờ xuất hiện.

## 4. Quy tắc xử lý theo tầng

```mermaid
flowchart LR
    D["Mã nghiệp vụ<br/>trả lỗi có kiểu của miền"] --> P["Chuyển thành Problem<br/>chọn lớp, mã, câu giải thích"]
    P --> H["Handler trả ApiResult, dùng ?"]
    H --> L["Lớp cửa vào<br/>ghi log một lần, dựng problem+json"]
    X["Panic"] --> L
    T["Quá hạn"] --> L
    N["Địa chỉ không có, sai phương thức, thân hỏng"] --> L
```

| Tầng | Quy tắc |
|---|---|
| Mã nghiệp vụ | Trả lỗi có kiểu. Không ghi log lỗi ở đây: tầng này không biết request nào đang chạy |
| Chuyển đổi | Mỗi lỗi của miền được gán một lớp và một mã. Lỗi không lường trước thành `internal` kèm nguyên nhân gốc |
| Handler | Trả `ApiResult<T>` và dùng `?`. Không tự dựng phản hồi lỗi, không tự ghi log |
| Lớp cửa vào | Nơi **duy nhất** ghi log lỗi của request và dựng phản hồi |
| Panic | Bị bắt ở lớp cửa vào, thành lỗi 500 có `error_id`. Kết nối không rơi, thông điệp panic chỉ vào log |
| Cơ sở dữ liệu | Trùng khoá thành `conflict`; không thấy dòng (kể cả do RLS) thành `not_found`; xung đột giao dịch được thử lại rồi mới thành `unavailable` |
| Phụ thuộc ngoài (LLM, kho tệp, thư) | Có thời hạn, có thử lại với khoảng chờ tăng dần, có circuit breaker; hết cách thì `unavailable` kèm `retry_after_s` |
| Việc chạy nền | Thử lại theo `side_effect_class` (K-17); quá số lần thì vào hàng đợi lỗi (DLQ) và trạng thái việc chuyển sang lỗi kèm `error_id`. Không có việc nào được kẹt ở "đang chạy" |

Cấm: bắt lỗi rồi bỏ qua; bắt lỗi rồi trả giá trị mặc định mà không ghi nhận; chuyển lỗi của hệ thống thành lỗi của người gọi.

## 5. Ghi log

Mỗi sự kiện là một dòng JSON ra `stdout`. Nền tảng chạy thu `stdout`; ứng dụng không tự quản tệp log.

```json
{"ts":"2026-11-22T11:31:18.411Z","level":"error","event":"http.request.failed",
 "service":"kaori-server","env":"production","version":"0.1.0","cell":"apne1-a",
 "request_id":"…","trace_id":"…","tenant_id":"…","method":"GET","route":"/api/v1/workspaces/{id}",
 "status":500,"latency_ms":12,"error_class":"internal","error_code":"INTERNAL.UNEXPECTED",
 "error_id":"…","cause":"không đọc được workspace: connection refused"}
```

| Nhóm trường | Trường | Nguồn |
|---|---|---|
| Luôn có | `ts`, `level`, `event`, `service`, `env`, `version`, `cell` | Bộ ghi log |
| Của request | `request_id`, `trace_id`, `tenant_id`, `user_id`, `method`, `route` | Span của lớp cửa vào; tự có ở mọi dòng log bên trong request (K-19) |
| Của sự kiện | Tuỳ sự kiện | Nơi ghi |

Quy tắc:

- **Tên sự kiện** dạng `miền.hành_động.kết_quả`, ví dụ `pipeline.clean.done`, `llm.call.retry`. Không viết câu văn tự do.
- **`route` là khuôn đường dẫn** (`/users/{id}`), không phải đường dẫn thật, để gom nhóm được và không ghi mã của khách.
- **Không ghi tham số trên địa chỉ và không ghi thân request**: chúng có thể chứa dữ liệu cá nhân.
- **Mỗi request đúng một dòng truy cập**: `http.request.done`, `http.request.rejected` (lỗi của người gọi), `http.request.degraded` (phụ thuộc ngoài, quá hạn) hoặc `http.request.failed` (lỗi của hệ thống).
- **Che thông tin nhạy cảm ở bộ ghi log**, không dựa vào người viết (K-5): trường có tên nhạy cảm (`password`, `token`, `authorization`, `api_key`…) bị thay bằng `[redacted]`; email, số điện thoại, token nằm lẫn trong chuỗi bị thay bằng nhãn.

| Mức | Dùng khi | Có người phải xem? |
|---|---|---|
| error | Hệ thống sai: lỗi `internal`, việc nền thất bại hẳn | Có, luôn luôn |
| warn | Hệ thống vẫn chạy nhưng kém đi: thử lại, phụ thuộc ngoài lỗi, quá hạn | Khi lặp lại |
| info | Diễn biến bình thường, kể cả lỗi của người gọi | Không |
| debug | Chi tiết để dò lỗi; tắt ở production | Không |

**Log vận hành khác audit log.** Log vận hành để dò sự cố, có thời hạn lưu, được phép lấy mẫu. Audit log (K-6, K-15) ghi ai làm gì với dữ liệu nào, nằm trong cơ sở dữ liệu, chỉ ghi thêm, không lấy mẫu và không bị xoá theo thời hạn của log vận hành.

## 6. Số đo và báo động

| Số đo | Báo động khi |
|---|---|
| Tỉ lệ request kết thúc bằng lỗi `internal` | Vượt ngưỡng trong 5 phút |
| Thời gian phản hồi ở phân vị 95 theo `route` | Vượt ngưỡng trong 10 phút |
| Số lần `unavailable` theo phụ thuộc | Kéo dài |
| Độ dài hàng đợi việc và tuổi của việc cũ nhất | Tăng liên tục |
| Số việc trong hàng đợi lỗi (DLQ) | Khác không |
| **Nhịp tim của mỗi việc định kỳ**: thời điểm lần chạy thành công gần nhất | Quá hai chu kỳ không có lần thành công |

Dòng cuối là bài học của watchdog: báo động theo sự **vắng mặt** của thành công, không chỉ theo sự có mặt của lỗi.

## 7. Phía giao diện

| Việc | Cách làm |
|---|---|
| Đọc lỗi | Một hàm duy nhất của client đọc `problem+json` thành một kiểu lỗi |
| Hiển thị | Thông báo dịch theo `code`; không có bản dịch thì dùng `detail`. Lỗi `internal` hiện kèm `error_id` để người dùng sao chép |
| Lỗi theo trường | `errors[]` gắn vào đúng ô nhập |
| Thử lại | Chỉ tự thử lại khi `retryable` là đúng, chờ theo `retry_after_s` |
| Lỗi khi vẽ màn hình | Ranh giới lỗi của từng trang: hiện thông báo, không trắng trang; gửi lỗi về backend kèm `trace_id` |
| Nối dấu vết | Mỗi request gửi header `traceparent`; backend dùng lại mã dấu vết đó |

## 8. Đã triển khai và chưa triển khai

| Hạng mục | Trạng thái | Ở đâu |
|---|---|---|
| Kiểu lỗi `Problem`, chín lớp, `error_id`, tách nguyên nhân gốc | Đã có, 9 kiểm thử | `kaori-core/src/error.rs` |
| Ghi log JSON, ngữ cảnh span, che thông tin nhạy cảm | Đã có, 6 kiểm thử | `kaori-core/src/telemetry.rs` |
| Lớp cửa vào: `request_id`, `trace_id`, một dòng truy cập, bắt panic, quá hạn, địa chỉ không có, sai phương thức, thân hỏng | Đã có, 15 kiểm thử | `kaori-http/src/lib.rs`; kiểm thử ở `kaori-server/tests/http_errors.rs` |
| `tenant_id` và `user_id` trong span | Đã có: bộ trích của `kaori-auth` điền sau khi kiểm token | `kaori-auth/src/extract.rs` |
| Ánh xạ lỗi cơ sở dữ liệu | Đã có, kiểm trên Postgres thật | `kaori-db` (`map_error`) |
| Thử lại, circuit breaker cho phụ thuộc ngoài | Chưa | Lát S5 |
| Vòng chạy việc nền: thử lại có giới hạn, hàng đợi lỗi, thời hạn mỗi việc, nhịp tim, log mang mã việc và tenant | Đã có với hàng đợi trong bộ nhớ; 12 kiểm thử (6 vòng chạy, 6 hợp đồng cổng) | `kaori-infra/src/worker.rs`; kiểm thử ở `kaori-infra/tests/` |
| Hàng đợi bền vững nối hai tiến trình | Đã có, 6 kiểm thử | `kaori-db/src/queue.rs` (`PgQueue`) |
| Số đo và báo động | Chưa | Cùng hạ tầng AWS, xem [DEPLOY-AWS](DEPLOY-AWS.md) |
| Phía giao diện | Chưa | Mỗi lát cắt nối các màn hình của lát đó |

## 9. Mã lỗi của xác thực và chính sách

Giao diện dịch thông báo theo các mã dưới đây ([BASE](BASE.md) mục 7).

| Mã | Lớp | Khi nào |
|---|---|---|
| `AUTH.TOKEN_MISSING` | `unauthenticated` | Thiếu header `Authorization: Bearer` |
| `AUTH.TOKEN_INVALID` | `unauthenticated` | Chữ ký sai, sai loại token, token không đúng hình dạng |
| `AUTH.TOKEN_EXPIRED` | `unauthenticated` | Access token hết hạn: làm mới token |
| `AUTH.SESSION_REVOKED` | `unauthenticated` | Phiên đã đăng xuất, bị thu hồi, hoặc tài khoản không còn hoạt động |
| `AUTH.SESSION_EXPIRED` | `unauthenticated` | Làm mới token trong 60 giây cuối trước thời hạn tối đa của phiên. Sau hạn, refresh token đã hết hiệu lực nên làm mới trả `AUTH.REFRESH_INVALID`, còn access token của phiên đó nhận `AUTH.SESSION_REVOKED` |
| `AUTH.TOKEN_STALE` | `unauthenticated` | Quyền vừa đổi sau khi cấp token: làm mới token |
| `AUTH.INVALID_CREDENTIALS` | `unauthenticated` | Sai email hoặc mật khẩu, hoặc tài khoản đang khoá tạm, hoặc không còn hoạt động (một mã cho mọi trường hợp để không lộ tài khoản nào tồn tại) |
| `AUTH.BUSY` | `rate_limited` | Quá nhiều lần kiểm mật khẩu cùng lúc; có `Retry-After` |
| `AUTH.PASSWORD_INCORRECT` | `forbidden` | Nhập lại mật khẩu sai khi bật MFA |
| `AUTH.MFA_INVALID` | `unauthenticated` khi đăng nhập, `validation` khi bật MFA | Mã sai hoặc đã dùng |
| `AUTH.MFA_REQUIRED` | `forbidden` | Nhân viên Kaori, ở bất kỳ vai nào, gọi route quản trị khi phiên chưa qua MFA (D9) |
| `AUTH.MFA_ALREADY_ENABLED`, `AUTH.MFA_NOT_STARTED` | `conflict` | Bật MFA sai thứ tự |
| `AUTH.REFRESH_INVALID` | `unauthenticated` | Refresh token không còn hiệu lực |
| `AUTH.REFRESH_REUSED` | `unauthenticated` | Refresh token đã đổi bị gửi lại; cả phiên bị thu hồi |
| `AUTH.NO_ENTERPRISE_ACCESS` | `forbidden` | Tài khoản chưa được cấp quyền ở pháp nhân nào |
| `AUTH.ENTERPRISE_NOT_GRANTED` | `forbidden` | Chọn pháp nhân không được cấp quyền |
| `AUTH.WRONG_PORTAL` | `forbidden` | Token người dùng ở cổng quản trị, hoặc ngược lại |
| `AUTH.PERMISSION_DENIED` | `forbidden` | Vai không có quyền; `detail` nêu mã quyền |
| `ENTERPRISE.NOT_FOUND` | `not_found` | Pháp nhân ngoài phạm vi (không tiết lộ sự tồn tại) |
| `POLICY.CONSENT_REQUIRED` | `forbidden` | Chưa đồng ý bản chính sách hiện hành (CS-08) |
| `POLICY.CONSENT_MISSING` | `validation` | Đồng ý thiếu văn bản bắt buộc |
| `POLICY.VERSION_OUTDATED` | `conflict` | Đồng ý một bản không còn hiện hành |
| `POLICY.NOT_APPLICABLE`, `POLICY.AUDIENCE_INVALID` | `validation` | Văn bản không áp cho loại tài khoản; tham số `audience` sai |
| `POLICY.NOT_FOUND` | `not_found` | Không có phiên bản chính sách này |
| `AUTH.INVITATION_INVALID` | `not_found` | Lời mời hoặc token đặt lại mật khẩu đã dùng, hết hạn hoặc bị thay |
| `AUTH.INVITATION_SUPERSEDED` | `conflict` | Lời mời người quản lý đầu tiên của Kaori được nhận sau khi pháp nhân đã có người quản lý; quyền và lời mời bị thu hồi (D21) |
| `WORKSPACE.NOT_FOUND` | `not_found` | Workspace không có, hoặc nhân viên chưa được gán vào (D9) |
| `ENTERPRISE.PARENT_INVALID` | `validation` | Pháp nhân mẹ không thuộc cùng workspace |
| `ORG.BRANCH_MISMATCH`, `ORG.DEPARTMENT_MISMATCH`, `ORG.BRANCH_INVALID`, `ORG.DEPARTMENT_INVALID` | `validation` | Chi nhánh hoặc phòng ban không thuộc pháp nhân, hoặc thiếu mã và tên |
| `ORG.ALREADY_GRANTED` | `conflict` | Người này đã có quyền ở pháp nhân này |
| `ORG.GRANT_NOT_FOUND` | `not_found` | Không có quyền để thu hồi |
| `ORG.LAST_MANAGER` | `conflict` | Thu hồi người quản lý đầy đủ (không giới hạn chi nhánh, phòng ban) cuối cùng đang hoạt động của pháp nhân |
| `ORG.PENDING_STAFF_INVITATION` | `conflict` | Quản lý doanh nghiệp cấp thêm quyền hay phát lại lời mời cho tài khoản còn lời mời của nhân viên Kaori (kể cả đã hết hạn) |
| `ORG.PENDING_FOREIGN_INVITATION` | `conflict` | Cấp thêm quyền cho tài khoản đang chờ lời mời do người khác phát; phát lại lời mời trước (D26) |
| `ORG.OUTSIDE_SCOPE` | `forbidden` | Tài khoản đang chờ có quyền ở pháp nhân ngoài phạm vi quản lý đầy đủ của người gọi (D26) |
| `PLATFORM.ROLE_NOT_ALLOWED` | `validation` (422) | Nhân viên Kaori mời vai khác MANAGER, hoặc giới hạn chi nhánh, phòng ban (D21) |
| `PLATFORM.FIRST_MANAGER_ONLY` | `conflict` | Nhân viên Kaori mời hay phát lại lời mời khi pháp nhân đã có người quản lý đang hoạt động, hoặc email là tài khoản đang chờ (D21, D22) |
| `ORG.SCOPE_LIMITED` | `forbidden` | Quản lý chỉ có quyền ở một chi nhánh hoặc phòng ban mà muốn quản người dùng |
| `AUTH.WORKSPACE_INACTIVE` | `forbidden` | Nhận lời mời khi doanh nghiệp đang tạm ngừng |
| `USER.ALREADY_ACTIVE` | `conflict` | Phát lại lời mời cho tài khoản không còn chờ (đã kích hoạt, bị vô hiệu hoá, đã rút đồng ý) |
| `USER.MFA_REQUIRED_FOR_RESET` | `conflict` | Nhân viên Kaori đặt lại mật khẩu cho tài khoản chưa bật MFA (D10) |
| `PLATFORM.ASSIGNMENT_INVALID`, `PLATFORM.ASSIGNMENT_NOT_FOUND` | `validation`, `not_found` | Mời `SUPER_ADMIN` kèm danh sách workspace (route gán workspace hiện chưa chặn gán cho `SUPER_ADMIN`); bỏ gán một gán không có |
| `USER.EMAIL_UNAVAILABLE` | `conflict` | Email đã thuộc workspace khác |
| `USER.NOT_FOUND`, `USER.NOT_ACTIVE` | `not_found`, `conflict` | Đặt lại mật khẩu cho người không có, hoặc tài khoản không `active` |
| `PLATFORM.ALREADY_BOOTSTRAPPED`, `PLATFORM.ADMIN_NOT_FOUND` | `conflict`, `not_found` | Tạo admin đầu tiên lần hai; gán workspace cho nhân viên không có |
| `POLICY.DOCUMENT_NOT_FOUND`, `POLICY.NOTHING_TO_PUBLISH` | `not_found`, `validation` | Phát hành cho văn bản không có; danh sách rỗng |
| `IDEMPOTENCY.KEY_REQUIRED`, `IDEMPOTENCY.KEY_INVALID` | `validation` (400) | POST thiếu `Idempotency-Key`, hoặc khoá sai dạng |
| `IDEMPOTENCY.KEY_REUSED` | `validation` | Khoá đã dùng cho một request khác |
| `IDEMPOTENCY.IN_PROGRESS` | `conflict` | Request cùng khoá đang chạy; có `Retry-After` |
| `IDEMPOTENCY.ALREADY_DONE` | `conflict` | Đã thực hiện, kết quả chứa bí mật nên không trả lại |
| `IDEMPOTENCY.OUTCOME_UNKNOWN` | `conflict` | Lần gửi trước không rõ đã hoàn tất chưa; không chạy lại, dùng khoá mới nếu cần làm lại |
| `HTTP.BODY_READ_FAILED` | `validation` (400) | Không đọc được thân request (khách ngắt kết nối giữa chừng) |
| `PAGE.CURSOR_INVALID` | `validation` | Con trỏ phân trang hỏng |
| `HTTP.BODY_TOO_LARGE` | `validation` (413) | Thân request quá lớn: 64 KB ở `/auth/*`, 1 MiB ở route chống gửi trùng |
| `QUEUE.INVALID_JOB` | `internal` | Việc do mã Kaori dựng bị sai: thiếu tenant hay loại việc, khoá chống trùng ngoài 1–300 ký tự, hẹn quá 7 ngày, nội dung quá 256 KiB |
| `QUEUE.TENANT_MISMATCH` | `internal` | Giao dịch tenant xếp việc cho pháp nhân khác pháp nhân đang làm việc (lỗi lập trình hoặc dấu hiệu bị khai thác) |
| `QUEUE.KIND_NOT_ALLOWED` | `internal` | Giao dịch tenant xếp việc của nền tảng (`platform.*`) |
| `DB.INVALID_TEXT` | `validation` (422) | Dữ liệu có ký tự Postgres không lưu được (byte NUL, mã hoá sai): lỗi của người gọi, không phải 500 |
| `VALIDATION.EMPTY_CHANGE` | `validation` (422) | Yêu cầu sửa (PATCH) không có trường nào |
| `SAMPLE.ITEM_NOT_FOUND` | `not_found` | Module mẫu: không có mục này ở pháp nhân đang làm việc (mục của khách khác cũng trả mã này) |
| `RIVALS.SHOP_NOT_FOUND`, `RIVALS.ENTRY_NOT_FOUND`, `RIVALS.FACTOR_NOT_FOUND`, `RIVALS.WEATHER_NOT_FOUND` | `not_found` | Module `rivals`: không có quán, số liệu của ngày, yếu tố (hoặc yếu tố đã ẩn), thời tiết của ngày ở pháp nhân đang làm việc ([PLAN-RIVALS](PLAN-RIVALS.md) mục 7) |
| `RIVALS.SHOP_NAME_TAKEN`, `RIVALS.SHOP_LIMIT`, `RIVALS.SHOP_ARCHIVED`, `RIVALS.SHOP_HAS_CUSTOMERS`, `RIVALS.FACTOR_LIMIT`, `RIVALS.FACTOR_OVERLAP_LIMIT` | `conflict` | Module `rivals`: trùng tên quán; quá 100 quán đang theo dõi, 500 quán kể cả đã lưu trữ, hay 3000 yếu tố; một ngày quá 30 yếu tố chồng nhau; ghi số liệu cho quán đã lưu trữ; bỏ đánh dấu quán mình khi quán còn số khách thật |
| `RIVALS.WEATHER_DISABLED`, `RIVALS.PLACE_REQUIRED`, `RIVALS.LOCATION_CHANGED` | `conflict` | Module `rivals`: nguồn thời tiết chưa bật; chưa đặt vị trí hay múi giờ đã lưu không còn hợp lệ; vị trí đổi trong lúc đang lấy thời tiết |
| `RIVALS.CUSTOMERS_OWN_ONLY`, `RIVALS.DAY_OUT_OF_RANGE`, `RIVALS.RANGE_INVALID`, `RIVALS.YEAR_UNSUPPORTED` | `validation` (422) | Module `rivals`: số khách cho quán không phải quán mình; ngày số liệu ngoài 2000-01-01 tới hôm nay (thời tiết: từ 1940-01-01); khoảng ngày ngược, quá dài, ngoài 1940-01-01..2100-12-31 hay (lấy thời tiết) sau hôm nay theo giờ của vị trí; năm sinh ngày lễ ngoài 2016–2099 |
| `RIVALS.REFRESH_TOO_SOON`, `RIVALS.PLACES_TOO_MANY` | `rate_limited` (429) | Module `rivals`: làm mới thời tiết lần nữa trong 30 giây; tìm địa điểm quá 20 lần trong 10 phút. Có `Retry-After`; khoảng tính bằng đồng hồ của cơ sở dữ liệu |
| `WEATHER.UNAVAILABLE` | `unavailable` (503, `Retry-After: 30`) | Cổng `WeatherSource`: nguồn lỗi mạng, trả 5xx, 408 hay 429, quá hạn hoặc trả thân quá 2 MiB (chỉ 5xx và lỗi mạng được thử lại một lần). Nguồn từ chối yêu cầu (4xx khác) là lỗi của Kaori: `internal` |
| `QUEUE.DEAD_JOB_NOT_FOUND` | `not_found` | Giao lại hoặc bỏ một việc không có trong hàng đợi lỗi |
| `EVENT.INVALID_ID` | `internal` | Mã sự kiện rỗng hoặc dài quá 200 ký tự |
| `EVENT.INVALID_PAYLOAD`, `EVENT.KIND_MISMATCH` | `validation` | Worker đọc nội dung việc không đúng hình dạng sự kiện người nhận đã đăng ký; việc đi theo đường thử lại rồi hàng đợi lỗi |
| `JOB.TIMEOUT` | `timeout` | Người xử lý chạy quá thời hạn của worker |
| `JOB.LEASE_EXPIRED` | (chỉ trong lý do của hàng đợi lỗi) | Worker giữ việc ở lần thử cuối rồi không báo kết quả (tiến trình chết) |
| `AUTH.RATE_LIMITED` | `rate_limited` (429) | Một địa chỉ IP gửi quá nhiều request tới đăng nhập, MFA, làm mới token hoặc nhận lời mời; có `Retry-After` |
| `HTTP.INVALID_BODY` | `validation` (400 sai cú pháp JSON; 422 sai hình dạng như sai kiểu, thiếu trường, trường lạ; 415 thiếu `Content-Type: application/json`) | Thân request không đọc được thành kiểu mà route nhận |
| `HTTP.ROUTE_NOT_FOUND` | `not_found` (404) | Không có route này |
| `HTTP.METHOD_NOT_ALLOWED` | `validation` (405) | Route không nhận phương thức đã dùng |
| `HTTP.TIMEOUT` | `timeout` | Request chạy quá `KAORI_REQUEST_TIMEOUT_S` |
| `VALIDATION.INVALID_FIELD` | `validation` (422) | Một hay nhiều trường sai; danh sách trường nằm trong `errors` |
| `DB.DUPLICATE` | `conflict` (409) | Trùng khoá duy nhất (Postgres 23505) |
| `DB.REFERENCE` | `conflict` (409) | Vi phạm khoá ngoại (23503) |
| `DB.CONSTRAINT` | `validation` (422) | Vi phạm ràng buộc kiểm tra (23514) |
| `DB.NOT_FOUND` | `not_found` (404) | Câu lệnh đòi một dòng mà không có |
| `DB.RETRY` | `unavailable` (503, `Retry-After: 1`) | Xung đột tuần tự hoá hoặc khoá chết; thử lại |
| `DB.TIMEOUT` | `timeout` | Câu lệnh quá thời hạn (57014) |
| `DB.UNAVAILABLE` | `unavailable` (503, `Retry-After: 2`) | Cơ sở dữ liệu tắt, đang khởi động, hết kết nối, mất kết nối |
| `INTERNAL.UNEXPECTED` | `internal` (500) | Lỗi không lường trước; chi tiết chỉ có trong log, tra bằng `error_id` |
| `HTTP.INVALID_PATH`, `HTTP.INVALID_QUERY` | `validation` (400) | Tham số trên đường dẫn hoặc truy vấn sai kiểu; dùng `ApiPath`, `ApiQuery` của `kaori-http` |
| `STORE.INVALID_KEY` | `validation` (trong mã); coi như `internal` | Cổng kho tệp (`kaori-infra/src/object_store.rs`): mã tenant hay đường dẫn rỗng, có đoạn `.` hoặc `..`, hoặc ký tự ngoài chữ, số, `-`, `_`, `.`. Cổng hạ tầng nội bộ, chưa route nào trả mã này: khoá tệp do mã Kaori dựng, sai là lỗi lập trình |
| `STORE.ALREADY_EXISTS` | `conflict` (trong mã); coi như `internal` | Cổng kho tệp: ghi ở chế độ chỉ tạo mới (`CreateOnly`, tầng chỉ ghi thêm K-2) vào một tệp đã có |
| `STORE.NOT_FOUND` | `not_found` (trong mã); coi như `internal` | Cổng kho tệp: đọc tệp không có |
