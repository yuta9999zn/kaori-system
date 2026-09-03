---
sidebar_position: 2
title: P2 — Enterprise Portal · Product & UX Design
description: Full 24-module design doc cho Enterprise Portal (Data Intelligence Core). Ready cho Figma, API & DB implementation.
tags: [p2, enterprise-portal, design, ux, api, rbac, abac, medallion, knowledge-graph, mcp, llm]
---

# 🏢 P2 — Enterprise Portal · Product & UX Design

> **Vai trò:** Core product portal dành cho doanh nghiệp khách hàng. Gồm Authorization 3-tầng (RBAC + ABAC + Hybrid PDP), Medallion data warehouse (Bronze/Silver/Gold), 5-step Pipeline Wizard, Multi-tier Analysis, Insights Engine, Knowledge Graph, Blast Radius, Chart Library (~100 chart types).
>
> **Phạm vi tài liệu:** 24 module. Mỗi module gồm 7 phần: Functional Breakdown · User Flow · UX/UI Design · Security & Authorization · Data Model · Backend Behavior · Metrics & Observability.
>
> Version: 1.0 · Ngày: 2026-04-19

---

## 🧭 Nguyên tắc xuyên suốt (áp dụng cho toàn bộ P2)

### Persona matrix

P2 phục vụ 4 persona chính trong enterprise:

| Role | Nhân vật | Mục tiêu chính | Privileged actions |
|---|---|---|---|
| `MANAGER` | Giám đốc / Data Lead | Ra quyết định, xem insight, duyệt strategy | Tất cả action + invite member + change plan |
| `OPERATOR` | Quản lý vận hành | Chạy pipeline, xử lý alert, override AI decision | Pipeline run, decision override, workflow trigger |
| `ANALYST` | Chuyên viên dữ liệu | Phân tích sâu, viết report, tuning framework | Analysis run, chart build, report compose |
| `VIEWER` | Stakeholder ngoài team | Đọc report, xem dashboard chia sẻ | Read-only + comment |

**Multi-role per user** (AP-5 compound PK) — 1 user có thể cùng lúc là `MANAGER + ANALYST`; permission là union của các role.

### Layout shell P2

```
┌──────────────────────────────────────────────────────────────────┐
│ Top bar: [Logo org] [env] · [Search global] · [🔔] [User menu] │
├──────────┬───────────────────────────────────────────────────────┤
│ Sidebar  │  Breadcrumb · Page title · Page actions               │
│ (groups) │  ───────────────────────────────────────────────────  │
│  🏠 Home │                                                       │
│  📊 Data │   [Main content — tùy layout module]                  │
│  🔬 Lab  │                                                       │
│  📋 Rep  │                                                       │
│  ⚙️ Admin│                                                       │
│          │                                                       │
├──────────┴───────────────────────────────────────────────────────┤
│ Status: quota X/Y · tenant scope · quick-help · AI status        │
└──────────────────────────────────────────────────────────────────┘
```

**Sidebar grouping** (menu items gom theo nghiệp vụ, không theo module ID):
- **Home:** Dashboard (2.3).
- **Data:** Sources/Upload (2.5/2.6), Pipelines (2.6), Auto DB (2.7), Knowledge Graph (2.21), Blast Radius (2.22).
- **Lab:** Analysis (2.8), Frameworks (2.9), Insights (2.10), AI Decisions (2.15/2.16).
- **Reports:** Reports (2.13), Strategy (2.12), Risks (2.11).
- **Admin:** Users & Roles (2.4 + 2.0a), Branding (2.1), Alerts (2.18), Subscription (2.19).

### Component kit dùng chung

Tất cả module P2 dùng chung bộ component sau (cùng design system với P1 + Enterprise-specific):

- `DataTable` — server-side pagination, column picker, bulk action, export.
- `FilterBar` — multi-filter với chip + persist URL query.
- `DetailDrawer` — 40% width side drawer cho inspect không rời list.
- `ConfirmModal` — với impact summary cho destructive action.
- `MFAChallenge` — step-up auth cho sensitive action.
- `QuotaGauge` — hiển thị quota theo plan (customer / token / storage).
- `ChartContainer` — wrapper dùng Chart Library 2.14.
- `InsightCard` — 3-panel "Chuyện gì / Tại sao / Nên làm gì".
- `LineageViewer` — trace lineage từ Knowledge Graph.
- `BlastRadiusBadge` — hiển thị downstream impact trước khi edit.

### Role matrix chuẩn cho toàn P2

| Action type | MANAGER | OPERATOR | ANALYST | VIEWER |
|---|:---:|:---:|:---:|:---:|
| Read workspace data | ✅ | ✅ | ✅ | ✅ (scope) |
| Run pipeline / analysis | ✅ | ✅ | ✅ | ❌ |
| Override AI decision | ✅ | ✅ | ❌ | ❌ |
| Create / edit report | ✅ | ✅ | ✅ | ❌ |
| Publish report | ✅ | ❌ | ❌ | ❌ |
| Create strategy / risk | ✅ | ❌ | ❌ | ❌ |
| Invite member | ✅ | ❌ | ❌ | ❌ |
| Change plan | ✅ | ❌ | ❌ | ❌ |
| Edit branding | ✅ | ❌ | ❌ | ❌ |
| Approve schema change (CRITICAL) | ✅ | ❌ | ❌ | ❌ |

**ABAC overrides:** mọi hành động có thể bị thu hẹp thêm qua ABAC policy (VD: `OPERATOR` chỉ được override decision trong business hours; `ANALYST` không được xem PII; cross-team resource cần owner approval).

### Quy ước hiển thị

- **Status chip:** `DRAFT` (xám), `ACTIVE` (xanh), `RUNNING` (xanh pulse), `WARNING` (cam), `ERROR` (đỏ), `ARCHIVED` (xám gạch).
- **Quality score:** `0.00` – `1.00` (NUMERIC 5,4) với color scale (<0.6 đỏ, 0.6-0.8 cam, >0.8 xanh).
- **Confidence score:** `0-100%` với gauge circle.
- **Tiền:** hiển thị VND (primary) với USD trong ngoặc.
- **Time:** relative ("5 phút trước") + tooltip absolute ISO.
- **Multi-tenancy:** top bar chips tên org + env (prod/staging) luôn visible.

### Cross-cutting services

Mọi module P2 phụ thuộc các service chung:

1. **PDP (Policy Decision Point)** — gọi trước mọi API để check ALLOW/DENY.
2. **Audit logger** — async Kafka producer.
3. **Knowledge Graph updater** — trigger khi data ingest / schema change.
4. **Blast Radius checker** — gọi trước mọi schema/formula change.
5. **LLM gateway** — route internal Qwen vs external AI theo privacy mode.
6. **Alert router** — unified stream vào 1.6 Platform Health + in-app banner.
7. **Billing meter** — đếm pipeline runs, LLM tokens, unique customer.

### State conventions

Mọi DataTable P2 support:
- **Loading:** shimmer 5-10 rows.
- **Empty (first time):** illustration + CTA tạo mới.
- **Empty (filter):** "Không có kết quả khớp" + nút xóa filter.
- **Error:** banner đỏ + retry.
- **Partial (quota exceeded):** banner vàng + CTA upgrade.

Mọi Wizard support:
- Autosave draft mỗi 30s vào localStorage (TTL 24h).
- Resume prompt khi mở lại tab.
- Back/Next keyboard shortcut (Alt+←/→).

### Tenant isolation guarantees

- Mọi request qua middleware extract `tenant_id` từ JWT (1 enterprise_id = 1 tenant).
- PDP enforce policy "Deny cross-tenant access" priority 1000.
- API trả 403 nếu resource ≠ tenant hiện tại.
- Audit log mọi denied access cho compliance.

---

## 📊 Danh sách 24 module trong P2

| # | Module | Leaves | Phase |
|---|---|---:|---|
| 2.0 | Authentication | 11 | 1 |
| 2.0a | Authorization (RBAC+ABAC+Hybrid) | 56 | 1-3 |
| 2.1 | Organization Branding & Customization | 8 | 1 |
| 2.2 | Onboarding + Pilot Flow | 12 | 1 |
| 2.3 | Enterprise Dashboard | 10 | 1 |
| 2.4 | User & Role Management | 8 | 1 |
| 2.5 | Data Architecture — Medallion (Bronze/Silver/Gold) | 27 | 1 |
| 2.6 | Data Pipeline Wizard — 5 bước | 45 | 1 |
| 2.7 | Auto Database Design | 12 | 1 |
| 2.8 | Multi-tier Data Analysis (Basic/Intermediate/Advanced) | 29 | 1-2 |
| 2.9 | Analysis Frameworks (SWOT/6W2H/Fishbone/MoM) | 25 | 1 |
| 2.10 | Insights Engine (What/Why/What-to-do) + Knowledge Base | 16 | 1 |
| 2.11 | Risk Management | 10 | 1 |
| 2.12 | Strategy Builder | 10 | 1-2 |
| 2.13 | Reports Management (Auto + Manual + Templates + Distribution) | 30 | 1-2 |
| 2.14 | Chart & Visualization Library | ~100 | 1 |
| 2.15 | AI Decision Log | 7 | 1 |
| 2.16 | Decision Detail & Override | 6 | 1 |
| 2.17 | Workflow Builder | 8 | 2 |
| 2.18 | Alert Rules | 6 | 1 |
| 2.19 | Subscription & Quota | 8 | 1 |
| 2.20 | ROI Billing Report | 4 | 2 |
| 2.21 | Data Knowledge Graph | 45 | 2 |
| 2.22 | Blast Radius / Impact Analysis | 25 | 2 |
| **Tổng** | | **~579** | |

---

## 2.0 Authentication (P2)

### 1. 🧩 Functional Breakdown

**Sub-module A — Login & First-time Activation**
- Đăng nhập Enterprise User (email + password)
- Kích hoạt tài khoản qua email invite
- First Login — force change password
- SSO (OAuth Google/Microsoft) — Phase 2

**Sub-module B — Password Lifecycle**
- Quên mật khẩu → email reset
- Reset password qua token
- Đổi mật khẩu

**Sub-module C — Session & MFA**
- Đăng xuất
- MFA / 2FA optional (enterprise-level policy toggle)
- Session Management (JWT + Refresh)

**Sub-module D — Defensive Controls**
- Rate Limit (5 lần/15 phút lock)

**Dependencies:**
- **Phụ thuộc:** 2.4 User Management (data source), 2.1 Branding (email template branding), Email service.
- **Ảnh hưởng:** Mọi module khác (gating access).

### 2. 🧭 User Flow

**Flow A — First Login (invited user)**
1. Manager mời qua 2.4 → user nhận email có branding tổ chức + link activate.
2. User click link `/p2/auth/activate/:token` (TTL 72h).
3. Form "Đặt mật khẩu lần đầu" + chấp nhận ToS.
4. Nếu org enforce MFA → setup TOTP + backup codes.
5. Welcome tour (5 screens giới thiệu dashboard) → có thể skip.
6. Redirect `/p2/dashboard`.

**Flow B — Daily login**
1. `/p2/auth/login`: email + password.
2. Nếu org có MFA → challenge OTP.
3. Nếu org có SSO → redirect OAuth provider.
4. Redirect intended page hoặc dashboard.

**Flow C — Onboarding với private key**
1. User tự setup qua `/p2/onboarding` (flow khác, xem 2.2). Không cần login trước — sau khi nhập key → tạo account admin đầu tiên → chuyển sang login.

**Edge cases:**
- Org vừa deactivate → user login thấy "Tổ chức của bạn đã tạm ngưng. Liên hệ primary contact."
- Enterprise quota đã vượt (>100% customer) → login OK nhưng banner đỏ + restrict create new action.
- SSO domain mismatch → fallback form login.
- User bị deactivate giữa session → request trả 401, force logout.

### 3. 🖥 UX/UI Design

**Login screen** (`/p2/auth/login`)
- Branded theo 2.1 Organization Branding (logo + primary color).
- Form email + password + checkbox "Ghi nhớ thiết bị" + "Quên mật khẩu" link.
- Nếu org setup SSO → nút "Đăng nhập với Google/Microsoft" trước form email.
- Footer: "Tổ chức của bạn được bảo vệ bởi Kaori AI" + link support.

**Activation screen** (`/p2/auth/activate/:token`)
- Hiển thị "Chào [tên user]! Bạn được mời bởi [manager name] tham gia [org name]."
- Form set password + show password policy checklist live.
- Accept ToS + privacy policy checkboxes.

**MFA setup** (first-time, post-password)
- 3-step modal: (1) Download authenticator app với QR link → (2) Scan QR → (3) Nhập OTP verify + save 10 backup codes.

**Welcome tour** (post-activation, optional)
- 5 screen overlay: Dashboard / Pipeline Wizard / Insights / Reports / Help center.
- Skip button always visible top-right.

**States:**
- **Loading:** button spinner.
- **Error generic:** "Email hoặc mật khẩu không đúng" (anti-enumeration).
- **Error org suspended:** banner đỏ modal "Tổ chức đã tạm ngưng."
- **Locked:** countdown "Thử lại sau 14:23".
- **Success:** fade + redirect.

### 4. 🔐 Security & Authorization

| Action | Role |
|---|---|
| Login | public |
| Activate via token | public (token acts as auth) |
| Forgot/reset password | public |
| Change own password | any authed |
| Enable MFA | self (+ org policy) |
| Setup SSO | `MANAGER` (org-wide) |

**Org-level policy** (set by MANAGER):
- Enforce MFA for all users (default off).
- Allowed SSO providers.
- Session timeout (default 8h).
- Password complexity (default strong).

**Audit:** `ENTERPRISE_USER_LOGIN_SUCCESS/FAILED`, `LOGIN_LOCKED`, `MFA_ENABLED/DISABLED`, `PASSWORD_RESET_*`, `SESSION_REVOKED`, `ACTIVATED`.

### 5. 🗄 Data Model

**Main entities:**
- `enterprise_users` — `{ id, enterprise_id FK, email, password_hash, status, mfa_enabled, mfa_secret_enc, created_at, last_login_at }`
- `enterprise_user_sessions` — `{ id, user_id, refresh_token_hash, ua, ip, issued_at, revoked_at }`
- `enterprise_user_invites` — `{ id, enterprise_id, email, role, token_hash, invited_by, expires_at, accepted_at }`
- `enterprise_auth_policy` — per-enterprise: `{ enforce_mfa, allowed_sso, session_timeout, password_policy }`.

### 6. ⚙️ Backend Behavior

**APIs:**
- `POST /api/v1/enterprise/auth/login` · `mfa/verify` · `logout`
- `POST /api/v1/enterprise/auth/activate/:token`
- `POST /api/v1/enterprise/auth/forgot-password` · `reset-password`
- `POST /api/v1/enterprise/auth/change-password`
- `POST /api/v1/enterprise/auth/sso/:provider/callback`
- `GET/PUT /api/v1/enterprise/auth/policy` (MANAGER)

**Background jobs:**
- Expire invites > 72h.
- Cleanup sessions > 30d.
- Enforce MFA policy (daily email users chưa bật nếu policy on).

**Validation:**
- Password min 10 + ký tự đặc biệt + số (adjustable per org policy).
- Email verified before activation.
- SSO domain match (organization domain whitelist).

### 7. 📊 Metrics & Observability

- `enterprise.login.success_rate` · `login.latency` · `mfa_adoption_rate`.
- `invite.acceptance_rate` — target >80% trong 48h.
- **Alerts:** Login fail spike > 20/min (possible credential stuffing).
- **Logs:** mọi attempt (success/fail) với reason + IP + UA.

---

## 2.0a Authorization — RBAC + ABAC + Hybrid

### 1. 🧩 Functional Breakdown

**Sub-module A — RBAC Core (Phase 1) — 2.0a.1**
- Catalog ~80 atomic permissions (resource:action)
- 10 SYSTEM roles cross-portal (MANAGER, OPERATOR, ANALYST, VIEWER, ...)
- role_permissions junction
- user_role_assignments cross-portal (compound PK AP-1)
- Multi-role per user (union permissions)
- Role expiry (TTL)
- Redis cache 15 phút + invalidate qua Kafka

**Sub-module B — Custom Roles per Enterprise (Phase 2) — 2.0a.2**
- Manager tự tạo custom role
- Clone from system role
- Max 20 custom per enterprise (ENT BASIC), unlimited ENT MAX
- Warning over-privileged

**Sub-module C — ABAC Policies (Phase 2) — 2.0a.3**
- `abac_policies` với DSL + JSON AST
- Effect ALLOW/DENY
- Combining algorithm (DENY_OVERRIDES default)
- Attribute sources: SUBJECT/RESOURCE/ACTION/ENVIRONMENT
- Operators EQ/NEQ/IN/GT/LT/CONTAINS/MATCHES_REGEX
- Built-in policies (cross-tenant, pilot expiry, PII masking, business-hours)

**Sub-module D — PDP Hybrid Engine — 2.0a.4**
- Java Spring Boot bean
- Step 1: RBAC gate (~1ms Redis cache)
- Step 2: ABAC evaluation
- Attribute resolver
- Fail-secure (DENY on timeout/error)
- SLO p99: RBAC 5ms, Hybrid 20ms, >3 policies 50ms

**Sub-module E — Policy Builder UI (Phase 2) — 2.0a.5**
- Visual rule builder (drag-drop)
- DSL editor với syntax highlight
- Policy simulation
- Version history + rollback
- Impact analysis
- Template policies (10 pre-built)

**Sub-module F — Delegated Permissions (Phase 3) — 2.0a.6**
- User A delegate user B tạm thời
- Max 30d TTL, no recursive, reason required

**Sub-module G — Decision Audit — 2.0a.7**
- `authorization_decisions` PARTITIONED monthly
- Log ALLOW/DENY với attributes snapshot
- Retention 90d, sampling khi volume cao
- DENY dashboard + user-view "Why was I denied?"

**Sub-module H — Compliance & Reporting — 2.0a.8**
- Role matrix report
- Permission drift detection
- Privilege creep analysis
- Export SOC 2 PDF
- Policy coverage report

### 2. 🧭 User Flow

**Flow A — Manager assign role cho member mới**
1. Manager qua 2.4 Users → select user → "Gán role".
2. Dropdown system role + optional custom role + optional expiry.
3. Confirm → invalidate Redis cache qua Kafka → user next request get new permissions.

**Flow B — Tạo ABAC policy "PII masking cho external AI"**
1. Policy Builder UI (2.0a.5) → click "Template: PII masking External AI".
2. Review & customize: effect DENY khi `action = llm.external` AND `resource.contains_pii = true` AND `subject.role ≠ MANAGER`.
3. Simulate với sample subject/resource → PDP trả DENY ✓.
4. Publish → active ngay.

**Flow C — User bị denied action, xem lý do**
1. User click action → 403 modal "Không có quyền".
2. Banner "Why was I denied?" → show policy name + applied condition + suggest contact manager.

**Flow D — Manager investigate permission drift**
1. Compliance → "Permission drift detection".
2. System so sánh role permissions tuần này vs 30d trước → flag role có > 5 permission mới.
3. Manager review → accept hoặc rollback.

**Edge cases:**
- Delegation + role expiry overlap → lấy cái stricter.
- PDP timeout → fail-secure DENY + alert ops.
- Invalidate cache lag → user thấy "quyền hiện tại không đồng bộ, thử lại sau 15s" hiếm khi xảy ra.
- Compound role conflict (role A allow, role B deny) → DENY_OVERRIDES thắng.

### 3. 🖥 UX/UI Design

**RBAC Management page** (`/p2/authz/rbac/roles`)
- Tabs: System roles · Custom roles · Permissions catalog · Assignments.
- System roles table read-only (seeded).
- Custom roles table CRUD.
- Permissions catalog filter by resource/action.
- Assignments: user × role × expiry; bulk assign.

**Permission matrix view**
- Grid user × permission (scroll horizontal).
- Cell color xanh nếu có quyền, trắng nếu không.
- Search/filter user + permission.
- Export PDF cho SOC 2.

**Policy Builder** (`/p2/authz/abac/builder`)
- Split view: Visual rule builder (left) · DSL preview (right, auto-sync).
- Visual: drag block "Subject attribute" / "Resource attribute" / "Environment" / "Operator" → drop vào rule canvas.
- Top toolbar: Simulate · Test · Publish · Save draft.
- Right panel: Policy metadata (name, effect, priority, combining).

**Policy Simulation modal**
- Form điền subject/resource/action/environment sample.
- Submit → PDP trả decision + reason path.
- So sánh với expected.

**Decision Audit table** (`/p2/authz/audit/decisions`)
- Filter: actor, resource, decision (ALLOW/DENY), date range.
- Row detail: show full attributes snapshot + matched policies.
- "Why was I denied?" link cho user view own decisions.

**States:**
- **Empty custom roles:** "Chưa có role tùy chỉnh. Dùng system role hoặc clone để bắt đầu."
- **Policy draft:** banner "DRAFT — chưa áp dụng. Publish để active."
- **Policy over-broad:** warning "Policy này ảnh hưởng 80% user. Review kỹ."
- **Decision DENY:** modal user-facing "Không có quyền vì: [policy name]. Liên hệ manager."

### 4. 🔐 Security & Authorization

| Action | Role |
|---|---|
| View roles/permissions catalog | All authed |
| Assign/revoke role | `MANAGER` + (ABAC: cannot self-upgrade) |
| Create custom role | `MANAGER` |
| Create ABAC policy | `MANAGER` + MFA + policy doesn't conflict với built-in |
| Simulate policy | `MANAGER`, `ANALYST` |
| View decision audit | `MANAGER`, `OPERATOR` (own scope) |
| Compliance reports | `MANAGER` |

**Policy precedence:** Built-in > Custom enterprise > Inherited from higher tier.

**Audit:** `ROLE_ASSIGNED/REVOKED`, `CUSTOM_ROLE_CREATED/UPDATED`, `ABAC_POLICY_CREATED/PUBLISHED/ROLLED_BACK`, `DELEGATION_GRANTED/REVOKED`, `DECISION_AUDITED` (sampled).

### 5. 🗄 Data Model

- `permissions` — catalog atomic: `{ id, resource, action, description }`.
- `roles` — `{ id, enterprise_id nullable (null = system), name, display_name, is_system, created_by, created_at }`.
- `role_permissions` — junction `{ role_id, permission_id }` (AP-1).
- `user_role_assignments` — `{ user_id, role_id, scope_enterprise_id, expires_at, granted_by, granted_at }`.
- `abac_policies` — `{ id, enterprise_id, name, effect, priority, dsl, ast_json, status, version, created_by, published_at }`.
- `abac_policy_versions` — append-only versioning.
- `delegations` — `{ id, delegator, delegatee, scope, reason, expires_at, revoked_at }`.
- `authorization_decisions` — PARTITIONED monthly `{ id, actor_id, resource, action, decision, applied_policies, attributes_snapshot, ts }`.

### 6. ⚙️ Backend Behavior

**APIs (abridged):**
- `GET /api/v1/enterprise/authz/permissions` · `/roles` · `/policies`.
- `POST /api/v1/enterprise/authz/roles` (custom) · `PATCH :id` · `DELETE :id`.
- `POST /api/v1/enterprise/authz/users/:id/roles` `{ role_id, expires_at? }` · `DELETE`.
- `POST /api/v1/enterprise/authz/policies` · `POST :id/publish` · `POST :id/rollback/:ver` · `POST :id/simulate`.
- `GET /api/v1/enterprise/authz/decisions?user_id=&resource=&decision=`.
- `GET /api/v1/enterprise/authz/compliance/role-matrix`.
- `POST /api/v1/enterprise/authz/delegations` (Phase 3).

**Internal PDP API (fast path):**
- `POST /internal/pdp/check` `{ subject, resource, action, environment }` → `{ decision, reason, applied_policies }` · sub-10ms target.

**Background jobs:**
- Cache invalidation consumer (Kafka `authz.role.updated`).
- Delegation expiry (daily).
- Decision log archiver (monthly partition rotate).
- Drift detector (weekly, analyze role change pattern).

**Validation:**
- DSL parser + AST compiler trước save.
- Max 20 custom roles per enterprise (ENT BASIC).
- Policy priority unique within enterprise scope.
- Delegation chain depth ≤ 1 (no recursive).

### 7. 📊 Metrics & Observability

- `pdp.latency_p99` — SLO < 20ms hybrid.
- `pdp.decision_count` by decision type.
- `pdp.cache_hit_rate` — target > 95%.
- `pdp.fail_secure_triggered` — alert nếu > 0.
- `authz.custom_role_count` per enterprise.
- `authz.policy_coverage` — % resource có policy.

**Alerts:**
- `CRITICAL` — PDP p99 > 100ms (performance degradation).
- `HIGH` — Fail-secure triggered (PDP down).
- `HIGH` — Cross-tenant access attempt (security).
- `MEDIUM` — Drift detected trong role.

**Dashboard:**
- PDP latency histogram.
- Decision stream (ALLOW/DENY over time).
- Top denied actions (often indicates missing permission / over-restricted).
- Policy fire frequency.

---

## 2.1 Organization Branding & Customization

### 1. 🧩 Functional Breakdown

- Đặt tên tổ chức
- Upload logo / avatar
- Chọn màu primary / secondary / accent
- Chọn theme sáng/tối
- Preview trước khi áp dụng
- Custom subdomain (Phase 2)
- Custom email template branding
- Custom PDF report header branding

**Dependencies:** 2.2 Onboarding (initial setup), 2.0 Auth (login page branding), 2.13 Reports (PDF branding), email template service.

### 2. 🧭 User Flow

**Flow A — Setup branding ban đầu (lần đầu login Manager)**
1. Sau activation → Welcome tour → step "Tùy chỉnh thương hiệu".
2. Upload logo (drag-drop) → crop square → apply.
3. Color picker: primary (auto-extract từ logo) + secondary + accent.
4. Preview dashboard live với brand → "Áp dụng".
5. Email/PDF template auto-branded.

**Flow B — Update branding (định kỳ rebrand)**
1. Admin → Branding → change logo/color.
2. Preview + apply. Notify all active users qua banner "Branding đã cập nhật".

**Edge cases:**
- Logo too large (>2MB) → auto-resize.
- Color contrast < WCAG AA → warning "Màu này khó đọc trên nền tối, confirm?".
- Subdomain conflict → suggest alternatives.

### 3. 🖥 UX/UI Design

**Branding page** (`/p2/branding`)
- Left: editor form (logo, colors, theme, subdomain).
- Right: live preview với dashboard mini + email mini + PDF header mini.
- Apply button sticky bottom.

**Color picker**
- 3 picker (primary/secondary/accent) + "Auto-extract từ logo" button.
- Live contrast ratio display + WCAG compliance badge.

**States:** Loading (upload) / Preview (dirty) / Applied (saved).

### 4. 🔐 Security & Authorization

- **MANAGER** only. Destructive (major rebrand) — no MFA (low risk).
- Audit: `BRANDING_UPDATED` với diff.

### 5. 🗄 Data Model

- `organization_branding` — `{ enterprise_id PK, name, logo_url, primary_color, secondary_color, accent_color, theme, subdomain, email_template_id, pdf_template_id, updated_at, updated_by }`.

### 6. ⚙️ Backend Behavior

- `GET/PUT /api/v1/enterprise/branding`.
- `POST /api/v1/enterprise/branding/logo` — S3 upload + CDN invalidate.
- `POST /api/v1/enterprise/branding/subdomain` — Phase 2, CNAME + cert.

Validation: color hex format, logo ≤ 2MB PNG/JPG/SVG, subdomain DNS-valid.

### 7. 📊 Metrics

- `branding.customized_rate` per tier.
- `branding.subdomain_adopted` (Phase 2).

---

## 2.2 Onboarding + Pilot Flow

### 1. 🧩 Functional Breakdown

- Nhập private key (auto-format, validate, rate-limit 5 lần/phút)
- Điền thông tin công ty (tên, industry, timezone)
- Upload logo
- Chọn industry (RETAIL/FINANCE/LOGISTICS/F&B/EDUCATION/…)
- Mời thành viên đầu tiên (skip-able)
- Pilot countdown D25 notification
- Pilot countdown D30 upgrade prompt
- 1-click upgrade với data migrate seamless

**Dependencies:** 1.2 Private Key (verify), 1.1 Workspace (create), 2.1 Branding (setup), 2.4 Users (first invite), 1.5 Pilot Conversion (D25/D30 triggers).

### 2. 🧭 User Flow

**Flow A — Onboarding lần đầu với private key**
1. User được phát key KAORI-XXXX → mở `/p2/onboarding`.
2. Step 1: Nhập key → auto-format + validate hash với rate-limit.
3. Step 2: Thông tin công ty (tên, industry, timezone, primary contact).
4. Step 3: Upload logo (optional, có default).
5. Step 4: Mời thành viên đầu tiên (skip-able).
6. Step 5: Welcome + tour → redirect dashboard.

**Flow B — Pilot countdown**
- D25: Email nhắc + banner.
- D30: Modal upgrade prompt + email.
- D+3 no action: workspace SUSPENDED (login blocked).

**Flow C — 1-click upgrade từ pilot**
1. Click "Nâng cấp" từ banner.
2. Modal compare plans → chọn ENT BASIC/MAX.
3. Billing cycle + payment method → confirm.
4. Data migrate seamless (same workspace, plan change).

**Edge cases:**
- Key invalid → error + rate-limit counter.
- Key already used → message "Key đã kích hoạt trước đó. Contact sales."
- User cancel mid-wizard → autosave, resume khi quay lại.
- Pilot extend request → contact primary contact Kaori để approve manual.

### 3. 🖥 UX/UI Design

**Onboarding wizard** (`/p2/onboarding`)
- 5-step stepper sticky top.
- Each step full-screen với illustration + form.
- Back/Next với keyboard shortcut.
- Progress saved in localStorage.

**Key input screen**
- Large input centered với auto-format X-X-X-X.
- Attempt counter hiển thị "Còn 4/5 lần thử" khi fail.
- After success: checkmark + proceed button.

**Pilot banner** (countdown D25/D30)
- Top banner persistent: "Còn 5 ngày pilot. Nâng cấp ngay để không mất data." + CTA.

**States:**
- **Key validating:** spinner inline.
- **Key locked (rate limit):** countdown "Thử lại sau 5 phút."
- **Pilot D-0:** modal block, force action upgrade/extend.
- **Upgrade success:** confetti + flash "Workspace đã chuyển ENT MAX. Chào mừng!"

### 4. 🔐 Security & Authorization

- Onboarding: public (key acts as auth).
- Upgrade flow: `MANAGER` của workspace hoặc sign-up-in-flow primary contact.
- Audit: `ONBOARDED`, `PILOT_EXTENDED`, `UPGRADED`.

### 5. 🗄 Data Model

- `onboarding_sessions` (optional staging) — `{ id, key_hash, company_info jsonb, step_completed int, created_at, completed_at }`.
- Actual persist → `workspaces` + `enterprise_users` + `enterprise_user_invites`.

### 6. ⚙️ Backend Behavior

- `POST /api/v1/enterprise/onboarding/validate-key` → cross-call P1 1.2 key verify.
- `POST /api/v1/enterprise/onboarding/company` · `logo` · `industry` · `invite`.
- `POST /api/v1/enterprise/onboarding/complete` — finalize + create workspace + enterprise_user manager.
- `POST /api/v1/enterprise/onboarding/upgrade` — plan change wizard.

Cron: D25/D30 triggers (shared với 1.5).

Validation: industry enum, timezone IANA, email valid, phone VN regex.

### 7. 📊 Metrics

- `onboarding.completion_rate` (step → step funnel) — target > 85%.
- `onboarding.time_to_complete_median`.
- `pilot.conversion_rate` (cross với 1.5).
- `pilot.upgrade_1click_success_rate`.

---

## 2.3 Enterprise Dashboard

### 1. 🧩 Functional Breakdown

- Widget KPI chính theo ngành (tùy chỉnh)
- Widget "Doanh thu đang được bảo vệ"
- Widget HIGH risk count
- Widget AI decisions today
- Quota gauge "X/Y khách được phát hiện"
- Alert list real-time
- Quick link → Data Pipeline Wizard
- Auto-refresh 60s
- Mobile responsive (tablet)
- Customize widget layout (drag-drop)

**Dependencies:** 2.8 Analysis (KPI data), 2.11 Risk, 2.15 AI Decision Log, 2.18 Alert, 2.19 Quota, 2.6 Pipeline Wizard.

### 2. 🧭 User Flow

**Flow A — Morning dashboard check (Manager)**
1. Login → landing `/p2/dashboard`.
2. Scan KPI row (headline numbers + trend arrow).
3. Check Alert widget (high/critical).
4. Drill-down KPI click → open Analysis.

**Flow B — Operator triage alerts**
1. Dashboard → Alert widget.
2. Click critical alert → redirect to affected pipeline/risk.

**Flow C — Customize layout**
1. Button "Tùy chỉnh" → drag-drop mode.
2. Add/remove/resize widgets.
3. Save preset.

**Edge cases:**
- Pilot workspace chưa có data → empty state với CTA "Bắt đầu với Pipeline Wizard".
- Quota exceeded → banner đỏ + nút upgrade.
- Industry-specific KPI chưa config → default set generic.

### 3. 🖥 UX/UI Design

**Dashboard layout** (`/p2/dashboard`)
- Top KPI row (4 cards, responsive).
- Middle: Chart widgets (trend, risk radar).
- Bottom: Alert feed + Quick actions + Recent insights.
- Customize button top-right.

**KPI card variants**
- Number + delta vs period.
- Number + mini sparkline.
- Gauge (quota, target vs actual).
- Progress ring.

**Alert widget**
- Severity-grouped list.
- WebSocket realtime update.
- Click → context drawer hoặc deep-link.

**States:**
- **Empty (pilot first-day):** illustration "Chào mừng! Bắt đầu bằng cách tải file data đầu tiên." + CTA Pipeline Wizard.
- **Quota critical:** banner đỏ sticky + block create new.
- **Loading:** skeleton.

### 4. 🔐 Security & Authorization

| Widget | Roles visible |
|---|---|
| KPI (revenue, risk, decisions) | All authed |
| Billing/Quota | MANAGER, OPERATOR, ANALYST |
| Customize layout | Self |

Role-sensitive: VIEWER thấy KPI nhưng không thấy actions.

### 5. 🗄 Data Model

- `enterprise_dashboard_preferences` — `{ user_id, layout jsonb, pinned_widgets, refresh_interval, hidden }`.
- Read-only aggregates từ analysis_runs, risks, ai_decisions, alerts.

### 6. ⚙️ Backend Behavior

- `GET /api/v1/enterprise/dashboard/kpis?industry=&user_id=`.
- `GET /api/v1/enterprise/dashboard/alerts?limit=20`.
- `GET/PUT /api/v1/enterprise/dashboard/preferences`.
- WebSocket `/ws/enterprise/dashboard/alerts`.

Cron: KPI aggregator mỗi 5 phút.

### 7. 📊 Metrics

- `dashboard.load_latency_p95` — target < 2s.
- `dashboard.widget_customization_rate`.
- `dashboard.alert_ack_latency_median` (UX responsiveness).

---

## 2.4 User & Role Management

### 1. 🧩 Functional Breakdown

- Danh sách members
- Mời member qua email
- Multi-role per user (AP-5 compound PK)
- Gán role MANAGER / OPERATOR / ANALYST / VIEWER
- Deactivate member
- Resend invite
- Đổi role
- Enforce ≥1 MANAGER active

**Dependencies:** 2.0 Auth (invite flow), 2.0a Authz (role assignment), 2.1 Branding (email template).

### 2. 🧭 User Flow

**Flow A — Invite member mới**
1. Manager → Users → "Mời member".
2. Form: email, name, role (multi-select), optional initial pipeline access.
3. Preview email → Send.
4. User nhận email → activate flow 2.0.

**Flow B — Đổi role**
1. Click user row → detail drawer.
2. "Đổi role" → dropdown + diff permission card.
3. Confirm → update + cache invalidate + email user "Role đã đổi".

**Flow C — Deactivate**
1. Row action "Deactivate".
2. Impact modal: số pipeline owned, reports authored, delegations active.
3. Confirm reason → status INACTIVE + force logout + transfer owned resources tới manager.

**Edge cases:**
- Deactivate MANAGER duy nhất → block + message "Mời/promote thêm manager trước".
- Bulk invite 50 emails → preview all + send queued với progress.
- Resend invite > 5 lần/ngày → rate-limit.

### 3. 🖥 UX/UI Design

**Users page** (`/p2/users`)
- Table: Avatar · Name · Email · Roles (chip list) · Status · Last login · Menu.
- Bulk: invite, change role, deactivate.
- FilterBar: search, role, status.

**Invite modal**
- Multi-email input (paste CSV hoặc line-by-line).
- Role picker multi-select.
- Email preview (branded từ 2.1).
- Send queue progress nếu > 10 emails.

**User detail drawer**
- Tabs: Profile · Roles & Permissions · Activity · Delegations · Access history.

**States:**
- **Empty:** "Chưa có member. Mời đồng nghiệp đầu tiên."
- **Pending invite:** row vàng + countdown "Hết hạn sau 48h".
- **MANAGER floor warning:** banner nếu sắp deactivate cuối.

### 4. 🔐 Security & Authorization

- Invite / role change / deactivate: **MANAGER**.
- View list + self profile: all.
- Enforce: ≥ 1 MANAGER active, no self-role change up.

Audit: `USER_INVITED/ACTIVATED/DEACTIVATED`, `ROLE_ASSIGNED/REVOKED`.

### 5. 🗄 Data Model

Reuse 2.0a: `user_role_assignments` compound PK.
Plus `enterprise_user_invites` (shared với 2.0).

### 6. ⚙️ Backend Behavior

- `GET /api/v1/enterprise/users?role=&status=`.
- `POST /api/v1/enterprise/users/invite` bulk.
- `PATCH /api/v1/enterprise/users/:id/roles`.
- `POST /api/v1/enterprise/users/:id/deactivate` `{ reason, transfer_to }`.
- `POST /api/v1/enterprise/users/:id/resend-invite`.

Background: expire invites, guardrail MANAGER floor.

### 7. 📊 Metrics

- `users.active_count` by role.
- `users.invite_acceptance_rate` target > 80% trong 48h.
- `users.role_change_frequency`.
- `users.manager_below_1_alerts` — CRITICAL.

---

## 2.5 Data Architecture — Medallion (Bronze / Silver / Gold)

### 1. 🧩 Functional Breakdown

**Sub-module A — Bronze Layer (Raw Data, 2.5.1)**
- Ingestion từ file upload (CSV/Excel/JSON/Parquet)
- Ingestion từ data source connect (DB/API/CRM/ERP)
- Streaming ingestion (webhook/Kafka) — Phase 2
- Lưu raw data as-is (no transformation)
- Truncate & Insert load method
- Metadata source (source_name, ingested_at, file_name)
- Data lineage tracking
- History ingestion
- Rollback ingestion (restore previous snapshot)
- Retention policy per tenant (default 90 ngày)

**Sub-module B — Silver Layer (Clean & Standardized, 2.5.2)**
- Data Cleaning (dedup, trim, null handling)
- Data Standardization (date format, case, encoding)
- Data Normalization (unit conversion, category mapping)
- Derived Columns (age from DOB, full_name, ...)
- Data Enrichment (from external / reference)
- Schema validation
- Before/After preview
- Step_log append-only
- Quality score

**Sub-module C — Gold Layer (Business-Ready, 2.5.3)**
- Data Integration (join Silver → dim/fact)
- Data Aggregation (SUM/AVG/COUNT)
- Business Logic & Rules (custom KPI)
- Star Schema modeling
- Aggregated Objects (daily/weekly/monthly)
- Flat Tables (denorm cho report)
- Materialized Views
- Version business rules

**Dependencies:**
- 2.6 Pipeline Wizard (drives Bronze → Silver → Gold transition).
- 2.7 Auto DB Design (suggests Gold schema).
- 2.8 Analysis (reads Gold).
- 2.21 Knowledge Graph (nodes/edges auto-built).
- 5.7 Shared Medallion engine (storage infra).

### 2. 🧭 User Flow

**Flow A — First data ingestion**
1. User qua Pipeline Wizard Step 1 → upload CSV.
2. System persists raw Bronze với metadata.
3. Wizard proceed to Silver (Step 2-3 clean).
4. Wizard proceed to Gold (Step 4-5 aggregate + insight).
5. User có thể xem từng layer sau đó qua Data Explorer.

**Flow B — Rollback ingestion (mistakenly uploaded wrong data)**
1. Data → Bronze History.
2. Select bad ingestion run.
3. "Rollback to previous snapshot" → restore pre-upload state.
4. Downstream pipelines auto-invalidate + rebuild.

**Flow C — Update Silver cleaning rule**
1. Data → Silver → pipeline view.
2. Toggle/add cleaning rule.
3. Re-run pipeline with new rule.
4. Quality score update.

**Edge cases:**
- Bronze file corrupt mid-upload → retry with resume.
- Silver transformation fails > 30% rows → block + prompt user review rules.
- Gold materialized view refresh lag → banner "Data updated 15 min ago."
- Retention policy expire → notify user 7d before purge.

### 3. 🖥 UX/UI Design

**Data Explorer** (`/p2/data`)
- Left sidebar: tree Bronze → Silver → Gold với dataset counts.
- Main: table list + filter + search.
- Click dataset → detail with schema + sample 10 rows + lineage badge.

**Bronze page** (`/p2/data/bronze`)
- Table: dataset · source · rows · ingested_at · status · actions.
- Actions: View sample · View lineage · Rollback · Delete (with 30d grace).

**Silver page** (`/p2/data/silver`)
- Table: dataset · derived from Bronze · quality score · last refreshed · rules applied count.
- Drawer: Step_log timeline with Before/After diff per step.

**Gold page** (`/p2/data/gold`)
- Tabs: Dimensions · Facts · Aggregates · Business Rules · Materialized Views.
- Canvas view: Star schema visualization (optional Phase 2).

**Sample data viewer**
- Table 10 rows với column profile (type, null rate, unique count).
- Histogram per column (numeric), value count (categorical).

**Lineage badge**
- Small chip showing "← 2 Bronze → 1 Silver → 3 Gold" với click deep-link tới KG view (2.21).

**States:**
- **Empty Bronze:** "Chưa có data. Bắt đầu với Pipeline Wizard."
- **Silver low quality:** banner "Quality score 0.52 — cần thêm cleaning rules."
- **Gold stale:** chip "Refreshed 2h ago. Click to refresh now."

### 4. 🔐 Security & Authorization

| Action | Role |
|---|---|
| View Bronze/Silver/Gold | All authed (scope-aware) |
| Delete Bronze | MANAGER + Blast Radius check |
| Modify Silver rules | MANAGER, ANALYST |
| Create Gold (business rule) | MANAGER, ANALYST |
| Rollback ingestion | MANAGER + MFA |

**PII:** ANALYST có thể thấy Silver/Gold nhưng cột PII được masked theo ABAC policy (xem 2.0a).

Audit: `BRONZE_INGESTED/ROLLBACK`, `SILVER_RULE_APPLIED`, `GOLD_RULE_CREATED/UPDATED`, `DATASET_DELETED`.

### 5. 🗄 Data Model

- `bronze_datasets` — `{ id, enterprise_id, source_type, source_name, file_name, row_count, ingested_at, ingested_by, checksum, status, retention_expire_at }`.
- `silver_datasets` — `{ id, bronze_dataset_id FK, pipeline_id, quality_score, row_count, created_at, updated_at, schema_json }`.
- `silver_transformation_steps` — append-only `{ id, silver_id, step_order, rule_type, rule_config, rows_affected, quality_delta, applied_at }`.
- `gold_datasets` — `{ id, enterprise_id, name, type (FLAT/DIM/FACT/AGG/MV), schema_json, refreshed_at, version, business_rules jsonb }`.
- `gold_business_rules` — versioned `{ id, gold_id, rule_dsl, description, version, published_by, published_at }`.

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/enterprise/data/bronze?source_type=` · `/silver` · `/gold`.
- `GET /api/v1/enterprise/data/:layer/:id/sample?rows=10`.
- `POST /api/v1/enterprise/data/bronze/upload` (multipart).
- `POST /api/v1/enterprise/data/bronze/connect` (DB/API/CRM).
- `POST /api/v1/enterprise/data/bronze/:id/rollback`.
- `POST /api/v1/enterprise/data/silver/:id/apply-rule`.
- `POST /api/v1/enterprise/data/gold` create (MANAGER, ANALYST).
- `POST /api/v1/enterprise/data/gold/:id/refresh`.

**Background jobs:**
- `bronze_retention_purge` — daily, hard-delete Bronze > retention days (export snapshot to cold storage before).
- `silver_quality_rescorer` — on rule change.
- `gold_mv_refresher` — scheduled per-MV (hourly/daily/weekly).
- `lineage_updater` — on any layer change, update Knowledge Graph.

**Validation:**
- File size ≤ 50MB (Bronze upload); larger → streaming API.
- Schema validation at Silver write.
- Business rule DSL parse trước publish Gold.

### 7. 📊 Metrics & Observability

- `data.bronze.ingested_per_day` · `data.silver.quality_score_avg` · `data.gold.refresh_latency`.
- `data.pipeline.end_to_end_latency_p95`.
- Alerts:
  - `HIGH` — Silver quality < 0.6 consistently (rules insufficient).
  - `MEDIUM` — Gold MV refresh fail.
  - `INFO` — Bronze retention auto-purge.

---

## 2.6 Data Pipeline Wizard — 5 Bước No-code

### 1. 🧩 Functional Breakdown

**Sub-module A — Step 1: Upload (2.6.1)** (11 leaves)
- Upload CSV/Excel/JSON/Parquet
- Drag-drop, progress bar
- Connect data source
- Template catalog (industry-specific)
- Pipeline naming, 10-row preview, stepper indicator

**Sub-module B — Step 2: Columns (2.6.2)** (11 leaves)
- Auto schema detection, data type, null_rate, sample values
- User vs required columns mapping (drag-drop)
- Quality gauge, warnings (null > 30%, quality < 0.6)
- Required columns validation
- Skip extra columns
- Type conversion suggestions

**Sub-module C — Step 3: Clean (2.6.3)** (19 leaves)
- AI suggested cleaning rules
- Toggle per rule
- Rule types: dedup, fillna, trim, date format, case, outliers (IQR/Z-score), email/phone validate, derive, enrich
- Rows affected per rule, quality delta
- Before/After preview 20 rows
- Explain rule button
- Apply all / Undo / Step_log

**Sub-module D — Step 4: Analyze (2.6.4)** (7 leaves)
- Chọn tier (Basic/Intermediate/Advanced)
- Chọn framework (SWOT/6W2H/Fishbone/MoM)
- Chọn external AI provider
- Config form auto-generate
- Run + progress + summary stats

**Sub-module E — Step 5: Results (2.6.5)** (10 leaves)
- 4-panel charts
- KPI widget theo analysis type
- Insight panel (What/Why/What-to-do)
- Recommended actions
- Filter/search result
- Export PDF/CSV/Excel/chart image
- Share link (có quyền)
- Save as template

**Dependencies:**
- 2.5 Medallion (output Bronze→Silver→Gold).
- 2.8 Analysis (Step 4 engine).
- 2.9 Frameworks (Step 4 framework).
- 2.10 Insights (Step 5 insight engine).
- 2.14 Charts (Step 5 visualization).
- 2.13 Reports (Step 5 export).
- Internal LLM gateway (rule suggestions, explain).

### 2. 🧭 User Flow

**Flow A — Happy path (Retail user, first pipeline)**
1. Dashboard → "Tạo pipeline mới".
2. Step 1: Upload `customers.csv` (30k rows). Preview 10 dòng. Name "Customer Q4".
3. Step 2: System detect 12 columns, show mapping vs Retail template. Drag customer_id → id. Quality gauge 0.85 ✓.
4. Step 3: AI suggest 6 rules (dedup, trim, fix dates, validate email). User toggle 5/6. Apply → 1240 rows affected. New quality 0.94.
5. Step 4: Chọn Basic analysis + SWOT framework + Internal LLM.
6. Step 5: Dashboard 4 charts + Insight "67% khách không mua lại trong 90 ngày — do gián đoạn seasonal Q3". Recommended action: "Chạy chiến dịch win-back." Export PDF.

**Flow B — Complex pipeline với DB connector**
1. Step 1: Connect PostgreSQL existing → select table `orders`.
2. Step 2-3 skip (data đã chuẩn).
3. Step 4: Advanced analysis (XGBoost churn prediction).
4. Step 5: Predictions + SHAP explanation + action list per customer.

**Flow C — Re-run pipeline với template saved**
1. Step 1: chọn template "Churn Monthly" saved từ lần trước.
2. Auto-config Step 2-4.
3. Upload new month data → run → results.

**Edge cases:**
- Upload file > 50MB → suggest streaming or DB connect.
- Schema changed mid-month (new column) → warning Step 2, prompt user review.
- AI rule suggestion timeout → show manual rule library fallback.
- Step 4 analysis run > 10 phút → show progress + allow close tab (email notify when done).
- LLM provider quota exceeded → fallback to internal Qwen.

### 3. 🖥 UX/UI Design

**Wizard shell** (`/p2/pipelines/new/step-:n`)
- Sticky stepper 1●○○○○ trên đầu.
- Content card fluid height.
- Footer Back/Next với enable state valid.
- Save-as-draft button top-right.

**Step 1 Upload**
- Large drop zone với icon + text "Kéo thả file hoặc click để chọn".
- Alt option: "Kết nối data source" button.
- Alt option: "Chọn từ template".
- Preview panel right side với 10 first rows after upload.
- Pipeline name input.

**Step 2 Columns**
- Side-by-side: Your columns (left) ↔ Template required (right).
- Drag-drop mapping with visual lines.
- Quality gauge top-right.
- Warning list với icon color-coded.
- Table per column với type/null_rate/sample/actions.

**Step 3 Clean**
- Rules list với toggle switch, expanded detail on click.
- Rule detail: description, rows affected preview, explain button.
- Before/After preview panel bottom with tab switcher.
- Apply all + Undo buttons.

**Step 4 Analyze**
- Radio tier: Basic · Intermediate · Advanced (với description + badge tier).
- Framework cards: SWOT · 6W2H · Fishbone · MoM (chọn 0-N).
- Provider selector: Internal Qwen (default) · External (OpenAI/Claude/Gemini).
- Privacy toggle banner nếu chọn external.
- Config form adapt theo tier/framework.
- Run button prominent.

**Step 5 Results**
- Dashboard grid 2×2 charts (chọn từ Chart Library).
- KPI row top.
- Insight card 3-panel (What/Why/What-to-do).
- Recommended actions list với CTA per action.
- Export dropdown top-right.
- Share link button.

**States:**
- **Empty Step 1:** illustration "Kéo file CSV/Excel vào đây".
- **Uploading:** progress bar + pause/cancel.
- **Step 2 warning:** "3 cột thiếu quan trọng. Map hoặc bỏ qua?"
- **Step 3 quality low:** "Quality còn 0.52. Áp thêm rule hoặc skip?"
- **Step 4 running:** progress bar với ETA.
- **Step 5 loading:** shimmer charts.
- **Error mid-pipeline:** banner + save partial + retry from step.

### 4. 🔐 Security & Authorization

| Step | Role |
|---|---|
| Upload (Bronze) | MANAGER, OPERATOR, ANALYST |
| Column mapping | Same |
| Clean rules | Same |
| Analysis | Same |
| Save template | MANAGER, ANALYST |
| Share link | MANAGER |
| Advanced (external AI) | MANAGER approve + privacy ABAC check |

PII sensitive columns: auto-masked cho ANALYST/OPERATOR via ABAC.

Audit: `PIPELINE_STARTED/COMPLETED/FAILED`, `PIPELINE_TEMPLATE_SAVED`, `EXPORT_GENERATED`, `SHARE_LINK_CREATED`.

### 5. 🗄 Data Model

- `pipeline_configs` — `{ id, enterprise_id, name, template_id nullable, config_json, created_by, created_at }`.
- `pipeline_runs` — `{ id, config_id, status, started_at, completed_at, step_progress, bronze_id, silver_id, gold_id, result_summary jsonb }`.
- `pipeline_templates` — `{ id, enterprise_id nullable (null=global), name, industry, config_json, created_by, shared }`.
- `pipeline_step_logs` — append-only per step.

### 6. ⚙️ Backend Behavior

**APIs:**
- `POST /api/v1/enterprise/pipelines/new` — draft config.
- `POST /api/v1/enterprise/pipelines/:id/step/:n` — each step commit.
- `POST /api/v1/enterprise/pipelines/:id/run` — submit full run.
- `GET /api/v1/enterprise/pipelines/:id/run/:run_id/progress`.
- `GET /api/v1/enterprise/pipelines/:id/run/:run_id/result`.
- `POST /api/v1/enterprise/pipelines/templates` (save).

**Background jobs:**
- `pipeline_runner` queue consumer — orchestrate Bronze ingest → Silver transform → Gold materialize → Analysis trigger.
- Cancellable; progress emit via SSE.

**Validation:**
- Schema required fields present Step 2.
- Quality threshold gate Step 3 → 4 (warn but allow force).
- Quota check (pipeline runs per month).

### 7. 📊 Metrics

- `pipeline.completion_rate` by step — drop-off analysis.
- `pipeline.avg_time_per_step`.
- `pipeline.run_success_rate` per tier.
- `pipeline.template_reuse_count`.

---

## 2.7 Auto Database Design

### 1. 🧩 Functional Breakdown

- Phân tích pattern từ pipelines đã chạy
- Đề xuất schema tối ưu (3NF / star schema)
- Auto-generate CREATE TABLE scripts
- Auto-generate index suggestions
- Auto-generate ERD
- Đề xuất quy trình quản lý data (workflow)
- Đề xuất quy trình nhập liệu (form structure, validation)
- Tạo data entry form tự động
- Save workflow template
- Auto-classify Bronze/Silver/Gold khi upload theo template
- Đánh giá quality improvement theo thời gian
- Version control schema (migration scripts)

**Dependencies:** 2.5 Medallion (pattern source), 2.6 Pipeline (data source), 2.21 Knowledge Graph (impact), 2.22 Blast Radius (change check), internal LLM (suggestions).

### 2. 🧭 User Flow

**Flow A — AI đề xuất schema sau 3 pipelines**
1. Hệ thống detect user có 3+ pipelines cùng domain (customer data) → banner "AI đã đề xuất schema tối ưu cho customer".
2. User click → Auto DB Design wizard.
3. Review suggested schema (tables + columns + relationships) + ERD preview.
4. Accept → generate CREATE TABLE + migration + workflow template + data entry form.
5. Save template. Next upload theo template → auto-classify Bronze/Silver/Gold.

**Flow B — Manual request**
1. Data → Auto DB Design → "Request analysis".
2. Select datasets to analyze.
3. LLM generate suggestion → review → accept/reject/modify.

**Flow C — Quality improvement tracking**
1. Data → Auto DB → Quality Trend.
2. Line chart quality_score over time.
3. Drill-down issues + recommendations.

**Edge cases:**
- < 3 pipelines → Auto DB unavailable, show "Cần thêm data để AI đề xuất".
- Schema conflict với existing → offer merge strategy.
- Migration script dangerous (drop column with data) → Blast Radius required.

### 3. 🖥 UX/UI Design

**Auto DB page** (`/p2/auto-db`)
- Tabs: Suggestions · Schemas · Forms · Quality Trend · Migrations.

**Schema suggestion wizard**
- Step 1: Review tables (list với description + estimated rows).
- Step 2: Review relationships (ERD interactive).
- Step 3: Review indexes.
- Step 4: Review workflow + form structure.
- Step 5: Accept + customize.

**ERD view**
- Interactive canvas (zoom/pan) với tables as boxes, relations as lines.
- Click table → detail panel.
- Export PNG/SVG/PDF.

**Form generator preview**
- Show rendered React form từ schema.
- Edit field labels, help text inline.

**Quality Trend**
- Multi-line chart quality per dataset over time.
- Annotation markers khi có rule change.

**States:**
- **Empty (< 3 pipelines):** guidance "Chạy thêm 2 pipeline nữa để AI đủ data phân tích."
- **Suggestion ready:** banner highlight + CTA.
- **Migration pending approval:** queue tab với approval workflow.

### 4. 🔐 Security & Authorization

- Accept schema suggestion: **MANAGER** + Blast Radius check.
- Generate migration: **MANAGER** + 2nd approval nếu CRITICAL.
- Deploy migration: **MANAGER** + MFA.

Audit: `AUTO_SCHEMA_SUGGESTED/ACCEPTED`, `MIGRATION_GENERATED/APPLIED/ROLLED_BACK`.

### 5. 🗄 Data Model

- `auto_schema_suggestions` — `{ id, enterprise_id, domain, schema_json, rationale, score, status, created_at, accepted_at }`.
- `schema_migrations` — `{ id, schema_id, version, ddl_script, status, applied_at }`.
- `workflow_templates` — derived from schema.
- `data_entry_forms` — generated form config.

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/enterprise/auto-db/suggestions`.
- `POST /api/v1/enterprise/auto-db/suggestions/:id/accept`.
- `GET /api/v1/enterprise/auto-db/schemas/:id/erd`.
- `POST /api/v1/enterprise/auto-db/migrations/:id/apply`.
- `POST /api/v1/enterprise/auto-db/migrations/:id/rollback`.

**Background jobs:**
- `auto_schema_analyzer` weekly — scan pipelines, LLM suggest.
- `quality_trend_computer` daily.

Validation: DDL syntax, dry-run migration, Blast Radius clearance.

### 7. 📊 Metrics

- `auto_db.suggestion_accept_rate`.
- `auto_db.migration_success_rate`.
- `auto_db.quality_trend_improvement` (aggregate).

---

## 2.8 Multi-tier Data Analysis

### 1. 🧩 Functional Breakdown

**Sub-module A — Basic Analysis (2.8.1)**
- Descriptive statistics (mean/median/mode/std/range)
- Data distribution (histogram, box plot)
- Frequency count / proportion
- Top N / Bottom N
- Missing data analysis
- Correlation matrix đơn giản
- Time-series trend (line)
- Category breakdown (pie/bar)

**Sub-module B — Intermediate Analysis (2.8.2)**
- Segmentation (K-means, hierarchical clustering)
- Cohort analysis
- Funnel analysis
- RFM analysis
- A/B test statistics
- Hypothesis testing (t-test, chi-square)
- Regression (linear/logistic)
- Forecasting (ARIMA, Prophet)
- MoM / YoY comparison

**Sub-module C — Advanced Analysis (2.8.3)**
- ML models (XGBoost, RF, NN)
- Deep Learning (CNN/RNN) — Phase 2
- NLP (sentiment, topic modeling)
- Anomaly detection
- Causal inference
- Recommendation systems
- Multi-variate analysis
- Survival analysis
- Network/graph analysis — Phase 2
- External AI call (opt-in)
- Privacy toggle

**Sub-module D — Analysis Scope (2.8.4)**
- Single dataset
- Multi-dataset (join)
- Cross-pipeline
- Time-window
- A vs B comparison

**Dependencies:** 2.5 Gold (data source), 2.6 Pipeline Wizard Step 4, 2.10 Insights (output feed), 2.14 Charts (visualize), 5.5 Internal LLM + 5.6 External AI + 5.6a Guardrails.

### 2. 🧭 User Flow

**Flow A — Basic analysis (Analyst daily)**
1. Data → Analysis → "New analysis".
2. Select Gold dataset + tier Basic.
3. Choose analysis type (e.g., Top 10 customers by revenue).
4. Configure (filter by region, time).
5. Run → results with chart + table.
6. Save report or export.

**Flow B — Advanced ML (Analyst / ANALYST pro)**
1. Select tier Advanced → XGBoost churn prediction.
2. Feature selection (auto từ Gold + manual).
3. Train/test split.
4. Run → model accuracy + SHAP explanation.
5. Deploy model (optional, cross-link 3.4 Studio Phase 2).

**Flow C — Compare period A vs B**
1. Scope: A vs B.
2. Period A: 2026-01 to 2026-03; Period B: 2026-04 to 2026-06.
3. Metric: revenue growth rate.
4. Run → delta + significance test.

**Edge cases:**
- Data insufficient (<100 rows) → warn + block advanced tier.
- Advanced tier requires ANALYST+ role + quota (ENT BASIC limits).
- LLM timeout during anomaly explain → fallback to rule-based.
- External AI call with PII → auto-mask via Guardrails or block if INTERNAL_ONLY policy.

### 3. 🖥 UX/UI Design

**Analysis page** (`/p2/analysis`)
- Left: tier filter + history + saved templates.
- Right: wizard to build new analysis.

**Tier picker**
- 3 cards với description, examples, quota impact.
- Badge "Upgrade to unlock" cho tier bị lock bởi plan.

**Analysis type catalog**
- Grid cards by type: Descriptive · Distribution · Correlation · Clustering · Forecasting · ML · ...
- Filter by tier + tag (time-series, categorical, multi-variate).

**Run config form**
- Dynamic per analysis type (e.g., K-means: select k, features).
- Dataset/column picker với preview.
- Privacy toggle nếu external AI available.
- Run button + estimated time.

**Results view**
- Chart canvas (từ Chart Library 2.14).
- Metric table.
- Insight card (AI-generated description).
- Download/share/save-as-report.

**States:**
- **Running:** progress bar + cancel + ETA.
- **Error (data insufficient):** "Cần ít nhất 100 rows cho K-means với k=5."
- **LLM fallback:** banner "Dùng internal LLM do external timeout."

### 4. 🔐 Security & Authorization

| Tier | Role |
|---|---|
| Basic | All authed |
| Intermediate | ANALYST, OPERATOR, MANAGER |
| Advanced | ANALYST (+ ENT BASIC plan) |
| External AI | MANAGER approve + Guardrails PII check |

Quota enforcement: analysis runs per month per tier.

Audit: `ANALYSIS_STARTED/COMPLETED/FAILED`, `EXTERNAL_AI_USED` with provider + token count.

### 5. 🗄 Data Model

- `analysis_runs` — `{ id, enterprise_id, user_id, tier, type, scope, config_json, gold_dataset_ids jsonb, llm_provider, started_at, completed_at, status, result_json, cost_tokens }`.
- `analysis_templates` — reusable configs.
- `analysis_favorites` — per-user bookmarks.

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/enterprise/analysis/types?tier=`.
- `POST /api/v1/enterprise/analysis/runs` — submit.
- `GET /api/v1/enterprise/analysis/runs/:id`.
- `DELETE /api/v1/enterprise/analysis/runs/:id` (cancel).
- `POST /api/v1/enterprise/analysis/templates`.

**Background:**
- Python worker pool (pandas, scikit-learn, statsmodels, Prophet).
- Advanced ML: separate XGBoost/PyTorch worker.
- Result cache (identical config + data → reuse).

Validation: config schema per type, quota check, privacy policy check.

### 7. 📊 Metrics

- `analysis.runs_per_day` by tier.
- `analysis.success_rate` by type.
- `analysis.avg_duration` by tier.
- `analysis.external_ai_usage` for cost tracking.

---

## 2.9 Analysis Frameworks

### 1. 🧩 Functional Breakdown

**Sub-module A — SWOT (2.9.1)**
- 4 ô Strengths/Weaknesses/Opportunities/Threats
- AI fill per ô từ data
- User edit/add
- Export PDF/PPT

**Sub-module B — 6W Framework (2.9.2)**
- What/Where/Why/Who/When/Whom
- AI fill + user edit

**Sub-module C — 2H Framework (2.9.3)**
- How / How much

**Sub-module D — Fishbone (2.9.4)**
- Root cause analysis canvas
- 6M branches (Man/Machine/Method/Material/Measurement/Environment)
- AI suggest sub-causes
- Drag-drop edit
- Export PDF/PNG

**Sub-module E — MoM/YoY Analysis (2.9.5)**
- Month/Year/Quarter/Week over X
- Drill-down per metric
- Highlight anomalies
- Chart trend + % change

**Sub-module F — Custom Framework Builder (2.9.6)** — Phase 2
- Create N-cell framework
- Save template
- Share in org

**Dependencies:** 2.5 Gold data, 2.8 Analysis output, 2.10 Insights, Internal LLM (fill cells), 2.14 Chart Library (MoM/YoY chart).

### 2. 🧭 User Flow

**Flow A — SWOT cho business review**
1. Lab → Frameworks → "New SWOT".
2. Select data context (analysis run hoặc Gold dataset).
3. "AI fill" → 4 cells populated với citations.
4. User edit + add bullets.
5. Export PDF với branding.

**Flow B — Fishbone cho incident**
1. Frameworks → Fishbone → "Customer churn spike".
2. AI suggest sub-causes per 6M branch từ data.
3. User refine, add evidence links.
4. Export PNG cho meeting.

**Flow C — MoM comparison standard**
1. Frameworks → MoM → select metric "revenue_per_customer".
2. Period compare: 2026-03 vs 2026-04.
3. Chart với % change + anomaly arrows.

**Edge cases:**
- AI fill low confidence → show score + flag for review.
- Custom framework không có AI fill → manual only.
- MoM metric không có data lịch sử → prompt upload more.

### 3. 🖥 UX/UI Design

**Frameworks page** (`/p2/frameworks`)
- Grid cards: SWOT · 6W · 2H · 6W2H (combined) · Fishbone · MoM/YoY · Custom.

**SWOT canvas**
- 2×2 grid, each quadrant card với list bullets.
- AI fill button → spinner → populate with citation chips.
- Edit inline, drag-drop reorder.
- Export dropdown top-right.

**Fishbone canvas**
- Interactive canvas với head (problem) + 6 branches.
- Each branch expandable với sub-causes.
- Drag-drop sub-cause vào branch.
- Zoom/pan.

**MoM/YoY view**
- Controls: metric, period A, period B, granularity.
- Chart line với overlay delta bars.
- Anomaly markers với explanation tooltip.

**States:**
- **AI filling:** progress "AI đang phân tích (ước tính 15s)".
- **Low confidence:** chip "⚠ Confidence 0.55 — xem xét kỹ."
- **Empty (custom framework):** "Chọn số cell và đặt tên để bắt đầu."

### 4. 🔐 Security & Authorization

- Create framework: all authed.
- AI fill: **ANALYST, OPERATOR, MANAGER** + LLM quota check.
- Share in org (custom template): **MANAGER**.
- Export: all authed.

### 5. 🗄 Data Model

- `framework_instances` — `{ id, type (SWOT/6W/2H/FISHBONE/MOM/CUSTOM), enterprise_id, user_id, context_ref, cells jsonb, created_at, updated_at }`.
- `custom_framework_templates` — `{ id, enterprise_id, name, cell_schema jsonb, shared_with jsonb }`.

### 6. ⚙️ Backend Behavior

- `POST /api/v1/enterprise/frameworks` create.
- `POST /api/v1/enterprise/frameworks/:id/ai-fill`.
- `PATCH /api/v1/enterprise/frameworks/:id/cells`.
- `POST /api/v1/enterprise/frameworks/:id/export?format=pdf|ppt|png`.

Background: AI fill job với LLM, Guardrails validate (citation required + business language).

### 7. 📊 Metrics

- `frameworks.usage_by_type`.
- `frameworks.ai_fill_accept_rate` (user accept vs edit).
- `frameworks.export_count`.

---

## 2.10 Insights Engine — "Chuyện gì · Tại sao · Nên làm gì"

### 1. 🧩 Functional Breakdown

- Input: analysis result + uploaded documents
- "Chuyện gì đang xảy ra?" (factual)
- "Tại sao?" (causal)
- "Nên làm gì?" (action plan)
- Confidence score per insight
- Data citation
- Document citation
- Internal / External LLM toggle
- Export as PDF
- Save + track acted/not-acted
- Feedback loop (user rate → improve prompt)

**Sub-module Knowledge Base**
- Upload internal docs (PDF/Word/TXT/MD)
- Vector embedding + index
- RAG (retrieval-augmented generation)
- Version management
- Role-based access

**Dependencies:** 2.8 Analysis (input), 2.5 Gold, 2.9 Frameworks, 2.14 Charts (embed chart trong insight), 5.5 Internal LLM, 5.6 External AI, 5.6a Guardrails, pgvector for KB.

### 2. 🧭 User Flow

**Flow A — Generate insight từ analysis result**
1. Analysis complete → "Generate insight" button.
2. Engine runs: retrieve related KB docs, call LLM, validate guardrails.
3. 3-panel card: What/Why/What-to-do + confidence + citations.
4. User review → Save + mark "Actioned" khi đã làm.

**Flow B — Upload KB doc**
1. Lab → Insights → Knowledge Base → Upload.
2. Select file, tags, role access.
3. System embed + index → "Ready" status.

**Flow C — Feedback loop**
1. User rate insight ⭐⭐⭐⭐⭐ hoặc comment "Why section chưa đúng".
2. Feedback stored → Prompt Engineering team review (cross với 1.8 Prompt Templates).

**Edge cases:**
- No KB docs → insight chỉ dựa data + general knowledge, flag "consider adding internal docs".
- LLM hallucination detected (no citation) → Guardrails block, retry.
- User có role restricted → KB doc filter ẩn.
- Insight confidence < 0.6 → banner "Low confidence, manual review khuyến nghị".

### 3. 🖥 UX/UI Design

**Insights page** (`/p2/insights`)
- List saved insights filter by date/status (ACTED/PENDING/DISMISSED).
- Click → detail card.

**Insight card (3-panel)**
- Header: title + confidence gauge + date + author (AI/hybrid/manual).
- What panel: factual description với data citation chips.
- Why panel: causal reasoning với citation.
- What-to-do panel: action list với priority + owner assignment.
- Footer: Rate (stars) + comment + "Mark Actioned" + Export.

**Knowledge Base page** (`/p2/insights/knowledge-base`)
- Upload zone + file list.
- Each file: status (INDEXED/PROCESSING/ERROR), version, access list.

**States:**
- **Generating:** "AI đang phân tích 15 documents..."
- **Low confidence:** banner "⚠ 0.52 — verify manual."
- **Empty KB:** "Upload docs nội bộ để AI dùng làm ngữ cảnh."
- **Hallucination caught:** "Insight bị guardrails chặn do thiếu dẫn chứng. Đang thử lại..."

### 4. 🔐 Security & Authorization

- Generate insight: **ANALYST, OPERATOR, MANAGER**.
- Upload KB doc: **MANAGER, ANALYST**.
- Access KB doc: role-based per doc.
- External AI: policy check (Guardrails PII).

Audit: `INSIGHT_GENERATED/SAVED/ACTED`, `KB_DOC_UPLOADED/ACCESSED`.

### 5. 🗄 Data Model

- `insights` — `{ id, analysis_run_id FK, what_text, why_text, whattodo_text, confidence, citations jsonb, llm_provider, status (PENDING/ACTED/DISMISSED), created_at }`.
- `insight_feedback` — `{ id, insight_id, user_id, rating, comment, at }`.
- `knowledge_base_docs` — `{ id, enterprise_id, title, file_url, content_hash, version, access_role, status, embedded_at }`.
- `knowledge_base_chunks` — `{ id, doc_id, chunk_text, embedding vector(1536), metadata }`.

### 6. ⚙️ Backend Behavior

**APIs:**
- `POST /api/v1/enterprise/insights` — generate.
- `GET /api/v1/enterprise/insights/:id`.
- `POST /api/v1/enterprise/insights/:id/feedback`.
- `PATCH /api/v1/enterprise/insights/:id/status`.
- `POST /api/v1/enterprise/insights/kb/upload`.
- `GET /api/v1/enterprise/insights/kb/search?q=`.

**Background:**
- Embedding worker (Qwen embedding model) on KB upload.
- Insight generation pipeline: retrieve KB → construct prompt → LLM → guardrails validate → citation check → store.

Validation: citation array ≥ 1 (guardrail), confidence ∈ [0, 1], language business-friendly.

### 7. 📊 Metrics

- `insights.generated_per_day`.
- `insights.acted_rate` — target > 30%.
- `insights.avg_confidence`.
- `kb.retrieval_hit_rate`.

---

## 2.11 Risk Management

### 1. 🧩 Functional Breakdown

- Risk radar dashboard (heatmap probability × impact)
- Auto-detect từ data (anomaly, trend negative, threshold breach)
- Thêm rủi ro thủ công
- Phân loại (Financial/Operational/Compliance/Reputation/Strategic)
- Risk score = probability × impact
- AI mitigation suggestions
- Gán owner
- Status machine (OPEN / MITIGATING / CLOSED / ACCEPTED)
- Alert khi escalate
- Export risk register

**Dependencies:** 2.8 Analysis (anomaly source), 2.18 Alerts, 2.12 Strategy (link mitigation), 2.10 Insights.

### 2. 🧭 User Flow

**Flow A — Auto-detected risk**
1. Anomaly detection (2.8) → rule triggers → risk auto-created with DRAFT status.
2. Banner "3 rủi ro mới phát hiện. Review?".
3. Manager opens Risk Radar → see heatmap với new risks.
4. Click risk → AI suggest mitigation.
5. Assign owner + set status MITIGATING.

**Flow B — Manual risk entry**
1. Reports → Risks → "Add risk".
2. Form: title, description, category, probability (slider 1-5), impact (1-5), owner.
3. Auto compute score = prob × impact.
4. Save → appears on radar.

**Flow C — Risk escalation**
1. Monthly review: risk score drift detected (was 9, now 15).
2. Alert fire: "Risk 'Customer churn Q4' escalated."
3. Status auto MITIGATING → EXPOSED if not actioned in 7d.

**Edge cases:**
- Owner deactivated → auto-reassign to MANAGER or orphan queue.
- Duplicate risk detection (AI found same issue already in register) → dedup prompt.
- Accepted risk (intentional) → status ACCEPTED with rationale required.

### 3. 🖥 UX/UI Design

**Risk Radar** (`/p2/risks`)
- 5×5 heatmap grid (probability × impact) với bubble per risk (size=count).
- Click cell → list risks in that bucket.
- Filter by category, status, owner.
- Bulk: change status, assign owner.

**Risk detail drawer**
- Header: title + status chip + score + category.
- Tabs: Overview · Mitigation · Linked Strategies · Audit.
- Overview: description, source (auto-detected anomaly link or manual), probability/impact sliders (edit), risk trend chart.
- Mitigation: AI-suggested actions + manual actions + progress.
- Linked: strategies (2.12) addressing this risk.

**Risk register export**
- Dropdown: CSV / XLSX / PDF.
- PDF with branding cho compliance.

**States:**
- **Empty radar:** "Chưa có rủi ro. Auto-detect đang scan..."
- **New risk pulse:** animation vàng trên cell mới xuất hiện.
- **Escalation banner:** đỏ top-of-page "2 risks escalated. Review ngay."

### 4. 🔐 Security & Authorization

- Create/edit risk: **MANAGER, OPERATOR**.
- Accept risk (policy decision): **MANAGER** + rationale required.
- View register: all authed.

Audit: `RISK_CREATED/UPDATED/ESCALATED/ACCEPTED/CLOSED`.

### 5. 🗄 Data Model

- `risks` — `{ id, enterprise_id, title, description, category, probability int(1-5), impact int(1-5), score computed, source (AUTO/MANUAL), source_ref, status, owner_id, created_at, updated_at, accepted_rationale }`.
- `risk_history` — snapshot per update (audit risk score drift).
- `risk_mitigations` — `{ id, risk_id, action_text, owner, due_date, status, completed_at }`.

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/enterprise/risks?category=&status=`.
- `POST /api/v1/enterprise/risks`.
- `PATCH /api/v1/enterprise/risks/:id`.
- `POST /api/v1/enterprise/risks/:id/accept` `{ rationale }`.
- `POST /api/v1/enterprise/risks/:id/mitigations`.
- `GET /api/v1/enterprise/risks/export?format=csv|xlsx|pdf`.

**Background:**
- `risk_scorer` daily recompute from anomaly detection.
- `risk_escalation_watcher` hourly — alert khi drift.
- `risk_staleness` weekly — flag MITIGATING risks no update > 30d.

### 7. 📊 Metrics

- `risks.count_by_status`.
- `risks.avg_time_to_close`.
- `risks.escalation_rate`.
- `risks.accepted_rate` (governance signal).

---

## 2.12 Strategy Builder

### 1. 🧩 Functional Breakdown

- OKR framework (Objectives + Key Results)
- OGSM framework (Objective/Goal/Strategy/Measure)
- AI suggest strategy từ insights + benchmark
- Link strategy → risks need mitigation
- Link strategy → actions từ insights
- Timeline roadmap (Gantt chart)
- Assign responsible team/person
- Track progress theo KR/Measure
- Review meeting template (auto-generate agenda)
- Export strategy PDF/PPT

**Dependencies:** 2.10 Insights, 2.11 Risks, 2.14 Charts (Gantt), 2.13 Reports (export).

### 2. 🧭 User Flow

**Flow A — OKR Quý tiếp theo**
1. Reports → Strategy → "New OKR".
2. Define Objectives (3-5) với deadline cuối quý.
3. Per Objective, define 3-5 Key Results (measurable).
4. AI suggest: "Based on Q3 insights, consider KR: tăng retention 90d từ 45% → 60%."
5. Link KR tới actions từ insights engine.
6. Assign owner per KR.
7. Publish + share với team.

**Flow B — Progress tracking weekly**
1. Strategy → OKR dashboard.
2. Per KR: progress bar + current value + target.
3. Update progress → manual hoặc auto từ Gold metric.
4. Comments/blockers per KR.

**Flow C — Review meeting**
1. Strategy → "Generate review agenda".
2. Auto-create: Top 3 on-track KRs + Top 3 at-risk + discussion points.
3. Export to Word/PPT.

**Edge cases:**
- OKR over-aggressive (< 30% confidence) → warn.
- KR linked to deleted risk → orphan warning.
- Strategy owner deactivated → reassign prompt.

### 3. 🖥 UX/UI Design

**Strategy page** (`/p2/strategy`)
- Tabs: OKR · OGSM · Active strategies · Completed · Templates.

**OKR canvas**
- Tree view: Objective → KRs → Actions.
- Progress ring per node.
- Drag-drop reorder.
- Timeline Gantt view toggle.

**Strategy detail**
- Header: name, framework, status, period.
- Sections: Objectives, Linked risks, Linked insights, Owners, Review history.

**Gantt chart (Timeline)**
- Standard Gantt với dependencies, milestones.
- Drag to reschedule.

**Review agenda preview**
- Auto-generated doc với sections + editable inline.

**States:**
- **Empty:** "Tạo OKR đầu tiên cho quý tới."
- **At-risk KR:** red chip + nudge.
- **Overdue:** banner escalation.

### 4. 🔐 Security & Authorization

- Create/edit strategy: **MANAGER**.
- Update progress: owner of KR.
- View: all authed.
- Publish/export: **MANAGER**.

Audit: `STRATEGY_CREATED/PUBLISHED/UPDATED/COMPLETED`.

### 5. 🗄 Data Model

- `strategies` — `{ id, enterprise_id, framework (OKR/OGSM/CUSTOM), name, period_start, period_end, status, created_by, published_at }`.
- `strategy_objectives` — `{ id, strategy_id, title, description, order }`.
- `strategy_krs` — `{ id, objective_id, title, metric_formula, target_value, current_value, progress computed, owner_id, due_date }`.
- `strategy_kr_linked_risks` junction.
- `strategy_kr_linked_insights` junction.
- `strategy_progress_log` — weekly snapshots.

### 6. ⚙️ Backend Behavior

**APIs:**
- `POST /api/v1/enterprise/strategies`.
- `POST /api/v1/enterprise/strategies/:id/objectives` · `krs`.
- `PATCH /api/v1/enterprise/strategies/:id/krs/:kr_id/progress`.
- `POST /api/v1/enterprise/strategies/:id/review-agenda`.
- `GET /api/v1/enterprise/strategies/:id/export?format=pdf|ppt`.

**Background:**
- `kr_progress_auto_updater` — daily, pull Gold metric per KR formula.
- `strategy_health_monitor` — weekly, flag at-risk KRs, create alerts.

### 7. 📊 Metrics

- `strategy.avg_kr_completion_rate`.
- `strategy.on_time_delivery_rate`.
- `strategy.ai_suggestion_accept_rate`.

---

## 2.13 Reports Management

### 1. 🧩 Functional Breakdown

**Sub-module A — Auto-generated Reports (2.13.1)**
- Từ file upload (Internal LLM)
- Qua External AI (ChatGPT/Claude/Gemini)
- Privacy mode toggle
- Tone (professional/casual/exec summary)
- Language (VN/EN)
- Weekly/monthly/quarterly auto
- Auto-send email scheduled
- Period comparison report

**Sub-module B — User-created Reports (2.13.2)**
- Drag-drop Report Builder (chart, text, table, image)
- Rich text editor với LaTeX
- Insert chart từ Chart Library
- Insert KPI card
- Insert insight từ Insights Engine
- Branding auto
- Draft autosave 30s
- Version history
- Collaborate multi-user — Phase 2
- Comment/review/approve workflow

**Sub-module C — Report Templates Library (2.13.3)**
- Executive Summary
- Monthly Business Review
- Sales Report
- Marketing Performance
- Financial Summary
- Customer Health
- Operational KPI
- Custom save

**Sub-module D — Report Distribution (2.13.4)**
- Export PDF/PPT/DOCX/XLSX
- Share link (read/edit)
- Send via email
- Schedule auto-send
- Password-protect PDF
- Watermark

**Dependencies:** 2.10 Insights, 2.14 Charts, 2.8 Analysis, 2.1 Branding, LLM stack, email service, PDF generator.

### 2. 🧭 User Flow

**Flow A — Auto weekly report**
1. Reports → Templates → "Monthly Business Review".
2. Configure: data source (Gold datasets), schedule (every Monday 09:00), recipients.
3. Save → first run pulls data, LLM generates → sent via email with PDF attachment.

**Flow B — Custom report build**
1. Reports → "New report".
2. Drag-drop: title block, KPI cards, chart (from Chart Library picker), text block, insight card.
3. Rich text editor: write executive summary with LaTeX math.
4. Apply branding theme.
5. Preview → Publish or Save draft.

**Flow C — Review + approve workflow**
1. Author → Submit for review.
2. Reviewer gets notification → opens report.
3. Add comments inline.
4. Approve or Request changes.
5. Author iterates.
6. Publish when approved.

**Edge cases:**
- Chart render fail (data pipeline broke) → placeholder + error note.
- Email send to invalid addresses → bounce + retry.
- Password-protected PDF → separate key delivery.
- Watermark removal attempt (Phase 2 forensic if needed).

### 3. 🖥 UX/UI Design

**Reports page** (`/p2/reports`)
- Tabs: All · Auto-generated · My reports · Templates · Scheduled · Archived.
- Card grid với preview thumbnail.

**Report Builder** (`/p2/reports/builder`)
- Left panel: Components (blocks: text, KPI, chart, image, insight, spacer).
- Canvas: drag-drop arrange.
- Right panel: block properties + branding.
- Top bar: Save draft / Preview / Submit / Publish.

**Chart picker**
- Modal chọn chart từ Chart Library 2.14.
- Pass data source + filter.

**Preview mode**
- Rendered view như PDF output (pagination, page break).
- Print dialog.

**States:**
- **Autosaving:** footer "Đã lưu 5 giây trước".
- **Review pending:** banner yellow "Đang chờ approve".
- **Published:** lock editing + version note.

### 4. 🔐 Security & Authorization

- Create/edit own report: all authed (except VIEWER).
- Publish: **MANAGER**.
- Approve workflow: assigned reviewer.
- Distribute externally: **MANAGER** + Guardrails check (external AI if used).
- Auto-schedule: **MANAGER**.

Audit: `REPORT_CREATED/PUBLISHED/EXPORTED/SHARED/EMAILED`.

### 5. 🗄 Data Model

- `reports` — `{ id, enterprise_id, title, type (AUTO/USER/TEMPLATE_INST), template_id, config_json, status (DRAFT/REVIEW/APPROVED/PUBLISHED), author_id, created_at, published_at }`.
- `report_versions` — append-only snapshots.
- `report_comments` — `{ id, report_id, block_id, text, author_id, resolved_at }`.
- `report_schedules` — `{ id, report_id, cron_expr, recipients, last_run_at, next_run_at }`.
- `report_share_links` — `{ id, report_id, token_hash, scope (RO/RW), expires_at }`.

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/enterprise/reports?status=&type=`.
- `POST /api/v1/enterprise/reports`.
- `PATCH /api/v1/enterprise/reports/:id`.
- `POST /api/v1/enterprise/reports/:id/publish`.
- `POST /api/v1/enterprise/reports/:id/export?format=pdf|ppt|docx|xlsx`.
- `POST /api/v1/enterprise/reports/:id/share` `{ scope, expires_at }`.
- `POST /api/v1/enterprise/reports/:id/schedule`.

**Background:**
- `report_auto_generator` — cron per schedule → LLM generate → email.
- `report_pdf_worker` — render via headless browser + branding.
- `report_cleanup` — delete drafts > 90d.

Validation: LaTeX syntax, chart data source permission, email valid.

### 7. 📊 Metrics

- `reports.created_per_week`.
- `reports.auto_vs_manual_ratio`.
- `reports.share_link_access_count`.
- `reports.approve_cycle_time`.

---

## 2.14 Chart & Visualization Library

### 1. 🧩 Functional Breakdown

Kho ~100 loại chart, dùng chung toàn P2 (dashboard, pipeline results, reports, Knowledge Graph). Chia làm 16 sub-group:

**Framework sub-modules:**
- **2.14.1** Chart Picker & Recommendation Engine — auto-suggest chart theo data shape, gallery preview, pin favorite.
- **2.14.13** Chart Customization — color palette, brand theme, data labels, axis, legend, grid, annotation, reference lines, trend lines, error bars, dual Y-axis.
- **2.14.14** Chart Interactivity — tooltip, drill-down, zoom/pan, brush, cross-filter, legend toggle, animations.
- **2.14.15** Chart Export & Share — PNG/SVG/PDF, clipboard, embed link (Phase 2), CSV export data.
- **2.14.16** Chart Template & Saved Charts — personal/org templates, duplicate, version.

**Chart type categories (~100 types total):**
- **2.14.2** Comparison (bar, column, stacked, grouped, 100%-stacked, bullet, lollipop, diverging) — 8 types.
- **2.14.3** Trend / Time-series (line, multi-line, area, stacked area, step, spline, candlestick, OHLC, waterfall, sparkline) — 10 types.
- **2.14.4** Proportion (pie, donut, semi-donut, treemap, sunburst, nested pie) — 6 types.
- **2.14.5** Distribution (histogram, box plot, violin, density/KDE, ridgeline, Q-Q, swarm) — 7 types.
- **2.14.6** Relationship (scatter, bubble, heatmap, correlation matrix, radar/spider, parallel coordinates, polar, chord) — 8 types.
- **2.14.7** KPI & Metric Cards (KPI basic, with sparkline, gauge, speedometer, progress bar, progress ring, target-vs-actual, comparison) — 8 types.
- **2.14.8** Hierarchy & Flow (Sankey, funnel, pyramid, dendrogram, tree, org chart, network graph, flowchart) — 8 types.
- **2.14.9** Geographic (Vietnam choropleth 63 provinces, district drill-down, world choropleth, bubble map, heatmap geo, flow map, cluster map) — 7 types.
- **2.14.10** Table & Matrix (data table, pivot, crosstab, conditional format, data bar in cell) — 5 types.
- **2.14.11** Time & Cohort (cohort retention heatmap, calendar heatmap, Gantt, timeline, swimlane) — 5 types.
- **2.14.12** Text & Specialty (word cloud, sentiment bar, pictograph, Nightingale rose, fishbone link) — 5 types.

**Dependencies:** 5.8 Chart Rendering Engine (backend render for PDF/PPT), 2.1 Branding (theme), 2.5 Gold (data source), Recharts/ECharts/D3 libs.

### 2. 🧭 User Flow

**Flow A — Pick chart từ Pipeline Step 5**
1. Results Step 5 → 4-chart panel placeholder.
2. Click "Chọn chart" → modal gallery.
3. Engine auto-recommend top 3 based on data shape.
4. User browse by use case (Comparison/Trend/Proportion/...).
5. Click chart → preview with sample → apply.

**Flow B — Customize chart**
1. Click chart → properties panel right.
2. Change palette, legend position, axis scale.
3. Add annotation (text, reference line).
4. Enable drill-down interaction.
5. Save customization as template personal.

**Flow C — Insert into report**
1. Report Builder → drag "Chart block".
2. Picker: select existing chart OR create new.
3. Bind data source → embedded.

**Flow D — Export chart standalone**
1. Click chart title menu → Export → PNG/SVG/PDF/CSV data.

**Edge cases:**
- Data not compatible với chart type → recommendation engine fallback.
- Chart render fail (server overload) → show error + retry.
- Too many data points (>10k) → auto-bin hoặc aggregate recommendation.
- Accessibility: pie chart với > 7 slices → warn (hard to read).

### 3. 🖥 UX/UI Design

**Chart Picker Modal**
- Tab grid: Recommended · All types · Favorites · Templates.
- Filter sidebar: use case (Comparison, Trend, ...) + data shape.
- Each card: thumbnail + name + description + best-for tag.
- Click card → preview with sample data + apply.

**Chart properties panel**
- Tabs: Data · Style · Interactivity · Annotations · Export.
- Data: select columns, filter, aggregation.
- Style: palette, colors, font, labels.
- Interactivity: enable zoom/pan/drill-down/cross-filter.
- Annotations: add text, line, area markers.

**Chart container**
- Responsive size.
- Loading state: skeleton skeleton với dimensions preserved.
- Error state: placeholder + "Chart fail: [reason]" + retry.
- Empty state: "No data for this chart."

**States:**
- **Loading:** shimmer in chart area.
- **Error:** placeholder with error message.
- **Low data quality:** chart renders + banner "Some data missing (15%)".

### 4. 🔐 Security & Authorization

- View chart: tùy data source permission (ABAC check).
- Customize / save template: all authed.
- Share template org-wide: **MANAGER, ANALYST**.
- Export data CSV: respect PII masking via ABAC.

### 5. 🗄 Data Model

- `chart_specs` — `{ id, enterprise_id, user_id, name, chart_type, data_source_ref, config_json, customizations_json, version, created_at, shared_scope (personal/org) }`.
- `chart_favorites` per user.
- `chart_versions` for saved templates.

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/enterprise/charts/types?use_case=`.
- `POST /api/v1/enterprise/charts/recommend` `{ data_schema }` — returns top-K types.
- `POST /api/v1/enterprise/charts` create spec.
- `POST /api/v1/enterprise/charts/:id/render?format=png|svg|pdf` — server-side render.
- `POST /api/v1/enterprise/charts/:id/export-data`.
- `GET /api/v1/enterprise/charts/templates?shared=org|personal`.

**Background:**
- Chart render worker (headless browser) for PDF/PPT export.
- Cache rendered chart by spec hash.

Validation: chart type enum, data binding valid, config schema per type.

### 7. 📊 Metrics

- `charts.created_per_day`.
- `charts.usage_by_type` — popular types.
- `charts.render_latency_p95` — SLO <1s.
- `charts.export_format_breakdown`.

---

## 2.15 AI Decision Log

### 1. 🧩 Functional Breakdown

- List decisions (pagination 50/page)
- Filter by date range / type / confidence
- Filter has_override
- Full-text search (GIN trigram AP-12)
- Sort columns
- Export CSV (max 10k records)
- Immutable UI (no edit/delete)

**Dependencies:** 2.8 Analysis (decisions from ML inference), 2.16 Decision Override, 5.4 Audit.

### 2. 🧭 User Flow

**Flow A — Daily decision review**
1. Lab → AI Decisions.
2. Filter: last 24h, confidence < 0.7 → review lowest confidence batch.
3. Click row → detail (2.16).

**Flow B — Audit investigation**
1. Filter: date range + has_override=true + user_id.
2. Export CSV → audit team review.

**Edge cases:**
- Very large result (>10k) → limit + suggest additional filter.
- Decisions archived > 180d → query prompts retrieval fee (Phase 2).

### 3. 🖥 UX/UI Design

**Decision Log page** (`/p2/decisions`)
- DataTable: ts · type · target (customer_id/risk/...) · confidence gauge · has_override · actor_id (if override).
- FilterBar: all standard.
- Export dropdown top-right.

**States:** standard table states.

### 4. 🔐 Security & Authorization

- View: all authed (scope-aware via ABAC).
- Export: **MANAGER, OPERATOR**.
- Immutable — no edit/delete endpoint.

Audit: `DECISION_LOG_EXPORTED`.

### 5. 🗄 Data Model

- `ai_decisions` — immutable `{ id, enterprise_id, model_id, type, target_id, features jsonb, output numeric, confidence numeric(5,4), created_at }`.

### 6. ⚙️ Backend Behavior

- `GET /api/v1/enterprise/decisions?type=&confidence_min=&has_override=&q=&from=&to=`.
- `POST /api/v1/enterprise/decisions/export`.

### 7. 📊 Metrics

- `decisions.count_per_day`.
- `decisions.avg_confidence`.
- `decisions.override_rate` — key AI quality signal.

---

## 2.16 Decision Detail & Override

### 1. 🧩 Functional Breakdown

- View features JSONB + output + confidence
- "Why AI decided" panel (top 3 factors via SHAP)
- Override form (Operator+)
- Override reason input
- Send feedback to retrain pipeline
- Decision gốc immutable

**Dependencies:** 2.15 Decision Log, 5.3 Explainability (SHAP), 3.4 Studio Model Registry (retrain feed).

### 2. 🧭 User Flow

**Flow A — Override low-confidence decision**
1. Decision Log → click row with confidence 0.55.
2. Detail: features, output (predicted churn=yes), top 3 factors.
3. Operator review → "Override" button.
4. Form: new output (no churn), reason textarea (required, min 20 chars).
5. Confirm → override recorded, original decision unchanged, feedback queued for retrain.

**Edge cases:**
- Same decision overridden multiple times → show override chain.
- Override conflicting with newer decision → resolve via timestamp priority.

### 3. 🖥 UX/UI Design

**Decision detail drawer** (`/p2/decisions/:id`)
- Header: decision ID, type, target link, confidence gauge.
- Features panel: JSON pretty with column names.
- Output panel: predicted value + business language.
- "Why" panel: top 3 factors bar chart với contribution %.
- Override panel: form only visible to Operator+.
- Audit panel: override history + original immutable.

**Override form**
- New output input (typed per decision type).
- Reason textarea.
- Confirm with impact warning "Override sẽ feed vào retrain pipeline."

**States:** standard + "Override pending review" nếu workflow approval.

### 4. 🔐 Security & Authorization

- View detail: all authed (scope).
- Override: **OPERATOR, MANAGER** + reason required.
- Feedback retrain feed: auto queued via Kafka.

Audit: `DECISION_OVERRIDDEN` with before/after.

### 5. 🗄 Data Model

- `ai_decision_overrides` — `{ id, decision_id FK, new_output, reason, override_by, at }` (append-only).

### 6. ⚙️ Backend Behavior

- `GET /api/v1/enterprise/decisions/:id`.
- `POST /api/v1/enterprise/decisions/:id/override`.
- Kafka producer: `ai.decision.overridden` → retrain consumer (P3).

### 7. 📊 Metrics

- `decisions.override_rate_by_confidence_band`.
- `decisions.override_to_retrain_cycle_time`.

---

## 2.17 Workflow Builder (Phase 2)

### 1. 🧩 Functional Breakdown

- Drag-drop canvas
- Config panel per step
- Auto-versioning
- Rollback version (30 days)
- Publish → ACTIVE
- Triggers: manual / schedule / AI decision / risk escalate
- Test mode với historical data
- Action library (email/webhook/CRM/Slack/SMS)

**Dependencies:** 2.15/2.16 AI Decisions (triggers), 2.11 Risks (triggers), 2.18 Alerts (output), external integrations.

### 2. 🧭 User Flow

**Flow A — Build churn intervention workflow**
1. Lab → Workflows → New.
2. Drag "Trigger: AI decision churn=yes" → "Action: Send email template X" → "Action: Notify sales Slack".
3. Config each step (filters, templates).
4. Test with historical data → verify.
5. Publish → ACTIVE.

**Flow B — Rollback after broken change**
1. Active workflow malfunctioning → "Versions" → select previous → rollback.

**Edge cases:**
- Circular trigger loop → validator blocks.
- External integration timeout → workflow retry + DLQ.

### 3. 🖥 UX/UI Design

**Workflow canvas** (`/p2/workflows/:id/builder`)
- Node-link editor (React Flow).
- Node types: Trigger · Action · Condition · Delay · Parallel.
- Side panel config per node.
- Toolbar: Save draft · Test · Version history · Publish.

**Action library**
- Catalog sidebar drag-from.

**Test mode**
- Modal: select historical time range → dry-run + show execution trace.

**States:**
- **Draft:** yellow banner.
- **Active:** green chip.
- **Paused:** gray.
- **Failed run:** red indicator with debug link.

### 4. 🔐 Security & Authorization

- Create/edit: **MANAGER, OPERATOR**.
- Publish: **MANAGER** + MFA.
- External actions (SMS/Slack): requires integration credentials setup by MANAGER.

Audit: `WORKFLOW_CREATED/PUBLISHED/ROLLBACKED`, `WORKFLOW_RUN_STARTED/FAILED`.

### 5. 🗄 Data Model

- `workflows` — `{ id, enterprise_id, name, version, status, config_json, published_at, published_by }`.
- `workflow_versions` — append-only.
- `workflow_runs` — `{ id, workflow_id, trigger_source, started_at, completed_at, status, execution_trace jsonb }`.

### 6. ⚙️ Backend Behavior

- `POST /api/v1/enterprise/workflows`.
- `POST /api/v1/enterprise/workflows/:id/publish`.
- `POST /api/v1/enterprise/workflows/:id/test`.
- `POST /api/v1/enterprise/workflows/:id/rollback/:ver`.
- Runtime: Temporal / Airflow / custom orchestrator.

### 7. 📊 Metrics

- `workflow.runs_per_day`.
- `workflow.success_rate`.
- `workflow.avg_duration`.

---

## 2.18 Alert Rules

### 1. 🧩 Functional Breakdown

- Create rule (name, condition, threshold)
- Add channels (email/Slack/webhook/SMS — AP-1 junction)
- Test notification
- Rate limit 1 alert/5 phút/rule
- Alert for risk escalate
- Alert for data quality drop

**Dependencies:** 2.11 Risks, 2.5 Silver (quality), 2.19 Subscription (quota channels), external integrations.

### 2. 🧭 User Flow

**Flow A — Create rule "Revenue drop > 10% WoW"**
1. Admin → Alerts → New rule.
2. Condition: metric=`revenue`, compare WoW, threshold -10%.
3. Channels: email Manager, Slack #business-alerts.
4. Test notification → verify receipt.
5. Save → active.

**Flow B — Triage alert**
1. Alert fires → channel notification.
2. Operator click deep-link → context drawer.
3. Acknowledge + action.

**Edge cases:**
- Rate-limit coalesce: 10 alerts in 5 phút → send 1 digest.
- Broken integration (webhook 500) → exponential backoff + DLQ.

### 3. 🖥 UX/UI Design

**Alert rules page** (`/p2/alerts`)
- Table rules + "New rule" button.
- Per rule: name, condition, channels, status (enabled/disabled), fired count.

**Rule editor**
- Form: name, condition builder (metric + operator + threshold + time window), channels multi-select, rate limit.
- Test button.

**States:** standard.

### 4. 🔐 Security & Authorization

- Create/edit rule: **MANAGER, OPERATOR**.
- Test notification: same.
- Acknowledge: Operator+.

Audit: `ALERT_RULE_CREATED/UPDATED/FIRED/ACKED`.

### 5. 🗄 Data Model

- `alert_rules` — `{ id, enterprise_id, name, condition_json, threshold, rate_limit_minutes, enabled, created_at }`.
- `alert_channels` — junction `{ rule_id, channel_type, config_json }`.
- `alert_events` — `{ id, rule_id, fired_at, value_actual, message, status, ack_at, ack_by }`.

### 6. ⚙️ Backend Behavior

- `GET/POST /api/v1/enterprise/alerts/rules`.
- `POST /api/v1/enterprise/alerts/rules/:id/test`.
- `POST /api/v1/enterprise/alerts/events/:id/ack`.
- Rule evaluator: runs every 5 phút, evaluates enabled rules against Gold metrics.

### 7. 📊 Metrics

- `alerts.fired_per_day`.
- `alerts.channel_delivery_rate`.
- `alerts.ack_latency_median`.

---

## 2.19 Subscription & Quota

### 1. 🧩 Functional Breakdown

- Tab Quota — gauge X/Y customer / token / pipeline
- Overage forecast
- Warning > 80%, critical > 95%
- Tab Plan — current plan, price VND+USD
- Tab Upgrade — compare 4 plans
- 1-click upgrade
- Contact sales (ENT ROI tier)

**Dependencies:** 1.7 Plans catalog, 1.4 Billing, Payment (6.1).

### 2. 🧭 User Flow

**Flow A — Check quota weekly**
1. Admin → Subscription → Quota tab.
2. 3 gauge (customers/tokens/pipelines) with threshold colors.
3. Forecast: "Sẽ vượt quota ngày 28/04 theo pace hiện tại."

**Flow B — Upgrade**
1. Hit 85% quota → banner dashboard.
2. Click banner → Upgrade tab.
3. Compare ENT BASIC vs ENT MAX side-by-side.
4. Select plan → Billing cycle → Confirm → payment.
5. Success → flash "Đã nâng cấp, data giữ nguyên."

**Flow C — Contact sales (ENT ROI tier)**
1. Compare plan → ENT ROI → "Contact sales" button.
2. Form pre-filled → submit → Kaori sales contact.

**Edge cases:**
- Payment declined → retry flow + fallback to different method.
- Downgrade → confirm data export + notice data loss if exceeds new quota.

### 3. 🖥 UX/UI Design

**Subscription page** (`/p2/subscription`)
- Tabs: Quota · Plan · Upgrade · Invoices (redirect to 1.4).
- Quota tab: 3 gauge with target/actual/forecast.
- Plan tab: current plan card + billing cycle + payment method.
- Upgrade tab: side-by-side compare 4 plans.

**States:**
- **Quota critical (>95%):** banner đỏ block create actions + urgent CTA upgrade.
- **Contract ending:** banner cam D-30 to renewal.

### 4. 🔐 Security & Authorization

- View: all authed.
- Upgrade/downgrade: **MANAGER** + MFA + payment method ready.

Audit: `SUBSCRIPTION_UPGRADED/DOWNGRADED/CANCELLED`.

### 5. 🗄 Data Model

Reuse 1.1 `workspaces` (plan_id, plan_version), 1.4 billing, 6.x payment.
- `subscription_forecasts` — daily snapshot for quota trend.

### 6. ⚙️ Backend Behavior

- `GET /api/v1/enterprise/subscription` — aggregated current + quota + forecast.
- `POST /api/v1/enterprise/subscription/upgrade` → trigger P1 1.1 plan change + payment.
- `POST /api/v1/enterprise/subscription/contact-sales`.

Background: quota forecast daily, alert pre-check.

### 7. 📊 Metrics

- `subscription.upgrade_rate`.
- `subscription.downgrade_rate`.
- `subscription.churn_rate`.

---

## 2.20 ROI Billing Report (Phase 2)

### 1. 🧩 Functional Breakdown

- Chọn billing_month
- View breakdown base + overage + ROI bonus
- Download PDF
- Export Excel

**Dependencies:** 5.9 ROI Hybrid Billing Engine, 1.4 Billing, tier ENT MAX opt-in.

### 2. 🧭 User Flow

1. Admin → Subscription → ROI tab (chỉ ENT MAX).
2. Select billing month → view detailed breakdown.
3. Download PDF cho CFO review.

**Edge cases:**
- < 3 months data → placeholder "Cần 3 tháng data để tính ROI."
- Cap exceeded → hiển thị capped amount + transparency.

### 3. 🖥 UX/UI Design

**ROI tab** (`/p2/billing/roi`)
- Month dropdown.
- 3 cards: Base · Overage · ROI Bonus.
- Waterfall chart showing composition.
- Download button.

### 4. 🔐 Security & Authorization

- View: **MANAGER** + ENT MAX tier.
- Export: same.

### 5. 🗄 Data Model

- `roi_billing_snapshots` — monthly per-workspace `{ id, workspace_id, billing_month, base, overage, roi_bonus, cap_applied bool, revenue_at_risk_actioned numeric }`.

### 6. ⚙️ Backend Behavior

- `GET /api/v1/enterprise/billing/roi?month=`.
- `POST /api/v1/enterprise/billing/roi/export?format=pdf|xlsx`.
- Background cron: `roi_calculator` monthly per 5.9 formula.

### 7. 📊 Metrics

- `roi.bonus_total_per_month`.
- `roi.cap_hit_rate`.

---

## 2.21 Data Knowledge Graph

### 1. 🧩 Functional Breakdown

**Sub-module A — Node Types (2.21.1)** — 11 loại node
- Dataset (Bronze/Silver/Gold)
- Column
- Pipeline
- Transformation (cleaning rule, derived formula)
- Metric / KPI
- Report
- Dashboard / Widget
- ML Model
- Insight
- Document / KB file
- User / Team

**Sub-module B — Edge Types (2.21.2)** — 12 relationships
- SOURCED_FROM (Silver ← Bronze)
- DERIVED_FROM (Gold ← Silver)
- TRANSFORMED_BY (Dataset ← Pipeline)
- USES_COLUMN (Metric → Column)
- COMPUTED_BY (Metric ← Formula)
- DISPLAYED_IN (Metric → Widget → Dashboard)
- REFERENCED_IN (Column → Report)
- TRAINED_ON (Model ← Dataset)
- PREDICTS_TO (Model → Column)
- CITES (Insight → Document / Data row)
- OWNED_BY (Dataset/Report → User/Team)
- CONSUMED_BY (Dashboard → User)

**Sub-module C — Graph Visualization & Exploration (2.21.3)**
- Interactive canvas (zoom/pan/drag)
- Toggle visibility per node type
- Filter by owner/tag/layer
- Click node → expand surrounding ecosystem
- Inspect properties + metadata
- Highlight path between 2 nodes
- Mini-map
- Export PNG/SVG/JSON

**Sub-module D — Data Lineage Tracing (2.21.4)**
- Upstream (Metric → Column → Dataset → file)
- Downstream (Column → Metric → Widget → Dashboard → Report)
- End-to-end (file → Bronze → Silver → Gold → KPI)
- Visualize Sankey/Flow
- Time-travel snapshot
- Export PDF for compliance

**Sub-module E — Semantic Search on Graph (2.21.5)**
- Vector embedding per node (via Qwen)
- Natural language query
- GraphRAG (graph traversal + vector similarity)
- Suggested similar datasets/metrics
- Auto-tag with concept (sales, customer, inventory...)

**Sub-module F — Graph Construction & Maintenance (2.21.6)**
- Auto-build on data ingest (Bronze)
- Auto-update edges on pipeline run
- Manual annotation (user add custom edge/tag)
- Detect orphan nodes
- Detect cycle / redundant path
- Version history (daily snapshots)

**Sub-module G — Graph API (2.21.7)**
- REST API list/get nodes/edges
- GraphQL flexible query
- Cypher-like DSL power user
- Export subgraph JSON / GraphML
- Webhook on graph change

**Dependencies:** 2.5 Medallion (data source), 2.6 Pipeline, 2.8 Analysis, 2.10 Insights, 2.22 Blast Radius, 5.5 Internal LLM (embedding), pgvector.

### 2. 🧭 User Flow

**Flow A — Data steward exploring**
1. Data → Knowledge Graph.
2. Interactive canvas shows all nodes.
3. Filter: show only Gold datasets + Metrics → visualize tight cluster.
4. Click metric "Revenue_per_customer" → expand → see computed from columns (quantity × price) in Orders table.
5. Follow downstream → see metric displayed in Dashboard "Sales Overview" + used in Report "MBR 2026-Q1".

**Flow B — Upstream lineage for data issue**
1. Business user reports "Revenue number wrong trong MBR report."
2. Data steward → KG → search "revenue_per_customer" metric.
3. Upstream trace → see formula: revenue / unique_customer_count.
4. Drill to unique_customer_count column → derived from Silver orders table.
5. Silver sourced from Bronze `orders.csv` uploaded 2h ago.
6. Inspect Bronze → detect schema changed (new column order_refund moved position).
7. Fix pipeline → re-run → metrics correct.

**Flow C — Semantic search NL query**
1. Search "Cột nào liên quan đến doanh thu?"
2. Engine returns top 5: revenue, sales_amount, total_price, gross_revenue, net_revenue.
3. Click each → see usage context.

**Flow D — Manual annotation for tribal knowledge**
1. KG admin → click column `customer_tier` → "Add annotation".
2. Tag as "Business critical - Gold tier customers drive 60% revenue".
3. Saved, next user exploring sees context.

**Edge cases:**
- Large graph (>10k nodes) → performance optimization: level-of-detail rendering, search-first approach.
- Cycle detected → warn + suggest refactor.
- Orphan node (no incoming/outgoing edge) → flag for cleanup.
- Sensitive node (PII column) → ABAC mask properties based on role.

### 3. 🖥 UX/UI Design

**Knowledge Graph canvas** (`/p2/knowledge-graph`)
- Canvas full-screen với toolbar top.
- Toolbar: zoom controls, search, filter pills, layout algorithm selector (force-directed / hierarchical / layered).
- Left sidebar: node type visibility toggles + legend.
- Right side drawer: node properties when selected.
- Mini-map bottom-right.

**Node visualization**
- Size: importance (in-degree + out-degree).
- Color: by node type (color-coded legend).
- Border: status (stale data = orange, critical = red).
- Label: name (truncated with tooltip).

**Lineage viewer** (deep-linked from any node)
- Sankey-style flowchart showing up/downstream.
- Time-travel slider for historical snapshots.

**Semantic search**
- Search bar top-right of canvas.
- Dropdown: vector similarity results + graph path results.

**Annotation modal**
- Click node → "Add annotation" → textarea + tag input.
- Persist to node.

**States:**
- **Loading graph:** skeleton nodes animation.
- **Empty:** "Chưa có dữ liệu. Upload đầu tiên qua Pipeline Wizard."
- **Orphan/cycle detected:** warning banner + CTA review.

### 4. 🔐 Security & Authorization

- View graph: all authed (ABAC filter visible nodes by data access).
- Manual annotation: **ANALYST, MANAGER**.
- Delete node (rare): **MANAGER** + Blast Radius check.
- API access (Cypher DSL): **MANAGER, ANALYST** with scope restriction.

Audit: `GRAPH_NODE_ANNOTATED`, `GRAPH_QUERY_EXECUTED`.

### 5. 🗄 Data Model

- `graph_nodes` — `{ id, enterprise_id, type, name, properties jsonb, embedding vector(1536), tags jsonb, created_at, updated_at }`.
- `graph_edges` — `{ id, from_node_id, to_node_id, type, properties jsonb, created_at }`.
- `graph_snapshots` — daily snapshot `{ snapshot_date, nodes_json, edges_json }`.
- `graph_annotations` — `{ id, node_id, user_id, text, tags, at }`.

Indexes: node type, embedding (HNSW pgvector), edge (from, to).

### 6. ⚙️ Backend Behavior

**APIs:**
- `GET /api/v1/enterprise/knowledge-graph/nodes?type=&tag=&q=`.
- `GET /api/v1/enterprise/knowledge-graph/nodes/:id`.
- `GET /api/v1/enterprise/knowledge-graph/nodes/:id/lineage?direction=up|down|both&depth=`.
- `POST /api/v1/enterprise/knowledge-graph/search` (semantic NL).
- `POST /api/v1/enterprise/knowledge-graph/cypher` (DSL).
- `POST /api/v1/enterprise/knowledge-graph/nodes/:id/annotate`.
- `GET /api/v1/enterprise/knowledge-graph/export?format=json|graphml`.
- `GraphQL /api/v1/enterprise/knowledge-graph/graphql`.
- `POST /api/v1/enterprise/knowledge-graph/webhooks` subscribe.

**Background:**
- `graph_autobuild` — trigger từ data ingest / pipeline run / report publish.
- `embedding_generator` — Qwen embedding mỗi node (nightly for new nodes).
- `orphan_detector` / `cycle_detector` — weekly.
- `snapshot_worker` — daily snapshot for time-travel.

Validation: DSL parse, node type enum, embedding dimension match.

### 7. 📊 Metrics

- `graph.node_count`, `graph.edge_count`.
- `graph.query_latency_p95` target < 500ms.
- `graph.semantic_search_recall` (compared to manual baseline).
- `graph.orphan_rate` — hygiene signal.

---

## 2.22 Blast Radius / Impact Analysis

### 1. 🧩 Functional Breakdown

**Sub-module A — Pre-change Impact Report (2.22.1)**
- Trigger on user opens edit form (column/metric/pipeline/dataset)
- Dry-run simulate change
- List downstream affected (metrics, widgets, dashboards, reports, models)
- Classify severity (CRITICAL/HIGH/MEDIUM/LOW)
- Count affected users/teams
- Tree or Sankey visualization
- Require approval from data owner if CRITICAL

**Sub-module B — Change Types (2.22.2)**
- Rename/drop column (Silver/Gold)
- Change data type
- Edit metric formula
- Delete dataset
- Deactivate pipeline
- Change business rule (Gold)
- Archive ML model version
- Change source file schema

**Sub-module C — Impact Visualization (2.22.3)**
- Radar chart impact per category
- Tree view downstream
- Heat map severity
- Diff view before/after (formula changes)
- Inline comment on graph node

**Sub-module D — Change Governance & Audit (2.22.4)**
- Log all change proposals + approve/reject (audit trail)
- Auto-notify downstream owners via email/Slack
- Pending approval queue for Data Steward role
- Rollback change within 30 days
- Export change report for compliance

**Sub-module E — Safe-change Assistants (2.22.5)**
- AI suggest refactor (e.g., deprecate old column + add new parallel 60 days)
- Auto-generate migration script
- Test impact with historical data before apply
- Notify user current viewing affected dashboard (real-time banner)

**Dependencies:** 2.21 Knowledge Graph (traversal), 2.5 Medallion, 2.6 Pipeline, 2.8 Analysis, 2.13 Reports, email/Slack integration.

### 2. 🧭 User Flow

**Flow A — Pre-change impact before edit column**
1. User opens Silver dataset → edit column "customer_tier".
2. Rename column → Blast Radius auto-triggered.
3. Modal shows: 3 metrics use this column, 2 reports reference, 1 model trained on.
4. Severity HIGH (Reports affected).
5. User reviews, then requires approval or rollback change.

**Flow B — Approval workflow cho CRITICAL change**
1. Analyst proposes: delete Gold dataset "customer_segments_v1".
2. Blast Radius shows 5 dashboards + 3 reports + 2 ML models → CRITICAL.
3. Proposal queued for Data Steward approval.
4. Data Steward reviews tree → approves with condition "deprecate for 60 days first".
5. Change applied with grace period.

**Flow C — Safe refactor via AI**
1. Rename "price" → "unit_price".
2. AI suggests: "Create view 'price' as alias → grace 60 days → rename all downstream → drop view."
3. Auto-generate migration script.
4. Test with historical data → verify no break.
5. Schedule phased rollout.

**Flow D — Live banner affected dashboard**
1. User A viewing Dashboard X containing metric Y.
2. User B proposes change to column Y depends on.
3. Dashboard X user A sees banner "Data change pending — metric Y may refresh in next 15 min."

**Edge cases:**
- Change impact undetermined (external systems) → conservative assume HIGH + manual review.
- Emergency hotfix bypass approval → audit + post-hoc review.
- Partial rollback (subset downstream affected) → snapshot-based rollback.

### 3. 🖥 UX/UI Design

**Pre-change modal**
- Triggered automatically when edit form opens.
- Top: change summary (before/after).
- Middle: impact tree with severity color-coded.
- Right: affected users/teams list.
- Bottom actions: Cancel · Modify · Submit for approval (if CRITICAL) · Apply (if LOW/MEDIUM).

**Approval queue** (`/p2/blast-radius/approvals`)
- Data Steward view: pending requests with full context.
- Per request: approve · reject · request modification · add comment.

**Impact visualization**
- Tree view with expand/collapse per level.
- Node coloring by severity.
- Click node → open in Knowledge Graph context.

**Safe-change wizard**
- AI suggestion step-by-step refactor plan.
- Confirm each phase.

**Live banner**
- Top-of-dashboard yellow banner when change affecting visible data pending.

**States:**
- **Change proposed:** yellow banner "Change pending approval."
- **Approved pending rollout:** countdown "Applied in 5 days (grace period)."
- **Rollback available:** button visible for 30 days post-change.

### 4. 🔐 Security & Authorization

- Trigger impact check: auto on edit form open (no action needed).
- Propose change: role depends on resource (MANAGER for dataset delete, ANALYST for column rename).
- Approve CRITICAL: **MANAGER** or **Data Steward** custom role.
- Emergency bypass: **MANAGER** + MFA + audit.
- Rollback: **MANAGER** + MFA.

Audit: `CHANGE_PROPOSED/APPROVED/REJECTED/APPLIED/ROLLBACKED`.

### 5. 🗄 Data Model

- `change_proposals` — `{ id, enterprise_id, actor_id, change_type, target_ref (node_id), from_state jsonb, to_state jsonb, impact_summary jsonb, severity, status (PROPOSED/APPROVED/REJECTED/APPLIED/ROLLBACKED), created_at, approved_by, applied_at, rollback_available_until }`.
- `change_approvals` — approval chain.
- `change_snapshots` — pre-change state for rollback.

### 6. ⚙️ Backend Behavior

**APIs:**
- `POST /api/v1/enterprise/blast-radius/preview` `{ change_type, target, new_state }` → impact report (synchronous, fast).
- `POST /api/v1/enterprise/blast-radius/propose` create proposal.
- `POST /api/v1/enterprise/blast-radius/proposals/:id/approve` · `reject`.
- `POST /api/v1/enterprise/blast-radius/proposals/:id/apply`.
- `POST /api/v1/enterprise/blast-radius/proposals/:id/rollback`.
- `GET /api/v1/enterprise/blast-radius/approvals` pending queue.

**Background:**
- Impact analyzer: traverses Knowledge Graph (2.21) downstream from target.
- AI refactor assistant: LLM with prompt templates for safe-refactor patterns.
- Live banner emitter: WebSocket push to dashboards viewing affected data.
- Rollback executor: restore snapshot within 30d window.

Validation: change_type enum, target resolves to valid graph node, snapshot captured before apply.

### 7. 📊 Metrics

- `blast_radius.proposals_per_week`.
- `blast_radius.severity_distribution`.
- `blast_radius.approval_cycle_time_median`.
- `blast_radius.rollback_rate` — signal of poor change discipline.
- `blast_radius.impact_detection_recall` (vs manual audit).

---

## 📊 Tóm tắt P2 Module-level Design

- **24 modules** · **~579 leaves** · **Module-level design 7-section** cho mỗi module.
- **Stack phức tạp:** Medallion architecture · Multi-tier analysis · Insights Engine · Knowledge Graph · Blast Radius · Chart Library (~100 types) · Guardrails-validated LLM gateway.
- **Phase 1 MVP core:** 2.0-2.13, 2.15-2.16, 2.18-2.19.
- **Phase 2 advanced:** 2.17 Workflow, 2.20 ROI, 2.21 KG, 2.22 Blast Radius.
- **Next step:** Screen-level breakdown trong [P2_Screens/](./P2_Screens/README.md) folder.

---

*Tạo bởi Business Analyst Team · 2026-04-19 · Companion doc: [P2_Screens/](./P2_Screens/README.md)*







