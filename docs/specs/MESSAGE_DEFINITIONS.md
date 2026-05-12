# Message Definition — Error / Warning / Success / Info / Confirmation / Helper

> **Source:** `D:\Kaori Document\Message Definition.pdf` v1.0.3 (28 Aug 2025)
> **Last imported:** 2026-05-12 — full PDF extract retained at `.claude/scratch_Message_Definition.txt` (gitignored)
> **Audience:** Frontend (toast component + inline form errors + i18n catalog), Backend (RFC 7807 problem-detail `type` URI + `errcode` field)
> **Maintenance:** when PDF version bumps, re-extract via `pypdf` and refresh below tables.

This spec replaces ad-hoc error strings in code. Every user-visible error MUST map to one row below. New error scenarios → add a row, do not invent a new code on the fly.

---

## 1. System Errors (technical / infra) — `SYS-ERR*`

Generic toast: **"Hệ thống đang trong quá trình bảo trì. Vui lòng quay lại sau ít phút."**

| Code | Type | Description | UI action |
|---|---|---|---|
| `SYS-ERR1` | Connection / Network Error | Không kết nối được máy chủ | Toast cảnh báo |
| `SYS-ERR2` | Resource Not Found / Server Timeout | Hết thời gian chờ tới server | Toast cảnh báo |
| `SYS-ERR3` | Internal Server Error / Timeout | Máy chủ nội bộ gặp sự cố | Toast cảnh báo |
| `SYS-ERR4` | Runtime Error | Lỗi không xác định khi xử lý | Toast cảnh báo |
| `SYS-ERR5` | Memory / Resource Error | Cạn kiệt bộ nhớ / tài nguyên | Toast cảnh báo |

**FE implementation note:** map RFC 7807 `status` ∈ `{500, 502, 503, 504}` → `SYS-ERR*`. Do not surface server stack trace. Always log full trace id from `X-Request-ID` header for support escalation.

---

## 2. User Errors (input / auth / business) — `USR-ERR*`

Inline message dưới trường tương ứng, KHÔNG dùng toast (toast chỉ cho system error).

| Code | Type | Information | Display message | HTTP | Note |
|---|---|---|---|---|---|
| `USR-ERR1` | Authentication Error | Nhập sai thông tin đăng nhập | "Thông tin đăng nhập không chính xác" | — | Login page error region |
| `USR-ERR2` | Data Not Found | Truy vấn dữ liệu không tồn tại | "Không tìm thấy dữ liệu phù hợp." | 400 (`errcode: data.invalid`) | Inline |
| `USR-ERR3` | Input Error — Required field missing | Bỏ trống trường bắt buộc | "Vui lòng nhập [Tên Field]." | 400 | Inline |
| `USR-ERR4` | Input Error — Invalid format | Sai định dạng dữ liệu | "[Tên Field] Định dạng dữ liệu không hợp lệ." | 400 | Inline |
| `USR-ERR5` | Length out of range (Min/Max) | Số ký tự ngoài phạm vi limit | • Khi `min > 0`: "[Tên Field] phải có độ dài từ [min] đến [max] ký tự"<br>• Khi `min = 0`: "[Tên Field] không được vượt quá [max] ký tự" | 400 | Inline |
| `USR-ERR6` | Duplicate input | Nhập trùng dữ liệu đã có | "[Tên Field] đã tồn tại trong hệ thống" | 409 | Inline |
| `USR-ERR7` | Value out of allowed range | Giá trị ngoài phạm vi | "Giá trị nhập vào [Tên Field] nằm ngoài phạm vi cho phép." | 400 | Inline |
| `USR-ERR8` | Date-range error (start > end) | Ngày bắt đầu > ngày kết thúc | "[Tên field bắt đầu] phải diễn ra trước [Tên field kết thúc]" | — | Inline |
| `USR-ERR9` | Data changed during edit | Dữ liệu thực thể đã thay đổi trước khi Lưu | "[Tên Field] đã được cập nhật!" | — | Inline; force user reload |
| `USR-ERR10` | Invalid whitespace in string | Khoảng trống không được phép | "Không được phép nhập khoảng trống" | — | Inline |

**FE i18n key convention:** `errors.user.{code}` → maps to message template. Bind field name + min/max programmatically (do not hard-code).

---

## 3. Business Logic Errors (`BIZ-ERR*`)

PDF v1.0.3 ghi trạng thái section này là TBD (table empty). Khi BE phát signal nghiệp vụ chuyên biệt (vd quota exceeded, plan not allowed, manager-approval required), thêm row mới ở đây — KHÔNG re-use `USR-ERR*`.

Reserve numbering từ `BIZ-ERR1`. Khi PDF cập nhật v1.0.4+, refresh table.

---

## 4. Warning / Success / Info / Confirmation / Helper

PDF v1.0.3 chưa fill 4 section này (1-line stubs only). Khi PDF cập nhật, mirror format trên với 2 trục chính:

- **Warning** (`WRN-*`): cảnh báo nhưng vẫn cho phép tiếp tục (vd "Quota còn 10% — cân nhắc nâng plan").
- **Success** (`SUC-*`): xác nhận hành động hoàn thành (vd "Đã lưu workspace 'Olist'").
- **Info** (`INF-*`): thông tin trung tính (vd "Pipeline đang chạy, ETA 3 phút").
- **Confirmation** (`CFM-*`): dialog xác nhận thao tác phá huỷ ("Xoá vĩnh viễn? Không thể hoàn tác").
- **Input Helper** (`HLP-*`): tooltip / placeholder hướng dẫn nhập liệu.

---

## 5. Backend wiring (RFC 7807 mapping)

Per K-14 (CLAUDE.md §4) backend errors là RFC 7807 `application/problem+json`. Mỗi error payload phải chứa:

```json
{
  "type": "https://kaori.ai/errors/{code-lowercase-kebab}",
  "title": "User-friendly title",
  "status": 400,
  "detail": "Specific instance detail (PII-safe)",
  "instance": "/api/v1/p2/...",
  "errcode": "USR-ERR4",         // ← maps to this catalog
  "trace_id": "...",
  "fields": {                     // optional, for multi-field validation errors
    "email": "USR-ERR4",
    "phone": "USR-ERR5"
  }
}
```

FE reads `errcode` first (canonical). Falls back to `title` if `errcode` missing (legacy endpoint).

---

## 6. Implementation checklist (when wiring an endpoint)

- [ ] Every `raise HTTPException` / `return Problem(...)` MUST include `errcode` matching a row above.
- [ ] FE error boundary catches → maps `errcode` → i18n template → renders toast OR inline (per §1 vs §2 split).
- [ ] Snapshot test compares the rendered template against the table above so PDF/code drift surfaces in CI.
- [ ] When PDF version bumps, regenerate the i18n catalog (FE `messages/{vi,en}/errors.json`) from this MD via codegen.
