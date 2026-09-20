---
sidebar_position: 3
title: P1 — Platform Manager · Product & UX Design
description: Full 9-module design doc cho Platform Manager portal (admin-first). Ready cho Figma, API & DB implementation.
tags: [p1, platform-manager, admin, design, ux, api, rbac, audit]
---

# 🎛 P1 — Platform Manager · Product & UX Design

> **Vai trò:** Portal nội bộ cho đội vận hành Kaori (SUPER_ADMIN / ADMIN / SUPPORT). Không phải end-user UI. Dense, tác vụ nhanh, kiểm soát cao, audit đầy đủ.
>
> **Phạm vi tài liệu:** 9 module (1.0 → 1.8). Mỗi module gồm 7 phần: Functional Breakdown · User Flow · UX/UI Design · Security & Authorization · Data Model · Backend Behavior · Metrics & Observability.
>
> Version: 1.0 · Ngày: 2026-04-19

---

## 🧭 Nguyên tắc xuyên suốt (áp dụng cho toàn bộ P1)

**Layout shell chung** — tất cả module P1 nằm trong shell này:

```
┌──────────────────────────────────────────────────────────────────┐
│ Top bar: [Kaori logo] [env: prod/staging]  [search] [admin menu] │
├──────────┬───────────────────────────────────────────────────────┤
│ Sidebar  │  Page title · breadcrumb · page-level actions         │
│  • Home  │  ───────────────────────────────────────────────────  │
│  • Work  │                                                       │
│  • Keys  │   [Main content area — table hoặc detail]             │
│  • ...   │                                                       │
│          │                                                       │
├──────────┴───────────────────────────────────────────────────────┤
│ Status bar: last sync · current actor · audit badge (unread)     │
└──────────────────────────────────────────────────────────────────┘
```

**Component kit dùng chung:**
- `DataTable` — server-side pagination, sticky header, column picker, bulk action, export.
- `FilterBar` — combo filter (status/plan/industry/date range/text search).
- `DetailDrawer` — side drawer 40% screen cho inspect mà không rời list.
- `ConfirmModal` — xác nhận với impact summary (row affected / downstream).
- `MFAChallenge` — modal nhập OTP khi action quan trọng.
- `AuditStrip` — dòng meta phía trên detail: "Tạo bởi X · 2d ago · Sửa gần nhất bởi Y · 3h ago".

**Quy ước hiển thị:**
- Status dùng chip màu: `ACTIVE` (xanh lá), `INACTIVE` (xám), `DEPRECATED` (cam), `LOCKED` (đỏ).
- Số tiền luôn hiển thị VND + USD parenthetical.
- Thời gian dùng relative ("3h ago") kèm tooltip absolute ISO.
- Mọi bảng đều có cột `Last updated` và `Updated by`.

**Role matrix chuẩn cho toàn P1:**

| Role | Read | Write | Destructive | MFA bắt buộc |
|---|---|---|---|---|
| `SUPER_ADMIN` | ✅ All | ✅ All | ✅ All | ✅ Có |
| `ADMIN` | ✅ All | ✅ Most | ❌ Delete plans, rotate master keys | Optional |
| `SUPPORT` | ✅ Most | ❌ Read-only + safe ticket actions | ❌ | Optional |

**Audit mặc định:** mọi write action → ghi vào `audit_logs` async qua Kafka (§5.4 shared). Schema tối thiểu `{ actor_id, role, action, resource_type, resource_id, before, after, ip, user_agent, trace_id, ts }`.

---

## 1.0 Authentication

### 1. 🧩 Functional Breakdown

**Sub-module A — Login & Session**
- Đăng nhập (email + password)
- MFA challenge (TOTP) — bắt buộc với SUPER_ADMIN, tuỳ chọn với ADMIN/SUPPORT
- Session Management (JWT 1h + refresh 30d)
- Đăng xuất (invalidate session hiện tại)
- Force logout all sessions (SUPER_ADMIN on another admin)

**Sub-module B — Password Lifecycle**
- Quên mật khẩu → email reset (HMAC-signed, TTL 1h)
- Reset mật khẩu qua token (one-time)
- Đổi mật khẩu (yêu cầu password cũ)

**Sub-module C — Defensive Controls**
- Rate limit login (5 lần / 15 phút lock)
- IP whitelist (tuỳ chọn, per-account CIDR)
- MFA enforcement policy

**Dependencies:**
- **Mandatory:** Email service (§transactional), Redis (rate limit, session blacklist), Authenticator (TOTP lib).
- **Downstream:** 1.3 Admin Management (user source), 5.4 Audit Log, PDP (RBAC check).
- **Upstream:** Không phụ thuộc module P1 nào khác ngoại trừ seed data 1.3.

### 2. 🧭 User Flow

**Flow A — First login của invited admin**
1. Admin mở email invite → click link `/p1/auth/activate/:token`.
2. Validate token (server-side, TTL 72h). Nếu hết hạn → show error + CTA "Yêu cầu gửi lại".
3. Form "Đặt mật khẩu lần đầu" → password policy (≥12 ký tự, ≥1 ký tự đặc biệt, ≥1 số).
4. Nếu role = SUPER_ADMIN → bắt buộc setup MFA (show QR TOTP + nhập 1 mã OTP verify) + 10 backup codes.
5. Redirect `/p1/home`.

**Flow B — Daily login**
1. `/p1/auth/login`: nhập email + password.
2. Nếu password đúng & MFA bật → challenge OTP (6 số, TOTP hoặc backup code).
3. Nếu IP whitelist bật & không match → deny + audit event "LOGIN_DENIED_IP".
4. Trả JWT 1h + set refresh cookie 30d (HttpOnly, SameSite=strict).
5. Redirect dashboard (`/p1/health`).

**Edge cases:**
- Sai password 5 lần → lock 15 phút, email alert cho SUPER_ADMIN.
- Expired refresh token → auto logout + redirect login với flash "Phiên hết hạn".
- MFA thiết bị mất → dùng backup code; SUPER_ADMIN khác có quyền reset MFA (require 2-SUPER_ADMIN approval).
- Forgot password + có MFA → reset password flow không bypass MFA; phải dùng backup code sau.

### 3. 🖥 UX/UI Design

**Login screen** (`/p1/auth/login`)
```
┌────────────────── Kaori Platform · Production ──────────────────┐
│                     [Logo · Kaori Admin]                        │
│                                                                 │
│   ┌───────────────────────────────────────────────┐             │
│   │ Email công việc                               │             │
│   │ ┌─────────────────────────────────────────┐   │             │
│   │ │ ops@kaori.ai                            │   │             │
│   │ └─────────────────────────────────────────┘   │             │
│   │ Mật khẩu                                      │             │
│   │ ┌─────────────────────────────────────────┐   │             │
│   │ │ ••••••••••••                        👁  │   │             │
│   │ └─────────────────────────────────────────┘   │             │
│   │ [ Đăng nhập ]          Quên mật khẩu?         │             │
│   └───────────────────────────────────────────────┘             │
│                                                                 │
│   ⚠ Môi trường PRODUCTION. Hành động được ghi log đầy đủ.      │
└─────────────────────────────────────────────────────────────────┘
```

**Key interactions:**
- Banner "Production" đỏ nếu môi trường prod; "Staging" vàng để tránh nhầm.
- Sau 3 lần sai password → show captcha; 5 lần → lock + countdown "Thử lại sau 14:23".

**MFA Challenge**
- Modal full-screen, 6 ô nhập OTP; auto-focus ô tiếp theo; paste tự động fill.
- Toggle "Dùng backup code thay vì OTP".
- Show rõ "Ứng dụng Authenticator thay đổi mã mỗi 30s".

**Sessions page** (`/p1/auth/sessions`)
- DataTable: Device / Browser · IP · Khu vực · Đăng nhập lúc · Trạng thái · [Kết thúc phiên].
- Phiên hiện tại highlight xanh, không cho kết thúc (dùng logout).
- Bulk action "Kết thúc tất cả phiên khác" (yêu cầu MFA re-auth).

**States:**
- **Loading:** shimmer 4 rows, button disable.
- **Empty (sessions):** "Chỉ có duy nhất phiên hiện tại".
- **Error (login):** toast đỏ + inline message "Email hoặc mật khẩu không đúng" (không nói rõ field nào sai, chống enumeration).
- **Success:** flash "Đăng nhập thành công" + auto-redirect sau 500ms.

**Language rules (UI copy):**
- Dùng "phiên đăng nhập", "mã xác thực", "mã dự phòng" — **không** dùng "JWT / TOTP / 2FA token".
- "Thiết bị tin cậy" thay vì "IP whitelist".

### 4. 🔐 Security & Authorization

| Action | Role | Extra |
|---|---|---|
| Login | public | Rate limit + optional IP whitelist |
| View own sessions | any authed | — |
| Force logout other admin | SUPER_ADMIN | MFA re-auth + reason bắt buộc |
| Reset another admin's MFA | 2× SUPER_ADMIN approval | Write "MFA_RESET" audit + email notify |
| Change own password | any authed | Yêu cầu password hiện tại |
| Set IP whitelist | SUPER_ADMIN | MFA re-auth |

**Sensitive action guard:** Force logout, MFA reset, IP whitelist edit → luôn step-up MFA (re-challenge trong 5 phút gần nhất).

**Audit events bắt buộc:**
`LOGIN_SUCCESS`, `LOGIN_FAILED`, `LOGIN_LOCKED`, `LOGIN_DENIED_IP`, `LOGOUT`, `PASSWORD_CHANGED`, `PASSWORD_RESET_REQUESTED`, `PASSWORD_RESET_COMPLETED`, `MFA_ENABLED`, `MFA_DISABLED`, `MFA_RESET`, `SESSION_REVOKED`, `SESSION_FORCE_LOGOUT`.

### 5. 🗄 Data Model

**Main entities:**
- `platform_admins` — `{ id, email UNIQUE, password_hash (bcrypt), role enum, status enum, mfa_enabled bool, mfa_secret_enc, ip_whitelist jsonb, created_at, last_login_at, deactivated_at }`
- `admin_sessions` — `{ id, admin_id FK, refresh_token_hash, user_agent, ip, region, issued_at, last_seen_at, revoked_at }`
- `admin_mfa_backup_codes` — `{ id, admin_id FK, code_hash, used_at }` — 10 row per admin.
- `password_reset_tokens` — `{ id, admin_id FK, token_hash, expires_at, used_at }`
- `login_attempts` — `{ id, email, ip, success bool, reason, ts }` (TTL 90d)

**Relationships:** 1 admin ↔ N sessions, 1 admin ↔ 10 backup codes, 1 admin ↔ * reset tokens.

### 6. ⚙️ Backend Behavior

**APIs (REST, JSON):**
- `POST /api/v1/platform/auth/login` → `{ email, password }` returns `{ access_token, mfa_required: bool, mfa_challenge_id }`.
- `POST /api/v1/platform/auth/mfa/verify` → `{ challenge_id, code }` returns `{ access_token, refresh_token }`.
- `POST /api/v1/platform/auth/logout` — kill current session.
- `GET /api/v1/platform/auth/sessions` — list own sessions.
- `DELETE /api/v1/platform/auth/sessions/:id` — revoke.
- `POST /api/v1/platform/auth/forgot-password` `{ email }` — always returns 204 (anti-enumeration).
- `POST /api/v1/platform/auth/reset-password` `{ token, new_password }`.
- `POST /api/v1/platform/auth/change-password` `{ old, new }`.
- `POST /api/v1/platform/admins/:id/force-logout` — SUPER_ADMIN only.

**Background jobs:**
- `cleanup_expired_sessions` — hourly, delete sessions có `last_seen_at > 30d`.
- `cleanup_login_attempts` — daily, drop rows > 90d.
- `expire_reset_tokens` — every 5 phút.
- `mfa_policy_enforcer` — daily check SUPER_ADMIN không có MFA → alert ops.

**Validation rules:**
- Password: min 12, có số + ký tự đặc biệt, không phải trong top-10k common list, không trùng password cũ trong 5 lần gần nhất.
- Email: phải khớp domain `@kaori.ai` hoặc allowlist.
- IP whitelist: CIDR valid (IPv4/IPv6).

### 7. 📊 Metrics & Observability

**Golden signals:**
- `auth.login.success_rate` — alert nếu < 95% trong 5 phút.
- `auth.login.latency_p99` — alert > 500ms.
- `auth.locked_accounts` — alert nếu > 10/ngày (dấu hiệu brute force).
- `auth.mfa_failure_rate` — alert > 10%.

**Dashboard (Grafana):**
- Attempts theo thời gian (success / failed / locked / ip-denied).
- Geo heatmap login IP.
- Active sessions count (real-time).

**Alerts:**
- `CRITICAL` — 3+ SUPER_ADMIN bị lock trong 10 phút.
- `HIGH` — login từ country ngoài allowlist.
- `MEDIUM` — cùng 1 email fail 10 lần trong 1h.

**Logs mandatory:** mọi attempt (success/fail) + reason + IP + UA → structured JSON → 90d retention → archive S3.

---

## 1.1 Workspace Management

### 1. 🧩 Functional Breakdown

**Sub-module A — Workspace CRUD**
- Tạo workspace mới (kèm plan, industry, manager email initial)
- Sửa thông tin workspace (plan, notes, primary contact, industry)
- Xem chi tiết workspace (tabs: Overview / Usage / Members / Billing / Audit)
- Activate / Deactivate (soft — block login nhưng giữ data)

**Sub-module B — Discovery & Export**
- Filter (status × plan × industry × created date range)
- Search (tên, customer_external_id, domain)
- Export CSV/Excel (respect filter hiện tại)

**Sub-module C — Lifecycle Actions** (bổ sung so với feature tree gốc, cần cho vận hành)
- Extend pilot (thêm ngày)
- Force expire pilot
- Merge duplicate workspaces (rare, SUPER_ADMIN only)
- Hard delete (SUPER_ADMIN + 30d soft-delete gate)

**Dependencies:**
- **Phụ thuộc:** 1.7 Subscription Plans (dropdown plan), 1.3 Admin (creator actor).
- **Ảnh hưởng:** 1.2 Key (key được phát cho workspace), 1.4 Billing (quota theo workspace), 1.5 Pilot Conversion (nếu workspace đang pilot).

### 2. 🧭 User Flow

**Flow A — Tạo workspace mới (onboarding Sale-led)**
1. Admin từ sidebar → `/p1/workspaces/new`.
2. Step 1: Info cơ bản (tên, customer_external_id, industry, timezone, primary contact email & phone).
3. Step 2: Gán plan (dropdown từ 1.7, hiển thị quota + giá).
4. Step 3: Pilot setup (nếu plan là Pilot): chọn ngày kết thúc, auto reminder D25/D30.
5. Step 4: Review & confirm → hiện summary + CTA "Tạo & sinh key".
6. Sau tạo → auto chuyển tới `/p1/keys/new?workspace_id=X` để sinh private key.

**Flow B — Deactivate workspace (customer churn)**
1. Detail page → nút menu "•••" → "Tạm ngưng workspace".
2. ConfirmModal hiển thị:
   - Số user bị block login.
   - Quota còn lại của tháng.
   - Checkbox "Gửi email thông báo cho primary contact".
   - Textarea "Lý do" (bắt buộc).
3. Confirm → status chuyển `INACTIVE`, log audit + gửi email.

**Edge cases:**
- Deactivate workspace còn quota active của tháng → cảnh báo billing dở dang, tự ghi nhận pro-rated billing cutoff.
- Reactivate sau > 90 ngày → yêu cầu re-verify primary contact email.
- Customer_external_id trùng → block + suggest workspace existing.
- Xoá cứng workspace đang active → chặn, chỉ deactivate 30d rồi mới cho xoá.

### 3. 🖥 UX/UI Design

**List page** (`/p1/workspaces`)

```
┌──────────────────────────────────────────────────────────────────────────┐
│ Workspace  ·  Quản lý tổ chức khách hàng                   [+ Tạo mới]  │
├──────────────────────────────────────────────────────────────────────────┤
│ [Search "tên / mã khách / domain"]  [Plan ▼] [Trạng thái ▼] [Ngành ▼]    │
│ [Ngày tạo: 7d | 30d | QTD | Custom]  [ + thêm filter ]    [Export ▼]    │
├──────────────────────────────────────────────────────────────────────────┤
│ □ │ Tên tổ chức    │ Mã KH    │ Plan       │ Quota      │ Trạng thái │  │
│ □ │ ACME Retail    │ C-00123  │ ENT MAX    │ 87/100     │ ● Active   │⋯│
│ □ │ Luna Logistics │ C-00124  │ ENT BASIC  │ 42/50      │ ● Active   │⋯│
│ □ │ Orion F&B      │ C-00125  │ Pilot D24  │ 15/30      │ ◑ Pilot    │⋯│
│ □ │ Zeta Finance   │ C-00126  │ ENT BASIC  │ 50/50      │ ● Active⚠  │⋯│
│ ...                                                                      │
├──────────────────────────────────────────────────────────────────────────┤
│ Hiển thị 20/284 · Trang 1/15          [← ]  [1] [2] [3]  [ →]           │
└──────────────────────────────────────────────────────────────────────────┘
```

**Key components:**
- Column picker (user chọn ẩn/hiện Industry, Timezone, Region, Primary contact).
- Quota column: mini progress bar + warning icon ⚠ nếu > 80%.
- Row hover → hiện 3-dot menu (Detail / Edit / Deactivate / Audit).
- Bulk action bar khi chọn nhiều row: "Change plan", "Export selected", "Deactivate".
- Status chip with tooltip absolute date: "Active (từ 2024-01-15)".

**Detail page** (`/p1/workspaces/:id`)

Tabs: **Overview** · Usage · Members · Billing · Audit · Key

```
┌─── Overview tab ───────────────────────────────────────────┐
│ [Logo] ACME Retail Co., Ltd.                               │
│        Mã khách: C-00123 · Ngành: Retail · GMT+7           │
│        ● Active từ 15/01/2024 · Tạo bởi Linh · 452 ngày    │
│        [Sửa]   [Tạm ngưng]   [Gia hạn pilot]   [Xem key]   │
├────────────────────────────────────────────────────────────┤
│ Plan hiện tại       │ Người dùng active  │ Doanh thu tháng │
│ ENT MAX             │ 24 / 50            │ 45,000,000 VND  │
│ 12M contract        │ (2 vô hiệu hoá)    │ ($1,875)        │
├────────────────────────────────────────────────────────────┤
│ Primary contact                                            │
│ Nguyễn Văn A · ceo@acme.vn · +84 901 234 567   [Sửa]       │
├────────────────────────────────────────────────────────────┤
│ Hoạt động gần đây (last 7d)                                │
│ • 08:30 — Pipeline "Customer Churn Q4" chạy xong ✓         │
│ • 15:22 — Mời thêm 3 member                                │
│ • ...                                              [Xem thêm]│
└────────────────────────────────────────────────────────────┘
```

**Create wizard** (`/p1/workspaces/new`) — 4 step với stepper trên đầu, chỉ cho next khi required fields valid.

**States:**
- **Loading (list):** shimmer 10 rows.
- **Empty (first load):** illustration + CTA "Tạo workspace đầu tiên". Subtext "Workspace là tổ chức khách hàng mua gói Kaori".
- **Empty (filter kết quả):** "Không có workspace khớp bộ lọc" + nút "Xoá filter".
- **Error (create fail):** inline error cạnh field + toast đỏ. Giữ lại data đã nhập.
- **Success (create):** flash "Đã tạo ACME Retail. Cấp key tiếp theo?" + primary CTA sang cấp key.

### 4. 🔐 Security & Authorization

| Action | Role |
|---|---|
| List / search / export | ADMIN, SUPPORT, SUPER_ADMIN |
| Create workspace | ADMIN, SUPER_ADMIN |
| Edit info (non-plan) | ADMIN, SUPER_ADMIN |
| Change plan | ADMIN, SUPER_ADMIN |
| Deactivate | ADMIN, SUPER_ADMIN (MFA step-up) |
| Hard delete | SUPER_ADMIN only (MFA + 2nd approval) |
| Merge workspaces | SUPER_ADMIN (MFA) |

**Destructive confirm pattern:**
- Modal hiển thị: số member active · số pipeline đang chạy · MRR tháng bị impact · textarea lý do (min 10 chars) · checkbox "Tôi hiểu tác động".

**Audit:** `WORKSPACE_CREATED`, `WORKSPACE_UPDATED` (diff), `WORKSPACE_PLAN_CHANGED`, `WORKSPACE_ACTIVATED`, `WORKSPACE_DEACTIVATED`, `WORKSPACE_DELETED`, `WORKSPACE_MERGED`.

### 5. 🗄 Data Model

**Main entity:**
- `workspaces` — `{ id, name, customer_external_id UNIQUE, industry enum, timezone, domain, logo_url, primary_contact_name, primary_contact_email, primary_contact_phone, plan_id FK → plans, plan_version, billing_cycle enum, pilot_end_at nullable, status enum (ACTIVE/INACTIVE/SUSPENDED/DELETED), notes, created_by FK → platform_admins, created_at, updated_by, updated_at, deactivated_at }`

**Snapshot entity (for billing immutability):**
- `workspace_plan_history` — append-only: `{ workspace_id, plan_id, plan_version, effective_from, effective_to, changed_by }`.

**Relationships:**
- 1 workspace → 1 plan (current) + N plan history.
- 1 workspace → N members (via P2 enterprise_users, cross-portal join).
- 1 workspace → N private_keys.
- 1 workspace → N monthly_billing rows.

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/platform/workspaces?status=&plan=&industry=&q=&from=&to=&page=&size=`
- `GET /api/v1/platform/workspaces/:id` — full detail + counts.
- `POST /api/v1/platform/workspaces` — create.
- `PATCH /api/v1/platform/workspaces/:id` — partial update.
- `POST /api/v1/platform/workspaces/:id/deactivate` `{ reason, send_email: bool }`.
- `POST /api/v1/platform/workspaces/:id/activate`.
- `POST /api/v1/platform/workspaces/:id/extend-pilot` `{ days, reason }`.
- `POST /api/v1/platform/workspaces/:id/merge` `{ target_id, reason }` — SUPER_ADMIN.
- `DELETE /api/v1/platform/workspaces/:id` — soft; hard after 30d.
- `GET /api/v1/platform/workspaces/export?format=csv|xlsx`.

**Background jobs:**
- `pilot_expiry_watcher` — daily, workspace với `pilot_end_at = today+5` → trigger D25 reminder; `= today` → D30 upgrade prompt + set status SUSPENDED nếu chưa pay.
- `purge_soft_deleted` — daily, workspace status=DELETED > 30 ngày → archive + DB hard delete.
- `quota_recalc` — hourly per workspace (cost-bounded).

**Validation:**
- `name` unique per active; soft-deleted không block re-use sau 30d.
- `customer_external_id` match pattern `^C-\d{5}$`.
- `pilot_end_at` phải trong tương lai tại thời điểm tạo.
- Plan change: chỉ cho upgrade/downgrade nếu account billing current; else block + gợi ý clear invoice trước.

### 7. 📊 Metrics & Observability

**Business metrics:**
- `workspace.total_active` · `workspace.created_per_day` · `workspace.churn_rate_30d`.
- `workspace.pilot_conversion_rate` (cross với 1.5).

**Operational metrics:**
- `workspace.list_api.latency_p95` — alert > 400ms.
- `workspace.create_fail_rate` — alert > 5%.
- `pilot_expiry_job.success` — daily check.

**Alerts:**
- `HIGH` — > 5 workspace deactivate trong 1 ngày (khả năng bug/mass-churn).
- `MEDIUM` — workspace tạo mà không phát key trong 24h (onboarding bị stuck).
- `INFO` — workspace không có activity > 30 ngày (low engagement).

**Dashboard panels:**
- Funnel: Created → Key issued → First pipeline → Billing active.
- Distribution: plan × industry.
- Churn reason wordcloud (từ textarea "lý do deactivate").

---

## 1.2 Private Key Management

### 1. 🧩 Functional Breakdown

**Sub-module A — Key Issuance**
- Generate key mới (format `KAORI-XXXX-XXXX-XXXX`) gắn với 1 workspace
- Copy key lần duy nhất (reveal-once)
- Print as PDF "Onboarding Kit" (key + hướng dẫn cho khách)

**Sub-module B — Key Lifecycle**
- Revoke key (mark revoked, không cho reuse)
- Re-issue key thay thế (auto revoke cái cũ)
- Expire key theo TTL (optional — mặc định 30 ngày từ khi phát)

**Sub-module C — Traceability**
- Xem lịch sử sử dụng (IP + timestamp từng attempt)
- Xem ai attempt thất bại (brute-force detection)
- Link tới workspace đã onboard thành công

**Sub-module D — Bulk Operations** (thêm cho vận hành)
- Bulk generate (batch event/partner campaign)
- Bulk revoke (security incident response)

**Dependencies:**
- Phụ thuộc 1.1 Workspace (mỗi key gắn 1 workspace).
- Cung cấp data cho P2 onboarding flow (verify key hash).

### 2. 🧭 User Flow

**Flow A — Issue key đơn lẻ**
1. Từ detail workspace → nút "Cấp key" hoặc `/p1/keys/new?workspace_id=X`.
2. Form: TTL (dropdown 7/14/30/60/90 days + "Không hết hạn"), mục đích (onboarding / re-issue / partner demo), ghi chú.
3. Submit → server gen 16 ký tự crypto-random, hash SHA-256 lưu DB, plaintext trả client 1 lần.
4. Modal reveal-once:
   - Key hiển thị lớn, mono font.
   - [Copy] button + toast "Đã copy, hiện tại 1 lần duy nhất".
   - [Tải PDF Onboarding Kit] — có key + QR code + instructions.
   - [Email cho primary contact] — gửi key qua email (kèm warning bảo mật).
5. Đóng modal → key không bao giờ hiển thị lại.

**Flow B — Revoke key**
1. `/p1/keys` hoặc tab Key trong workspace detail → row action "Thu hồi".
2. Confirm: hiện thông tin usage (ai đã dùng, lần cuối khi nào) + textarea lý do.
3. Revoke → status `REVOKED`, mọi attempt sau trả 403 + event.

**Flow C — Bulk generate (partner event)**
1. `/p1/keys/bulk-generate`.
2. Upload CSV `{ workspace_name, customer_external_id, contact_email }` hoặc nhập tay.
3. Preview + confirm.
4. Server tạo N workspace skeleton + N key → trả về zip chứa N PDF Onboarding Kit.

**Edge cases:**
- Khách bị trùng key (siêu hiếm do collision): server retry tối đa 5 lần, alert ops.
- Reveal-once modal đóng accidentally trước khi copy → admin phải revoke + re-issue.
- Key expired nhưng khách chưa onboard → button "Gia hạn" kéo dài TTL thêm X ngày (max 2 lần).

### 3. 🖥 UX/UI Design

**List page** (`/p1/keys`)

```
┌──────────────────────────────────────────────────────────────────────────┐
│ Private Keys · Khóa onboarding                   [+ Cấp key] [Bulk ▼]   │
├──────────────────────────────────────────────────────────────────────────┤
│ [Search workspace / mã KH]  [Trạng thái: Tất cả ▼]  [Mục đích ▼]         │
├──────────────────────────────────────────────────────────────────────────┤
│ Workspace     │ Mục đích     │ Ngày phát │ Hết hạn  │ Trạng thái  │      │
│ ACME Retail   │ Onboarding   │ 15/04    │ 15/05    │ ● Chưa dùng  │⋯   │
│ Luna Log.     │ Re-issue     │ 10/04    │ 10/05    │ ● Đã dùng 1× │⋯   │
│ Orion F&B     │ Partner demo │ 01/04    │ 01/05    │ ◎ Hết hạn    │⋯   │
│ Zeta Finance  │ Onboarding   │ 20/03    │ —        │ ⊘ Thu hồi    │⋯   │
└──────────────────────────────────────────────────────────────────────────┘
```

**Cột "Trạng thái" có 5 state:**
- `● Chưa dùng` (xanh lá) — key còn hiệu lực, chưa onboard.
- `● Đã dùng` (xanh dương) — key đã onboard thành công (once-used).
- `◎ Hết hạn` (xám) — TTL qua.
- `⊘ Thu hồi` (đỏ) — admin revoke.
- `⚠ Nhiều attempt thất bại` (cam) — brute-force suspect (≥5 fail trong 1h).

**Reveal-once modal**

```
┌──────────────── Key đã tạo cho ACME Retail ───────────────┐
│                                                           │
│  ⚠ Key chỉ hiển thị MỘT LẦN. Copy ngay.                  │
│                                                           │
│  ┌───────────────────────────────────────────────────┐   │
│  │   KAORI-A4F2-9B3C-7D81                           │   │
│  │                                              [⧉]  │   │
│  └───────────────────────────────────────────────────┘   │
│                                                           │
│  Hết hạn: 15/05/2026 · Tạo bởi: Linh · 14:23 hôm nay     │
│                                                           │
│  ┌───────────────┐  ┌──────────────────────┐             │
│  │ Tải Onboarding│  │ Gửi email cho        │             │
│  │ Kit (PDF)     │  │ primary contact      │             │
│  └───────────────┘  └──────────────────────┘             │
│                                                           │
│  [ Tôi đã lưu key ] ← chỉ nút này để đóng                │
└───────────────────────────────────────────────────────────┘
```

**Usage history drawer** (click row "Xem lịch sử")

- Timeline các lần gọi `verify_key`: IP · region · result (OK/INVALID) · UA.
- Nếu OK duy nhất → show "Đã bind vào workspace ACME Retail".
- Brute-force alert banner nếu ≥ 5 fail trong 1h.

**States:**
- **Loading:** shimmer + disable create button.
- **Empty:** illustration "Chưa có key nào được phát. Hãy tạo workspace trước." + link tới 1.1.
- **Error (create):** giữ form + error banner top.
- **Success (create):** modal reveal-once, chỉ đóng được sau khi user tick "Tôi đã lưu key".

**UI language:**
- "Khóa onboarding" thay "private key".
- "Đã dùng" thay "consumed hash matched".

### 4. 🔐 Security & Authorization

| Action | Role |
|---|---|
| View list + history | ADMIN, SUPPORT, SUPER_ADMIN |
| Generate single | ADMIN, SUPER_ADMIN |
| Bulk generate | SUPER_ADMIN (MFA) |
| Revoke | ADMIN, SUPER_ADMIN (confirm + reason) |
| Re-issue | ADMIN, SUPER_ADMIN |
| View raw key plaintext | **Chỉ 1 lần tại modal reveal-once — không có API trả plaintext về sau** |

**Security:**
- Key plaintext never logged, never stored sau reveal.
- DB lưu `hex(SHA-256(plaintext + pepper))`.
- Reveal-once: server trả plaintext trong response + flag `revealed_at`; subsequent GET không trả plaintext.
- PDF Onboarding Kit được gen client-side hoặc server-side nhưng không lưu file có key trên disk (stream trực tiếp).

**Audit:** `KEY_GENERATED`, `KEY_REVEALED` (chỉ log metadata, không log plaintext), `KEY_USED` (từ P2 onboarding), `KEY_REVOKED`, `KEY_EXPIRED`, `KEY_BRUTEFORCE_DETECTED`.

### 5. 🗄 Data Model

**Main entity:**
- `private_keys` — `{ id, workspace_id FK, key_hash (hex SHA-256 + pepper), purpose enum, ttl_days, issued_at, expires_at, revealed_at, used_at (first onboard), used_by_ip, status enum (ACTIVE/USED/EXPIRED/REVOKED), revoke_reason, issued_by FK → platform_admins }`

**History entity:**
- `private_key_attempts` — `{ id, key_hash_matched nullable, workspace_id nullable, ip, ua, success bool, reason, ts }` — dùng cho brute-force detection + usage history (TTL 180d).

**Relationships:** 1 workspace → N keys (usually chỉ 1 active + cold history).

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/platform/keys?workspace_id=&status=` — list (không bao giờ trả plaintext).
- `POST /api/v1/platform/keys` `{ workspace_id, ttl_days, purpose, notes }` — trả plaintext 1 lần + set `revealed_at`.
- `POST /api/v1/platform/keys/:id/revoke` `{ reason }`.
- `POST /api/v1/platform/keys/:id/extend` `{ additional_days }` — max 2 lần extend.
- `GET /api/v1/platform/keys/:id/attempts` — usage history.
- `POST /api/v1/platform/keys/bulk` — bulk generate, streaming response.
- `POST /api/v1/platform/keys/:id/onboarding-kit.pdf` — generate PDF, stream.

**Internal (called by P2 onboarding):**
- `POST /internal/auth/verify-key` `{ key_plaintext, ip, ua }` — compute hash, compare + rate limit per IP.

**Background jobs:**
- `expire_keys` — every 10 phút, mark `status=EXPIRED` khi `expires_at < now`.
- `bruteforce_detector` — every 1 phút, COUNT fail attempts per IP/key, nếu > 5 trong 1h → mark key `BRUTEFORCE_DETECTED` + alert.
- `purge_old_attempts` — daily, delete attempts > 180d.

**Validation:**
- `ttl_days` trong [0, 365].
- `workspace_id` phải ACTIVE.
- Không cho phát key mới nếu workspace đã có key ACTIVE chưa dùng (force re-issue flow thay vì duplicate).

### 7. 📊 Metrics & Observability

**Metrics:**
- `keys.issued_per_day` — trend.
- `keys.conversion_rate` = used / issued (target > 85%).
- `keys.unused_expired_rate` — đo onboarding friction.
- `keys.bruteforce_alert_count` — security metric.

**Alerts:**
- `CRITICAL` — cùng 1 IP fail verify > 20 lần trong 10 phút (cross-key brute).
- `HIGH` — unused key expired > 20% tuần này (sales/onboarding funnel vỡ).
- `MEDIUM` — brute-force detect trên 1 key cụ thể.

**Dashboard:**
- Funnel issued → revealed → first-used → onboarded.
- Time to first use (median / p95).
- Map IP attempts (geo heatmap).

---

## 1.3 Platform Admin Management

### 1. 🧩 Functional Breakdown

**Sub-module A — Admin Directory**
- List admins (role, status, last login, MFA state)
- Search + filter (role × status × MFA)

**Sub-module B — Invitation**
- Invite admin qua email (role được assign lúc invite)
- Resend invite / cancel invite
- Invite bulk (CSV)

**Sub-module C — Role & Permission**
- Gán role SUPER_ADMIN / ADMIN / SUPPORT
- Role change history
- Policy: min 1 SUPER_ADMIN active mọi lúc

**Sub-module D — Lifecycle**
- Deactivate admin (block login, giữ audit)
- Reactivate
- Reset password (force user flow reset)
- Reset MFA (require 2nd SUPER_ADMIN approval)
- Force logout all sessions

**Sub-module E — Policy**
- Enforce MFA cho SUPER_ADMIN (org-wide toggle)
- Enforce IP whitelist cho role nhất định
- Password rotation policy (optional — 90d)

**Dependencies:**
- Integrate với 1.0 (session, MFA).
- Cung cấp actor cho mọi audit cross-module.

### 2. 🧭 User Flow

**Flow A — Mời admin mới**
1. `/p1/admins/invite`.
2. Form: email (bắt buộc), full name, role (dropdown), notes.
3. Nếu role = SUPER_ADMIN → hiển thị warning "Role này có quyền cao nhất, bao gồm xoá workspace & quản lý plan. Xác nhận?" + require 2nd SUPER_ADMIN co-sign.
4. Submit → backend tạo `pending_invite` + send email với link kích hoạt.
5. Admin mới click link → flow First Login (§1.0).

**Flow B — Change role**
1. Admin detail → nút "Đổi role".
2. Modal show current role + dropdown role mới + diff permission (auto từ role matrix).
3. Warning nếu downgrade khỏi SUPER_ADMIN và sẽ còn < 2 SUPER_ADMIN active → block hoặc require another SUPER_ADMIN confirm.
4. Confirm → update + audit.

**Flow C — Reset MFA (thiết bị mất)**
1. Admin kia (SUPER_ADMIN) → detail của admin cần reset → "Reset MFA".
2. Textarea lý do + button "Yêu cầu co-sign từ SUPER_ADMIN khác".
3. System email SUPER_ADMIN thứ 2 + link approve.
4. Khi đủ 2 approval → MFA bị clear; admin đó lần login tiếp theo sẽ được yêu cầu setup MFA mới.

**Edge cases:**
- Deactivate admin đang có session active → auto force-logout + send email thông báo.
- Admin tự đổi role mình → block (prevent self-escalation).
- Còn đúng 1 SUPER_ADMIN active → không cho deactivate/downgrade; hiện banner "Bạn là SUPER_ADMIN duy nhất. Vui lòng tạo thêm trước."

### 3. 🖥 UX/UI Design

**List page** (`/p1/admins`)

```
┌──────────────────────────────────────────────────────────────────────────┐
│ Platform Admin · Đội vận hành Kaori               [+ Mời admin]  [Bulk▼] │
├──────────────────────────────────────────────────────────────────────────┤
│ [Search email / tên]   [Role ▼]   [Trạng thái ▼]   [MFA: tất cả ▼]      │
├──────────────────────────────────────────────────────────────────────────┤
│ Tên           │ Email            │ Role         │ MFA │ Phiên │ Cập nhật │
│ Linh Nguyễn  │ linh@kaori.ai    │ SUPER_ADMIN  │ ✓   │ 2     │ 5m ago   │
│ Minh Trần    │ minh@kaori.ai    │ ADMIN        │ ✓   │ 1     │ 2h ago   │
│ An Phạm      │ an@kaori.ai      │ SUPPORT      │ —   │ 0     │ 3d ago   │
│ Dũng Lê      │ dung@kaori.ai    │ SUPPORT      │ —   │ 0     │ 45d ago⚠ │
├──────────────────────────────────────────────────────────────────────────┤
│ Tổng: 12 · Active 10 · Pending invite 1 · Deactivated 1                  │
└──────────────────────────────────────────────────────────────────────────┘
```

**Key:**
- Cột MFA: `✓` xanh, `—` xám, `⚠` cam (SUPER_ADMIN chưa bật → bắt buộc policy breach).
- "Phiên" column = số session active. Click vào → drawer list session + force-logout.
- Warning ⚠ last login > 30d → cân nhắc deactivate.

**Admin detail** (`/p1/admins/:id`) — Tabs: Info · Sessions · Audit history · Policies

```
┌── Info ──────────────────────────────────────────────────┐
│ Linh Nguyễn · linh@kaori.ai                              │
│ Role: ● SUPER_ADMIN · Status: ● Active                   │
│ MFA: ✓ Enabled (TOTP + 7/10 backup codes)                │
│ Last login: 5 phút trước · từ Hà Nội (113.160.x.x)       │
│ Invited by: Admin gốc · 15/01/2024                       │
│                                                           │
│ [Đổi role]  [Reset mật khẩu]  [Reset MFA]                │
│ [Force logout]  [Tạm ngưng tài khoản]                    │
└──────────────────────────────────────────────────────────┘
```

**Invite modal**

- Email (validate domain), Full name, Role (dropdown with description).
- Preview email content (bilingual VN/EN toggle).
- Co-sign widget nếu SUPER_ADMIN: "Gửi yêu cầu tới [dropdown]".

**States:**
- **Empty:** "Đội bạn chưa có admin nào ngoài bạn. Mời thêm để phân chia trách nhiệm."
- **Pending invite badge:** row highlight vàng, status = "Chờ kích hoạt (gửi 2h trước)".
- **Locked account:** row đỏ, cột status "Khoá tạm thời · mở lại sau 13:45".

### 4. 🔐 Security & Authorization

| Action | Role |
|---|---|
| List admins | ADMIN, SUPER_ADMIN, SUPPORT (read-only) |
| Invite ADMIN / SUPPORT | ADMIN, SUPER_ADMIN |
| Invite SUPER_ADMIN | SUPER_ADMIN + 2nd SUPER_ADMIN co-sign |
| Change role | SUPER_ADMIN + prevent self |
| Deactivate | SUPER_ADMIN + prevent self + min-1-SA rule |
| Reset password | ADMIN, SUPER_ADMIN |
| Reset MFA | 2× SUPER_ADMIN approval |
| Force logout | SUPER_ADMIN |
| Change own profile | self |

**Enforcement:**
- Never allow action that reduces active SUPER_ADMIN below 1.
- Self-escalation blocked (cannot change own role up).
- MFA step-up cho mọi destructive action.

**Audit:** `ADMIN_INVITED`, `ADMIN_ACTIVATED`, `ADMIN_ROLE_CHANGED` (before/after), `ADMIN_DEACTIVATED`, `ADMIN_REACTIVATED`, `ADMIN_PASSWORD_RESET_TRIGGERED`, `ADMIN_MFA_RESET_REQUESTED`, `ADMIN_MFA_RESET_APPROVED`, `ADMIN_MFA_RESET_COMPLETED`, `ADMIN_FORCE_LOGOUT`.

### 5. 🗄 Data Model

Đã mô tả ở 1.0 (`platform_admins`, `admin_sessions`, `admin_mfa_backup_codes`).

**Thêm:**
- `admin_invites` — `{ id, email, role, token_hash, invited_by, co_signed_by nullable, expires_at, accepted_at, cancelled_at }`.
- `admin_role_history` — append-only `{ id, admin_id, from_role, to_role, changed_by, reason, ts }`.
- `admin_mfa_reset_requests` — `{ id, target_admin_id, requested_by, reason, approvals jsonb [], status, completed_at }`.

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/platform/admins?role=&status=&mfa=&q=`.
- `GET /api/v1/platform/admins/:id`.
- `POST /api/v1/platform/admins/invite` `{ email, name, role, co_signer_id? }`.
- `POST /api/v1/platform/admins/invite/:id/resend` · `DELETE /api/v1/platform/admins/invite/:id`.
- `PATCH /api/v1/platform/admins/:id/role` `{ new_role, reason }`.
- `POST /api/v1/platform/admins/:id/deactivate` `{ reason }`.
- `POST /api/v1/platform/admins/:id/reset-password`.
- `POST /api/v1/platform/admins/:id/reset-mfa/request` `{ reason, co_signer_id }`.
- `POST /api/v1/platform/admins/:id/reset-mfa/approve/:request_id`.
- `POST /api/v1/platform/admins/:id/force-logout`.

**Background jobs:**
- `expire_pending_invites` — daily, drop invite > 72h not accepted.
- `mfa_policy_enforcer` — daily, list SUPER_ADMIN không có MFA → email reminder + escalate sau 3 lần bỏ qua.
- `stale_admin_detector` — weekly, admin không login > 60d → email review reminder.

**Validation:**
- Email domain allowlist (default `@kaori.ai` + configurable).
- Role enum fixed, không cho custom (custom role là feature của P2 §2.0a.2).
- Co-sign: cùng action, 2 different SUPER_ADMIN IDs, trong cùng 24h window.

### 7. 📊 Metrics & Observability

**Metrics:**
- `admins.active_count` by role.
- `admin.invite_acceptance_rate` (target > 90% trong 48h).
- `admin.mfa_coverage` = enabled / total (target 100% SUPER_ADMIN, ≥ 80% ADMIN).
- `admin.stale_count` = không login > 60d.

**Alerts:**
- `CRITICAL` — SUPER_ADMIN active count < 2.
- `HIGH` — MFA reset approved nhưng không complete trong 24h (nghi ngờ lạm dụng).
- `HIGH` — admin role change trong business hours không có ticket.
- `MEDIUM` — pending invite > 48h chưa accept.

**Dashboard:**
- Admin count theo role theo thời gian.
- MFA coverage gauge.
- Activity heatmap (login hours).

---

## 1.4 Billing Monitor

### 1. 🧩 Functional Breakdown

**Sub-module A — Global Billing Overview**
- Tổng quan billing tháng (MRR, ARR, invoice paid/outstanding)
- Trend 12 tháng (growth, churn MRR)
- Breakdown theo plan, theo industry

**Sub-module B — Per-workspace Drill-down**
- Chi tiết billing 1 workspace (invoice history, quota usage, overage)
- Xem lại invoice PDF đã phát

**Sub-module C — Quota Monitoring**
- Dashboard gauge quota usage theo workspace
- Aggregate distinct customer_external_id per month (§5.1)
- Warning 80% / critical 95%

**Sub-module D — Overage & Alerts**
- Tính overage cost tự động
- Alert workspace > 80% quota (email Sales + in-app banner)
- Configure alert threshold

**Sub-module E — Export & Reconciliation**
- Export báo cáo billing (CSV/XLSX/PDF)
- Reconciliation với payment provider (Stripe/VietQR/Momo)
- Tax report monthly/quarterly

**Dependencies:**
- `workspace_monthly_billing` table (§5.1 shared).
- Payment engine (§6 cross-portal).
- LLM cost feed (§1.8.3) vào `llm_tokens_used`.

### 2. 🧭 User Flow

**Flow A — Overview hàng ngày**
1. `/p1/billing/overview` — landing page default cho role Billing.
2. Xem KPI headline (MRR, ARR, outstanding invoice, at-risk workspace count).
3. Click KPI → drill-down drawer.

**Flow B — Xử lý workspace overage**
1. Alert tab → list "Workspace vượt quota".
2. Click 1 row → detail drill-down.
3. Options:
   - Liên hệ customer (email template auto-fill).
   - Upgrade plan on-behalf (trigger 1.1 edit plan).
   - Bỏ qua tháng này (approve overage charge).

**Flow C — Export tháng cho accounting**
1. `/p1/billing/export` → wizard:
   - Chọn tháng billing.
   - Chọn format (CSV / XLSX / PDF aggregated).
   - Chọn cột (include/exclude LLM breakdown).
2. Submit → job chạy async, email notify khi xong + download link.

**Edge cases:**
- Workspace deactivate giữa tháng → pro-rated billing (tính đến ngày deactivate).
- Overage tính sai do bug pipeline → manual adjustment với lý do + approval SUPER_ADMIN.
- Provider webhook delay → billing hiển thị "Đang đồng bộ" khi gap > 30 phút.

### 3. 🖥 UX/UI Design

**Overview page** (`/p1/billing/overview`)

```
┌──────────────────────────────────────────────────────────────────────────┐
│ Billing · Tháng 04/2026                   [Tháng khác ▼]  [Export ▼]    │
├──────────────────────────────────────────────────────────────────────────┤
│ MRR              │ ARR              │ Chưa thanh toán │ Quá quota        │
│ 845M VND         │ 10.1B VND        │ 42M (5 invoice) │ 7 workspace      │
│ ↑ 12% vs T03     │ ↑ 8% YoY         │ ⚠ 2 overdue     │ ⚠ 3 critical     │
├──────────────────────────────────────────────────────────────────────────┤
│ Doanh thu theo plan (tháng 04)       │ Trend 12 tháng (MRR)              │
│ ▓▓▓▓▓▓▓▓▓▓▓▓▓ ENT MAX  450M         │ [Line chart 12 tháng]             │
│ ▓▓▓▓▓▓▓▓     ENT BASIC 280M         │                                    │
│ ▓▓▓         Pilot     115M          │                                    │
├──────────────────────────────────────────────────────────────────────────┤
│ Workspace cần chú ý                                                      │
│ ─────────────────────────────────────────────────────────────────────    │
│ Workspace     │ Vấn đề             │ Hành động                           │
│ ACME Retail   │ 92% quota (47/50)  │ [Liên hệ] [Upgrade]                 │
│ Orion F&B     │ Invoice overdue 3d │ [Gửi reminder] [Xem invoice]        │
│ ...                                                                      │
└──────────────────────────────────────────────────────────────────────────┘
```

**Drill-down drawer** (click KPI MRR)
- Split by plan, by industry, by region.
- Export scope hiện tại.

**Workspace billing tab** (trong detail workspace `/p1/workspaces/:id` tab Billing)
- Invoice list (số, tháng, amount VND+USD, status, due date, PDF link).
- Quota history chart (tháng qua tháng).
- Payment method đang dùng (masked `•••• 4242`).
- LLM token cost breakdown sub-table.

**Alert center** (`/p1/billing/alerts`)
- Filter theo severity + status (open/resolved).
- Bulk acknowledge.

**States:**
- **Loading:** skeleton KPI + chart placeholder.
- **Empty (no data):** "Chưa có dữ liệu billing tháng này. Dữ liệu đầu tiên sẽ xuất hiện sau ngày đầu tháng."
- **Error (data sync delay):** banner vàng "Dữ liệu đồng bộ trễ (gap 32 phút). Số liệu hiển thị tạm thời."
- **Export success:** toast "Báo cáo đang chuẩn bị. Chúng tôi sẽ email bạn trong 2-5 phút." + link "Xem danh sách export".

**UI language:**
- "Doanh thu tháng" thay "MRR".
- "Chưa thanh toán" thay "outstanding invoice".
- "Vượt quota" thay "over limit".

### 4. 🔐 Security & Authorization

| Action | Role |
|---|---|
| View overview | ADMIN, SUPER_ADMIN, SUPPORT (read) |
| Drill down workspace billing | ADMIN, SUPER_ADMIN, SUPPORT |
| Acknowledge alert | ADMIN, SUPER_ADMIN, SUPPORT |
| Manual invoice adjustment | SUPER_ADMIN + 2nd approval |
| Trigger refund | SUPER_ADMIN (MFA) |
| Export | ADMIN, SUPER_ADMIN (SUPPORT can export own enterprise scope only) |

**Compliance:** PII masking trên primary contact nếu role = SUPPORT (chỉ show last 4 số phone, email local-part ẩn).

**Audit:** `BILLING_EXPORT`, `INVOICE_ADJUSTED`, `REFUND_TRIGGERED`, `OVERAGE_APPROVED`, `ALERT_ACKNOWLEDGED`.

### 5. 🗄 Data Model

**Main entities:**
- `workspace_monthly_billing` — partitioned by `billing_month`: `{ workspace_id, billing_month date, plan_id, plan_version, base_amount, overage_amount, llm_tokens_used bigint, llm_cost_amount, unique_customer_count, currency, status enum (DRAFT/FINALIZED/PAID/VOID), finalized_at, paid_at }`.
- `invoices` — `{ id, workspace_id, billing_month, amount_vnd, amount_usd, pdf_url, due_date, status, issued_at, paid_at }`.
- `billing_adjustments` — `{ id, invoice_id, delta_amount, reason, approved_by, applied_at }`.
- `billing_alerts` — `{ id, workspace_id, type enum, severity, message, threshold, actual_value, status, created_at, acknowledged_by, acknowledged_at }`.

**Relationships:** 1 workspace → N monthly billing → N invoices → * adjustments.

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/platform/billing/overview?month=YYYY-MM` — aggregated KPI.
- `GET /api/v1/platform/billing/workspaces/:id/summary?month=`.
- `GET /api/v1/platform/billing/workspaces/:id/invoices`.
- `GET /api/v1/platform/billing/alerts?status=&severity=&workspace_id=`.
- `POST /api/v1/platform/billing/alerts/:id/ack`.
- `POST /api/v1/platform/billing/invoices/:id/adjust` `{ delta, reason }`.
- `POST /api/v1/platform/billing/export` `{ month, format, scope }` — returns `{ job_id }`; client poll `/export/:job_id`.

**Background jobs:**
- `daily_billing_aggregate` — 02:00 VN time, aggregate distinct customer, compute overage, feed LLM cost.
- `month_end_finalize` — run 1st ngày mỗi tháng, finalize previous month billing, issue invoices.
- `invoice_reminder` — daily, send reminder 3d trước due + 1d after.
- `overdue_escalator` — daily, invoice overdue > 7d → auto-pause workspace hoặc escalate.
- `quota_alert_scanner` — hourly, compute quota usage, tạo alerts.
- `export_job_worker` — process export requests, generate file, email link (link TTL 24h).

**Validation:**
- `billing_month` format `YYYY-MM`.
- Adjustment delta phải có approval meta; block nếu `|delta| > 10%` của base mà không có 2nd approval.
- Finalized invoice không được sửa; chỉ issue adjustment delta (append-only).

### 7. 📊 Metrics & Observability

**Business metrics:**
- `billing.mrr`, `billing.arr`, `billing.new_mrr_this_month`, `billing.churned_mrr`, `billing.expansion_mrr`, `billing.contraction_mrr`.
- `billing.collection_rate` = paid / issued.
- `billing.dso` (days sales outstanding).

**Operational:**
- `billing.aggregate_job_duration` — alert > 30 phút.
- `billing.invoice_gen_fail_rate` — alert > 1%.
- `billing.export_job_queue_depth` — alert > 100 pending.

**Alerts:**
- `CRITICAL` — invoice overdue > 14d cho ENT MAX (cần sales intervene).
- `HIGH` — MRR drop > 5% so với tháng trước.
- `HIGH` — ≥ 3 workspace cùng lúc > 95% quota (possible viral churn risk).
- `MEDIUM` — export job fail.

**Dashboard:**
- MRR waterfall (new / expansion / contraction / churn).
- Cohort retention revenue.
- Collection aging bucket (0-30d / 31-60d / 60+).

---

## 1.5 Pilot Conversion Tracking

### 1. 🧩 Functional Breakdown

**Sub-module A — Conversion Analytics**
- Xem conversion rate tổng (pilot → paying customer)
- Drill-down theo tháng / theo cohort
- Filter theo ngành

**Sub-module B — Pipeline View**
- Kanban 3 cột: Prospect → Pilot → Enterprise
- Card per workspace với pilot countdown
- Drag-drop stage (with guardrails)

**Sub-module C — Automated Lifecycle Triggers**
- Auto D25 reminder (email nhắc 5 ngày cuối pilot)
- Auto D30 upgrade prompt (modal in-app + email)
- 1-click upgrade flow
- Configure trigger schedule per cohort

**Sub-module D — Conversion Playbook**
- Template email cho sales khi pilot gần hết hạn
- Script talking points auto-gen dựa usage data
- Track touchpoint (call/email/meeting) — bổ sung cho sales ops

**Dependencies:**
- 1.1 Workspace (pilot status).
- 1.4 Billing (convert → active billing).
- 1.6 Health (track pilot engagement).

### 2. 🧭 User Flow

**Flow A — Daily pipeline review (Sales Ops)**
1. `/p1/pilot-conversion/pipeline` → Kanban.
2. Drag card từ Pilot → Enterprise → trigger upgrade wizard.
3. Upgrade wizard: chọn plan, billing cycle, confirm payment method.
4. Confirm → 1.1 workspace plan change + 1.4 first billing issue.

**Flow B — D25 reminder trigger (automation)**
1. Cron daily 09:00 VN → find pilot có `pilot_end_at = today + 5`.
2. Send email từ template (branded theo enterprise).
3. Tạo in-app banner cho Enterprise Manager của workspace đó (cross-portal sync).
4. Ghi event `pilot_reminder_sent`.

**Flow C — Manual extend pilot**
1. Kanban card → menu → "Gia hạn pilot".
2. Input extra days (max 30d), reason.
3. Update `pilot_end_at` + reset D25/D30 schedule.

**Edge cases:**
- Workspace chưa có activity trong 7d đầu pilot → auto flag "at-risk", hiện badge cam.
- Upgrade flow failed payment → quay lại stage Pilot với reason "payment_failed", không đẩy thẳng xuống Prospect.
- Customer reject upgrade → move to "Lost" archive với reason mandatory.

### 3. 🖥 UX/UI Design

**Pipeline view** (`/p1/pilot-conversion/pipeline`)

```
┌────────────────────────────────────────────────────────────────────┐
│ Pilot Conversion Pipeline                     [Kanban ▼]  [Table] │
├────────────────────────────────────────────────────────────────────┤
│  Prospect (8)    │  Pilot (14)            │  Enterprise (42)       │
│  ─────────────  │  ──────────────────    │  ──────────────────    │
│  ┌───────────┐  │  ┌──────────────────┐  │  ┌──────────────────┐  │
│  │ Acme Corp │  │  │ Luna Logistics   │  │  │ ACME Retail      │  │
│  │ Retail    │  │  │ D−5 ⚠            │  │  │ ENT MAX · 12m    │  │
│  │ intro 3d  │  │  │ 8 pipelines run  │  │  │ 6 tháng retention│  │
│  └───────────┘  │  │ [Gia hạn][Convert]│  │  └──────────────────┘  │
│                 │  └──────────────────┘  │                        │
│  + Thêm prospect│  ┌──────────────────┐  │  ┌──────────────────┐  │
│                 │  │ Orion F&B        │  │  │ Zeta Finance     │  │
│                 │  │ D+2 OVERDUE 🔴   │  │  │ ENT BASIC · 12m  │  │
│                 │  │ No pipeline run  │  │  └──────────────────┘  │
│                 │  └──────────────────┘  │                        │
└────────────────────────────────────────────────────────────────────┘
```

**Card state indicators:**
- `D-5` vàng — 5 ngày còn (D25 trigger).
- `D-0` cam — hết hôm nay.
- `D+X OVERDUE` đỏ — đã quá hạn mà chưa convert/close.
- `⚠ At-risk` cam — 7d đầu chưa có activity.
- `✓ Engaged` xanh — đã chạy ≥ 3 pipeline.

**Analytics view** (`/p1/pilot-conversion/overview`)

```
┌──────────────────────────────────────────────────────────────────┐
│ Conversion rate tổng (L6M)      │  Avg time to convert           │
│ 42%  (64/152)                   │  17 ngày                        │
│ ↑ 5% vs H2 2025                 │                                  │
├──────────────────────────────────────────────────────────────────┤
│ Funnel theo cohort              │  Phân tích ngành                │
│ [Stacked bar per month]         │  [Horizontal bar theo industry] │
├──────────────────────────────────────────────────────────────────┤
│ Pilot đang at-risk (cần intervene)                                │
│ ─────────────────────────────────────────────────────────────     │
│ Workspace     │ Dấu hiệu risk              │ Action               │
│ Orion F&B     │ 0 pipeline, D+2           │ [Gọi ngay] [Gia hạn]  │
└──────────────────────────────────────────────────────────────────┘
```

**Upgrade wizard** (trigger khi drag card Pilot → Enterprise):
1. Step 1: Chọn plan (card-style, pre-select recommended dựa usage).
2. Step 2: Billing cycle (monthly / annually -10%).
3. Step 3: Payment method (nếu chưa có).
4. Step 4: Review + confirm → kick off billing lần đầu.

**States:**
- **Empty prospect:** "Chưa có prospect nào. Nhập từ CRM hoặc tạo tay."
- **Empty pilot:** "Tất cả pilot đã convert hoặc hết hạn 🎉" (rare nhưng đẹp).
- **Drag-drop invalid:** rung nhẹ + toast đỏ "Không thể chuyển thẳng từ Prospect sang Enterprise. Hãy qua Pilot trước."
- **Loading card data:** shimmer trên từng card.

### 4. 🔐 Security & Authorization

| Action | Role |
|---|---|
| View pipeline | ADMIN, SUPER_ADMIN, SUPPORT |
| Move card (stage change) | ADMIN, SUPER_ADMIN |
| Manual extend pilot | ADMIN, SUPER_ADMIN (MFA nếu > 2nd extend) |
| Convert to enterprise | ADMIN, SUPER_ADMIN |
| Archive as Lost | ADMIN, SUPER_ADMIN (reason mandatory) |
| Configure trigger schedule | SUPER_ADMIN |

**Audit:** `PILOT_STAGE_CHANGED`, `PILOT_EXTENDED`, `PILOT_CONVERTED`, `PILOT_LOST`, `PILOT_REMINDER_SENT` (auto).

### 5. 🗄 Data Model

**Entities:**
- `pilot_workspaces` (view hoặc specialized table) — enrich từ `workspaces` + `pipeline_runs`: `{ workspace_id, stage enum (PROSPECT/PILOT/ENTERPRISE/LOST), pilot_end_at, days_remaining computed, engagement_score, risk_flag bool, converted_at nullable, lost_reason nullable }`.
- `pilot_stage_history` — append-only `{ workspace_id, from_stage, to_stage, changed_by, reason, ts }`.
- `pilot_touchpoints` — `{ id, workspace_id, type enum (CALL/EMAIL/MEETING), actor_id, summary, ts }`.
- `pilot_triggers` — `{ id, workspace_id, type enum (D25/D30/AT_RISK), scheduled_at, fired_at nullable, status }`.

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/platform/pilot-conversion/pipeline?stage=&industry=` — returns grouped.
- `POST /api/v1/platform/pilot-conversion/:id/stage` `{ to_stage, reason }`.
- `POST /api/v1/platform/pilot-conversion/:id/extend` `{ days, reason }`.
- `POST /api/v1/platform/pilot-conversion/:id/convert` `{ plan_id, billing_cycle, payment_method_id }`.
- `POST /api/v1/platform/pilot-conversion/:id/touchpoint` `{ type, summary }`.
- `GET /api/v1/platform/pilot-conversion/analytics?from=&to=`.
- `GET /api/v1/platform/pilot-conversion/at-risk` — list pilot cần intervene.

**Background jobs:**
- `pilot_lifecycle_daily` — 09:00 VN:
  - Find pilot D-5 → send D25 reminder (email + in-app banner).
  - Find pilot D=0 → fire D30 upgrade prompt modal.
  - Find pilot D+3 và chưa convert → auto status SUSPENDED (block login).
  - Find pilot D+14 → auto LOST nếu không có intervene touchpoint.
- `engagement_scorer` — hourly, compute score theo activity (pipeline run, member invite, insight generated).
- `risk_flagger` — daily, flag workspace không activity 7d đầu.

**Validation:**
- `to_stage` transitions allowed: `PROSPECT→PILOT`, `PILOT→ENTERPRISE`, `PILOT→LOST`, `ENTERPRISE→LOST` (churn); block skip-stage.
- Extend max 2 lần per pilot + cumulative max +60d.

### 7. 📊 Metrics & Observability

**Business metrics:**
- `pilot.conversion_rate_overall` (target > 40%).
- `pilot.avg_time_to_convert`.
- `pilot.at_risk_count`.
- `pilot.extend_frequency` — nếu cao → pilot scope chưa đủ hấp dẫn.

**Dashboard:**
- Funnel chart Prospect → Pilot → ENT.
- Cohort conversion by month + by industry.
- At-risk list (actionable).

**Alerts:**
- `HIGH` — conversion rate tháng drop > 10% so với baseline.
- `MEDIUM` — số pilot OVERDUE > 5.
- `INFO` — trigger job fail (D25/D30 not fired).

---

## 1.6 Platform Health Dashboard

### 1. 🧩 Functional Breakdown

**Sub-module A — Headline KPI Cards**
- Workspace count (total / active / pilot / at-risk)
- MRR (current month, trend)
- Customers billed (unique distinct per month)
- System SLA (uptime 30d)

**Sub-module B — Trend Visualizations**
- 30-day chart (new workspace, revenue, active users)
- Pipeline runs per day (system utilization)
- LLM token consumption trend

**Sub-module C — Real-time Alert Feed**
- Stream alerts từ tất cả module (billing, auth, pilot, quota)
- Severity-grouped: CRITICAL / HIGH / MEDIUM
- Quick-link jump to affected workspace/admin

**Sub-module D — Quick Actions**
- Link to workspace at risk
- Jump to pending admin invites
- Jump to overdue invoices

**Sub-module E — Customizable Views**
- Toggle widget layout
- Save personal preset (layout per admin)
- Auto-refresh interval (5/10/30 phút hoặc off)

**Dependencies:**
- Aggregate từ mọi module P1 (read-only dashboard).
- Prometheus + Grafana backend (optional embed).

### 2. 🧭 User Flow

**Flow A — Morning routine**
1. SUPER_ADMIN đăng nhập → landing mặc định `/p1/health`.
2. Quét 4 KPI card → xem có warning icon không.
3. Check Alert feed → click vào CRITICAL nếu có.
4. Jump tới module tương ứng (workspace / admin / billing).

**Flow B — Incident response**
1. Khi có CRITICAL alert → notification push + banner đỏ top toàn bộ P1.
2. Click banner → drawer với:
   - Context (what/when/affected).
   - Recommended action.
   - Button "Mở incident runbook" (link Confluence).
3. Acknowledge + assign owner → alert rời CRITICAL → HIGH acknowledged.

**Edge cases:**
- Data sync delay > 10 phút → banner vàng + timestamp "Cập nhật lần cuối: 12 phút trước".
- User chỉ có role SUPPORT → hide widget financial (MRR/ARR), show "N/A" với tooltip "Không đủ quyền".

### 3. 🖥 UX/UI Design

**Dashboard layout** (`/p1/health`)

```
┌──────────────────────────────────────────────────────────────────────────┐
│ Platform Health          ● 99.94% uptime · Refresh: 5m ▼ · [Customize]  │
├──────────────────────────────────────────────────────────────────────────┤
│ 🏢 Workspace    │ 💰 MRR          │ 👥 Billed users │ 🤖 LLM cost       │
│ 284 active      │ 845M VND        │ 1,247 unique    │ 120M VND          │
│ 14 pilot (⚠3)   │ ↑ 12% vs T03    │ ↑ 8%            │ ↑ 22% (!)         │
├──────────────────────────────────────────────────────────────────────────┤
│  30-day trend                                                            │
│  [Multi-line chart: new workspace + revenue + pipelines]                 │
├──────────────────────────────────────────────────────────────────────────┤
│ 🚨 Alert feed (5 CRITICAL · 12 HIGH · 34 MEDIUM)   [Xem tất cả →]        │
│ ─────────────────────────────────────────────────────────────────────    │
│ 🔴 10:23 · Workspace ZETA overdue invoice 14d → [Mở]                    │
│ 🔴 09:47 · MFA coverage giảm còn 80% (SUPER_ADMIN) → [Mở]                │
│ 🟡 09:12 · LLM cost tăng 22% WoW → [Xem breakdown]                       │
│ 🟡 08:30 · 3 pilot workspace D+2 overdue → [Pipeline]                   │
├──────────────────────────────────────────────────────────────────────────┤
│ Quick jump                                                               │
│ → 7 workspace > 80% quota    → 2 pending admin invite > 48h              │
│ → 5 invoice overdue          → 1 SUPER_ADMIN active (BELOW 2!)           │
└──────────────────────────────────────────────────────────────────────────┘
```

**Widget grid:**
- 4-column responsive, drag-drop reorder (grid-layout style).
- User có thể hide widget không cần.
- "Customize" button mở modal chọn widget + layout preset.

**Alert feed item** (hover state):
- Left: severity badge + timestamp.
- Middle: concise message (max 120 char).
- Right: "[Mở]" action → navigate + deep-link context.
- Hover → secondary: "Acknowledge" / "Snooze 1h" / "Escalate".

**States:**
- **Loading:** full shimmer KPI + chart placeholder.
- **Empty (no alerts):** "🎉 Không có cảnh báo. Hệ thống vận hành ổn định."
- **Error (data sync):** banner vàng "Một số widget dùng cache. Lần cập nhật gần nhất 15 phút trước."
- **Role restricted:** widget bị ẩn với message "Yêu cầu role ADMIN trở lên".

**UI language:**
- "Cảnh báo nghiêm trọng / cao / trung bình" thay "CRITICAL/HIGH/MEDIUM" (hoặc giữ viết tắt kèm icon để scannable).
- "Cập nhật lần cuối" thay "last sync".

### 4. 🔐 Security & Authorization

| Widget | Role visibility |
|---|---|
| Workspace count | All roles |
| MRR / ARR / Cost | ADMIN, SUPER_ADMIN only |
| System SLA | All roles |
| Alert feed | All roles, filter theo scope (SUPPORT chỉ thấy alert workspace mình support) |
| Quick jump links | Theo role permission của module đích |
| Customize layout | All (saved per user) |

**No destructive action từ dashboard** — chỉ navigation. Reduce risk của misclick.

**Audit:** `HEALTH_ALERT_ACKED`, `HEALTH_LAYOUT_SAVED`.

### 5. 🗄 Data Model

Dashboard chủ yếu **read-only aggregates**. Backend expose view/cached aggregates:
- `dashboard_kpi_snapshot` — `{ snapshot_at, key (enum), value, delta_vs_prev, meta jsonb }` — refresh bởi cron mỗi 5 phút.
- `platform_alerts` — unified alert stream `{ id, source (billing/auth/pilot/quota/llm), severity, workspace_id?, admin_id?, title, body, status (OPEN/ACK/RESOLVED/SNOOZED), created_at, acknowledged_by, acknowledged_at, resolved_at }`.
- `dashboard_user_preferences` — `{ admin_id, layout jsonb, refresh_interval_seconds, hidden_widgets text[] }`.

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/platform/health/kpis` — trả 4 headline KPI.
- `GET /api/v1/platform/health/trend?window=30d&metrics=new_workspace,mrr,pipelines`.
- `GET /api/v1/platform/health/alerts?severity=&status=&limit=`.
- `POST /api/v1/platform/health/alerts/:id/ack` `{ note? }`.
- `POST /api/v1/platform/health/alerts/:id/snooze` `{ minutes }`.
- `GET /api/v1/platform/health/preferences` · `PUT /api/v1/platform/health/preferences`.

**Background jobs:**
- `kpi_snapshotter` — every 5 phút, compute & cache KPI.
- `alert_router` — realtime Kafka consumer subscribe `billing.alert`, `auth.alert`, `pilot.alert`, `quota.alert`, `llm.alert` → normalize vào `platform_alerts`.
- `alert_auto_resolver` — scan rule: billing paid → resolve overdue alert, MFA enabled → resolve MFA gap.

**Validation:**
- Layout JSON schema validation.
- Refresh interval ∈ {300, 600, 1800, -1} (seconds; -1 = off).

### 7. 📊 Metrics & Observability

**Meta observability (dashboard tự observed):**
- `dashboard.kpi_snapshot_age` — alert nếu > 10 phút.
- `dashboard.alert_stream_lag` — alert nếu Kafka consumer lag > 5 phút.
- `dashboard.page_load_latency_p95` — alert > 2s.

**Alerts policy:**
- Dashboard chính nó phải **luôn available** (degrade gracefully với cache). SLA uptime 99.9%.

---

## 1.7 Subscription Plans Config

### 1. 🧩 Functional Breakdown

**Sub-module A — Plan Catalog**
- List plans (active / deprecated)
- View plan detail (quota, features, pricing, translations)
- Version history per plan

**Sub-module B — Plan CRUD**
- Tạo plan mới (draft → publish)
- Sửa plan (soft update — tạo version mới, AP-8)
- Deactivate plan cũ (không ảnh hưởng khách đang dùng)

**Sub-module C — Pricing**
- Giá VND + USD (auto FX optional)
- Billing cycle (monthly / annually)
- Discount tiers (annual -10%, volume)
- Free trial length (days)

**Sub-module D — Features & Quota**
- Quota: `customers_per_month`, `pipelines_per_month`, `llm_tokens_per_month`, `storage_gb`.
- Feature flags (per plan): enable Knowledge Graph, MCP, Advanced Analysis, ROI Billing, ...
- Limits: max users, max workspaces per org.

**Sub-module E — Impact Analysis (critical UX)**
- Khi edit plan → hiển thị số workspace đang ảnh hưởng.
- Preview diff (before/after features + pricing).
- Migration path (keep current subscribers on old version, new subscribers get new version).

**Dependencies:**
- Tách biệt với workspace: workspace lock vào `plan_version` cụ thể.
- 1.1 Workspace (dropdown khi tạo).
- 1.4 Billing (pricing feed).
- P2 ENT feature gates (gated by plan flags).

### 2. 🧭 User Flow

**Flow A — Tạo plan mới**
1. `/p1/plans/new`.
2. Wizard 4 bước:
   - Step 1: Info (tên, slug, mô tả VN/EN).
   - Step 2: Pricing (monthly VND + USD, annually discount).
   - Step 3: Quota (4 quota type với slider).
   - Step 4: Features (toggle list). Show "suggested" badge nếu flag tương tự với plan existing.
3. Review → "Save as draft" hoặc "Publish".
4. Draft → không visible cho workspace; Publish → xuất hiện trong dropdown 1.1.

**Flow B — Sửa plan đang dùng (critical)**
1. Detail plan → "Sửa plan".
2. Banner warning: "X workspace đang dùng. Thay đổi sẽ tạo version mới. Khách cũ giữ version hiện tại."
3. Edit form (tương tự create).
4. Impact preview modal: diff features + pricing + số workspace potential upgrade.
5. Confirm → tạo `plan_version + 1`, active khách mới; khách cũ unchanged.
6. Optional: tick "Auto-upgrade existing workspaces" → schedule migration batch.

**Flow C — Deactivate plan legacy**
1. Plan detail → "Ngừng bán plan này".
2. Confirm modal: "X workspace đang dùng. Họ sẽ tiếp tục giữ plan. Plan này chỉ biến mất khỏi menu upgrade mới."
3. Status → `DEPRECATED`.

**Edge cases:**
- Tạo plan với quota = 0 → block (force non-zero).
- Giảm giá plan đang active → prompt "Rollout cho existing? Nếu không, version mới chỉ áp cho khách mới."
- Xoá plan có workspace đang dùng → chặn hoàn toàn (deactivate thay vì delete).

### 3. 🖥 UX/UI Design

**List page** (`/p1/plans`)

```
┌──────────────────────────────────────────────────────────────────────────┐
│ Subscription Plans                                   [+ Tạo plan mới]   │
├──────────────────────────────────────────────────────────────────────────┤
│ [Active] Deprecated  Draft                                               │
├──────────────────────────────────────────────────────────────────────────┤
│ ┌─────────────┐ ┌──────────────┐ ┌─────────────┐ ┌──────────────┐       │
│ │ Pilot       │ │ ENT BASIC    │ │ ENT MAX     │ │ ENT ROI (new)│       │
│ │ Miễn phí 30d│ │ 15M VND/m    │ │ 45M VND/m   │ │ Custom       │       │
│ │ 30 KH/tháng │ │ 50 KH/tháng  │ │ 100 KH/m    │ │ Unlimited    │       │
│ │ ● 14 đang   │ │ ● 124 đang   │ │ ● 89 đang   │ │ ● 0 (draft)  │       │
│ │ dùng        │ │ dùng         │ │ dùng        │ │              │       │
│ │ v3 · 15/02  │ │ v7 · 28/03   │ │ v4 · 10/01  │ │ v1 · draft   │       │
│ │ [Detail]    │ │ [Detail]     │ │ [Detail]    │ │ [Detail]     │       │
│ └─────────────┘ └──────────────┘ └─────────────┘ └──────────────┘       │
└──────────────────────────────────────────────────────────────────────────┘
```

**Plan detail** (`/p1/plans/:id`) — tabs: Overview · Versions · Subscribers · Settings

```
┌──── Overview ─────────────────────────────────────────────────┐
│ ENT BASIC · v7                                                │
│ ● Active · 124 workspace đang dùng                            │
│ Tạo 15/01/2024 · Lần cập nhật gần nhất 28/03/2026 bởi Linh    │
│                                                               │
│ ┌─────────────┐ ┌────────────────────────────────┐            │
│ │ Giá         │ Monthly: 15,000,000 VND / $625   │            │
│ │             │ Annually: 162,000,000 (-10%)     │            │
│ └─────────────┘                                               │
│                                                               │
│ Quota                                                         │
│ • Khách unique:     50 / tháng                                │
│ • Pipeline runs:    200 / tháng                               │
│ • LLM tokens:       2,000,000 / tháng                         │
│ • Storage:          50 GB                                     │
│                                                               │
│ Features                                                      │
│ ✓ Knowledge Graph     ✓ Risk Management    ✓ Report builder   │
│ ✗ MCP Server          ✗ Advanced Analysis  ✗ ROI Billing      │
│                                                               │
│ [Sửa]  [Tạo version mới]  [Deprecate plan]                    │
└───────────────────────────────────────────────────────────────┘
```

**Version history tab:**
- Table: Version · Published at · Published by · Pricing change · Quota change · Feature change · Subscribers on this version.
- Click row → diff view between versions (side-by-side).

**Subscribers tab:**
- List workspace đang dùng plan này + version họ đang locked vào.
- Filter by version.
- Bulk action "Prompt upgrade to latest version" (gửi in-app banner tới Enterprise Manager).

**Edit wizard — Impact preview step:**

```
┌──── Impact Preview ──────────────────────────────────────┐
│ Thay đổi sẽ tạo version 8 từ version 7                   │
│                                                          │
│ Diff                                                     │
│ + Giá: 15M → 18M VND/tháng (+20%)                        │
│ + Quota LLM tokens: 2M → 3M                              │
│ + Feature: MCP Server (mới bật)                          │
│                                                          │
│ Ảnh hưởng                                                │
│ • 124 workspace đang dùng v7 sẽ KHÔNG bị thay đổi        │
│ • Workspace mới chọn ENT BASIC sẽ auto dùng v8           │
│                                                          │
│ [ ] Rollout cho existing workspace (cần schedule batch)  │
│                                                          │
│ [ Huỷ ]              [ Xác nhận tạo v8 ]                 │
└──────────────────────────────────────────────────────────┘
```

**States:**
- **Loading:** skeleton card.
- **Empty (first time):** "Bạn chưa có plan nào. Tạo plan đầu tiên để bắt đầu onboard khách."
- **Draft badge:** banner cam "Plan này đang ở DRAFT, chưa visible cho Sales."
- **Confirm deprecate:** modal đỏ soft, hiển thị subscriber count + "Ảnh hưởng: 0 (họ giữ plan)".

### 4. 🔐 Security & Authorization

| Action | Role |
|---|---|
| View plans | ADMIN, SUPER_ADMIN, SUPPORT |
| Create plan (draft) | ADMIN, SUPER_ADMIN |
| Publish plan | SUPER_ADMIN (MFA) |
| Edit plan (new version) | SUPER_ADMIN (MFA) |
| Deprecate plan | SUPER_ADMIN (confirm + reason) |
| Delete plan | Không cho phép — chỉ deprecate |
| Rollout existing | SUPER_ADMIN + 2nd approval |

**Safeguards:**
- Không bao giờ được sửa `plan_version` existing (append-only). Luôn tạo version mới.
- Không cho pricing = 0 trên non-pilot plan (protect against misconfig).
- Max rollout batch size 100 workspace / ngày.

**Audit:** `PLAN_CREATED`, `PLAN_PUBLISHED`, `PLAN_VERSION_BUMPED`, `PLAN_DEPRECATED`, `PLAN_ROLLOUT_STARTED`, `PLAN_ROLLOUT_APPLIED` (per workspace).

### 5. 🗄 Data Model

**Entities:**
- `plans` — `{ id, slug, name_vn, name_en, description_vn, description_en, status enum (DRAFT/ACTIVE/DEPRECATED), current_version, deprecated_at, created_by, created_at }`.
- `plan_versions` — append-only: `{ id, plan_id FK, version int, price_vnd_monthly, price_usd_monthly, price_vnd_annually, price_usd_annually, quota_customers_per_month, quota_pipelines_per_month, quota_llm_tokens_per_month, quota_storage_gb, features jsonb, published_at, published_by, change_summary }`.
- `workspace_plan_assignments` (link workspace ↔ version) đã có ở 1.1.
- `plan_rollout_jobs` — `{ id, plan_id, from_version, to_version, target_count, applied_count, status, started_by, started_at, completed_at }`.

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/platform/plans?status=` — list.
- `GET /api/v1/platform/plans/:id` — detail with current version.
- `GET /api/v1/platform/plans/:id/versions` — history.
- `GET /api/v1/platform/plans/:id/versions/:ver/diff?against=` — compare.
- `GET /api/v1/platform/plans/:id/subscribers?version=` — workspace list.
- `POST /api/v1/platform/plans` — create draft.
- `POST /api/v1/platform/plans/:id/publish`.
- `POST /api/v1/platform/plans/:id/versions` `{ ...new fields, change_summary }` → trả version mới.
- `POST /api/v1/platform/plans/:id/deprecate` `{ reason }`.
- `POST /api/v1/platform/plans/:id/rollout` `{ to_version, batch_size, reason }` — start rollout job.
- `GET /api/v1/platform/plans/rollout/:job_id` — progress.

**Background jobs:**
- `plan_rollout_worker` — process rollout queue: per-workspace migrate `plan_version`, record `workspace_plan_history` entry, notify Enterprise Manager in-app.
- `feature_flag_cache_invalidator` — khi plan update → invalidate PDP/feature cache.

**Validation:**
- Price > 0 for non-pilot plan.
- Quota values ≥ 1.
- Feature flags enum whitelisted (prevent typo enabling non-existent feature).
- Change summary required khi bump version.

### 7. 📊 Metrics & Observability

**Metrics:**
- `plans.active_count` · `plans.workspaces_per_plan` (distribution).
- `plan.rollout_job.success_rate`.
- `plan.pricing_drift` — % difference price cũ vs price mới (governance).

**Alerts:**
- `HIGH` — rollout job fail > 10% workspaces.
- `MEDIUM` — plan created but not published trong 7d.
- `INFO` — deprecated plan vẫn có workspace đang dùng > 90d (prompt migrate).

**Dashboard:**
- Subscribers by plan (stacked bar trend).
- Revenue contribution by plan (pie).
- Feature flag coverage matrix (plan × feature).

---



