# Validation Rules — Per-Field Input Constraints

> **Source:** `D:\Kaori Document\Validation Rule.pdf` v1.0.3 (06 Aug 2025)
> **Last imported:** 2026-05-12 — full extract retained at `.claude/scratch_Validation_Rule.txt` (gitignored)
> **Audience:** Frontend (form-field validators + error-message wiring), Backend (server-side echo of same constraints — never trust FE alone, K-3 / K-12 spirit)
> **Cross-ref:** error codes in `docs/specs/MESSAGE_DEFINITIONS.md`

This spec is the **single canonical source** of input validation. Both FE and BE MUST implement identical constraints. Drift surfaces when CI snapshot test (planned P15-S11) diffs FE form-validator output vs BE Pydantic `field_validator` against fixture inputs.

---

## 1. Common pattern (applies to every field)

Every field declares 5 concerns:

| Concern | Question |
|---|---|
| **Kiểu dữ liệu** (data type) | String / Int / Timestamp / Year? |
| **Độ dài hợp lệ** (length) | Min, Max characters? |
| **Ký tự hợp lệ** (allowed chars) | Letters, digits, special set? |
| **Cấu trúc hợp lệ** (structure) | Regex / format spec? |
| **Yêu cầu nghiệp vụ** (business rule) | Unique, in range, dependent on other field? |

Trim convention: tất cả String field auto-trim leading/trailing space; nội-tâm space giữ trừ field cấm.

---

## 2. Field rules

### 2.1 Email (`email`)

| Concern | Rule | Error on fail |
|---|---|---|
| Type | String | — |
| Length | Min 6, Max 255 (incl. `@` + local-part + domain) | `USR-ERR5` |
| local-part chars | `A-Z`, `a-z`, `0-9`, `.`, `-`, `_`, `+` | `USR-ERR4` |
| local-part rules | Không toàn số, không toàn ký tự đặc biệt, không 2 special liên tiếp, không bắt đầu/kết thúc bằng special | `USR-ERR4` |
| domain | Min 2 labels, ngăn cách bởi `.` | `USR-ERR4` |
| each label | 1-63 ký tự; `A-Z` `a-z` `0-9` `-`; không toàn số/special | `USR-ERR4` |
| top-level label | 2-6 ký tự; chỉ `A-Z` `a-z` | `USR-ERR4` |
| Structure | Match `^[local-part]@[domain]$` (≥1 `@`) | `USR-ERR4` |
| Business | Unique trong tenant (per signup / invite) | `USR-ERR6` |
| Whitespace | Disallow space inside string (auto-fail) | `USR-ERR4` |

### 2.2 Username / Code (`username`, `*_code`)

| Concern | Rule | Error |
|---|---|---|
| Type | String | — |
| Length | Min 1, Max 20 | `USR-ERR5` |
| Chars | `A-Z` `a-z` `0-9` `A-Y` (Vietnamese hoa, không dấu) `a-y` (thường, không dấu) `.` `-` `_` `+` | `USR-ERR4` |
| Rules | Không emoji, không ký tự ngoài set; không dấu thanh (huyền sắc hỏi ngã nặng); không toàn special | `USR-ERR4` |
| Business | Unique trong tenant; không nhập trùng mã | `USR-ERR6` |
| Whitespace | Auto-trim leading/trailing | (silent) |

### 2.3 Password (`password`)

| Concern | Rule | Error |
|---|---|---|
| Type | String | — |
| Length | Per-field định nghĩa (thường Min 8, Max 64) | `USR-ERR5` |
| Chars | Letters (`A-Z` `a-z`), digits, special: `.` `-` `_` `+` `*` `&` `@` `(` `)` `,` `;` `:` `?` `!` `/` `'` | `USR-ERR4` |
| Rules | Không emoji, không ký tự control, không SQL injection / `<script>` / HTML tag | `USR-ERR4` |
| Business | Per zxcvbn or NIST 800-63B (planned) | `USR-ERR4` |

### 2.4 Number — natural int (`*_count`, `*_quantity`)

| Concern | Rule | Error |
|---|---|---|
| Type | int | — |
| Length | Per-field | `USR-ERR5` |
| Chars | Chỉ `0-9` | `USR-ERR4` |
| Structure | String convertible → natural int | `USR-ERR4` |
| Business | `≥ 0` (natural number, không âm) | `USR-ERR7` |

### 2.5 Free text / description (`description`, `notes`)

| Concern | Rule | Error |
|---|---|---|
| Type | String | — |
| Length | Min 1, Max 2000 | `USR-ERR5` |
| Chars | `A-Z` `a-z` `0-9` + special set: `.` `-` `_` `+` `*` `&` `@` `(` `)` `,` `;` `:` `?` `!` `/` | `USR-ERR4` |
| Rules | Không emoji, không script/XSS payload | `USR-ERR4` |
| Business | Có thể chứa whitelist HTML tag nếu nghiệp vụ define (`<b>`, `<i>`, `<br>`) — declare per field | — |

### 2.6 Datetime (`created_at`, `updated_at`, `due_at`)

| Concern | Rule | Error |
|---|---|---|
| Type | Timestamp | — |
| Format | `dd/mm/yyyy hh:mm:ss` | `USR-ERR4` |
| Length | Date 01-31, Month 01-12, Year 1900-2200 | `USR-ERR4` |
| Chars | `0-9`, `/`, `:` | `USR-ERR4` |
| Business | Date phải tồn tại (no 30/02, no 29/02 non-leap) | `USR-ERR4` |

### 2.7 Year (`fiscal_year`, `expiry_year`)

| Concern | Rule | Error |
|---|---|---|
| Type | Year | — |
| Length | Min 4, Max 5 chars | `USR-ERR5` |
| Chars | Chỉ `0-9` | `USR-ERR4` |
| Structure | `yyyy` | `USR-ERR4` |
| Business | Trong khoảng 1900-2200 | `USR-ERR7` |
| Whitespace | Auto-trim toàn bộ space, không hiện message | (silent) |

### 2.8 Phone (`phone`)

| Concern | Rule | Error |
|---|---|---|
| Type | String | — |
| Length | VN: 8, 10, 11 ký tự (không tính `+`); Intl: ≤15 (E.164) | `USR-ERR4` |
| Chars | `0-9`, `+` (chỉ ở đầu) | `USR-ERR4` |
| Structure | • `+84` → 9 số, bắt đầu 9x/8x/7x/3x/5x (di động) hoặc 2x (cố định)<br>• `0` → tương tự<br>• Cố định 02x: 11 số<br>• Tổng đài: 8 số bắt đầu `19xx` / `18xx` | `USR-ERR4` |
| Business | Lưu cả prefix (`+84`, `+1`, ...) để phân biệt VN vs nước ngoài; FE hiển thị nội bộ auto-convert `+84` → `0` | — |

### 2.9 URL (`website`, `link_*`)

| Concern | Rule | Error |
|---|---|---|
| Type | String (URL structure) | — |
| Length | Total ≤ 255, mỗi label ≤ 63 | `USER-ERR5` |
| Chars | Per RFC 3986 (host/path/query/fragment); special chars percent-encoded | `USER-ERR4` |
| Structure | • Bắt đầu `http://` hoặc `https://` (nếu thiếu auto-add `https://`)<br>• Host có ≥1 `.`<br>• Mỗi label: `A-Z` `a-z` `0-9` `-`, không toàn số/special, không bắt đầu/kết thúc bằng `-` hoặc `.` | `USER-ERR4` |
| Business | Path/query/fragment optional; chứa script/mã độc → reject | `USER-ERR4` |

### 2.10 Symbol / Code (mã hiệu văn bản, `doc_no`)

| Concern | Rule | Error |
|---|---|---|
| Type | String | — |
| Length | ≤50 | — |
| Chars | `A-Z` (auto-uppercase nếu thường), tiếng Việt `Ă Â Ê Đ Ô Ơ Ư`, `0-9`, `:` `/` `-` | `USER-ERR4` |
| Structure | `Số/KýhiệuVB-KýhiệuVB`; không cách chữ; số < 10 thêm `0` ở đầu | `USER-ERR4` |

### 2.11 Address (`address`)

| Concern | Rule | Error |
|---|---|---|
| Type | String | — |
| Length | 10-255 | `USR-ERR5` |
| Chars | Chữ, số, space, `,` `.` `-` `/` | `USR-ERR4` |
| Structure | 3 formats theo loại:<br>• Nhà riêng: `[Số nhà],[Tổ/thôn],[Phường/Xã],[Quận/Huyện],[Tỉnh/TP],[Quốc gia]`<br>• Chung cư: thêm `[Số căn hộ],[Tầng],[Toà],[Dự án]` ở đầu<br>• Cơ quan: thêm `[Tên cơ quan]` ở đầu | `USR-ERR4` |
| Business | Unique nếu nghiệp vụ yêu cầu (vd 1 enterprise = 1 trụ sở chính) | `USR-ERR6` |

### 2.12 ID card (CCCD) — `national_id`

| Concern | Rule | Error |
|---|---|---|
| Type | String | — |
| Length | VN: 9 hoặc 12 ký tự; Foreign: ≤20 | `USR-ERR5` |
| Chars | • VN: chỉ `0-9` (bắt buộc nhập)<br>• Foreign: `0-9` + `a-z` (optional; cho phép toàn số, cấm toàn chữ; cấm ký tự đặc biệt) | `USR-ERR4` |

---

## 3. Gridview / Pagination (UI control validation)

Per PDF §8.

| Field | Widget | Behavior |
|---|---|---|
| Số bản ghi / trang | droplist `[10, 20, 50, 100]` mặc định 10 | Nếu `Σ records > page_size` → hiện total_pages; auto về trang 1 khi đổi size; sort `createDate` desc default |
| Số trang nhảy đến | textbox numeric | Display: "Trang [n] trên [max]". Nếu `n > max` → return trang 1. Nếu `n ≤ max` → trang `n`. `n = 0` → trang 1 |

---

## 4. Backend implementation (Pydantic)

Each FE rule mirrors as a Pydantic `field_validator`. Pattern:

```python
from pydantic import BaseModel, Field, field_validator

class UserCreate(BaseModel):
    email: str = Field(min_length=6, max_length=255)
    username: str = Field(min_length=1, max_length=20)

    @field_validator("email")
    @classmethod
    def email_format(cls, v: str) -> str:
        # mirror VALIDATION_RULES.md §2.1
        if not EMAIL_RE.match(v):
            raise ValueError("USR-ERR4")  # errcode for RFC 7807 envelope
        ...
```

CI test pinning (planned P15-S11 — `tests/test_validation_drift.py`) loads this MD's tables + asserts every Pydantic schema rejects the matching invalid-case fixtures.

---

## 5. Frontend implementation (Zod / RHF)

Mirror in `frontend/lib/validators/`. Each schema imports the constraint tuple from a single source-of-truth file (`frontend/lib/validators/constants.ts`) generated from this MD via codegen (planned with P15-S11 cleanup).

```ts
import { z } from "zod";
import { EMAIL_RE, EMAIL_LEN } from "./constants";

export const emailSchema = z
  .string()
  .min(EMAIL_LEN.min, "USR-ERR5")
  .max(EMAIL_LEN.max, "USR-ERR5")
  .regex(EMAIL_RE, "USR-ERR4");
```

---

## 6. Maintenance

- PDF version bump → re-extract via `python -c "import pypdf; ..."` → diff with this MD → update sections.
- New field nghiệp vụ (vd `tax_code`, `bank_account_number`) → add §2.x with same 5-concern table.
- FE/BE drift caught at runtime → file bug + update this MD as the canonical fix.
