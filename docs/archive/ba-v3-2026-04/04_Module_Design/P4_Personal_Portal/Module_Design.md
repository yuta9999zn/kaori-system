---
sidebar_position: 4
title: P4 — Personal Portal · Product & UX Design
description: Full 10-module design doc cho Personal Portal (B2C, self-signup). Ready cho Figma, API & DB implementation.
tags: [p4, personal, design, ux, api, self-signup, goals, gamification]
---

# 👤 P4 — Personal Portal · Product & UX Design

> **Vai trò:** Portal cá nhân (B2C) — duy nhất cho phép **self-signup**. Tracking goals, plans, strategies; upload personal data; AI suggestions cá nhân hoá. Hướng tới user end (không phải doanh nghiệp).
>
> **Phạm vi tài liệu:** 10 module (4.0 → 4.9). Mỗi module gồm 7 phần: Functional Breakdown · User Flow · UX/UI Design · Security & Authorization · Data Model · Backend Behavior · Metrics & Observability.
>
> Version: 1.0 · Ngày: 2026-04-19

---

## 🧭 Nguyên tắc xuyên suốt (áp dụng cho toàn bộ P4)

### Persona

P4 phục vụ 1 persona duy nhất: **PERSONAL_USER** — người dùng cá nhân, scope = chính tài khoản mình.
- Không có khái niệm role hierarchy (so với Manager/Operator của P2).
- Không có cross-tenant isolation (mỗi user là 1 tenant nhỏ).
- Không có MFA mandatory; MFA optional cho user lo ngại bảo mật.
- Login flexibility cao: email, phone, OAuth (Google/Facebook/Apple).

### Layout shell P4

```
┌──────────────────────────────────────────────────────────────────┐
│ Top: [Kaori logo] · [Search]    · [🔔 notifications] · [Avatar] │
├──────────┬───────────────────────────────────────────────────────┤
│ Sidebar  │  Page title + breadcrumb                              │
│  🏠 Home │  ───────────────────────────────────────────────────  │
│  📤 Upload│                                                       │
│  📚 Library│   [Main content]                                     │
│  🧙 Pipeline│                                                     │
│  🎯 Goals│                                                       │
│  📅 Track│                                                       │
│  🤖 AI   │                                                       │
│  🎨 Setting│                                                     │
├──────────┴───────────────────────────────────────────────────────┤
│ Status: Streak 🔥 X days · Quota: Y/Z files · Theme: Dark        │
└──────────────────────────────────────────────────────────────────┘
```

**Mobile-first responsive:** P4 prioritize mobile (B2C user dùng phone nhiều). Desktop là enhanced.

### Component kit dùng chung

- `StreakBadge` — gamification streak indicator.
- `GoalProgressRing` — circular progress per goal.
- `QuickLog` — fast entry component cho daily tracking.
- `AISuggestionCard` — actionable suggestion với accept/dismiss/later.
- `ThemeToggle` — light/dark switcher persistent.
- `OAuthButton` — Google/Facebook/Apple login buttons.

### Quy ước hiển thị

- **Goal status chip:** `ACTIVE` (xanh), `PAUSED` (cam), `COMPLETED` (xanh đậm), `ARCHIVED` (xám).
- **Plan status:** Same as Goal.
- **Strategy status:** `TODO` (xám), `IN_PROGRESS` (xanh), `DONE` (xanh đậm).
- **AI suggestion:** `UNREAD` (đỏ pulse), `READ` (xám), `ACCEPTED` (xanh), `DISMISSED` (gạch ngang), `LATER` (cam).
- **Currency:** VND theo user locale; user tự config.

### Cross-cutting services

- **OAuth identity provider** — Google/Facebook/Apple login.
- **Email/SMS OTP** — verification + 2FA optional.
- **Personal LLM** — internal Qwen với personalized prompt context.
- **AI suggestion engine** — rank suggestions by relevance score.
- **Streak/gamification engine** — daily login + activity streak.
- **GDPR data erasure** — delete account triggers full data wipe.

### Plan tier (Personal)

- **FREE** — 5 goals max, 1GB storage, Basic analysis only, 100 AI suggestions/month.
- **PERSONAL_PRO** — 20 goals, 10GB, Intermediate analysis, 1000 suggestions, no ads.
- **PERSONAL_LIFETIME** — one-time purchase, unlimited goals, 50GB, Advanced analysis.

### Tenant isolation guarantees

- Mỗi user có scope chính mình (`user_id`).
- Không user nào thấy data user khác (zero-leak).
- API auto-filter `WHERE user_id = current_user.id`.

---

## 📊 Danh sách 10 module trong P4

| # | Module | Leaves |
|---|---|---:|
| 4.0 | Authentication (P4) | 11 |
| 4.1 | Personal Dashboard | 6 |
| 4.2 | Data Upload | 6 |
| 4.3 | Data Library | 4 |
| 4.4 | Personal Data Pipeline | 3 |
| 4.5 | Goals & Plans Hierarchy | 8 |
| 4.6 | Goal Detail & Tracking | 5 |
| 4.7 | Performance Tracking | 6 |
| 4.8 | AI Suggestions | 5 |
| 4.9 | Personal Customization | 4 |
| **Tổng** | | **58** |

---

## 4.0 Authentication (P4)

### 1. 🧩 Functional Breakdown

**Sub-module A — Self-signup (P4 only!)**
- Đăng ký tài khoản cá nhân (email/phone)
- Đăng ký qua Google/Facebook/Apple OAuth
- Xác thực email/SMS OTP

**Sub-module B — Login & Session**
- Đăng nhập Personal User
- Đăng xuất
- Session Management (JWT + Refresh)

**Sub-module C — Password & Security**
- Quên/Reset mật khẩu
- Đổi mật khẩu
- MFA / 2FA optional

**Sub-module D — Defensive Controls**
- Rate Limit (5 lần → lock 15 phút)

**Sub-module E — Account Lifecycle**
- Xóa tài khoản (GDPR-style data erasure)

**Dependencies:** OAuth providers (Google/Facebook/Apple), email service, SMS gateway, KMS.

### 2. 🧭 User Flow

**Flow A — Self-signup (web/mobile)**
1. Landing → "Sign up" → choose method (email / phone / Google / Facebook / Apple).
2. **Email:** form (email + password) → send OTP → verify OTP → account ACTIVE → onboarding tour.
3. **Phone:** form (phone VN format) → send SMS OTP → verify → set password → ACTIVE → onboarding.
4. **OAuth:** redirect provider → authorize → return token → auto-create account → ACTIVE.
5. Welcome tour 5 screens (Goals/Upload/Pipeline/Insights/Customize).
6. Land on Dashboard.

**Flow B — Login**
1. Landing → "Login" → choose method.
2. Email/Phone + password (or OAuth).
3. Optional MFA challenge nếu enabled.
4. Land on Dashboard với restored last context.

**Flow C — Delete account (GDPR erasure)**
1. Settings → "Delete account".
2. Confirm dialog với warning data loss + reason.
3. Type password to confirm.
4. Server: Mark user DELETED → schedule erasure job (24h grace period).
5. Email confirmation + cancel link.
6. After 24h: full data wipe (uploads, goals, suggestions, logs); audit retention 2 năm cho compliance.

**Edge cases:**
- Email already exists → suggest login or reset password.
- OAuth email mismatch existing account → prompt link accounts.
- Cancel deletion within 24h grace → restore.
- Lost MFA device → email recovery flow với backup codes.

### 3. 🖥 UX/UI Design

**Signup screen** (`/p4/auth/signup`)
- Tabs: Email / Phone / OAuth (Google/Facebook/Apple buttons).
- Each tab có form riêng + terms checkbox.
- Friendly tone — illustrations, motivational copy.

**Login screen** (`/p4/auth/login`)
- Same providers + remember me + forgot password.

**OTP screen** — 6-digit input boxes, auto-focus next, paste support, resend option.

**Onboarding tour** — 5 swipeable screens với illustrations + skip button.

**Delete account flow** — multi-step warnings (impact summary → confirm reason → password verify → final confirm).

**States:**
- **Loading:** button spinner.
- **OTP wrong:** rung input + countdown.
- **OAuth fail:** fallback prompt với retry.
- **Delete success:** flash "Account scheduled for deletion in 24h" + cancel link.

### 4. 🔐 Security & Authorization

| Action | Access |
|---|---|
| Signup | public |
| Login | public |
| Forgot/reset password | public |
| Change password | self |
| Setup MFA | self (optional) |
| Delete account | self + password verify + 24h grace |

**OAuth security:** Verify token với provider; email match theo OAuth claim; refresh token store encrypted.

**Audit:** `SIGNUP`, `LOGIN_SUCCESS/FAILED`, `LOCKED`, `MFA_ENABLED/DISABLED`, `PASSWORD_RESET_*`, `ACCOUNT_DELETION_REQUESTED/CONFIRMED/CANCELLED`.

### 5. 🗄 Data Model

- `personal_users` — `{ id, email UNIQUE, phone UNIQUE, password_hash nullable (OAuth-only might not have), oauth_provider, oauth_subject, mfa_enabled, mfa_secret_enc, plan (FREE/PRO/LIFETIME), status, created_at, last_login_at, locale, timezone }`
- `personal_user_sessions` — `{ id, user_id, refresh_token_hash, ua, ip, issued_at, revoked_at }`
- `personal_user_otp` — `{ id, user_id, code_hash, channel (EMAIL/SMS), expires_at, used_at }` (TTL 5 min)
- `personal_user_deletion_requests` — `{ id, user_id, requested_at, scheduled_erasure_at, cancelled_at, reason }`

### 6. ⚙️ Backend Behavior

**APIs:**
- `POST /api/v1/personal/auth/signup/email` `{ email, password }` → send OTP
- `POST /api/v1/personal/auth/signup/phone` `{ phone, password }` → send SMS
- `POST /api/v1/personal/auth/verify-otp` `{ user_id, code }`
- `POST /api/v1/personal/auth/oauth/:provider/callback`
- `POST /api/v1/personal/auth/login`
- `POST /api/v1/personal/auth/forgot-password` · `reset-password`
- `POST /api/v1/personal/auth/change-password`
- `POST /api/v1/personal/auth/delete-account` `{ password, reason }`
- `POST /api/v1/personal/auth/cancel-deletion`

**Background jobs:**
- OTP expiry cleanup.
- Sessions > 30d cleanup.
- Account deletion erasure (after 24h grace) — wipe all user data; preserve audit log only.
- Daily streak counter (cross với gamification).

**Validation:**
- Email format; phone VN E.164.
- Password ≥ 8 chars (relaxed vs P1/P2 since B2C).
- OTP 6 digits + TTL 5 min.

### 7. 📊 Metrics & Observability

- `personal.signup_per_day` (trend B2C growth).
- `personal.signup_method_breakdown` (email vs phone vs OAuth).
- `personal.otp_verification_success_rate` (target > 90%).
- `personal.account_deletion_rate` (churn signal).
- **Alerts:** Signup spike > 10x normal (bot/abuse); OAuth fail spike (provider issue).

---

## 4.1 Personal Dashboard

### 1. 🧩 Functional Breakdown

- KPI goals active
- Streak badge (consecutive days)
- Stats hôm nay NUMERIC(12,4)
- AI suggestions unread panel
- Chart 7 ngày (dùng Chart Library 2.14)
- Progress overview

**Dependencies:** 4.5 Goals, 4.7 Performance Tracking, 4.8 AI Suggestions, 2.14 Chart Library.

### 2. 🧭 User Flow

**Flow A — Daily check-in**
1. Login → Dashboard.
2. See streak (gamification motivator).
3. Quick-log today's measure.
4. Review AI suggestions (top 3).

**Edge cases:**
- New user (no goals) → empty state với CTA "Set your first goal".
- Streak broken → soft notification "Your streak ended yesterday. Start a new one today!"

### 3. 🖥 UX/UI Design

**Dashboard** (`/p4/dashboard`)
- Streak badge top (🔥 7 days).
- Active goals grid với progress rings.
- Today stats card.
- AI suggestions panel (3 unread).
- 7-day chart.

**Mobile responsive:** stack vertically, large touch targets.

**States:** Standard.

### 4. 🔐 Security & Authorization

- Self only (zero cross-user leak).

### 5. 🗄 Data Model

Read-only aggregates from `personal_goals`, `personal_performance_logs`, `personal_ai_suggestions`.

### 6. ⚙️ Backend Behavior

- `GET /api/v1/personal/dashboard` — aggregated payload.

### 7. 📊 Metrics

- DAU (Daily Active Users) — key engagement metric.
- Streak avg length, max length per user.
- Time-to-first-goal post-signup.

---

## 4.2 Data Upload

### 1. 🧩 Functional Breakdown

- Chọn type HEALTH / FINANCE / PRODUCTIVITY / GENERIC
- Drag-drop upload
- Progress bar realtime
- Checksum SHA-256 (AP-6)
- Virus scan
- Status lifecycle PENDING → PROCESSING → READY/ERROR

**Dependencies:** S3 storage, virus scanner (ClamAV), 4.4 Pipeline (downstream).

### 2. 🧭 User Flow

**Flow A — Upload health data**
1. Sidebar → Upload.
2. Choose type "HEALTH".
3. Drag-drop CSV (e.g., Apple Health export).
4. Progress + checksum + virus scan.
5. Status PROCESSING → READY → notify.

**Edge cases:**
- File > 100MB → suggest split or compress.
- Virus detected → reject + alert security.
- Checksum mismatch → reject + ask retry.

### 3. 🖥 UX/UI Design

**Upload page** (`/p4/uploads`)
- Type selector cards (4 categories).
- Large drop zone.
- Progress + status indicator.

**States:** Idle / Uploading / Processing / Ready / Error.

### 4. 🔐 Security & Authorization

- Self only.
- Virus scan mandatory.

### 5. 🗄 Data Model

- `personal_uploads` — `{ id, user_id, type (HEALTH/FINANCE/PRODUCTIVITY/GENERIC), file_url, checksum, size, status, created_at }`

### 6. ⚙️ Backend Behavior

- `POST /api/v1/personal/uploads` (multipart).
- Background: virus scan + checksum + status update.

**Validation:** File size, type whitelist.

### 7. 📊 Metrics

- Upload success rate, avg file size by type.

---

## 4.3 Data Library

### 1. 🧩 Functional Breakdown

- List files
- Filter type / status
- Preview 10 dòng
- Soft-delete (giữ 30 ngày) + Restore

**Dependencies:** 4.2 Upload, 4.4 Pipeline.

### 2. 🧭 User Flow

**Flow A — Browse files**
1. Library → see all uploaded files.
2. Filter by type/status.
3. Click file → preview.

**Flow B — Delete + restore**
1. Row delete → soft-delete (30d retention).
2. Trash bin tab → restore option within 30d.

**Edge cases:**
- Restore after 30d → not possible; show message.
- File in active pipeline → warn before delete.

### 3. 🖥 UX/UI Design

**Library** (`/p4/library`)
- File grid với thumbnails (CSV preview icon).
- Filter chips top.
- Trash bin tab.

### 4. 🔐 Security & Authorization

- Self only.

### 5. 🗄 Data Model

- Reuse `personal_uploads` với `deleted_at` soft-delete column.

### 6. ⚙️ Backend Behavior

- `GET /api/v1/personal/library`
- `DELETE /api/v1/personal/library/:id` (soft)
- `POST /api/v1/personal/library/:id/restore`
- Background: hard-delete after 30d.

### 7. 📊 Metrics

- Library size, deletion rate, restore rate.

---

## 4.4 Personal Data Pipeline

### 1. 🧩 Functional Breakdown

- Wizard 5 bước (Tải → Nhận diện → Làm sạch → Phân tích → Kết quả)
- Basic analysis only (nâng cấp để unlock Intermediate/Advanced)
- Insights cá nhân hóa

**Dependencies:** 2.6 Pipeline Wizard (reuse with personal scope), 2.10 Insights, plan tier.

### 2. 🧭 User Flow

**Flow A — Run personal pipeline**
1. Library → file → "Analyze".
2. Wizard 5 steps (similar to P2 nhưng Basic only cho FREE plan).
3. Result với personalized insights.

**Edge cases:**
- FREE plan attempt Intermediate → upgrade CTA.
- Insufficient data → suggest upload more.

### 3. 🖥 UX/UI Design

**Pipeline wizard** (`/p4/pipelines/new`) — same flow as 2.6 nhưng simplified UI.

### 4. 🔐 Security & Authorization

- Self only.
- Plan-tier check.

### 5. 🗄 Data Model

- Reuse pipeline tables filtered by user_id.

### 6. ⚙️ Backend Behavior

- Same endpoints as 2.6 với scope user.

### 7. 📊 Metrics

- Pipeline runs per user/day.

---

## 4.5 Goals & Plans Hierarchy

### 1. 🧩 Functional Breakdown

- Tree view Goal → Plan → Strategy
- Tạo Goal (target_value NUMERIC(12,4))
- Add Plan dưới Goal
- Add Strategy dưới Plan
- Drag-drop reorder (persist ngay)
- Edit inline
- Progress circle auto-compute
- Max 10 goals active per user

**Dependencies:** 4.6 Goal Detail, 4.7 Performance Tracking, 4.8 AI Suggestions.

### 2. 🧭 User Flow

**Flow A — Create first goal**
1. Goals → "+ New goal".
2. Form: title, target_value, unit, deadline.
3. Add Plans dưới Goal.
4. Add Strategies (action items) dưới Plan.

**Flow B — Reorder via drag**
1. Tree → drag goal/plan/strategy.
2. Drop → persist ngay.

**Edge cases:**
- Max 10 goals reached → block create + suggest archive.
- Delete goal with sub-plans → confirm cascade.

### 3. 🖥 UX/UI Design

**Goals page** (`/p4/goals`)
- Tree view với expand/collapse.
- Drag handle per row.
- Inline edit (click pencil).

**States:** Standard.

### 4. 🔐 Security & Authorization

- Self only.

### 5. 🗄 Data Model

- `personal_goals` — `{ id, user_id, title, target_value, unit, deadline, status, order, created_at }`
- `personal_plans` — `{ id, goal_id, title, status, order }`
- `personal_strategies` — `{ id, plan_id, title, status, order }`

### 6. ⚙️ Backend Behavior

- `POST /api/v1/personal/goals` create
- `POST /api/v1/personal/goals/:id/plans` add plan
- `POST /api/v1/personal/plans/:id/strategies` add strategy
- `PATCH ../order` reorder

**Validation:** Max 10 active goals; target_value > 0.

### 7. 📊 Metrics

- Goals created/completed; avg Plans per Goal; avg Strategies per Plan.

---

## 4.6 Goal Detail & Tracking

### 1. 🧩 Functional Breakdown

- Target vs progress chart
- Plans accordion
- Strategy checklist
- Edit inline
- Archive goal

**Dependencies:** 4.5 Hierarchy, 4.7 Performance Logs.

### 2. 🧭 User Flow

**Flow A — Track goal progress**
1. Goal detail → see chart target vs current.
2. Check off strategies done.
3. Add quick-log measurement.

**Edge cases:**
- Goal completed → celebration animation + suggest new goal.

### 3. 🖥 UX/UI Design

**Goal detail** (`/p4/goals/:id`)
- Header: goal title + progress ring.
- Chart target vs actual time-series.
- Plans accordion với strategies checklist.
- Quick-log button.

### 4. 🔐 Security & Authorization

- Self only.

### 5. 🗄 Data Model

- Same as 4.5.

### 6. ⚙️ Backend Behavior

- `GET /api/v1/personal/goals/:id` detail.
- `POST /api/v1/personal/goals/:id/archive`.

### 7. 📊 Metrics

- Goal completion rate; avg time to complete.

---

## 4.7 Performance Tracking

### 1. 🧩 Functional Breakdown

- Quick-log value + note
- measured_value NUMERIC(12,4)
- 1 log/goal/day (update nếu đã có)
- Line chart target vs actual
- Calendar heatmap
- Partition by (user, month)

**Dependencies:** 4.5 Goals, 4.6 Detail.

### 2. 🧭 User Flow

**Flow A — Daily quick-log**
1. Dashboard hoặc Goal → "Quick log".
2. Enter value + optional note.
3. Save → chart updates.

**Edge cases:**
- Already logged today → update existing (upsert).
- Value out of range (vs target sense) → warning prompt.

### 3. 🖥 UX/UI Design

**Tracking** (`/p4/tracking`)
- Quick-log form.
- Line chart per goal.
- Calendar heatmap (GitHub-style).

### 4. 🔐 Security & Authorization

- Self only.

### 5. 🗄 Data Model

- `personal_performance_logs` — `{ id, user_id, goal_id, log_date, measured_value, note, created_at }` partitioned by (user_id, month).
- Unique constraint (user_id, goal_id, log_date).

### 6. ⚙️ Backend Behavior

- `POST /api/v1/personal/tracking/quick-log` (upsert).
- `GET /api/v1/personal/tracking/chart?goal_id=&from=&to=`.

### 7. 📊 Metrics

- Logs per user per day; goal adherence rate.

---

## 4.8 AI Suggestions

### 1. 🧩 Functional Breakdown

- List suggestions sort relevance DESC
- relevance_score NUMERIC(5,4) AP-7
- Action Accept / Dismiss / Later
- Filter by type
- Unread badge

**Dependencies:** Internal LLM (Qwen), 4.5 Goals, 4.7 Logs.

### 2. 🧭 User Flow

**Flow A — Browse suggestions**
1. AI Suggestions tab → see ranked list.
2. Click suggestion → see detail (rationale, action steps).
3. Accept/Dismiss/Later.

**Edge cases:**
- No data → suggestions limited to generic; prompt upload data.
- Quota exceeded (FREE plan) → block + upgrade CTA.

### 3. 🖥 UX/UI Design

**Suggestions** (`/p4/suggestions`)
- Card list với relevance score badge.
- Filter chips by type.
- Unread count badge in sidebar.

### 4. 🔐 Security & Authorization

- Self only.

### 5. 🗄 Data Model

- `personal_ai_suggestions` — `{ id, user_id, type, title, content, relevance_score, status (UNREAD/READ/ACCEPTED/DISMISSED/LATER), created_at, actioned_at }`

### 6. ⚙️ Backend Behavior

- `GET /api/v1/personal/suggestions?type=&status=`
- `PATCH /api/v1/personal/suggestions/:id { status }`
- Background: daily AI generator (Qwen).

### 7. 📊 Metrics

- Acceptance rate (key quality signal); generated per day.

---

## 4.9 Personal Customization

### 1. 🧩 Functional Breakdown

- Avatar upload
- Theme sáng/tối
- Chọn màu accent yêu thích
- Ngôn ngữ (VN/EN)

**Dependencies:** S3 storage cho avatar.

### 2. 🧭 User Flow

**Flow A — Customize**
1. Settings → Customization.
2. Upload avatar, choose theme + accent + language.
3. Save → applies immediately.

**Edge cases:**
- Avatar > 2MB → auto-resize.
- Theme conflicts với accent → preview show.

### 3. 🖥 UX/UI Design

**Customization** (`/p4/customize`)
- Form sections: Avatar / Theme / Accent / Language.
- Live preview right side.

### 4. 🔐 Security & Authorization

- Self only.

### 5. 🗄 Data Model

- Reuse `personal_users.locale` + `theme` + `accent_color` + `avatar_url`.

### 6. ⚙️ Backend Behavior

- `PATCH /api/v1/personal/customize`
- `POST /api/v1/personal/customize/avatar` (multipart).

### 7. 📊 Metrics

- Customization adoption rate.

---
