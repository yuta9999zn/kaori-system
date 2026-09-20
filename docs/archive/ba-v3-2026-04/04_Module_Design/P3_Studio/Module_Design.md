---
sidebar_position: 3
title: P3 — Studio · Product & UX Design
description: Full 9-module design doc cho Studio portal (Kaori Staff + Enterprise Analyst). Ready cho Figma, API & DB implementation.
tags: [p3, studio, design, ux, api, ml, model-registry, prompt-tuning]
---

# 🎓 P3 — Studio · Product & UX Design

> **Vai trò:** Studio dành cho 2 persona: **Kaori Staff** (in-house ML/data team support đa enterprise) + **Enterprise Analyst** (chuyên viên enterprise focus 1 enterprise mình). Quản lý project, model registry, training log, report composer, custom LLM prompt tuning.
>
> **Phạm vi tài liệu:** 9 module (3.0 → 3.8). Mỗi module gồm 7 phần: Functional Breakdown · User Flow · UX/UI Design · Security & Authorization · Data Model · Backend Behavior · Metrics & Observability.
>
> Version: 1.0 · Ngày: 2026-04-19

---

## 🧭 Nguyên tắc xuyên suốt (áp dụng cho toàn bộ P3)

### Persona matrix

| Role | Type | Scope | Primary mission |
|---|---|---|---|
| `KAORI_STAFF` (Admin) | Internal Kaori | All enterprises | Setup project, build model, support khách enterprise |
| `KAORI_STAFF` (Member) | Internal Kaori | Assigned projects | Train model, write report, deliver tới enterprise |
| `ENTERPRISE_ANALYST` | External enterprise | Chỉ enterprise mình | Analyze own data, write reports, không thấy enterprise khác |

**Multi-tenant isolation rất nghiêm:** ENTERPRISE_ANALYST tuyệt đối không thấy data, project, report của enterprise khác. KAORI_STAFF thấy all theo permission.

### Layout shell P3

```
┌──────────────────────────────────────────────────────────────────┐
│ Top: [Kaori Studio logo] [env] · [Project switcher] · [User]    │
├──────────┬───────────────────────────────────────────────────────┤
│ Sidebar  │  Project breadcrumb · Page title · Page actions       │
│  🏠 Home │  ───────────────────────────────────────────────────  │
│  📂 Proj │                                                       │
│  🤖 Model│   [Main content — tùy module]                         │
│  📈 Train│                                                       │
│  ✍️ Rep  │                                                       │
│  🎯 Promp│                                                       │
│  ⚙️ Set  │                                                       │
├──────────┴───────────────────────────────────────────────────────┤
│ Status: Project context · Role badge · Last sync · Help          │
└──────────────────────────────────────────────────────────────────┘
```

**Project switcher:** dropdown top bar — quan trọng vì Studio user thường jump giữa nhiều project. Persist last selected per user.

### Component kit dùng chung

- `ProjectSwitcher` — dropdown top với search.
- `RoleBadge` — chip hiển thị KAORI_STAFF / ANALYST + scope indicator.
- `ModelVersionCard` — version chip + checksum mini display + status.
- `MetricsTable` — accuracy/precision/recall/F1 với baseline compare.
- `TrainingLogChart` — loss/accuracy by epoch với multi-run compare.
- `PromptEditor` — Monaco với variable autocomplete.

### Role matrix chuẩn cho toàn P3

| Action type | KAORI_STAFF Admin | KAORI_STAFF Member | ENTERPRISE_ANALYST |
|---|:---:|:---:|:---:|
| View any enterprise | ✅ | ✅ (assigned only) | ✅ (own only) |
| Create project | ✅ (any) | ✅ (own scope) | ✅ (own enterprise) |
| Edit project | ✅ | LEAD only | LEAD only |
| Promote model DEPLOYED | ✅ | ❌ | ❌ |
| Send report cross-enterprise | ✅ | ❌ | ❌ |
| Tune custom prompt | ✅ | ✅ | ✅ (own enterprise) |
| Invite Studio member | ✅ | ❌ | ❌ |
| Change member type/scope | ✅ | ❌ | ❌ |

### Quy ước hiển thị

- **Project status chip:** `DRAFT` (xám), `ACTIVE` (xanh), `ARCHIVED` (xám gạch).
- **Model status:** `DRAFT` (xám), `STAGING` (vàng), `DEPLOYED` (xanh), `ARCHIVED` (xám), `ROLLED_BACK` (cam).
- **Training run status:** `QUEUED` (xám) → `RUNNING` (xanh pulse) → `COMPLETED` (xanh) / `FAILED` (đỏ) / `CANCELLED` (cam).

### Cross-cutting services

- **PDP (Authorization)** — gọi cho mọi action với scope check (KAORI_STAFF cross-enterprise vs ENTERPRISE_ANALYST single-enterprise).
- **Model registry** — store + version + checksum (AP-6).
- **Training orchestrator** — submit/track/cancel training jobs.
- **Report fan-out delivery** — gửi report tới multiple enterprise đồng thời.
- **Cross-portal sync với P2** — model deployed → available trong P2 Analysis (tier Advanced); report sent → appears trong P2 Reports inbox.

### Tenant isolation guarantees

- ENTERPRISE_ANALYST queries auto-injected `WHERE enterprise_id = current_user.scope_enterprise_id`.
- KAORI_STAFF queries unfiltered nhưng audit log mọi cross-enterprise access.
- API trả 403 cho ENTERPRISE_ANALYST khi access resource enterprise khác.

---

## 📊 Danh sách 9 module trong P3

| # | Module | Leaves |
|---|---|---:|
| 3.0 | Authentication (P3) | 9 |
| 3.1 | Studio Home | 6 |
| 3.2 | Project List | 6 |
| 3.3 | Project Detail | 8 |
| 3.4 | Model Registry & Version | 8 |
| 3.5 | Training Log | 5 |
| 3.6 | Report Composer & Delivery | 9 |
| 3.7 | Custom LLM Prompt Tuning | 5 |
| 3.8 | Studio Settings | 6 |
| **Tổng** | | **62** |

---

## 3.0 Authentication (P3)

### 1. 🧩 Functional Breakdown

- Đăng nhập Studio User (Kaori Staff / Enterprise Analyst)
- Kích hoạt tài khoản qua email invite
- Quên / Reset mật khẩu
- Đăng xuất
- Đổi mật khẩu
- First Login (force change password)
- MFA / 2FA bắt buộc cho Kaori Staff Admin
- Session Management (JWT + Refresh)
- Rate Limit (5 lần → lock 15 phút)

**Dependencies:** 3.8 Studio Settings (member source), 2.1 Branding nếu Enterprise Analyst (theo enterprise mình), email service.

### 2. 🧭 User Flow

**Flow A — Kaori Staff first login**
1. Studio Admin invite qua 3.8 → Staff nhận email → activate.
2. Set password + accept ToS.
3. KAORI_STAFF Admin role → bắt buộc setup MFA TOTP + backup codes.
4. Welcome tour Studio.
5. Redirect Studio Home.

**Flow B — Enterprise Analyst first login**
1. Studio Admin invite với type=ANALYST + scope=enterprise_id.
2. Branded email theo enterprise (logo + màu).
3. Set password (MFA optional unless enterprise enforce).
4. Tour Studio (chỉ tab thấy được — projects của enterprise mình).
5. Redirect Home.

**Flow C — Daily login**
1. Login → MFA (Staff Admin required, others optional).
2. Auto-detect type → load appropriate menu visibility.
3. Restore last project context (from preferences).

**Edge cases:**
- Staff bị deactivate giữa session → 401 → force logout với message.
- Analyst enterprise deactivated → block login với message "Tổ chức của bạn đang tạm ngưng".
- MFA Staff Admin chưa setup → block + force setup flow trước access portal.

### 3. 🖥 UX/UI Design

**Login screen** (`/p3/auth/login`)
- Kaori Studio logo + tagline.
- Form email + password + checkbox remember device + "Quên mật khẩu".
- Footer "Production environment — actions logged".

**Activation screen** branded theo persona (Staff: Kaori; Analyst: enterprise brand).

**Type detector post-login** — server returns user.type → client load menu accordingly.

**States:** Loading / Generic error / MFA required / Locked countdown / Success redirect.

### 4. 🔐 Security & Authorization

| Action | Role |
|---|---|
| Login | public |
| Activate token | public (token auth) |
| Forgot/reset password | public |
| Change own password | self |
| Setup MFA | self (Staff Admin enforce) |

**Audit:** `STUDIO_LOGIN_SUCCESS/FAILED`, `LOCKED`, `MFA_ENABLED/DISABLED`, `PASSWORD_RESET_*`, `ACTIVATED`.

### 5. 🗄 Data Model

- `studio_users` — `{ id, email, password_hash, type (KAORI_STAFF/ENTERPRISE_ANALYST), scope_enterprise_id nullable, mfa_enabled, mfa_secret_enc, status, created_at }`
- `studio_sessions` — `{ id, user_id, refresh_token_hash, ua, ip, issued_at, revoked_at }`
- `studio_invites` — `{ id, email, type, scope_enterprise_id, token_hash, invited_by, expires_at, accepted_at }`

### 6. ⚙️ Backend Behavior

**APIs:**
- `POST /api/v1/studio/auth/login` · `mfa/verify` · `logout`
- `POST /api/v1/studio/auth/activate/:token`
- `POST /api/v1/studio/auth/forgot-password` · `reset-password`
- `POST /api/v1/studio/auth/change-password`

**Background:**
- Expire invites > 72h.
- Cleanup sessions > 30d.
- MFA enforcement check (daily) cho Staff Admin.

**Validation:** Password policy; email RFC; token TTL.

### 7. 📊 Metrics

- `studio.login.success_rate`, `mfa_adoption (Staff)`, `invite_acceptance_rate`.
- **Alerts:** Login fail spike; cross-enterprise access by Analyst (security incident).

---

## 3.1 Studio Home

### 1. 🧩 Functional Breakdown

- Xem projects được assign
- Activity feed (50 records)
- Shortcut tạo project
- Shortcut compose report
- Role badge hiển thị
- Isolation: Analyst chỉ thấy enterprise mình

**Dependencies:** 3.2 Project List, 3.6 Report Composer, 3.0 Auth (role badge), 5.4 Audit (activity feed).

### 2. 🧭 User Flow

**Flow A — Daily landing (Staff Admin)**
1. Login → land Home.
2. See assigned projects (cards) + recent activity feed.
3. Quick actions: New project, Compose report.

**Flow B — Analyst landing**
1. Login → Home filtered scope enterprise mình.
2. Activity feed shows only own enterprise actions.
3. Cannot see other enterprises (zero leak).

**Edge cases:**
- New user (no projects assigned) → empty state với CTA Setup project.
- Activity feed > 50 → "View all" link to audit log.

### 3. 🖥 UX/UI Design

**Home page** (`/p3/home`)
- Top welcome banner với role badge.
- Project cards grid (assigned projects).
- Activity feed sidebar right.
- Quick actions row top.

**States:** Loading / Loaded / Empty (new user CTA setup).

### 4. 🔐 Security & Authorization

- All authed.
- Scope-aware via PDP (Analyst sees own only).

### 5. 🗄 Data Model

- Read-only aggregates from `studio_projects`, `studio_project_members`, `studio_activity_log`.

### 6. ⚙️ Backend Behavior

- `GET /api/v1/studio/home` → aggregated payload (assigned projects + activity).

### 7. 📊 Metrics

- `studio.home.load_latency_p95`, daily active users (DAU).

---

## 3.2 Project List

### 1. 🧩 Functional Breakdown

- List projects table
- Filter theo enterprise (Kaori Staff)
- Filter theo status (ACTIVE/ARCHIVED/DRAFT)
- Tạo project mới
- Archive project
- Auto-assign creator as lead

**Dependencies:** 3.3 Project Detail, 2.1 Branding (enterprise data), 3.0 Auth.

### 2. 🧭 User Flow

**Flow A — Browse projects (Staff)**
1. Sidebar → Projects.
2. Filter by enterprise + status.
3. Click project → Detail.

**Flow B — Create new project (Staff)**
1. "New project" → form (name, enterprise, description, scope).
2. Submit → creator auto = LEAD.
3. Redirect Detail.

**Flow C — Archive project**
1. Project row menu → Archive.
2. Confirm modal với impact (members, models, reports).
3. Status → ARCHIVED.

**Edge cases:**
- Analyst create project for enterprise khác → blocked.
- Archive with running training → warn + cancel jobs.

### 3. 🖥 UX/UI Design

**List page** (`/p3/projects`)
- Table: Name · Enterprise · Status · Members count · Models count · Last activity · Menu.
- FilterBar: enterprise + status + search.
- "+ New project" button.

**States:** Standard.

### 4. 🔐 Security & Authorization

| Action | Role |
|---|---|
| List | All authed (scope) |
| Create | KAORI_STAFF, ENTERPRISE_ANALYST (own enterprise) |
| Archive | LEAD or KAORI_STAFF Admin |

**Audit:** `PROJECT_CREATED/ARCHIVED`.

### 5. 🗄 Data Model

- `studio_projects` — `{ id, name, enterprise_id, description, status, created_by, created_at, archived_at }`.

### 6. ⚙️ Backend Behavior

- `GET /api/v1/studio/projects?enterprise=&status=`
- `POST /api/v1/studio/projects` (creator auto LEAD)
- `POST /api/v1/studio/projects/:id/archive`

### 7. 📊 Metrics

- Projects per enterprise; archive rate; avg project lifecycle.

---

## 3.3 Project Detail

### 1. 🧩 Functional Breakdown

- Xem info project
- Tab Members (junction AP-1)
- Add/remove members
- Assign role (LEAD/MEMBER/REVIEWER)
- Tab Models
- Tab Reports
- Tab Datasets (Bronze/Silver/Gold snapshot)
- Edit (chỉ lead)

**Dependencies:** 3.4 Model Registry, 3.6 Report Composer, 2.5 Medallion (read snapshot), 3.0 Auth.

### 2. 🧭 User Flow

**Flow A — Open project**
1. Click project → Detail tabs (Overview/Members/Models/Reports/Datasets).
2. Each tab loads relevant data scoped to project.

**Flow B — Add member**
1. Members tab → "Add member".
2. Picker (Studio users) + role selector.
3. Add → email notify.

**Flow C — View dataset snapshot**
1. Datasets tab → see linked datasets từ enterprise's Medallion (read-only, time-snapshot).

**Edge cases:**
- Add member from outside Studio (not invited) → block + suggest invite first.
- Remove last LEAD → block + require promote another first.
- Edit by non-LEAD → action disabled.

### 3. 🖥 UX/UI Design

**Detail page** (`/p3/projects/:id`)
- Header: name + enterprise + status chip + lead avatar.
- Tabs: Overview · Members · Models · Reports · Datasets.
- Edit pencil top-right (LEAD only).

**Members tab** — table với role chips + add/remove/change role.

**States:** Standard.

### 4. 🔐 Security & Authorization

| Action | Role |
|---|---|
| View | Members + KAORI_STAFF Admin |
| Add/remove member | LEAD + KAORI_STAFF Admin |
| Edit info | LEAD |

**Audit:** `PROJECT_MEMBER_ADDED/REMOVED/ROLE_CHANGED`, `PROJECT_EDITED`.

### 5. 🗄 Data Model

- `studio_project_members` — `{ project_id, user_id, role (LEAD/MEMBER/REVIEWER), added_at }` (compound PK AP-1).

### 6. ⚙️ Backend Behavior

- `GET /api/v1/studio/projects/:id`
- `POST /api/v1/studio/projects/:id/members`
- `PATCH /api/v1/studio/projects/:id/members/:user_id { role }`
- `DELETE /api/v1/studio/projects/:id/members/:user_id`

### 7. 📊 Metrics

- Avg members per project; role distribution.

---

## 3.4 Model Registry & Version

### 1. 🧩 Functional Breakdown

- List models
- Click → version detail
- Xem checksum CHAR(64) AP-6
- Xem metrics NUMERIC(5,4) AP-7
- Tab Training Log
- State machine DRAFT → STAGING → DEPLOYED → ARCHIVED
- Promote DEPLOYED (yêu cầu +2% accuracy)
- Rollback version

**Dependencies:** 3.5 Training Log, 2.16 Decision Override (retrain feed), 2.8 Analysis Advanced (consume model), 3.3 Project.

### 2. 🧭 User Flow

**Flow A — Train + register new model**
1. Studio Member train model (external pipeline) → submit version với artifacts (weights + metrics + checksum).
2. Status DRAFT in registry.

**Flow B — Promote to STAGING → DEPLOYED**
1. Model detail → state machine action "Promote to STAGING".
2. Run validation tests → pass → STAGING.
3. Promote DEPLOYED — check accuracy improvement vs current DEPLOYED ≥ +2%.
4. If pass → DEPLOYED, consumed by 2.8 Analysis Advanced.
5. Previous DEPLOYED → ARCHIVED.

**Flow C — Rollback**
1. DEPLOYED model có issue → Detail → "Rollback".
2. Confirm modal → previous DEPLOYED restored.
3. Current → ROLLED_BACK status.

**Edge cases:**
- Promote with accuracy gain < 2% → block + warning.
- Rollback when no previous DEPLOYED → blocked.
- Multiple users promote simultaneously → optimistic lock.

### 3. 🖥 UX/UI Design

**Models tab** trong Project Detail (`/p3/projects/:id` tab Models).
- List models với current version + status chip.

**Model version detail** (`/p3/models/:id/versions/:ver`)
- Header: model name + version + status + checksum mini.
- Tabs: Overview · Metrics · Training Log · Artifacts · Compare.
- State machine action buttons (top): Promote / Rollback / Archive.

**States:** Loading / Loaded / Promote validation in progress / Action confirm modal.

### 4. 🔐 Security & Authorization

| Action | Role |
|---|---|
| View model | Project members |
| Submit DRAFT version | MEMBER, LEAD |
| Promote STAGING | LEAD, KAORI_STAFF Admin |
| Promote DEPLOYED | KAORI_STAFF Admin (4-eyes review) |
| Rollback | KAORI_STAFF Admin + MFA |

**Audit:** `MODEL_VERSION_REGISTERED/PROMOTED/ARCHIVED/ROLLED_BACK` với before/after.

### 5. 🗄 Data Model

- `ml_models` — `{ id, project_id, name, type (classification/regression/...), created_at }`
- `ml_model_versions` — `{ id, model_id, version_number, checksum CHAR(64), metrics jsonb (NUMERIC 5,4), status, artifacts_url, created_by, created_at, deployed_at, archived_at }`

### 6. ⚙️ Backend Behavior

- `POST /api/v1/studio/models/:id/versions` register new
- `POST /api/v1/studio/models/:id/versions/:ver/promote { target_status }`
- `POST /api/v1/studio/models/:id/versions/:ver/rollback`
- `GET /api/v1/studio/models/:id/versions/:ver`

**Validation:** Checksum SHA-256 verify; promote DEPLOYED requires accuracy delta ≥ +2%; reversibility for rollback.

### 7. 📊 Metrics

- `models.deployed_count` per enterprise; promotion success rate; avg accuracy improvement; rollback frequency.

---

## 3.5 Training Log

### 1. 🧩 Functional Breakdown

- Chart loss/accuracy by epoch
- Compare epochs
- Xem hyperparameters
- Xem dataset info
- Readonly (immutable)

**Dependencies:** 3.4 Model Registry, training orchestrator.

### 2. 🧭 User Flow

**Flow A — Inspect training**
1. Model detail → Training Log tab.
2. Charts loss/accuracy/val_loss/val_accuracy by epoch.
3. Hyperparams + dataset info display.

**Flow B — Compare runs**
1. Select 2+ runs → "Compare" button.
2. Side-by-side charts overlay.

**Edge cases:**
- Long training (1000+ epochs) → downsample chart for performance.
- Failed run mid-training → show partial log + failure reason.

### 3. 🖥 UX/UI Design

**Training Log tab** trong Model Version Detail.
- Multi-line chart loss/accuracy với epoch x-axis.
- Hyperparams panel sidebar.
- Dataset info card.
- Compare button.

**States:** Standard + readonly badge.

### 4. 🔐 Security & Authorization

- View: Project members.
- Readonly — no edit/delete (immutable).

### 5. 🗄 Data Model

- `ml_training_runs` — `{ id, model_version_id, hyperparams jsonb, dataset_ref, started_at, completed_at, status, error_message }`
- `ml_training_log_entries` — `{ id, run_id, epoch, loss, accuracy, val_loss, val_accuracy, ts }` (append-only).

### 6. ⚙️ Backend Behavior

- `GET /api/v1/studio/training-runs/:id`
- `GET /api/v1/studio/training-runs/:id/log?from_epoch=&to_epoch=`
- Streaming write từ training orchestrator (Kafka producer → consumer insert).

### 7. 📊 Metrics

- `training.duration_avg`; `training.success_rate`; `training.gpu_hours`.

---

## 3.6 Report Composer & Delivery

### 1. 🧩 Functional Breakdown

- Rich text editor
- Attach files
- Insert chart/analysis từ Gold layer (dùng Chart Library 2.14)
- Chọn enterprise nhận
- Draft autosave 30s
- Send report
- Fan-out delivery
- Preview trước khi gửi
- Isolation: Analyst chỉ enterprise mình

**Dependencies:** 2.14 Chart Library, 2.5 Gold (data source), 2.13 P2 Reports inbox (delivery target), 3.0 Auth, 5.4 Audit.

### 2. 🧭 User Flow

**Flow A — Compose & send (Staff)**
1. Sidebar → Compose Report.
2. Editor: title + body rich text + attach charts + attachments.
3. Choose recipient enterprises (multi-select cho fan-out).
4. Preview → Send.
5. Report appears in P2 Reports inbox của recipient(s) + email notification.

**Flow B — Analyst send (own enterprise only)**
1. Same flow nhưng recipient picker pre-filled với own enterprise (không thể chọn enterprise khác).
2. Send → arrive in own enterprise inbox.

**Edge cases:**
- Cross-enterprise send by Analyst → blocked (PDP enforcement).
- Large attachment > 50MB → chunked upload + cloud link.
- Recipient enterprise deactivated → warn + send anyway, queue for delivery khi reactivate.

### 3. 🖥 UX/UI Design

**Composer page** (`/p3/reports/composer`)
- Top: title input + recipient picker.
- Editor: TipTap rich text với insert chart/attachment buttons.
- Sidebar: chart picker từ 2.14 + Gold dataset browser.
- Footer: Draft autosave indicator + Preview + Send.

**Preview modal** — full PDF-style preview before send.

**Send confirmation modal** — recipients list + delivery method.

**States:** Editing / Autosaving / Saved / Sending / Sent toast.

### 4. 🔐 Security & Authorization

| Action | Role |
|---|---|
| Compose | All authed |
| Send to own enterprise | All authed |
| Send to multiple enterprises | KAORI_STAFF only |
| Edit sent report | Cannot — sent immutable, create revision |

**Audit:** `REPORT_COMPOSED/SENT/REVISED` với recipient list.

### 5. 🗄 Data Model

- `studio_reports` — `{ id, author_id, title, body_html, attachments jsonb, status (DRAFT/SENT), created_at, sent_at }`
- `studio_report_deliveries` — `{ id, report_id, recipient_enterprise_id, delivered_at, opened_at }` (junction).

### 6. ⚙️ Backend Behavior

- `POST /api/v1/studio/reports` create draft
- `PATCH /api/v1/studio/reports/:id` autosave
- `POST /api/v1/studio/reports/:id/send { enterprise_ids }`
- Background: fan-out delivery worker → push vào P2 enterprise reports inbox + email.

**Validation:** Recipient list valid; PDP scope check; attachment size limits.

### 7. 📊 Metrics

- `reports.sent_per_day`; fan-out average; delivery success rate; opened rate.

---

## 3.7 Custom LLM Prompt Tuning

### 1. 🧩 Functional Breakdown

- Tạo prompt template cho ngành/tác vụ
- Test prompt với sample data
- Version prompt
- Share prompt với enterprise
- A/B test 2 prompt versions

**Dependencies:** 1.8 P1 LLM Prompt Templates (cross-portal), 5.5 Internal LLM (test execution), 5.6a Guardrails.

### 2. 🧭 User Flow

**Flow A — Tune custom prompt cho industry**
1. Sidebar → Prompts → New.
2. Editor: prompt text + variables + scope (global/per enterprise).
3. Test với sample data → see output + Guardrails validation.
4. Iterate → save version.

**Flow B — Share with enterprise**
1. Prompt detail → Share → pick enterprise(s).
2. Prompt available trong P2 ANALYST tools dropdown.

**Flow C — A/B test**
1. Create A and B versions.
2. Setup experiment (traffic split, metric, duration).
3. Monitor results trong Experiment dashboard.

**Edge cases:**
- Prompt exceeds context window → warning.
- Test exceeds quota → block + suggest upgrade.
- Conflict version sharing → version lock.

### 3. 🖥 UX/UI Design

**Prompts page** (`/p3/prompts`)
- List prompts với version + scope + last tested.
- "+ New" button.

**Prompt editor** — Monaco với variable autocomplete + test panel right side (input + run + output).

**A/B experiment dashboard** — chart winner over time + statistical significance.

**States:** Editing / Testing / Saved / Sharing / Experiment running.

### 4. 🔐 Security & Authorization

| Action | Role |
|---|---|
| Create prompt | All authed |
| Global scope | KAORI_STAFF Admin |
| Test execution | All authed (quota) |
| Share to enterprise | LEAD or KAORI_STAFF |
| A/B experiment | KAORI_STAFF Admin |

**Audit:** `PROMPT_CREATED/UPDATED/SHARED/EXPERIMENT_STARTED`.

### 5. 🗄 Data Model

- `prompt_templates` (shared với 1.8) — `{ id, scope (global/enterprise), name, content, variables jsonb, status, version }`
- `prompt_template_versions` append-only.
- `prompt_ab_experiments` — `{ id, prompt_a_id, prompt_b_id, traffic_split, metric, duration, status, winner }`.

### 6. ⚙️ Backend Behavior

- `POST /api/v1/studio/prompts` create
- `POST /api/v1/studio/prompts/:id/test { sample_input }`
- `POST /api/v1/studio/prompts/:id/share { enterprise_ids }`
- `POST /api/v1/studio/prompts/:id/experiment { variant_b_id, ... }`

**Validation:** Variable references match placeholders; Guardrails check output before save.

### 7. 📊 Metrics

- Prompt usage frequency; test success rate; A/B experiment conclusion rate.

---

## 3.8 Studio Settings

### 1. 🧩 Functional Breakdown

- List all members
- Invite new member
- Change type KAORI_STAFF / ENTERPRISE_ANALYST
- Scope enterprise_id cho Analyst
- Deactivate member
- Enforce ≥1 KAORI_STAFF admin active

**Dependencies:** 3.0 Auth (invite flow), 1.1 Workspace (enterprise picker for scope), email service.

### 2. 🧭 User Flow

**Flow A — Invite Kaori Staff**
1. Settings → Invite → form (email, name, type=KAORI_STAFF, role=Admin/Member).
2. Send invite.

**Flow B — Invite Enterprise Analyst**
1. Form: type=ENTERPRISE_ANALYST + scope_enterprise_id picker.
2. Send invite branded theo enterprise.

**Flow C — Change member type/scope**
1. Member detail → "Change type/scope".
2. Confirm với impact warning.

**Flow D — Deactivate**
1. Member row → Deactivate → confirm.
2. Block guard: nếu là KAORI_STAFF Admin cuối → block.

**Edge cases:**
- Try downgrade only KAORI_STAFF Admin → blocked.
- Analyst scope changed mid-session → force logout.

### 3. 🖥 UX/UI Design

**Settings page** (`/p3/settings`)
- Tabs: Members · Invites · Policies.
- Members table: Name · Email · Type · Scope · Status · Last login · Menu.

**Invite modal** — type picker + scope conditional (Analyst → enterprise picker).

**States:** Standard.

### 4. 🔐 Security & Authorization

- All actions: KAORI_STAFF Admin only.
- Audit: `STUDIO_MEMBER_INVITED/ACTIVATED/TYPE_CHANGED/SCOPE_CHANGED/DEACTIVATED`.

### 5. 🗄 Data Model

- Reuse `studio_users` + `studio_invites` from 3.0.
- Add `studio_user_history` for type/scope changes audit.

### 6. ⚙️ Backend Behavior

- `GET /api/v1/studio/settings/members`
- `POST /api/v1/studio/settings/members/invite`
- `PATCH /api/v1/studio/settings/members/:id { type, scope_enterprise_id }`
- `POST /api/v1/studio/settings/members/:id/deactivate`

**Validation:** Type+scope consistency (KAORI_STAFF không có scope; ANALYST phải có scope).

### 7. 📊 Metrics

- Studio user count by type; invite acceptance rate.

---
