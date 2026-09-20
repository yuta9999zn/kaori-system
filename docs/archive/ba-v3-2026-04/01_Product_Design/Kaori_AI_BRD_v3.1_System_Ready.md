# KAORI AI PLATFORM
## BRD v3.1 — System-Ready Supplement

> **Mục đích tài liệu này:** Bổ sung 5 dimensions production-level cho BRD v3.0 — đủ chi tiết để engineer viết SRD và test case ngay không cần hỏi thêm.
>
> **Đọc cùng với:** BRD v3.0 (Kaori_AI_BRD_v3.0.md) — tài liệu này là *supplement*, không thay thế v3.0.
>
> **Source of Truth:** Feature Tree v2.5 (Feature_Tree_Kaori_AI_with_Routes.xlsx)
>
> Version: 3.1 · Date: 2026-04-21 · Author: Principal Product Owner

---

## 5 Dimensions — Định nghĩa

| Dimension | Ý nghĩa | Mục đích |
|-----------|---------|---------|
| **D1 — Entry Point & Navigation** | URL pattern, navigation path, deep link, breadcrumb | FE biết route nào cần build |
| **D2 — User Action Granularity** | Từng action → states: empty/loading/error/permission_denied/success | FE + QA biết test case nào cần cover |
| **D3 — Cross-module Flow** | Module A trigger → Module B → output C | Engineer biết dependency để không vỡ flow |
| **D4 — Data Layer Definition** | Table/API source, write target, sync type, billing binding | BE biết query gì, write đâu, khi nào |
| **D5 — Role & Permission** | Role nào có access, level: view/edit/admin, guardrails | Auth layer biết enforce gì |

---

## PRIORITY ORDER
1. Platform Manager (PM)
2. Billing System (end-to-end)
3. Data Pipeline (EP-F06 Wizard + EP-F08 Analysis)

---

## ═══════════════════════════════════════
## SECTION A: PLATFORM MANAGER — Production Detail
## ═══════════════════════════════════════

### A.0 PM — Authentication

#### D1: Entry Point & Navigation
```
Entry: /p1/auth/login
Post-login redirect: /p1/dashboard (SUPER_ADMIN/ADMIN) | /p1/workspaces (SUPPORT)
Breadcrumb: — (auth pages have no breadcrumb)
Deep link protected: Bất kỳ /p1/** → redirect to /p1/auth/login nếu unauthenticated
```

#### D2: User Actions & States

| Action | Trigger | States | Success outcome |
|--------|---------|--------|-----------------|
| Login | Submit form | loading → success / error (wrong cred) / error (rate-limited) / error (MFA required) | JWT access (1h) + refresh (30d) set in HttpOnly cookie |
| Submit MFA code | Submit TOTP | loading → success / error (invalid code) / error (expired) | Token upgraded, redirect to /p1/dashboard |
| Forgot password | Click link | loading → success (email sent) / error (email not found) | Email reset link (HMAC signed, TTL 1h) |
| Reset password | Submit form | loading → success / error (link expired) / error (password too weak) | Password updated, redirect to login |
| Logout | Click button | loading → success | Refresh token revoked, cookie cleared |
| Revoke session | Admin clicks revoke | loading → success / error | Target session invalidated |
| Force logout user | SUPER_ADMIN action | loading → success | All sessions of target user invalidated |

**Empty state:** Login page không có empty state — luôn có form.
**Rate limit UI:** Sau 5 lần thất bại → hiển thị banner: *"Tài khoản bị khóa 15 phút. Thử lại lúc HH:MM."* (countdown timer).

#### D3: Cross-module Flow
```
Login success
  → JWT payload có: { sub: admin_id, role: SUPER_ADMIN|ADMIN|SUPPORT, exp }
  → Middleware verify token mọi /p1/** request
  → Role mismatch → 403 Forbidden
  → Token expired → 401 → FE auto-refresh nếu refresh token còn hạn → nếu không → logout
```

#### D4: Data Layer

| Operation | Table/API | Sync | Notes |
|-----------|-----------|------|-------|
| Validate credentials | `platform_admins` | Sync | Bcrypt verify, cost=12 |
| Check MFA | `platform_admin_mfa` (totp_secret CHAR(64)) | Sync | TOTP 30s window |
| Rate limit | Redis: `auth:ratelimit:{ip}:{email}` | Sync | TTL 15 phút |
| Audit login | `audit_logs` | Async (Kafka) | action=AUTH_LOGIN_SUCCESS/FAIL |
| Session store | Redis: `session:{jti}` | Sync | TTL = access token exp |
| Refresh token | `platform_admin_refresh_tokens` | Sync | Rotated on use |

#### D5: Role & Permission

| Role | Login allowed | Actions available |
|------|---------------|------------------|
| SUPER_ADMIN | ✅ | Full access all PM screens |
| ADMIN | ✅ | All screens except: delete SUPER_ADMIN, platform config |
| SUPPORT | ✅ | Read-only: workspaces, billing view. Write: support notes only |
| — (unauthenticated) | → redirect /p1/auth/login | — |

**Guardrail:** SUPER_ADMIN must have MFA enabled. API returns `409 MFA_REQUIRED` if admin attempts login without MFA setup. Frontend shows forced MFA setup screen.

---

### A.1 PM-F01 — Workspace Management

#### D1: Entry Point & Navigation
```
List:         /p1/workspaces
Detail:       /p1/workspaces/:workspace_id
Create:       /p1/workspaces/new
Edit:         /p1/workspaces/:workspace_id/edit
Breadcrumb:   Platform Manager > Workspaces > [Workspace Name]
Deep link:    /p1/workspaces/:id → loads workspace detail directly
```

#### D2: User Actions & States

| Screen | Action | States | Outcome |
|--------|--------|--------|---------|
| List | Load list | empty (no workspaces yet) / loading / loaded / error (API fail) | Table of workspaces |
| List | Search | loading → filtered results / empty (no match) | Filter by name/industry |
| List | Filter by status | loading → filtered | Filter ACTIVE/TRIAL/SUSPENDED/INACTIVE |
| List | Export CSV | loading → download / error | CSV file download |
| Create | Submit form | loading → success / error (dup name) / error (validation) | New workspace row, private key generated |
| Detail | Load | loading → loaded / error (not found → 404) | Workspace info + quota stats |
| Edit | Submit changes | loading → success / error (validation) | Changes saved, audit log |
| Deactivate | Confirm dialog → click | loading → success / error (last active) | Status → INACTIVE, logins blocked |
| Reactivate | Click | loading → success | Status → ACTIVE, logins re-enabled |

**Empty state — Workspace List:** Khi chưa có workspace nào → hiển thị illustration + CTA "Tạo workspace đầu tiên" → link to /p1/workspaces/new.

#### D3: Cross-module Flow
```
Create Workspace
  → Allocate PostgreSQL schema (schema_name = 'tenant_' + workspace_id)
  → Insert initial lookup data (industry templates, default plan)
  → Generate Private Key (PM-F02) → linked to workspace
  → Trigger email to PM admin: "Workspace XYZ created"

Deactivate Workspace
  → Block login: enterprise_auth middleware returns 403 WORKSPACE_INACTIVE
  → Pause LLM token quota allocation
  → No data deleted (AP-8 soft disable)
  → Billing: pending invoices still generated for unpaid period

Upgrade Plan (from Subscription & Quota EP-F19)
  → Update workspace.plan_id
  → Update quota limits in Redis: quota:{workspace_id}:customers, quota:{workspace_id}:tokens
  → PM-F04 Billing Monitor picks up new plan in next cycle
```

#### D4: Data Layer

| Operation | Table/API | Sync | Notes |
|-----------|-----------|------|-------|
| List workspaces | `workspaces` | Sync | Paginated, 50/page |
| Create workspace | `workspaces` + init schema migration | Sync (blocking) | Alembic migrate per-tenant schema |
| Get workspace detail | `workspaces` JOIN `enterprise_monthly_billing` | Sync | Last 3 months billing included |
| Edit workspace | `workspaces` | Sync | Audit log async Kafka |
| Deactivate | `workspaces.status = INACTIVE` | Sync | + Kafka event workspace.deactivated |
| Quota usage | `enterprise_monthly_billing.unique_customers_billed` | Sync read (batch write) | Current month aggregate |
| Export | `workspaces` full table query | Async (background job) | Background CSV generation, presigned URL |

#### D5: Role & Permission

| Role | List | View Detail | Create | Edit | Deactivate/Reactivate | Export |
|------|------|-------------|--------|------|----------------------|--------|
| SUPER_ADMIN | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| ADMIN | ✅ | ✅ | ✅ | ✅ | ✅ (not own account's) | ✅ |
| SUPPORT | ✅ | ✅ | ❌ | ❌ | ❌ | ✅ |

---

### A.2 PM-F02 — Private Key Management

#### D1: Entry Point & Navigation
```
List:     /p1/workspaces/:workspace_id/keys
Generate: /p1/workspaces/:workspace_id/keys/new  (modal)
Detail:   No separate page — inline in workspace detail tab "Keys"
Breadcrumb: Platform Manager > Workspaces > [Name] > Private Keys
```

#### D2: User Actions & States

| Action | Trigger | States | Outcome |
|--------|---------|--------|---------|
| View keys list | Tab click | loading / loaded (masked keys) / empty (no keys) | Table with: key_id, created_at, status, used_at |
| Generate key | Click "Tạo key mới" | loading → modal show (ONE TIME) / error | Modal shows plaintext key ONCE. User copies. |
| Copy key | Click copy button in modal | instant | Clipboard, counter increments (track) |
| Close modal | Click X or outside | — | Key never shown again. Modal warns "Đây là lần duy nhất bạn thấy key này." |
| Revoke key | Click revoke → confirm dialog | loading → success / error | key.revoked = true, onboarding fails for this key |
| View usage | — | Inline in table: used_at, used_by_ip | — |

**Critical UX rule:** Modal must display key plaintext with:
1. Large monospace font
2. Copy button
3. Warning text: *"Kaori không lưu key này. Đây là lần duy nhất bạn thấy. Hãy sao lưu ngay."*
4. Không thể đóng modal bằng click outside (chỉ đóng bằng nút "Đã sao lưu")

#### D3: Cross-module Flow
```
Generate Key
  → Create key record: { key_hash: SHA256(plaintext), workspace_id, created_by }
  → Return plaintext ONLY in create response (never stored, never returned again)
  → Enterprise Onboarding (EP-F01) validates key_hash

Revoke Key
  → key.revoked = true
  → Enterprise tries to use revoked key → EP-F01 returns 403 KEY_REVOKED
  → Audit log: action=KEY_REVOKED

Successful Key Use (EP-F01 Onboarding)
  → key.used_at = now(), key.used_by_ip = request.ip
  → Key becomes single-use (block reuse by different enterprise)
```

#### D4: Data Layer

| Operation | Table/API | Sync | Notes |
|-----------|-----------|------|-------|
| Store key | `workspace_private_keys` (key_hash CHAR(64), revoked BOOL, used_at TIMESTAMPTZ) | Sync | Never store plaintext |
| Validate key | SELECT WHERE key_hash = SHA256(input) AND revoked = false | Sync | From EP-F01 |
| Revoke | UPDATE workspace_private_keys SET revoked=true | Sync | + Kafka audit event |
| List keys (masked) | SELECT id, LEFT(key_hash, 8) + '...' masked display | Sync | Never expose full hash |

#### D5: Role & Permission

| Role | View Keys | Generate | Revoke |
|------|-----------|----------|--------|
| SUPER_ADMIN | ✅ | ✅ | ✅ |
| ADMIN | ✅ | ✅ | ✅ |
| SUPPORT | ❌ (security) | ❌ | ❌ |

---

### A.3 PM-F04 — Billing Monitor

#### D1: Entry Point & Navigation
```
Main:         /p1/billing
Workspace drill: /p1/billing/:workspace_id
Invoice:      /p1/billing/:workspace_id/invoices/:invoice_id
Breadcrumb:   Platform Manager > Billing > [Workspace Name]
```

#### D2: User Actions & States

| Screen | Action | States | Outcome |
|--------|--------|--------|---------|
| Billing overview | Load | loading / loaded / error | KPI cards + trend chart |
| Billing overview | Select month filter | loading → filtered | Chart + table filtered by month |
| Workspace drill-down | Click workspace row | loading → detail / 404 | Workspace billing detail page |
| Workspace drill-down | Toggle MoM view | instant (client-side) | % change overlay on chart |
| Invoice view | View invoice | loading → loaded / not found | Invoice detail + line items |
| Alert config | Set threshold % | loading → saved / error | Alert threshold updated |
| Export | Click export | background job → download link email / direct download | CSV/Excel billing data |

**Empty state — No billing data yet:** Show placeholder with text: *"Chưa có dữ liệu billing. Dữ liệu sẽ xuất hiện sau khi enterprise chạy pipeline đầu tiên."*

**Alert widget:** Red badge khi workspace >80% quota. Clicking badge → jump to workspace detail.

#### D3: Cross-module Flow
```
Pipeline Wizard Run completes (EP-F06 Step 5)
  → emit Kafka event: pipeline.run.completed { workspace_id, run_id, customer_rows }
  → Billing cron picks up daily:
      UPDATE enterprise_monthly_billing
      SET unique_customers_billed = (
          SELECT COUNT(DISTINCT customer_external_id)
          FROM pipeline_customer_outputs
          WHERE workspace_id = :wid AND billing_month = :month
      )
  → If unique_customers_billed > quota_limit * 0.8:
      → Send alert email to PM admin + workspace Manager
      → Update quota_warning_sent_at

Invoice Generation (cron: 1st of month)
  → Calculate: base_fee + overage + roi_bonus (if applicable)
  → Insert into enterprise_invoices
  → Trigger email delivery (invoice PDF attachment)
  → Update workspace.billing_status

PM-F04 reads: enterprise_monthly_billing (batch, refreshed daily)
PM-F04 does NOT write to billing tables — read-only view into billing engine output
```

#### D4: Data Layer

| Data | Table | Sync | Notes |
|------|-------|------|-------|
| MRR overview | `enterprise_monthly_billing` GROUP BY billing_month | Batch (daily cron) | Materialized or cached |
| Per-workspace billing | `enterprise_monthly_billing` WHERE workspace_id | Batch | |
| Invoice history | `enterprise_invoices` | Sync read | |
| Quota usage % | `unique_customers_billed / quota_limit` | Batch | |
| Alert thresholds | `billing_alert_config` | Sync read | |
| Export | All tables above JOIN | Background async | |

**unique_customers_billed computation:**
```sql
-- Run daily by cron job
INSERT INTO enterprise_monthly_billing (workspace_id, billing_month, unique_customers_billed)
SELECT
    workspace_id,
    DATE_TRUNC('month', run_completed_at) AS billing_month,
    COUNT(DISTINCT customer_external_id) AS unique_customers_billed
FROM pipeline_customer_outputs
WHERE run_completed_at >= DATE_TRUNC('month', CURRENT_DATE)
GROUP BY workspace_id, billing_month
ON CONFLICT (workspace_id, billing_month)
DO UPDATE SET
    unique_customers_billed = EXCLUDED.unique_customers_billed,
    updated_at = NOW();
```

#### D5: Role & Permission

| Role | View billing | Configure alerts | Export |
|------|-------------|-----------------|--------|
| SUPER_ADMIN | ✅ All workspaces | ✅ | ✅ |
| ADMIN | ✅ All workspaces | ✅ | ✅ |
| SUPPORT | ✅ Read-only | ❌ | ✅ |

---

### A.4 PM-F05 — Pilot Conversion Tracking

#### D1: Entry Point & Navigation
```
Main:   /p1/pilots
Detail: /p1/pilots/:workspace_id
Breadcrumb: Platform Manager > Pilot Conversion
```

#### D2: User Actions & States

| Action | States | Outcome |
|--------|--------|---------|
| Load dashboard | loading / loaded / empty (no pilots) | Funnel + KPI cards |
| Filter by industry | loading → filtered | Filtered funnel view |
| Drill-down workspace | loading → detail | Workspace pilot timeline |
| Manual trigger D30 upgrade prompt | loading → success / error | Modal shown in enterprise portal immediately |
| Mark as converted | loading → success | Status: PILOT → ENT, conversion metric updates |

**Empty state:** "Chưa có pilot nào. Tạo workspace pilot đầu tiên tại Workspaces."

#### D3: Cross-module Flow
```
PILOT_PLAN workspace created (PM-F01)
  → Insert into pilot_tracking { workspace_id, pilot_start_date, pilot_end_date }

Daily cron check (runs at 06:00 VN time)
  → IF today = pilot_start_date + 25:
      → Send D25 email (workspace Manager email)
      → Set pilot_tracking.d25_sent_at = now()
  → IF today = pilot_start_date + 30 (pilot_end_date):
      → Set upgrade modal flag in Redis: upgrade_modal:{workspace_id} = true
      → Enterprise portal login → EP-F01 checks flag → show D30 modal

Upgrade (1-click from EP-F01 D30 modal)
  → Update workspace.plan_id = target_plan
  → Update workspace.pilot_status = CONVERTED
  → Recalculate quota limits
  → PM pilot conversion dashboard auto-updates next load
```

#### D4: Data Layer

| Data | Table | Sync | Notes |
|------|-------|------|-------|
| Pilot list | `workspaces WHERE plan_id = PILOT` JOIN `pilot_tracking` | Sync read | |
| D25/D30 flags | `pilot_tracking.d25_sent_at, d30_triggered_at` | Batch (daily cron write) | |
| Conversion rate | COUNT(CONVERTED) / COUNT(ALL) per cohort_month | Batch | Materialized view |
| D30 modal flag | Redis: `upgrade_modal:{workspace_id}` | Sync | TTL 48h, cleared on upgrade |

#### D5: Role & Permission

| Role | View | Manual trigger | Mark converted |
|------|------|---------------|---------------|
| SUPER_ADMIN | ✅ | ✅ | ✅ |
| ADMIN | ✅ | ✅ | ✅ |
| SUPPORT | ✅ | ❌ | ❌ |

---

### A.5 PM-F08 — LLM Provider Management

#### D1: Entry Point & Navigation
```
Main:       /p1/llm
Models:     /p1/llm/models
API Keys:   /p1/llm/keys
Token:      /p1/llm/tokens
Privacy:    /p1/llm/privacy
Prompts:    /p1/llm/prompts
Breadcrumb: Platform Manager > LLM Management > [Sub-section]
```

#### D2: User Actions — Token Quota Management

| Action | States | Outcome |
|--------|--------|---------|
| Set token quota per plan | loading → saved / validation error | `subscription_plans.max_llm_tokens_per_month` updated |
| View token burn rate | loading / loaded (chart) | Daily token usage chart per enterprise |
| Alert when enterprise >80% | Automatic (cron) | Email to PM admin + banner in enterprise portal |
| Block enterprise at 100% | Automatic | LLM calls return 429 QUOTA_EXCEEDED |

#### D3: Cross-module Flow
```
Any LLM call (Insights Engine, Analysis, Report gen...)
  → SH-F05 Internal LLM OR SH-F06 External Gateway
  → Guardrails (SH-F06a) input/output validation
  → If PASS: execute call
  → Log: INSERT inference_logs { workspace_id, model_id, tokens_input, tokens_output, latency_ms, cost_usd }
  → Async: UPDATE token_usage_daily via Kafka consumer
  → Cron: if SUM(tokens_today) > quota * 0.8: trigger alert
  → Cron: if SUM(tokens_month) >= quota: block further LLM calls for workspace
  → Month-end: feed token_cost into enterprise_monthly_billing.llm_tokens_cost

Privacy Mode decision tree:
  User requests LLM call
    → Check enterprise.privacy_mode
    → If INTERNAL_ONLY: route to SH-F05 (Qwen)
    → If HYBRID: use internal unless user explicitly selects external
    → If user selects external:
        → Show confirmation modal: "Dữ liệu của bạn sẽ được gửi ra ngoài Kaori. Xác nhận?"
        → If confirmed: route to SH-F06 (external AI) with PII masking
        → Log privacy decision in audit_logs
```

#### D4: Data Layer

| Data | Table | Sync | Notes |
|------|-------|------|-------|
| Model catalog | `llm_models` (name, provider, version, status) | Sync read | |
| API keys (encrypted) | `llm_api_keys` (provider, encrypted_key AES-GCM, workspace_id nullable) | Sync | Decrypt only server-side |
| Token usage | `token_usage_daily` (workspace_id, model_id, date, tokens_in, tokens_out, cost_usd) | Batch (daily cron) | Partitioned by month |
| LLM call log | `inference_logs` | Async (Kafka) | Partitioned by month |
| Prompt templates | `prompt_templates` (scope, version, content, created_at) | Sync | Append-only versioning |

#### D5: Role & Permission

| Sub-section | SUPER_ADMIN | ADMIN | SUPPORT |
|-------------|-------------|-------|---------|
| View models | ✅ | ✅ | ✅ |
| Deploy/deprecate model | ✅ | ❌ | ❌ |
| View API keys (masked) | ✅ | ✅ | ❌ |
| Add/rotate API keys | ✅ | ✅ | ❌ |
| Set token quotas | ✅ | ✅ | ❌ |
| View token usage | ✅ | ✅ | ✅ |
| Set global privacy default | ✅ | ❌ | ❌ |
| Manage prompt templates | ✅ | ✅ | ❌ |

---

## ═══════════════════════════════════════
## SECTION B: BILLING SYSTEM — End-to-End
## ═══════════════════════════════════════

> Billing system spans 5 modules: SH-F01 (Billing Engine) + SH-F09 (ROI Hybrid) + EP-F19 (Subscription & Quota) + EP-F20 (ROI Billing Report) + Section 6 (Payment UI).

### B.0 System Interaction Layer — Billing End-to-End

```
DATA FLOW:

[Pipeline Wizard Run]
        ↓ Kafka: pipeline.run.completed
[Billing Engine SH-F01]
        ↓ Cron daily: aggregate DISTINCT customers
[enterprise_monthly_billing]
        ↓ Cron 1st of month: calculate invoice
[enterprise_invoices]
        ↓ Email delivery
[Enterprise billing UI (EP-F19 + EP-F20)]
        ↓ Payment
[payment_transactions]
        ↓ Receipt
[enterprise_monthly_billing.paid = true]

NORTH STAR COMPUTATION:
[Decision Events: is_actioned=true + risk_label=HIGH]
        ↓ Cron daily
[north_star_metric_daily.revenue_protected]
        ↓ Dashboard widget (EP-F02)
[Enterprise Dashboard: "Doanh thu đang được bảo vệ = X VND"]

ROI HYBRID BILLING:
[north_star_metric_daily SUM per month]
        ↓ Cron 1st of month (Phase 2 only)
[enterprise_invoices.roi_bonus = 0.015 × SUM(revenue_at_risk_actioned)]
        ↓ CAP at 20,000,000 VND
[enterprise_invoices.total_amount += roi_bonus]
```

### B.1 SH-F01 — Unique Billing Engine

#### D1: Entry Point & Navigation
```
No user-facing URL — backend service only.
Observable via: /p1/billing (PM-F04) and /p2/subscription (EP-F19)
```

#### D2: System Actions & States

| Action | Trigger | States | Outcome |
|--------|---------|--------|---------|
| Daily aggregate | Cron 00:30 VN daily | running / completed / failed (alert ops) | `enterprise_monthly_billing` updated |
| Month-end billing | Cron 01:00 on 1st of month | running / completed / failed | `enterprise_invoices` generated |
| Quota check | Every pipeline run completion | sync check | Kafka event if >80%/100% |

**Anti-gaming validation (run as part of daily aggregate):**
```sql
-- Detect potential gaming: same batch of customers re-submitted multiple times
-- If a workspace submits the same customer_external_ids multiple times in same month
-- COUNT(DISTINCT) naturally handles this — no extra logic needed
-- ANTI-GAMING: we never count pipeline runs, only distinct customers
SELECT COUNT(DISTINCT customer_external_id) -- NOT COUNT(*)
FROM pipeline_customer_outputs
WHERE workspace_id = :wid
  AND DATE_TRUNC('month', run_completed_at) = :billing_month
```

#### D3: Cross-module Flow
```
INPUT EVENTS:
  pipeline.run.completed → from EP-F06 Pipeline Wizard
  decision.actioned → from EP-F08 is_actioned confirmation

OUTPUT:
  → enterprise_monthly_billing (read by PM-F04, EP-F19, EP-F20)
  → enterprise_invoices (read by 6.2 Invoice UI)
  → north_star_metric_daily (read by EP-F02 Dashboard widget)
  → Kafka: billing.quota.warning (→ PM-F04 alert + EP-F19 warning banner)
  → Kafka: billing.quota.exceeded (→ EP-F19 critical modal + feature block)

DEPENDENCY CHAIN:
  EP-F06 → SH-F01 → EP-F19 (quota display)
                   → PM-F04 (admin monitoring)
                   → EP-F02 (dashboard North Star widget)
                   → SH-F09 (ROI Hybrid calc, Phase 2)
```

#### D4: Data Layer — Full Schema Spec

```sql
-- Core billing tables

enterprise_monthly_billing (
    workspace_id        UUID        NOT NULL,
    billing_month       DATE        NOT NULL,  -- First day of month: '2026-04-01'
    unique_customers_billed  INTEGER NOT NULL DEFAULT 0,
    quota_limit         INTEGER     NOT NULL,  -- From subscription plan
    base_fee            NUMERIC(12,2) NOT NULL DEFAULT 0,
    overage_customers   INTEGER     NOT NULL DEFAULT 0,
    overage_fee         NUMERIC(12,2) NOT NULL DEFAULT 0,
    llm_tokens_cost     NUMERIC(12,2) NOT NULL DEFAULT 0,
    roi_bonus           NUMERIC(12,2) NOT NULL DEFAULT 0, -- Phase 2
    total_amount        NUMERIC(12,2) GENERATED ALWAYS AS (base_fee + overage_fee + llm_tokens_cost + roi_bonus) STORED,
    paid                BOOLEAN     NOT NULL DEFAULT false,
    invoice_id          UUID        REFERENCES enterprise_invoices(id),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (workspace_id, billing_month)  -- AP-1: compound PK
)
PARTITION BY RANGE (billing_month);

pipeline_customer_outputs (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    workspace_id        UUID NOT NULL,
    pipeline_run_id     UUID NOT NULL,
    customer_external_id VARCHAR(255) NOT NULL,  -- Enterprise's own customer ID
    run_completed_at    TIMESTAMPTZ NOT NULL,
    churn_probability   NUMERIC(5,4),
    risk_label          VARCHAR(10),  -- HIGH/MEDIUM/LOW
    revenue_at_risk     NUMERIC(12,2),
    INDEX (workspace_id, DATE_TRUNC('month', run_completed_at), customer_external_id)
)
PARTITION BY RANGE (run_completed_at);  -- AP-Partition-1

north_star_metric_daily (
    workspace_id        UUID NOT NULL,
    metric_date         DATE NOT NULL,
    revenue_protected   NUMERIC(12,2) NOT NULL,  -- SUM(revenue_at_risk WHERE is_actioned=true AND risk_label='HIGH')
    actioned_count      INTEGER NOT NULL,
    total_high_risk     INTEGER NOT NULL,
    action_rate         NUMERIC(5,4) GENERATED ALWAYS AS (actioned_count::NUMERIC / NULLIF(total_high_risk, 0)) STORED,
    PRIMARY KEY (workspace_id, metric_date)
)
```

#### D5: Role & Permission
```
SH-F01 is a backend service — no direct user access.
Access control via:
  - PM-F04 (PM admin reads billing data: SUPER_ADMIN/ADMIN/SUPPORT view)
  - EP-F19 (Enterprise reads own quota only: own workspace_id enforced by middleware)
  - EP-F20 (Enterprise reads own billing report: own workspace_id enforced)
```

---

### B.2 North Star Metric — Explicit System Feature

> **Status:** This is a REQUIRED SYSTEM FEATURE. Must be implemented as part of Phase 1. Widget visible Day 1.

#### D1: Entry Point & Navigation
```
Display surfaces:
  /p2/dashboard          → widget "Doanh thu đang được bảo vệ"
  /p2/billing/roi        → ROI report breakdown
  /p1/billing/:workspace_id → PM admin view per workspace
  API: GET /api/v1/billing/north-star?month=2026-04 → JSON
```

#### D2: User Actions & States

| Location | States | Value display |
|----------|--------|---------------|
| EP-F02 Dashboard widget | loading (skeleton) / loaded / empty (no actioned decisions yet) | "X triệu VND được bảo vệ tháng này" |
| Empty state | — | "Chưa có quyết định nào được thực hiện. Xử lý khách HIGH risk để bảo vệ doanh thu." |
| Trend micro-chart | loaded / loading | Last 6 months sparkline |

#### D3: Cross-module Flow
```
Source data:
  decision_events
    WHERE risk_label = 'HIGH'
      AND is_actioned = true
      AND DATE_TRUNC('month', actioned_at) = :target_month

Computation:
  revenue_protected = SUM(revenue_at_risk)
  (updated by cron daily at 00:45 VN → north_star_metric_daily)

Consumers:
  → EP-F02 dashboard widget (reads north_star_metric_daily)
  → EP-F20 ROI Billing Report (reads per billing_month)
  → SH-F09 ROI Hybrid billing (reads monthly sum for invoice)
  → PM-F04 Platform Admin monitoring
```

#### D4: Data Layer

```sql
-- Cron daily computation:
INSERT INTO north_star_metric_daily (workspace_id, metric_date, revenue_protected, actioned_count, total_high_risk)
SELECT
    de.workspace_id,
    CURRENT_DATE - INTERVAL '1 day' AS metric_date,
    SUM(CASE WHEN de.is_actioned = true THEN de.revenue_at_risk ELSE 0 END) AS revenue_protected,
    COUNT(CASE WHEN de.is_actioned = true THEN 1 END) AS actioned_count,
    COUNT(CASE WHEN de.risk_label = 'HIGH' THEN 1 END) AS total_high_risk
FROM decision_events de
WHERE de.risk_label = 'HIGH'
  AND DATE_TRUNC('day', de.created_at) = CURRENT_DATE - INTERVAL '1 day'
GROUP BY de.workspace_id
ON CONFLICT (workspace_id, metric_date)
DO UPDATE SET
    revenue_protected = EXCLUDED.revenue_protected,
    actioned_count = EXCLUDED.actioned_count,
    total_high_risk = EXCLUDED.total_high_risk;
```

#### D5: Role & Permission

| Role | View North Star | Breakdown detail |
|------|----------------|-----------------|
| MANAGER (P2) | ✅ Own workspace | ✅ |
| ANALYST (P2) | ✅ Own workspace | ✅ (read-only) |
| VIEWER (P2) | ✅ Own workspace | ❌ (summary only) |
| SUPER_ADMIN (P1) | ✅ All workspaces | ✅ |

---

### B.3 is_actioned Confirmation — Critical Path Feature

> **Status:** Phase 2, P2. But foundational dependency for ROI Hybrid billing. Must be well-designed.

#### D1: Entry Point & Navigation
```
Entry from:  /p2/analysis (Step 5 results page, HIGH risk customers list)
Entry from:  /p2/decisions (AI Decision Log — filter HIGH risk)
Action URL:  POST /api/v1/decisions/:decision_id/action
Route:       /p2/decisions/:id  (Decision Detail page EP-F16)
Bulk action: /p2/decisions/bulk-action (Phase 2 — batch mark, with evidence upload)
```

#### D2: User Actions & States

| Action | Trigger | States | Outcome |
|--------|---------|--------|---------|
| View HIGH risk customer | Click customer row in Step 5 results | loading → detail | Decision detail with "Đã xử lý?" CTA |
| Mark as actioned | Click "Đã xử lý" button | confirmation dialog → loading → success / error (already actioned) / error (permission denied) | `is_actioned = true`, audit log written |
| View action history | Tab "Lịch sử xử lý" | loading → list / empty | Immutable list of actioned decisions |
| Add evidence note | Textarea in confirmation dialog | required (min 10 chars) | Note stored in `decision_overrides.reason` |

**Confirmation dialog content:**
```
Modal title: "Xác nhận đã xử lý khách hàng HIGH risk"
Body:
  - Tên/ID khách: [customer_name or customer_external_id]
  - Revenue at risk: [XX,XXX,XXX đ]
  - Churn probability: [XX%]
  - Top factors: [3 factors in Vietnamese]
Textarea: "Mô tả hành động bạn đã thực hiện (bắt buộc, tối thiểu 10 ký tự)"
Buttons: [Hủy] [✓ Xác nhận đã xử lý]
```

**Anti-gaming UX:** Không cho bulk select + mark-actioned mà không nhập reason. Bulk action (Phase 2) yêu cầu evidence upload.

#### D3: Cross-module Flow
```
User clicks "Đã xử lý"
  → POST /api/v1/decisions/:id/action { reason: "..." }
  → PDP check: user must have role OPERATOR+ (MANAGER/ANALYST with action permission)
  → Validate: decision.risk_label == 'HIGH' (only HIGH risk decisions can be actioned)
  → UPDATE decision_events SET is_actioned=true, actioned_at=NOW(), actioned_by=user_id
  → INSERT decision_overrides { decision_id, user_id, reason, override_type='ACTIONED' }
  → Kafka event: decision.actioned { workspace_id, decision_id, revenue_at_risk }
  → north_star_metric_daily consumer updates today's revenue_protected
  → north_star_metric_daily → EP-F02 Dashboard widget updates on next refresh (60s)
  → SH-F09 ROI Hybrid billing reads at month-end
```

#### D4: Data Layer

```sql
-- Append-only: no UPDATE to is_actioned after set
ALTER TABLE decision_events ADD CONSTRAINT no_unaction
    CHECK (is_actioned IN (NULL, true));  -- Once true, cannot be set back to false

decision_events (
    id                  UUID PRIMARY KEY,
    workspace_id        UUID NOT NULL,
    customer_external_id VARCHAR(255) NOT NULL,
    risk_label          VARCHAR(10) NOT NULL,  -- HIGH/MEDIUM/LOW
    churn_probability   NUMERIC(5,4) NOT NULL,
    revenue_at_risk     NUMERIC(12,2),
    top_factors         JSONB NOT NULL,  -- min 3 items
    recommended_action  TEXT,
    is_actioned         BOOLEAN DEFAULT NULL,  -- NULL=pending, true=actioned
    actioned_at         TIMESTAMPTZ,
    actioned_by         UUID REFERENCES users(id),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
    -- NO updated_at: immutable after creation (AP-Immute-1)
)
PARTITION BY RANGE (created_at);  -- AP-Partition-1

decision_overrides (
    id                  UUID PRIMARY KEY,
    decision_id         UUID NOT NULL REFERENCES decision_events(id),
    user_id             UUID NOT NULL,
    override_type       VARCHAR(20) NOT NULL,  -- ACTIONED / OVERRIDE / FEEDBACK
    reason              TEXT NOT NULL CHECK (LENGTH(reason) >= 10),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
    -- Immutable: no UPDATE/DELETE
)
```

#### D5: Role & Permission

| Role | View HIGH risk list | Click "Đã xử lý" | Bulk action |
|------|--------------------|--------------------|-------------|
| MANAGER | ✅ | ✅ | ✅ (Ph2) |
| ANALYST | ✅ | ✅ | ❌ |
| OPERATOR | ✅ | ✅ | ❌ |
| VIEWER | ✅ | ❌ | ❌ |

---

### B.4 EP-F19 — Subscription & Quota (Enterprise-facing)

#### D1: Entry Point & Navigation
```
Main:     /p2/subscription
Quota:    /p2/subscription/quota
Plan:     /p2/subscription/plan
Upgrade:  /p2/subscription/upgrade
Breadcrumb: Enterprise Portal > Subscription & Quota
```

#### D2: User Actions & States

| Screen | Action | States | Outcome |
|--------|--------|--------|---------|
| Quota tab | Load | loading / loaded | Gauge: X/Y customers + token gauge |
| Quota tab | Overage forecast | automatic calculation | "Dự báo: bạn sẽ vượt quota trong X ngày nữa" |
| Warning banner (>80%) | Click "Nâng cấp ngay" | → redirect to /upgrade | Upgrade flow |
| Critical modal (>95%) | Auto-trigger | blocking modal | Block feature access until upgrade |
| Plan tab | Load | loading / loaded | Current plan card |
| Upgrade tab | Load | loading / loaded | 4 plan comparison table |
| Upgrade tab | Click plan | loading → payment flow | Payment modal → confirm → plan changed |
| Contact sales | Click | → form modal | Lead form → PM team gets email |

**Quota gauge display logic:**
```
< 50% usage: Green gauge
50–79%: Yellow gauge + text "Lưu ý: đang dùng X% quota"
80–94%: Orange banner: "⚠ Đã dùng 80% quota. Nâng cấp để tiếp tục phân tích."
≥95%: Red modal (blocking): "🛑 Quota gần hết. Tính năng phân tích bị tạm dừng. Nâng cấp ngay."
100%: Red modal (blocking): "🛑 Quota đã hết tháng này. Phân tích mới không khả dụng."
```

#### D3: Cross-module Flow
```
Quota warning trigger chain:
  SH-F01 cron → kafka: billing.quota.warning { workspace_id, usage_pct: 82 }
  → EP-F19 consumer: set banner flag in Redis: quota_warning:{workspace_id}
  → Enterprise portal layout: check flag each page load → show banner

Critical blocking chain:
  usage_pct >= 95
  → Redis: quota_critical:{workspace_id} = true
  → EP-F08 Analysis start → middleware checks flag → returns 429 QUOTA_CRITICAL
  → FE shows blocking modal with upgrade CTA

Upgrade flow:
  User selects plan → click "Nâng cấp"
  → POST /api/v1/subscription/upgrade { plan_id }
  → PDP: only MANAGER role can upgrade
  → Validate: new plan quota > current usage
  → Payment flow (Section 6.1 Payment Methods)
  → On payment success:
      → UPDATE workspace.plan_id
      → UPDATE workspace.quota_limit
      → Clear Redis quota flags
      → Kafka: workspace.plan.upgraded { workspace_id, old_plan, new_plan }
```

#### D4: Data Layer

| Data | Source | Sync |
|------|--------|------|
| unique_customers_billed | `enterprise_monthly_billing` | Batch (daily updated) |
| quota_limit | `workspaces.quota_limit` (from plan) | Sync |
| token_usage | `token_usage_daily` aggregated | Batch |
| token_quota | `subscription_plans.max_llm_tokens_per_month` | Sync |
| Upgrade options | `subscription_plans` WHERE active=true | Sync |

#### D5: Role & Permission

| Role | View Quota | Upgrade Plan | Contact Sales |
|------|-----------|-------------|---------------|
| MANAGER | ✅ | ✅ | ✅ |
| ANALYST | ✅ view | ❌ | ❌ |
| VIEWER | ✅ view (summary) | ❌ | ❌ |

---

### B.5 Payment Methods + Invoice (Section 6.1 & 6.2)

#### D1: Entry Point & Navigation
```
Payment methods:  /p2/billing/payment-methods
Add card:         /p2/billing/payment-methods/add-card  (modal)
Add VietQR:       /p2/billing/payment-methods/vietqr
Invoices:         /p2/billing/invoices
Invoice detail:   /p2/billing/invoices/:invoice_id
Breadcrumb: Enterprise Portal > Billing > [Sub-section]
```

#### D2: User Actions & States

| Action | States | Outcome |
|--------|--------|---------|
| View payment methods | loading / loaded / empty (add first) | List of saved methods |
| Add credit card | form → Stripe iframe loading → saved / error (declined) / error (invalid) | Card saved, set as default |
| Add VietQR | QR code loading → shown | QR for manual bank transfer (static, per workspace) |
| Add Momo/VNPay/ZaloPay | redirect to provider → callback success/fail | Wallet linked |
| Delete payment method | confirm → loading → success / error (last method) | Method removed |
| View invoices | loading / loaded / empty | List sorted by date desc |
| Download invoice PDF | loading → download | PDF with org branding + tax info |
| Pay invoice manually | loading → payment gateway → success / fail | Invoice marked paid |

**Empty state — Payment Methods:** "Chưa có phương thức thanh toán. Thêm thẻ hoặc ví để thanh toán tự động."

#### D3: Cross-module Flow
```
Invoice generation (cron 1st of month)
  → SH-F01 calculates: base_fee + overage + roi_bonus
  → INSERT enterprise_invoices { workspace_id, amount, due_date }
  → Auto-charge default payment method
  → If success: invoice.paid = true, workspace.billing_status = PAID
  → If fail: retry 3 times (D1, D3, D7)
  → If D7 fail: workspace.billing_status = OVERDUE
      → Email overdue notice
      → After D14: workspace.status = SUSPENDED (logins still work, features limited)

Payment webhook (from Stripe/Momo/VNPay)
  → POST /api/v1/billing/webhook (HMAC signature verified)
  → UPDATE payment_transactions.status
  → UPDATE enterprise_invoices.paid = true
  → Kafka: billing.invoice.paid { workspace_id, invoice_id }
  → Clear OVERDUE/SUSPENDED flags
```

#### D4: Data Layer

```sql
payment_methods (
    id                  UUID PRIMARY KEY,
    workspace_id        UUID NOT NULL,
    method_type         VARCHAR(20) NOT NULL,  -- CARD/VIETQR/MOMO/VNPAY/ZALOPAY
    provider_token      TEXT,  -- Stripe payment_method_id or wallet token
    last4               CHAR(4),  -- For cards
    is_default          BOOLEAN NOT NULL DEFAULT false,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
)

enterprise_invoices (
    id                  UUID PRIMARY KEY,
    workspace_id        UUID NOT NULL,
    billing_month       DATE NOT NULL,
    base_fee            NUMERIC(12,2),
    overage_fee         NUMERIC(12,2),
    llm_tokens_cost     NUMERIC(12,2),
    roi_bonus           NUMERIC(12,2),
    total_amount        NUMERIC(12,2),
    currency            CHAR(3) NOT NULL DEFAULT 'VND',
    status              VARCHAR(20) NOT NULL DEFAULT 'PENDING',  -- PENDING/PAID/OVERDUE
    due_date            DATE NOT NULL,
    paid_at             TIMESTAMPTZ,
    pdf_url             TEXT,  -- Presigned S3 URL
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
)

payment_transactions (
    id                  UUID PRIMARY KEY,
    invoice_id          UUID NOT NULL REFERENCES enterprise_invoices(id),
    payment_method_id   UUID REFERENCES payment_methods(id),
    amount              NUMERIC(12,2),
    status              VARCHAR(20),  -- PENDING/SUCCESS/FAILED/REFUNDED
    provider_tx_id      TEXT,  -- External provider transaction ID
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
)
```

#### D5: Role & Permission

| Role | View invoices | Download PDF | Add payment method | Pay invoice |
|------|--------------|-------------|-------------------|-------------|
| MANAGER | ✅ | ✅ | ✅ | ✅ |
| ANALYST | ✅ | ✅ | ❌ | ❌ |
| VIEWER | ❌ | ❌ | ❌ | ❌ |

---

## ═══════════════════════════════════════
## SECTION C: DATA PIPELINE — Production Detail
## ═══════════════════════════════════════

### C.0 Pipeline System Overview

```
PIPELINE FLOW (Wizard EP-F06):

[Step 1: Upload]           → pipeline_configs, file_uploads, bronze_ingestions
         ↓
[Step 2: Schema Detection]  → column_profiles, schema_mappings
         ↓
[Step 3: Data Cleaning]     → cleaning_rules, step_log (append-only), silver layer
         ↓
[Step 4: Analysis Config]   → analysis_configs, privacy_decisions
         ↓
[Step 5: Results]           → decision_events, pipeline_customer_outputs
                            → north_star_metric_daily (async)
                            → enterprise_monthly_billing (daily cron)

SCHEDULING (Phase 2):
  pipeline_schedules (cron expression, next_run_at)
         ↓ background worker
  [Auto-run steps 4+5 with latest data]
         ↓
  unique_customers_billed += new distinct customers
```

### C.1 EP-F06 — Pipeline Wizard

#### D1: Entry Point & Navigation
```
Dashboard CTA:   /p2/dashboard → "Bắt đầu phân tích mới" → /p2/pipelines/new
My Pipelines:    /p2/pipelines
New wizard:      /p2/pipelines/new (step-based URL)
  Step 1:        /p2/pipelines/new/step-1-upload
  Step 2:        /p2/pipelines/new/step-2-schema
  Step 3:        /p2/pipelines/new/step-3-clean
  Step 4:        /p2/pipelines/new/step-4-analyze
  Step 5:        /p2/pipelines/new/step-5-results
Saved result:    /p2/pipelines/:pipeline_id/results
Schedule:        /p2/pipelines/:pipeline_id/schedule  (Phase 2)
Breadcrumb: Enterprise Portal > Data Pipeline > New Analysis
Progress bar: Step 1 → 2 → 3 → 4 → 5 (with completion %)
```

#### D2: Step-by-Step User Actions

**STEP 1 — Upload**

| Action | States | Outcome |
|--------|--------|---------|
| Drag-drop file | dragover effect / file accepted / file rejected (wrong type) | File in drop zone |
| Click browse | file picker → selected / cancelled | File selected |
| Upload starts | progress bar 0→100% (WebSocket) / error (virus detected) / error (size >50MB) | File in Bronze layer |
| Select template | radio list (Retail/Finance/HR/Generic) | Template applied to Step 2 column mapping |
| Remove file | click X | File removed, re-upload prompt |

**Empty state Step 1:** Drop zone with dashed border, icon, text "Kéo thả file CSV/Excel/JSON vào đây, hoặc nhấp để chọn file. Tối đa 50MB."

**STEP 2 — Schema Detection**

| Action | States | Outcome |
|--------|--------|---------|
| Auto-detect runs | loading (spinner) / complete / error (file unreadable) | Column list displayed |
| Map required columns | dropdown per required column (customer_id, date, amount) | Mapping saved |
| Review warnings | — | UI shows: null_rate > 20% columns highlighted yellow |
| Manual override type | dropdown per column | Type updated |
| Click "Tiếp tục" | validation: required columns mapped? / error prompt if not | Proceed to step 3 |

**STEP 3 — Data Cleaning**

| Action | States | Outcome |
|--------|--------|---------|
| Load cleaning suggestions | loading / loaded / empty (data perfect) | Rule cards displayed |
| Toggle rule on/off | instant UI toggle / loading (preview update) | Rule applied/removed |
| Preview before/after | loading → 10-row sample / error | Before: raw, After: cleaned |
| Save cleaning config | loading → success / error | Cleaning rules stored, Silver layer created |
| Step log view | — | Link to view cleaning history (read-only) |

**STEP 4 — Analysis Selection**

| Action | States | Outcome |
|--------|--------|---------|
| Choose analysis type | click card (Churn, Segmentation, Forecast...) | Selected analyses highlighted |
| Privacy toggle | toggle → confirmation modal for external AI | Privacy mode set |
| Advanced settings expand | click "Cài đặt nâng cao" | Parameters form shown |
| Click "Chạy phân tích" | validation → loading → background job started | Job ID returned, redirect to step 5 with polling |

**STEP 5 — Results**

| Action | States | Outcome |
|--------|--------|---------|
| Poll for results | loading (progress bar % from background job) / completed / failed | Results displayed |
| View churn output | loaded | Table: customer_id, risk_label, probability, revenue_at_risk, top_factors |
| Filter by risk level | instant client-side filter | Filtered rows |
| Sort column | instant | Sorted table |
| Click customer row | loading → Decision Detail page | /p2/decisions/:id |
| Click "Đã xử lý" | confirmation modal → loading → success | is_actioned = true |
| Export PDF | loading → download | PDF with branding |
| Export CSV/Excel | loading → download | CSV/XLSX file |
| Save as template | modal → loading → success | Template saved for reuse |

#### D3: Cross-module Flow
```
Step 1 Upload complete
  → file_uploads record created
  → Async: virus scan (ClamAV)
  → Async: Bronze ingestion (parse → store raw parquet to MinIO)
  → Emit: pipeline.file.uploaded { workspace_id, file_id }

Step 2 Schema Detection
  → AI schema detection service reads Bronze layer
  → Writes: column_profiles { column_name, detected_type, null_rate, quality_score }
  → Template applied: pre-fills column mapping based on industry template

Step 3 Cleaning
  → Each cleaning rule generates: step_log entry (append-only)
  → Cleaned data written to Silver layer (PostgreSQL/ClickHouse)
  → quality_score computed post-cleaning, compared to pre-cleaning
  → Knowledge Graph auto-update: new Silver Dataset node + DERIVED_FROM Bronze edge

Step 4 Analysis start
  → Background job created (Celery/worker)
  → Job reads Silver layer data
  → Runs selected analysis models (Churn: XGBoost, Segmentation: K-means)
  → Guardrails validate LLM calls for top_factors generation

Step 5 Results written
  → decision_events INSERT (immutable, for each customer)
  → pipeline_customer_outputs INSERT (for billing)
  → Kafka: pipeline.run.completed { workspace_id, run_id, customer_count }
  → Knowledge Graph auto-update: Model node + PREDICTS_TO Column edge
  → north_star_metric_daily: async update via Kafka consumer
  → enterprise_monthly_billing: async update via daily cron
```

#### D4: Data Layer

```sql
pipeline_configs (
    id                  UUID PRIMARY KEY,
    workspace_id        UUID NOT NULL,
    name                TEXT NOT NULL,
    industry            VARCHAR(50),
    analysis_types      TEXT[] NOT NULL,  -- ['CHURN', 'SEGMENTATION', ...]
    privacy_mode        VARCHAR(20) NOT NULL DEFAULT 'INTERNAL_ONLY',
    column_mappings     JSONB,  -- { customer_id: "col_A", date: "col_B", amount: "col_C" }
    cleaning_rules      JSONB,  -- Array of rule configs
    status              VARCHAR(20) NOT NULL DEFAULT 'DRAFT',  -- DRAFT/RUNNING/COMPLETED/FAILED
    created_by          UUID NOT NULL REFERENCES users(id),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
)

pipeline_runs (
    id                  UUID PRIMARY KEY,
    pipeline_config_id  UUID NOT NULL,
    workspace_id        UUID NOT NULL,
    started_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at        TIMESTAMPTZ,
    status              VARCHAR(20) NOT NULL DEFAULT 'RUNNING',  -- RUNNING/COMPLETED/FAILED
    customer_count      INTEGER,  -- customers processed
    unique_customers    INTEGER,  -- DISTINCT count (for billing)
    error_message       TEXT
)
PARTITION BY RANGE (started_at);

step_log (
    id                  UUID PRIMARY KEY,
    pipeline_run_id     UUID NOT NULL,
    workspace_id        UUID NOT NULL,
    step_number         SMALLINT NOT NULL,
    step_name           VARCHAR(50) NOT NULL,  -- UPLOAD/SCHEMA/CLEAN/ANALYZE/RESULTS
    action_type         VARCHAR(50) NOT NULL,  -- RULE_APPLIED/COLUMN_MAPPED/...
    action_detail       JSONB,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
    -- NO update/delete — AP-Immute-1
)

column_profiles (
    id                  UUID PRIMARY KEY,
    pipeline_run_id     UUID NOT NULL,
    column_name         VARCHAR(255) NOT NULL,
    detected_type       VARCHAR(50),
    null_rate           NUMERIC(5,4),
    quality_score       NUMERIC(5,4),
    sample_values       JSONB  -- First 5 unique values for preview
)
```

**Sync types summary:**
| Step | Sync type | Trigger |
|------|-----------|---------|
| File upload | Async (background) | User upload |
| Virus scan | Async (background after upload) | After file upload |
| Schema detection | Async (background job) | After virus scan passes |
| Cleaning | Sync (immediate preview) + Async (Silver write) | User clicks apply |
| Analysis | Async (background job, 30s–5min) | User clicks "Chạy" |
| Results display | Polling every 5s until job.status=COMPLETED | After analysis start |
| Billing update | Batch cron (daily) | After run complete |

#### D5: Role & Permission

| Step/Action | MANAGER | ANALYST | VIEWER |
|-------------|---------|---------|--------|
| Create new pipeline | ✅ | ✅ | ❌ |
| View all pipelines in org | ✅ | ✅ (own only if ANALYST_LIMITED) | ✅ (own) |
| Run analysis (Step 4) | ✅ | ✅ | ❌ |
| Change privacy to external AI | ✅ | ✅ (must confirm) | ❌ |
| View results (Step 5) | ✅ | ✅ | ✅ (summary) |
| Export results | ✅ | ✅ | ❌ |
| Mark is_actioned | ✅ | ✅ | ❌ |
| Delete pipeline | ✅ | ❌ | ❌ |
| Schedule pipeline (Phase 2) | ✅ | ❌ | ❌ |

---

### C.2 Pipeline Scheduling (Phase 2)

#### D1: Entry Point & Navigation
```
From pipeline list: /p2/pipelines/:id → tab "Lịch chạy tự động"
Schedule config:    /p2/pipelines/:id/schedule
Breadcrumb: Enterprise Portal > Data Pipeline > [Pipeline Name] > Schedule
```

#### D2: User Actions & States

| Action | States | Outcome |
|--------|--------|---------|
| Enable scheduling | toggle ON | Scheduling activated, next_run_at calculated |
| Select frequency | radio (weekly/monthly) + day picker | Cron expression generated |
| Preview next run times | instant | "Lần chạy tiếp theo: Thứ 2, 30/06/2026 08:00" |
| Disable scheduling | toggle OFF | Scheduling paused, no more auto-runs |
| View run history | loading / loaded | Table of past auto-runs: date, status, customers |

#### D3: Cross-module Flow
```
Schedule configured
  → INSERT pipeline_schedules { pipeline_config_id, cron_expr, next_run_at, is_active }

Background scheduler (runs every minute)
  → SELECT schedules WHERE next_run_at <= NOW() AND is_active = true
  → For each: trigger pipeline run (same as manual run Steps 4+5 only — data already in Silver)
  → Update next_run_at per cron expr
  → Kafka: pipeline.scheduled_run.completed
  → Billing engine picks up new unique_customers in next daily cron
```

#### D4: Data Layer

```sql
pipeline_schedules (
    id                  UUID PRIMARY KEY,
    pipeline_config_id  UUID NOT NULL,
    workspace_id        UUID NOT NULL,
    cron_expression     VARCHAR(50) NOT NULL,  -- '0 8 * * 1' = every Monday 8am
    next_run_at         TIMESTAMPTZ NOT NULL,
    last_run_at         TIMESTAMPTZ,
    is_active           BOOLEAN NOT NULL DEFAULT true,
    created_by          UUID NOT NULL,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
)
```

#### D5: Role & Permission

| Action | MANAGER | ANALYST |
|--------|---------|---------|
| Enable/disable schedule | ✅ | ❌ |
| View schedule | ✅ | ✅ |
| View scheduled run history | ✅ | ✅ |

---

### C.3 Analysis — Churn Prediction (Core ML Feature)

#### D1: Entry Point & Navigation
```
Entry:    Pipeline Wizard Step 4 → select "Churn Prediction"
API:      POST /api/v1/analysis/churn/run
Results:  /p2/pipelines/:id/results?type=churn
Explain:  /p2/decisions/:decision_id/explain
```

#### D2: User Actions in Results View

| Action | States | Outcome |
|--------|--------|---------|
| Filter by risk_label | HIGH/MEDIUM/LOW buttons | Filtered customer table |
| Sort by revenue_at_risk | click column header | Sorted desc by default |
| Click customer row | loading → Decision Detail | See individual factors + override |
| View top factors | loaded in row expand | 3 factors in Vietnamese |
| Mark "Đã xử lý" | (see B.3 above) | is_actioned = true |

#### D3: Cross-module Flow
```
Churn analysis run
  → XGBoost model (from Model Registry ST-F04, DEPLOYED state)
  → Input: Silver layer data (customer transactions, engagement)
  → Output per customer: { churn_probability, risk_label, revenue_at_risk, shap_values }
  → Explainability Layer (SH-F03):
      → shap_values → Translate top 3 to Vietnamese
      → INSERT decision_events { customer_external_id, churn_probability, risk_label, top_factors }
  → pipeline_customer_outputs INSERT (for billing)
  → Knowledge Graph: Model node PREDICTS_TO churn_probability Column node
```

#### D4: Data Layer (Churn-specific)

| Output field | Table | Type | Constraint |
|-------------|-------|------|-----------|
| churn_probability | decision_events | NUMERIC(5,4) | CHECK (0 <= x <= 1) |
| risk_label | decision_events | VARCHAR(10) | CHECK IN ('HIGH','MEDIUM','LOW') |
| revenue_at_risk | decision_events | NUMERIC(12,2) | >= 0 |
| top_factors | decision_events | JSONB | CHECK jsonb_array_length >= 3 |
| recommended_action | decision_events | TEXT | NOT NULL when risk_label = 'HIGH' |

**Revenue at risk computation rule:**
```
revenue_at_risk = customer.avg_monthly_revenue × (1 / (1 - churn_probability))
-- Simplified: predicted revenue loss over next 3 months if customer churns
```

#### D5: Role & Permission

| Action | MANAGER | ANALYST | VIEWER |
|--------|---------|---------|--------|
| Run churn analysis | ✅ | ✅ | ❌ |
| View all customers' risk | ✅ | ✅ | ✅ (aggregate only) |
| View individual decision | ✅ | ✅ | ✅ |
| Mark actioned | ✅ | ✅ | ❌ |
| Override decision | ✅ | ❌ | ❌ |

---

## ═══════════════════════════════════════
## SECTION D: UI & SCREEN MAPPING
## ═══════════════════════════════════════

### D.0 Portal Structure Overview

```
Portal 1 — Platform Manager (/p1)
  /p1/auth/login
  /p1/dashboard              → PM-F06 Health Dashboard
  /p1/workspaces             → PM-F01 Workspace List
  /p1/workspaces/new         → PM-F01 Create
  /p1/workspaces/:id         → PM-F01 Detail (tabs: Info, Keys, Billing, Activity)
  /p1/workspaces/:id/keys    → PM-F02 Keys tab
  /p1/billing                → PM-F04 Billing Overview
  /p1/billing/:workspace_id  → PM-F04 Workspace billing drill
  /p1/pilots                 → PM-F05 Pilot Tracking
  /p1/admins                 → PM-F03 Admin Management
  /p1/plans                  → PM-F07 Subscription Plans
  /p1/llm                    → PM-F08 LLM Management
  /p1/llm/models             → PM-F08.1 Model Catalog
  /p1/llm/keys               → PM-F08.2 API Keys
  /p1/llm/tokens             → PM-F08.3 Token Monitor
  /p1/llm/privacy            → PM-F08.4 Privacy Config
  /p1/llm/prompts            → PM-F08.5 Prompt Templates

Portal 2 — Enterprise Portal (/p2)
  /p2/auth/login
  /p2/onboarding             → EP-F01 Onboarding Wizard
  /p2/dashboard              → EP-F02 Enterprise Dashboard
  /p2/authz                  → EP-F00a Authorization
  /p2/branding               → EP-F00 Branding
  /p2/users                  → EP-F03 User Management
  /p2/data/medallion         → EP-F04/05/06 Medallion
  /p2/pipelines              → EP-F06 Pipeline List
  /p2/pipelines/new          → EP-F06 Wizard (5 steps)
  /p2/pipelines/:id/results  → EP-F06 Results
  /p2/pipelines/:id/schedule → Pipeline Scheduling (Ph2)
  /p2/auto-db                → EP-F07 Auto DB Design
  /p2/analysis               → EP-F08 Analysis Hub
  /p2/frameworks             → EP-F09 Analysis Frameworks
  /p2/insights               → EP-F10 Insights Engine
  /p2/risks                  → EP-F11 Risk Management
  /p2/strategy               → EP-F12 Strategy Builder
  /p2/reports                → EP-F13 Reports
  /p2/charts                 → EP-F14 Chart Library
  /p2/decisions              → EP-F15 AI Decision Log
  /p2/decisions/:id          → EP-F16 Decision Detail + Override
  /p2/workflows              → EP-F17 Workflow Builder (Ph2)
  /p2/alerts                 → EP-F18 Alert Rules
  /p2/subscription           → EP-F19 Subscription & Quota
  /p2/billing/roi            → EP-F20 ROI Billing Report
  /p2/billing/invoices       → 6.2 Invoice List
  /p2/billing/payment-methods → 6.1 Payment Methods
  /p2/knowledge-graph        → EP-F21 Knowledge Graph
  /p2/blast-radius           → EP-F22 Blast Radius

Portal 3 — Studio (/p3)
  /p3/auth/login
  /p3/home                   → ST-F01 Studio Home
  /p3/projects               → ST-F02 Project List
  /p3/projects/new           → ST-F02 Create
  /p3/projects/:id           → ST-F03 Project Detail
  /p3/models                 → ST-F04 Model Registry
  /p3/models/:id/versions/:ver → ST-F04 Version Detail
  /p3/training-log           → ST-F05 Training Log
  /p3/reports/composer       → ST-F06 Report Composer
  /p3/prompts                → ST-F07 Prompt Tuning
  /p3/settings               → ST-F08 Studio Settings

Portal 4 — Personal (/p4)
  /p4/auth/login
  /p4/auth/signup
  /p4/dashboard              → PE-F01 Personal Dashboard
  /p4/uploads                → PE-F02 Data Upload
  /p4/library                → PE-F03 Data Library
  /p4/pipelines              → PE-F04 Personal Pipeline
  /p4/goals                  → PE-F05 Goals & Plans
  /p4/goals/:id              → PE-F06 Goal Detail
  /p4/tracking               → PE-F07 Performance Tracking
  /p4/suggestions            → PE-F08 AI Suggestions
  /p4/settings               → PE-F09 Customization

MCP Server (/mcp)
  /mcp/connect               → SH-F10 Client setup wizard
  /mcp/keys                  → SH-F10 API Key management
  /mcp/tools                 → SH-F10 Tool catalog
  /mcp/analytics             → SH-F10 Usage analytics
```

### D.1 Navigation Breadcrumb Spec

```
Pattern: [Portal Name] > [Module Name] > [Screen Name] > [Item]

Examples:
  Platform Manager > Workspaces > Công ty ABC
  Enterprise Portal > Data Pipeline > Phân tích #12 > Kết quả
  Enterprise Portal > Quyết định AI > #d-1234 > Chi tiết
  Studio > Projects > Project Alpha > Members
```

### D.2 Deep Link Security

All deep links follow this guard pattern:
```
1. Unauthenticated → redirect to portal-specific login (/p1|p2|p3|p4/auth/login)
2. Wrong portal (P2 user tries /p1/**) → 403 cross-portal
3. Wrong tenant (P2 user tries another workspace's resource) → 403 cross-tenant
4. Insufficient role (VIEWER tries edit endpoint) → 403 role-mismatch
5. Feature not in plan (PILOT user tries Phase 2 features) → 402 UPGRADE_REQUIRED
```

---

## ═══════════════════════════════════════
## SECTION E: DATA & METRICS LAYER — Explicit Reference
## ═══════════════════════════════════════

### E.1 Core Metric Definitions

| Metric | Formula | Type | Table | When updated |
|--------|---------|------|-------|-------------|
| `unique_customers_billed` | `COUNT(DISTINCT customer_external_id) per workspace per month` | BIGINT | `enterprise_monthly_billing` | Daily cron |
| `revenue_at_risk` | `SUM(avg_monthly_revenue × 1/(1−churn_probability)) per customer` | NUMERIC(12,2) | `decision_events`, `pipeline_customer_outputs` | Per pipeline run |
| `revenue_protected` (North Star) | `SUM(revenue_at_risk WHERE is_actioned=true AND risk_label='HIGH') per month` | NUMERIC(12,2) | `north_star_metric_daily` | Daily cron |
| `action_rate` | `COUNT(is_actioned=true HIGH) / COUNT(risk_label='HIGH')` | NUMERIC(5,4) | `north_star_metric_daily` | Daily cron |
| `churn_probability` | XGBoost model output | NUMERIC(5,4) | `decision_events` | Per pipeline run |
| `quality_score` | Column data quality (0=worst, 1=perfect) | NUMERIC(5,4) | `column_profiles` | Per pipeline step |
| `llm_tokens_cost` | `SUM(tokens_in + tokens_out) × rate per model` | NUMERIC(12,4) | `token_usage_daily` | Daily cron |
| `overage_fee` | `MAX(0, unique_customers - quota) × overage_unit_price` | NUMERIC(12,2) | `enterprise_monthly_billing` | Month-end cron |
| `roi_bonus` | `MIN(0.015 × revenue_protected, 20000000)` | NUMERIC(12,2) | `enterprise_monthly_billing` | Month-end cron (Ph2) |

### E.2 AP Rules Enforcement Summary

| Rule | Where enforced | How |
|------|---------------|-----|
| DISTINCT billing (AP-Billing-1) | SH-F01 cron SQL | COUNT(DISTINCT ...) |
| No FLOAT for money/probability (AP-7) | DB schema, ORM models | NUMERIC(p,s) with constraints |
| No plaintext keys (AP-6) | PM-F02 server code | SHA-256 before INSERT |
| Immutable logs (AP-Immute-1) | DB + ORM | No UPDATE/DELETE routes |
| Compound PK junction (AP-1) | DB schema | PRIMARY KEY (a_id, b_id) |
| Min 1 Manager (AP-Mgr-1) | DB trigger | BEFORE DELETE ON user_roles trigger |
| Fail-secure PDP (AP-Authz-1) | PDP service | try/catch → return DENY |
| Monthly partitions (AP-Partition-1) | DB schema | PARTITION BY RANGE (date) |

### E.3 Kafka Topics — Billing-Critical

| Topic | Publisher | Consumer | Payload |
|-------|-----------|----------|---------|
| `pipeline.run.completed` | EP-F06 Step 5 | SH-F01 billing cron | { workspace_id, run_id, customer_count } |
| `decision.actioned` | EP-F16 / EP-F08 | SH-F01 north star cron | { workspace_id, decision_id, revenue_at_risk } |
| `billing.quota.warning` | SH-F01 cron | EP-F19 UI banner | { workspace_id, usage_pct: 82 } |
| `billing.quota.exceeded` | SH-F01 cron | EP-F19 blocking modal | { workspace_id, usage_pct: 100 } |
| `workspace.plan.upgraded` | 6.1 Payment | PM-F04, EP-F19, SH-F01 | { workspace_id, old_plan, new_plan } |
| `billing.invoice.paid` | 6.2 Webhook handler | PM-F04, EP-F19 | { workspace_id, invoice_id, amount } |
| `authz.role.updated` | EP-F00a.1 | PDP Redis cache invalidate | { workspace_id, user_id } |

---

*BRD v3.1 — System-Ready Supplement*
*Author: Principal Product Owner · Date: 2026-04-21*
*Read with: Kaori_AI_BRD_v3.0.md (business requirements)*
*Next: SRD (Software Requirements Document) built from this supplement*
