---
sidebar_position: 2
title: Feature Tree v2.5 — with Routes & Definitions
description: Cây tính năng Kaori AI kèm router (Hybrid portal-prefix) và định nghĩa ngắn cho mọi group + leaf action
tags: [feature, roadmap, routing, router, definition, rbac, abac, knowledge-graph, mcp]
---

# 🌸 KAORI AI PLATFORM — Feature Tree v2.5 (Routes + Definitions)

> **Data Intelligence Platform** — Mọi tính năng kèm router (`/p{n}/<area>/<action>`) và định nghĩa ngắn 1 câu.
>
> Version: 2.5 · Ngày: 2026-04-19 · Trạng thái: Draft · Tổng tiến độ: `0%`

## 🗺 Quy ước Router (Hybrid: Portal prefix + Feature slug)

| Prefix | Portal / Nhóm | Ghi chú |
|--------|---------------|---------|
| `/p1` | Platform Manager | Back-office cho Kaori Platform Admin |
| `/p2` | Enterprise Portal | Core sản phẩm — Data Intelligence cho doanh nghiệp |
| `/p3` | Studio | Môi trường Kaori Staff & Enterprise Analyst |
| `/p4` | Personal | Portal cá nhân (self-signup) |
| `/shared` | System / Infra | API & service dùng chung cross-portal |
| `/billing` | Payment & Subscription | Cross-portal payment flow |
| `/api/v1` | REST API namespace | Được mount song song với UI route |
| `/mcp` | Kaori MCP Server | JSON-RPC 2.0 endpoint cho Claude/Cursor/ChatGPT |

**Cách đọc dòng feature:**

```
- 🔹 **Tên tính năng** — `→ /p2/pipeline/wizard/step1` — *Định nghĩa ngắn.* — `[0%]`
```

**Quy tắc đặt slug:**
- Viết thường, ngăn bằng dấu `-`, không dấu tiếng Việt.
- Theo nghiệp vụ (business slug), không theo tên biến/code.
- Detail page: `/<resource>/:id`; create: `/<resource>/new`; edit: `/<resource>/:id/edit`.
- Settings tab: `/<area>/settings/<tab>`.

---

## 🎛 1. P1 — Platform Manager — `→ /p1` — `[0%]`

> *Back-office dành cho đội Kaori. Quản lý workspace, private key, admin, billing, health, LLM provider và conversion pipeline. Không có self-signup.*

### 🔐 1.0 Authentication (P1) — `→ /p1/auth` — `[0%]`

> *Xác thực SUPER_ADMIN/ADMIN/SUPPORT với MFA bắt buộc cho super admin, rate limit và IP whitelist tùy chọn.*

- 🔹 **Đăng nhập Platform Admin** — `→ /p1/auth/login` — *Form email + password trả JWT 1h, ghi audit login.* — `[0%]`
- 🔹 **Quên mật khẩu → email reset** — `→ /p1/auth/forgot-password` — *Gửi link reset có chữ ký HMAC tới email admin.* — `[0%]`
- 🔹 **Reset mật khẩu (link 1h)** — `→ /p1/auth/reset-password/:token` — *Đổi password qua token, token hết hạn sau 1 giờ, one-time use.* — `[0%]`
- 🔹 **Đăng xuất (invalidate session)** — `→ /p1/auth/logout` — *Revoke refresh token + xoá JWT client-side, push blacklist Redis.* — `[0%]`
- 🔹 **Đổi mật khẩu** — `→ /p1/auth/change-password` — *Bắt nhập password cũ, check BCrypt rồi cập nhật hash mới.* — `[0%]`
- 🔹 **MFA / 2FA bắt buộc cho SUPER_ADMIN** — `→ /p1/auth/mfa` — *TOTP (Google Authenticator) + backup codes, enforce cho role SUPER_ADMIN.* — `[0%]`
- 🔹 **Session Management (JWT 1h + Refresh 30d)** — `→ /p1/auth/sessions` — *Danh sách phiên active + nút revoke từng phiên.* — `[0%]`
- 🔹 **Rate Limit Login (5 lần → lock 15 phút)** — `→ /p1/auth/login` — *Sliding-window Redis counter theo IP + email.* — `[0%]`
- 🔹 **Force logout all sessions (SUPER_ADMIN)** — `→ /p1/auth/sessions/force-logout` — *Xoá toàn bộ refresh token của 1 admin bất kỳ.* — `[0%]`
- 🔹 **IP Whitelist (tùy chọn)** — `→ /p1/auth/ip-whitelist` — *Cho phép enable whitelist CIDR cho tài khoản admin.* — `[0%]`

### 📁 1.1 Quản lý Workspace (PM-F01) — `→ /p1/workspaces` — `[0%]`

> *CRUD workspace doanh nghiệp: tạo/tạm ngưng/kích hoạt, lọc theo plan+status, export CSV.*

- 🔹 **Tạo workspace mới** — `→ /p1/workspaces/new` — *Form nhập tên, plan, industry, khởi tạo schema tenant.* — `[0%]`
- 🔹 **Sửa thông tin workspace (plan, notes)** — `→ /p1/workspaces/:id/edit` — *Cập nhật plan/metadata; log thay đổi sang audit.* — `[0%]`
- 🔹 **Xem chi tiết workspace** — `→ /p1/workspaces/:id` — *Hiển thị info + quota usage + recent activity.* — `[0%]`
- 🔹 **Activate / Deactivate workspace** — `→ /p1/workspaces/:id/status` — *Soft disable: block login nhưng giữ data; có thể reactivate.* — `[0%]`
- 🔹 **Filter workspaces (status, plan)** — `→ /p1/workspaces?status=&plan=` — *Query param filter, server-side pagination.* — `[0%]`
- 🔹 **Search workspaces** — `→ /p1/workspaces?q=` — *Full-text search theo tên + customer_external_id (GIN trigram).* — `[0%]`
- 🔹 **Export danh sách workspace** — `→ /p1/workspaces/export` — *Xuất CSV/Excel toàn bộ workspaces theo filter hiện tại.* — `[0%]`

### 🔑 1.2 Quản lý Private Key (PM-F02) — `→ /p1/keys` — `[0%]`

> *Sinh & revoke khóa onboarding KAORI-XXXX, hash SHA-256 trong DB, hiện raw duy nhất 1 lần.*

- 🔹 **Generate key mới (KAORI-XXXX-XXXX-XXXX)** — `→ /p1/keys/new` — *Sinh key 16 ký tự, lưu hash + plaintext hiển thị lần duy nhất.* — `[0%]`
- 🔹 **Copy key (hiện 1 lần duy nhất)** — `→ /p1/keys/:id/reveal` — *Modal show-once với nút copy clipboard.* — `[0%]`
- 🔹 **Revoke key** — `→ /p1/keys/:id/revoke` — *Đánh dấu revoked=true, từ chối mọi onboarding dùng key này.* — `[0%]`
- 🔹 **Xem lịch sử sử dụng (used_at, used_by_ip)** — `→ /p1/keys/:id/usage` — *Danh sách IP & timestamp đã thử key.* — `[0%]`
- 🔹 **Hash SHA-256 lưu DB (AP-6)** — `→ /p1/keys` — *Internal: store hex(SHA256(key)); không bao giờ lưu plaintext.* — `[0%]`

### 👤 1.3 Quản lý Platform Admin (PM-F03) — `→ /p1/admins` — `[0%]`

> *Mời/deactivate/reset admin; gán role SUPER_ADMIN/ADMIN/SUPPORT; enforce MFA.*

- 🔹 **Invite admin qua email** — `→ /p1/admins/invite` — *Gửi email có link kích hoạt + token 72h.* — `[0%]`
- 🔹 **Gán role (SUPER_ADMIN / ADMIN / SUPPORT)** — `→ /p1/admins/:id/role` — *Dropdown chọn role, hiển thị diff permissions.* — `[0%]`
- 🔹 **Deactivate admin** — `→ /p1/admins/:id/deactivate` — *Disable login + revoke token, giữ audit.* — `[0%]`
- 🔹 **Reset password admin** — `→ /p1/admins/:id/reset-password` — *Gửi email reset thay cho admin đó.* — `[0%]`
- 🔹 **Force logout admin** — `→ /p1/admins/:id/force-logout` — *Revoke toàn bộ refresh token của admin.* — `[0%]`
- 🔹 **Enforce MFA cho SUPER_ADMIN** — `→ /p1/admins/settings/mfa-policy` — *Policy: SUPER_ADMIN buộc bật MFA mới đăng nhập được.* — `[0%]`

### 💰 1.4 Billing Monitor (PM-F04) — `→ /p1/billing` — `[0%]`

> *Giám sát doanh thu, quota, overage theo workspace; alert >80% quota; export báo cáo.*

- 🔹 **Xem tổng quan billing theo tháng** — `→ /p1/billing/overview` — *Card MRR + breakdown plan + trend 12 tháng.* — `[0%]`
- 🔹 **Drill-down theo enterprise** — `→ /p1/billing/enterprises/:id` — *Xem invoice lịch sử + quota usage của 1 enterprise.* — `[0%]`
- 🔹 **Xem quota usage %** — `→ /p1/billing/quota` — *Dashboard gauge %quota consumed theo enterprise.* — `[0%]`
- 🔹 **Aggregate DISTINCT customer_external_id** — `→ /p1/billing/unique-customers` — *Pipeline count duy nhất để tính unit billing.* — `[0%]`
- 🔹 **Alert khi enterprise >80% quota** — `→ /p1/billing/alerts` — *Tạo alert tự động cho Sales khi quota gần cạn.* — `[0%]`
- 🔹 **Tính overage cost tự động** — `→ /p1/billing/overage` — *Cron tính overage = usage - quota × unit_price.* — `[0%]`
- 🔹 **Export báo cáo billing** — `→ /p1/billing/export` — *Xuất Excel/CSV cho accounting team.* — `[0%]`

### 📈 1.5 Pilot Conversion Tracking (PM-F05) — `→ /p1/pilot-conversion` — `[0%]`

> *Theo dõi tỉ lệ Pilot → Enterprise: pipeline view, reminder D25, upgrade prompt D30, 1-click upgrade.*

- 🔹 **Xem conversion rate tổng** — `→ /p1/pilot-conversion/overview` — *KPI card % Pilot → ENT overall.* — `[0%]`
- 🔹 **Drill-down theo tháng** — `→ /p1/pilot-conversion/monthly` — *Bar chart conversion theo cohort tháng.* — `[0%]`
- 🔹 **Pipeline view (Prospect → Pilot → ENT)** — `→ /p1/pilot-conversion/pipeline` — *Funnel kanban 3 giai đoạn.* — `[0%]`
- 🔹 **Filter theo ngành** — `→ /p1/pilot-conversion?industry=` — *Filter kết quả theo RETAIL/FINANCE/LOGISTICS/...* — `[0%]`
- 🔹 **Auto-trigger reminder D25** — `→ /p1/pilot-conversion/triggers/d25` — *Cron ngày 25: gửi email nhắc sắp hết pilot.* — `[0%]`
- 🔹 **Auto-trigger upgrade prompt D30** — `→ /p1/pilot-conversion/triggers/d30` — *Cron ngày 30: hiển thị modal upgrade trong app.* — `[0%]`
- 🔹 **1-click upgrade flow** — `→ /p1/pilot-conversion/:id/upgrade` — *Gắn payment + chuyển plan, migrate data seamless.* — `[0%]`

### 📊 1.6 Platform Health Dashboard (PM-F06) — `→ /p1/health` — `[0%]`

> *Realtime health: KPI cards, chart 30d, alerts, quick-link tới workspace vấn đề.*

- 🔹 **KPI cards (Workspace, MRR, Customers billed)** — `→ /p1/health/kpis` — *3 card headline metric ở top dashboard.* — `[0%]`
- 🔹 **Chart 30 ngày (trend)** — `→ /p1/health/trend` — *Multi-line chart new workspace + revenue 30 ngày.* — `[0%]`
- 🔹 **Alert widget real-time** — `→ /p1/health/alerts` — *Stream WebSocket critical alerts pushed từ backend.* — `[0%]`
- 🔹 **Quick link tới workspace vấn đề** — `→ /p1/health/workspaces-at-risk` — *Click alert → mở trực tiếp workspace detail.* — `[0%]`
- 🔹 **Auto-refresh 5 phút** — `→ /p1/health` — *Polling interval 300s, có toggle pause.* — `[0%]`

### ⚙️ 1.7 Cấu hình Subscription Plans (PM-F07) — `→ /p1/plans` — `[0%]`

> *CRUD plan (giá, quota, tính năng); soft update giữ lịch sử; deactivate plan cũ không ảnh hưởng khách đang dùng.*

- 🔹 **Xem danh sách plans** — `→ /p1/plans` — *Table plans: tên, giá, quota, status.* — `[0%]`
- 🔹 **Sửa giá plan (AP-8 soft update)** — `→ /p1/plans/:id/edit` — *Tạo version mới thay vì overwrite; plan cũ vẫn áp khách đang active.* — `[0%]`
- 🔹 **Sửa quota (customers_per_month)** — `→ /p1/plans/:id/quota` — *Tách slider quota/month, auto apply version mới.* — `[0%]`
- 🔹 **Deactivate plan cũ (soft)** — `→ /p1/plans/:id/deactivate` — *Plan biến mất khỏi upgrade UI nhưng vẫn có khách legacy.* — `[0%]`
- 🔹 **Tạo plan mới** — `→ /p1/plans/new` — *Wizard nhập tên, VND+USD, quota, features.* — `[0%]`

### 🤖 1.8 LLM & AI Provider Management (PM-F08) — `→ /p1/llm` — `[0%]`

> *Quản lý Qwen nội bộ + external AI providers (OpenAI/Claude/Gemini/Azure): model catalog, API key, token quota, privacy mode, prompt template.*

#### 🎛 1.8.1 Provider & Model Catalog — `→ /p1/llm/catalog` — `[0%]`

> *Catalog provider & model + pricing + trạng thái, cho phép deploy version mới qua config.*

- 🔹 **llm_providers lookup (AP-8): KAORI_VLLM_QWEN/OPENAI/ANTHROPIC/GEMINI/AZURE** — `→ /p1/llm/catalog/providers` — *Bảng lookup các provider + type (INTERNAL/EXTERNAL).* — `[0%]`
- 🔹 **llm_models catalog: Qwen 7B/14B/32B/72B + external models** — `→ /p1/llm/catalog/models` — *Bảng model theo provider + context window + giá token.* — `[0%]`
- 🔹 **Model pricing config (USD + VND auto-convert)** — `→ /p1/llm/catalog/pricing` — *Input/output price USD, auto FX sang VND qua rate daily.* — `[0%]`
- 🔹 **Model status machine (AVAILABLE/DEPRECATED/MAINTENANCE)** — `→ /p1/llm/catalog/models/:id/status` — *State machine 3 trạng thái với rule transition.* — `[0%]`
- 🔹 **Deploy new model version qua config** — `→ /p1/llm/catalog/deploy` — *YAML config → trigger vLLM reload.* — `[0%]`
- 🔹 **Model checksum AP-6 (verify weights integrity)** — `→ /p1/llm/catalog/models/:id/checksum` — *SHA-256 checksum weights, kiểm tra integrity khi load.* — `[0%]`

#### 🔑 1.8.2 External AI API Key Management — `→ /p1/llm/api-keys` — `[0%]`

> *Quản lý API key cho OpenAI/Claude/Gemini/Azure — AES-GCM encrypt, rotate quarterly, test connection.*

- 🔹 **Thêm OpenAI API key (AES-GCM encrypted)** — `→ /p1/llm/api-keys/openai/new` — *Mã hoá AES-GCM lưu DB, chỉ decrypt tại gateway.* — `[0%]`
- 🔹 **Thêm Anthropic API key** — `→ /p1/llm/api-keys/anthropic/new` — *Thêm key Claude, cấu hình default model.* — `[0%]`
- 🔹 **Thêm Google Gemini API key** — `→ /p1/llm/api-keys/gemini/new` — *Cấu hình key + project_id + location.* — `[0%]`
- 🔹 **Thêm Azure OpenAI endpoint + key** — `→ /p1/llm/api-keys/azure/new` — *Gồm endpoint URL + deployment name + API version.* — `[0%]`
- 🔹 **API key rotation (quarterly)** — `→ /p1/llm/api-keys/rotation` — *Schedule reminder 90 ngày rotate + wizard thay key.* — `[0%]`
- 🔹 **Test connection trước khi enable** — `→ /p1/llm/api-keys/:id/test` — *Ping /models endpoint provider → verify 200 OK.* — `[0%]`
- 🔹 **Per-enterprise key override (họ dùng API key của họ)** — `→ /p1/llm/api-keys/override` — *Enterprise upload key riêng, tính cost về ví họ.* — `[0%]`

#### 💰 1.8.3 Token Quota & Cost Monitor — `→ /p1/llm/tokens` — `[0%]`

> *Dashboard token quota, cost realtime, cost breakdown, alert >80%, feed vào billing engine.*

- 🔹 **Token quota per plan (max_llm_tokens_per_month)** — `→ /p1/llm/tokens/quota` — *Config max token cho từng plan, lưu trong plans table.* — `[0%]`
- 🔹 **Cost tracking real-time (Prometheus + Grafana)** — `→ /p1/llm/tokens/cost-live` — *Dashboard Grafana nhúng iframe, metric scrape từ vLLM.* — `[0%]`
- 🔹 **Daily aggregation → token_usage_daily** — `→ /p1/llm/tokens/daily` — *Cron tổng hợp token theo ngày × enterprise × model.* — `[0%]`
- 🔹 **Alert khi enterprise >80% token quota** — `→ /p1/llm/tokens/alerts` — *Rule engine trigger email Sales + in-app banner.* — `[0%]`
- 🔹 **Cost breakdown dashboard: provider × model × enterprise** — `→ /p1/llm/tokens/breakdown` — *Cube drill-down 3 chiều cost.* — `[0%]`
- 🔹 **Monthly cost feed vào enterprise_monthly_billing.llm_tokens_used** — `→ /p1/llm/tokens/billing-feed` — *Cron cuối tháng ghi cost vào bảng billing.* — `[0%]`

#### 🛡 1.8.4 Privacy Mode Default — `→ /p1/llm/privacy` — `[0%]`

> *Config privacy mode mặc định (INTERNAL/HYBRID/EXTERNAL) cho enterprise mới + override cấp user.*

- 🔹 **Default INTERNAL_ONLY cho all new enterprises** — `→ /p1/llm/privacy/defaults` — *Enterprise mới mặc định dùng Qwen nội bộ, không rò rỉ external.* — `[0%]`
- 🔹 **Platform Admin toggle default mode (INTERNAL/HYBRID/EXTERNAL)** — `→ /p1/llm/privacy/defaults/edit` — *Dropdown chọn default, có cảnh báo GDPR.* — `[0%]`
- 🔹 **Enterprise Manager override per-analysis** — `→ /p1/llm/privacy/override` — *Cho phép manager chọn per-run external nếu policy cho phép.* — `[0%]`
- 🔹 **User-level force INTERNAL_ONLY (trumps enterprise config)** — `→ /p1/llm/privacy/user-force` — *User có quyền tự khoá mình ở INTERNAL_ONLY, trump enterprise.* — `[0%]`
- 🔹 **Audit log mọi privacy decision** — `→ /p1/llm/privacy/audit` — *Ghi lại subject×resource×decision vào audit table riêng.* — `[0%]`

#### 📝 1.8.5 Prompt Template Management — `→ /p1/llm/prompts` — `[0%]`

> *Catalog prompt template (global + per-enterprise), versioned, rollback, similarity search, A/B.*

- 🔹 **prompt_templates catalog (global + per-enterprise)** — `→ /p1/llm/prompts/catalog` — *Table prompt với scope GLOBAL hoặc ENTERPRISE_ID.* — `[0%]`
- 🔹 **Versioned prompts (append-only versions)** — `→ /p1/llm/prompts/:id/versions` — *Append-only version table, không xoá.* — `[0%]`
- 🔹 **Rollback to previous version** — `→ /p1/llm/prompts/:id/versions/:ver/rollback` — *Tạo version mới copy từ version cũ.* — `[0%]`
- 🔹 **Similarity search (pgvector) — tìm prompt tương tự** — `→ /p1/llm/prompts/search` — *Embedding + ANN search trên pgvector.* — `[0%]`
- 🔹 **Phase 2: Visual prompt editor UI** — `→ /p1/llm/prompts/editor` — *Editor WYSIWYG với variable injection.* — `[0%]`
- 🔹 **Phase 2: A/B testing prompts (prompt_ab_experiments)** — `→ /p1/llm/prompts/ab` — *Setup 2 variant + traffic split + winner metric.* — `[0%]`

---

## 🏢 2. P2 — Enterprise Portal (Data Intelligence Core) — `→ /p2` — `[0%]`

> *Portal chính cho doanh nghiệp. Ingest data → Medallion → Multi-tier Analysis → Frameworks → Insights → Reports + Knowledge Graph + Blast Radius. Authz 3 tầng RBAC/ABAC/Hybrid.*

### 🔐 2.0 Authentication (P2) — `→ /p2/auth` — `[0%]`

> *Enterprise User đăng nhập qua invite hoặc private key, MFA optional, SSO Phase 2.*

- 🔹 **Đăng nhập Enterprise User** — `→ /p2/auth/login` — *Form email + password + remember me, JWT + refresh.* — `[0%]`
- 🔹 **Kích hoạt tài khoản qua email invite** — `→ /p2/auth/activate/:token` — *Set password lần đầu qua link invite.* — `[0%]`
- 🔹 **Quên mật khẩu → email reset** — `→ /p2/auth/forgot-password` — *Gửi link reset chữ ký HMAC TTL 1h.* — `[0%]`
- 🔹 **Reset mật khẩu (link 1h)** — `→ /p2/auth/reset-password/:token` — *One-time token, bcrypt new password.* — `[0%]`
- 🔹 **Đăng xuất** — `→ /p2/auth/logout` — *Revoke refresh + clear cookie, redirect /login.* — `[0%]`
- 🔹 **Đổi mật khẩu** — `→ /p2/auth/change-password` — *Yêu cầu password cũ, policy min 10 ký tự + ký tự đặc biệt.* — `[0%]`
- 🔹 **First Login (force change password cho invited user)** — `→ /p2/auth/first-login` — *Redirect bắt buộc sau lần login đầu tiên.* — `[0%]`
- 🔹 **MFA / 2FA optional** — `→ /p2/auth/mfa` — *User tự bật TOTP, manager có thể enforce theo org policy.* — `[0%]`
- 🔹 **Session Management (JWT + Refresh Token)** — `→ /p2/auth/sessions` — *Xem danh sách phiên + revoke từng phiên.* — `[0%]`
- 🔹 **Rate Limit (5 lần → lock 15 phút)** — `→ /p2/auth/login` — *Sliding window per IP+email.* — `[0%]`
- 🔹 **SSO (OAuth Google/Microsoft — Phase 2)** — `→ /p2/auth/sso/:provider` — *OAuth2 redirect, link account theo email domain.* — `[0%]`

---

### 🛡 2.0a Authorization — RBAC + ABAC + Hybrid (EP-F00a) — `→ /p2/authz` — `[0%]`

> *Phân quyền 3 tầng: RBAC (role+permission), ABAC (rule attribute-based), Hybrid PDP hợp nhất cả 2. Cross-portal P1/P2/P3/P4.*

#### 🎭 2.0a.1 RBAC — Role-Based Access Control (Phase 1) — `→ /p2/authz/rbac` — `[0%]`

> *Catalog ~80 permission atomic, 10 system role cố định, assign/revoke/expiry, cache Redis 15 phút.*

- 🔹 **Catalog permissions (~80 atomic permissions: resource:action)** — `→ /p2/authz/rbac/permissions` — *Bảng permission chuẩn resource:action, seeded migration.* — `[0%]`
- 🔹 **SYSTEM roles cố định (10 roles cross-portal)** — `→ /p2/authz/rbac/roles` — *Roles seed: SUPER_ADMIN, MANAGER, ANALYST, VIEWER... không cho xoá.* — `[0%]`
- 🔹 **role_permissions junction (AP-1)** — `→ /p2/authz/rbac/roles/:id/permissions` — *Table N-N giữa role và permission.* — `[0%]`
- 🔹 **user_role_assignments junction (AP-1) cross-portal** — `→ /p2/authz/rbac/users/:id/roles` — *N-N user × role, có scope portal & enterprise.* — `[0%]`
- 🔹 **Assign role cho user (by Manager/Admin)** — `→ /p2/authz/rbac/assign` — *Manager chọn user + role + optional expiry.* — `[0%]`
- 🔹 **Revoke role** — `→ /p2/authz/rbac/revoke` — *Xoá assignment + invalidate Redis cache.* — `[0%]`
- 🔹 **Multi-role per user (MANAGER + ANALYST cùng lúc)** — `→ /p2/authz/rbac/users/:id/roles` — *Compound PK user_id+role_id, union permission khi check.* — `[0%]`
- 🔹 **Role expiry (temporary role — TTL)** — `→ /p2/authz/rbac/assignments/:id/expiry` — *Expiry datetime, cron daily tự revoke.* — `[0%]`
- 🔹 **Min 1 MANAGER active per enterprise** — `→ /p2/authz/rbac/guardrails/manager-min` — *DB trigger chặn hành động làm 0 MANAGER.* — `[0%]`
- 🔹 **Permission check middleware (Java + Python)** — `→ /p2/authz/rbac/middleware` — *Spring filter + FastAPI dependency gọi PDP.* — `[0%]`
- 🔹 **Redis cache role-permission TTL 15 phút** — `→ /p2/authz/rbac/cache` — *Cache per-user permission set, TTL 900s.* — `[0%]`
- 🔹 **Invalidate cache qua Kafka event khi role update** — `→ /p2/authz/rbac/cache/invalidate` — *Topic authz.role.updated broadcast.* — `[0%]`

#### 🎯 2.0a.2 Custom Roles per Enterprise (Phase 2) — `→ /p2/authz/rbac/custom-roles` — `[0%]`

> *Enterprise Manager tự tạo role từ permission catalog, giới hạn theo plan.*

- 🔹 **Enterprise Manager tự tạo custom role** — `→ /p2/authz/rbac/custom-roles/new` — *Form tạo role + chọn permission + gán tên hiển thị.* — `[0%]`
- 🔹 **Pick permissions từ catalog** — `→ /p2/authz/rbac/custom-roles/new?mode=picker` — *Multi-select tree permission grouped by resource.* — `[0%]`
- 🔹 **Clone existing role làm starting point** — `→ /p2/authz/rbac/custom-roles/new?cloneFrom=:id` — *Duplicate role + cho đổi tên & permission.* — `[0%]`
- 🔹 **Max 20 custom roles/enterprise (ENT BASIC), unlimited ENT MAX** — `→ /p2/authz/rbac/custom-roles` — *Enforce limit server-side theo plan.* — `[0%]`
- 🔹 **Warning khi role over-privileged (> 50 permissions)** — `→ /p2/authz/rbac/custom-roles/:id/warnings` — *UI hiển thị warning gom quá nhiều quyền.* — `[0%]`

#### 🧩 2.0a.3 ABAC — Attribute-Based Access Control (Phase 2) — `→ /p2/authz/abac` — `[0%]`

> *Policy dựa attribute (subject/resource/env), DSL + JSON AST, combining algorithm DENY_OVERRIDES.*

- 🔹 **abac_policies table với condition DSL + compiled JSON AST** — `→ /p2/authz/abac/policies` — *Lưu policy dưới dạng DSL + AST compile cache.* — `[0%]`
- 🔹 **Policy effect: ALLOW / DENY** — `→ /p2/authz/abac/policies/:id` — *Mỗi policy ra 1 effect, dùng trong combining.* — `[0%]`
- 🔹 **Combining algorithm: DENY_OVERRIDES (default), PERMIT_OVERRIDES, FIRST_APPLICABLE** — `→ /p2/authz/abac/combining` — *Pick algorithm ở scope global hoặc per resource.* — `[0%]`
- 🔹 **Attribute sources: SUBJECT (user) / RESOURCE / ACTION / ENVIRONMENT** — `→ /p2/authz/abac/attributes` — *Resolver plug-in theo nguồn attribute.* — `[0%]`
- 🔹 **Subject attributes: role, department, region, clearance_level, custom** — `→ /p2/authz/abac/attributes/subject` — *Từ user profile + custom fields.* — `[0%]`
- 🔹 **Resource attributes: owner_id, confidentiality, team, tags (JSONB)** — `→ /p2/authz/abac/attributes/resource` — *Từ row metadata, lấy lúc fetch resource.* — `[0%]`
- 🔹 **Environment attributes: current_time, ip_address, device_type, day_of_week** — `→ /p2/authz/abac/attributes/environment` — *Lấy từ request context.* — `[0%]`
- 🔹 **Operators: EQ, NEQ, IN, NOT_IN, GT, LT, CONTAINS, MATCHES_REGEX** — `→ /p2/authz/abac/operators` — *Built-in operator set dùng trong DSL.* — `[0%]`
- 🔹 **Built-in policy: "Deny cross-tenant access" priority 1000** — `→ /p2/authz/abac/policies/builtin/cross-tenant` — *Policy nền tảng chặn truy cập ngoài tenant.* — `[0%]`
- 🔹 **Built-in policy: "Pilot expiry block"** — `→ /p2/authz/abac/policies/builtin/pilot-expiry` — *Block tính năng paid sau ngày hết pilot.* — `[0%]`
- 🔹 **Built-in policy: "PII masking External AI"** — `→ /p2/authz/abac/policies/builtin/pii-mask` — *Bắt buộc mask PII nếu call external AI.* — `[0%]`
- 🔹 **Built-in policy: "Business-hours decision override"** — `→ /p2/authz/abac/policies/builtin/business-hours` — *Chỉ cho AI auto-decide trong giờ làm việc, ngoài giờ cần manual.* — `[0%]`

#### 🏗 2.0a.4 Policy Decision Point (PDP) — Hybrid Engine — `→ /p2/authz/pdp` — `[0%]`

> *Java service chạy 2 bước (RBAC gate → ABAC eval), fail-secure default DENY, p99 <20ms hybrid.*

- 🔹 **PDP service (Java Spring Boot bean)** — `→ /p2/authz/pdp/service` — *Spring bean singleton, hỗ trợ batch decisions.* — `[0%]`
- 🔹 **Step 1: RBAC gate check (~1ms với Redis cache)** — `→ /p2/authz/pdp/rbac-gate` — *Load permission set từ cache, check fast-fail.* — `[0%]`
- 🔹 **Step 2: ABAC evaluation (policies fetch + AST eval)** — `→ /p2/authz/pdp/abac-eval` — *Eval tree expression với attribute resolver.* — `[0%]`
- 🔹 **Attribute resolver (fetch từ user/resource/env context)** — `→ /p2/authz/pdp/attribute-resolver` — *Plug-in pattern cho mỗi nguồn.* — `[0%]`
- 🔹 **Combining algorithm implementation** — `→ /p2/authz/pdp/combining` — *DENY_OVERRIDES default + hai cái khác optional.* — `[0%]`
- 🔹 **Fail-secure default: DENY khi PDP timeout/error** — `→ /p2/authz/pdp/fail-secure` — *Timeout 50ms → trả DENY + alert ops.* — `[0%]`
- 🔹 **p99 < 5ms RBAC-only** — `→ /p2/authz/pdp/slo` — *SLO monitoring RBAC-only branch.* — `[0%]`
- 🔹 **p99 < 20ms Hybrid (≤3 policies)** — `→ /p2/authz/pdp/slo` — *SLO hybrid với policy tối đa 3.* — `[0%]`
- 🔹 **p99 < 50ms Hybrid (>3 policies) — alert nếu vượt** — `→ /p2/authz/pdp/slo/alerts` — *Alert khi p99 > 50ms, cảnh báo model phức tạp.* — `[0%]`
- 🔹 **Async decision log qua Kafka** — `→ /p2/authz/pdp/decision-log` — *Publish event authz.decision → Kafka → audit sink.* — `[0%]`

#### 🎨 2.0a.5 Policy Builder UI (Phase 2) — `→ /p2/authz/abac/builder` — `[0%]`

> *Visual rule builder + DSL editor + policy simulation + impact analysis + template.*

- 🔹 **Visual rule builder (drag-drop conditions)** — `→ /p2/authz/abac/builder/visual` — *Kéo thả block attribute + operator + value.* — `[0%]`
- 🔹 **DSL editor với syntax highlighting** — `→ /p2/authz/abac/builder/dsl` — *Monaco editor + Tree-sitter grammar.* — `[0%]`
- 🔹 **Policy simulation (test với sample subject/resource)** — `→ /p2/authz/abac/builder/simulate` — *Form điền ngữ cảnh, trả ALLOW/DENY + reason.* — `[0%]`
- 🔹 **Policy version history + rollback** — `→ /p2/authz/abac/policies/:id/versions` — *Version append-only, rollback tạo version mới.* — `[0%]`
- 🔹 **Policy impact analysis (xem có bao nhiêu user/resource affected)** — `→ /p2/authz/abac/policies/:id/impact` — *Dry-run policy trên sample data.* — `[0%]`
- 🔹 **Template policies (10 pre-built: tenant isolation, PII, time-based, ...)** — `→ /p2/authz/abac/templates` — *Catalog policy template, clone để customize.* — `[0%]`

#### 🔄 2.0a.6 Delegated Permissions (Phase 3) — `→ /p2/authz/delegation` — `[0%]`

> *User A ủy quyền tạm B (max 30d, no-recursive), bắt buộc reason, audit đầy đủ.*

- 🔹 **User A ủy quyền user B hành động tạm thời** — `→ /p2/authz/delegation/new` — *Form chọn delegatee + scope + reason.* — `[0%]`
- 🔹 **Max 30 ngày TTL** — `→ /p2/authz/delegation/policy` — *Enforce TTL tối đa 30d.* — `[0%]`
- 🔹 **Không recursive (B không delegate tiếp)** — `→ /p2/authz/delegation/policy` — *Rule chặn chain delegation > 1 cấp.* — `[0%]`
- 🔹 **Reason bắt buộc** — `→ /p2/authz/delegation/new` — *Textarea reason min 10 ký tự.* — `[0%]`
- 🔹 **Revoke anytime** — `→ /p2/authz/delegation/:id/revoke` — *Delegator hoặc admin có thể revoke.* — `[0%]`
- 🔹 **Audit log đầy đủ** — `→ /p2/authz/delegation/audit` — *Ghi action delegated vào audit partition riêng.* — `[0%]`

#### 📊 2.0a.7 Authorization Decision Audit — `→ /p2/authz/audit` — `[0%]`

> *Authorization decision log partitioned monthly, DENY dashboard + explainability cá nhân.*

- 🔹 **authorization_decisions PARTITIONED monthly** — `→ /p2/authz/audit/decisions` — *Table partitioned theo tháng, retention 90 ngày.* — `[0%]`
- 🔹 **Log mọi ALLOW/DENY với reason + attributes snapshot** — `→ /p2/authz/audit/decisions/:id` — *Lưu context đầy đủ cho forensic.* — `[0%]`
- 🔹 **Retention 90 ngày** — `→ /p2/authz/audit/retention` — *Cron xoá partition cũ > 90 ngày.* — `[0%]`
- 🔹 **DENY dashboard (monitor denied access patterns)** — `→ /p2/authz/audit/denies` — *Dashboard top DENY theo resource + user.* — `[0%]`
- 🔹 **Explainability: "Why was I denied?" cho user view own** — `→ /p2/authz/audit/why-denied` — *User tự mở trace decision của mình.* — `[0%]`
- 🔹 **Sampled logging khi volume cao (10% ALLOW + 100% DENY)** — `→ /p2/authz/audit/sampling` — *Config sampling rate, giảm cost log.* — `[0%]`

#### 🔍 2.0a.8 Compliance & Reporting — `→ /p2/authz/compliance` — `[0%]`

> *Role matrix, drift detection, privilege creep, export SOC 2 PDF, policy coverage.*

- 🔹 **Role matrix report (ai có quyền gì)** — `→ /p2/authz/compliance/role-matrix` — *Ma trận user × permission, export PDF/XLSX.* — `[0%]`
- 🔹 **Permission drift detection (role bị thay đổi bất thường)** — `→ /p2/authz/compliance/drift` — *Diff role theo thời gian, alert nếu +permission đột ngột.* — `[0%]`
- 🔹 **Privilege creep analysis (user tích lũy nhiều roles theo thời gian)** — `→ /p2/authz/compliance/creep` — *Phát hiện user tích quá nhiều role cao.* — `[0%]`
- 🔹 **Export permission audit (PDF cho SOC 2)** — `→ /p2/authz/compliance/export` — *Sinh PDF có branding + chữ ký cho SOC2.* — `[0%]`
- 🔹 **Policy coverage report (resource nào chưa có policy)** — `→ /p2/authz/compliance/coverage` — *Báo cáo gap policy theo resource.* — `[0%]`

---

### 🏛 2.1 Organization Branding & Customization (EP-F00) — `→ /p2/branding` — `[0%]`

> *Tuỳ biến thương hiệu: tên, logo, màu, theme, subdomain, email + PDF branding.*

- 🔹 **Đặt tên tổ chức** — `→ /p2/branding/identity` — *Text input tên hiển thị toàn portal.* — `[0%]`
- 🔹 **Upload logo / avatar tổ chức** — `→ /p2/branding/logo` — *Uploader resize + store S3 + CDN.* — `[0%]`
- 🔹 **Chọn màu sắc thương hiệu (primary / secondary / accent)** — `→ /p2/branding/colors` — *Color picker 3 tông + preview realtime.* — `[0%]`
- 🔹 **Chọn theme sáng/tối** — `→ /p2/branding/theme` — *Switch light/dark, lưu theo org.* — `[0%]`
- 🔹 **Preview trước khi áp dụng** — `→ /p2/branding/preview` — *Modal xem dashboard demo với brand mới.* — `[0%]`
- 🔹 **Custom subdomain (vd: mycompany.kaori.ai) — Phase 2** — `→ /p2/branding/subdomain` — *Setup CNAME + cert tự động qua Let's Encrypt.* — `[0%]`
- 🔹 **Custom email template branding (logo trong email invite)** — `→ /p2/branding/email` — *MJML template có variable logo + màu.* — `[0%]`
- 🔹 **Custom PDF report header branding** — `→ /p2/branding/pdf` — *Header/footer PDF chèn logo + tên org.* — `[0%]`

### 🚪 2.2 Onboarding + Pilot Flow (EP-F01) — `→ /p2/onboarding` — `[0%]`

> *Flow nhập private key → khai báo company → invite member → pilot 30 ngày → upgrade.*

- 🔹 **Nhập private key** — `→ /p2/onboarding/key` — *Input KAORI-XXXX-XXXX-XXXX, verify hash.* — `[0%]`
- 🔹 **Auto-format key input** — `→ /p2/onboarding/key` — *Auto chèn dấu gạch ngang mỗi 4 ký tự.* — `[0%]`
- 🔹 **Validate key hash** — `→ /p2/onboarding/key/validate` — *API POST verify hash trùng, không lộ plaintext.* — `[0%]`
- 🔹 **Rate limit 5 lần thử/phút** — `→ /p2/onboarding/key` — *Redis counter chống brute force.* — `[0%]`
- 🔹 **Điền thông tin công ty (tên, industry, timezone)** — `→ /p2/onboarding/company` — *Form 3 fields required, timezone dropdown IANA.* — `[0%]`
- 🔹 **Upload logo công ty** — `→ /p2/onboarding/logo` — *Uploader 2MB max, auto crop square.* — `[0%]`
- 🔹 **Chọn industry (RETAIL, FINANCE, LOGISTICS, F&B, EDUCATION, ...)** — `→ /p2/onboarding/industry` — *Radio list 10 ngành, quyết định template dashboard.* — `[0%]`
- 🔹 **Mời thành viên đầu tiên** — `→ /p2/onboarding/invite` — *Bulk email invite qua CSV hoặc form.* — `[0%]`
- 🔹 **Skip invite step** — `→ /p2/onboarding/invite?skip=1` — *Nút skip + workflow vẫn hoàn tất.* — `[0%]`
- 🔹 **Pilot countdown D25 notification** — `→ /p2/onboarding/pilot/d25` — *Banner countdown + email nhắc 5 ngày cuối pilot.* — `[0%]`
- 🔹 **Pilot countdown D30 upgrade prompt** — `→ /p2/onboarding/pilot/d30` — *Modal ép upgrade ngày cuối, có CTA trực tiếp.* — `[0%]`
- 🔹 **1-click upgrade với data migrate seamless** — `→ /p2/onboarding/pilot/upgrade` — *Flow gắn card + đổi plan, data giữ nguyên.* — `[0%]`

### 📊 2.3 Enterprise Dashboard (EP-F02) — `→ /p2/dashboard` — `[0%]`

> *Dashboard tổng cho Manager/Operator: KPI, quota, alert, quick links, customize layout.*

- 🔹 **Widget KPI chính theo ngành (tùy chỉnh)** — `→ /p2/dashboard/widgets/kpi` — *KPI auto-pick theo industry được chọn lúc onboarding.* — `[0%]`
- 🔹 **Widget "Doanh thu đang được bảo vệ"** — `→ /p2/dashboard/widgets/revenue-at-risk` — *Tổng revenue AI đang giữ (mitigate churn/risk).* — `[0%]`
- 🔹 **Widget HIGH risk count** — `→ /p2/dashboard/widgets/high-risk` — *Số rủi ro HIGH chưa xử lý.* — `[0%]`
- 🔹 **Widget AI decisions today** — `→ /p2/dashboard/widgets/ai-decisions` — *Số decision AI sinh hôm nay + link drill.* — `[0%]`
- 🔹 **Quota gauge "X/Y khách được phát hiện"** — `→ /p2/dashboard/widgets/quota` — *Gauge khách unique đã billing.* — `[0%]`
- 🔹 **Alert list real-time** — `→ /p2/dashboard/widgets/alerts` — *Live list alert stream WebSocket.* — `[0%]`
- 🔹 **Quick link → Data Pipeline Wizard** — `→ /p2/dashboard/quick-actions` — *Button go-to wizard trong 1 click.* — `[0%]`
- 🔹 **Auto-refresh 60s** — `→ /p2/dashboard` — *Polling toàn dashboard 60 giây.* — `[0%]`
- 🔹 **Mobile responsive (tablet)** — `→ /p2/dashboard` — *Grid responsive breakpoint ≥768px.* — `[0%]`
- 🔹 **Customize widget layout (drag-drop)** — `→ /p2/dashboard/customize` — *Drag-drop reorder + resize, lưu per user.* — `[0%]`

### 👥 2.4 User & Role Management (EP-F03) — `→ /p2/users` — `[0%]`

> *CRUD member enterprise, gán role, enforce min 1 MANAGER.*

- 🔹 **Danh sách members** — `→ /p2/users` — *Table members + search/filter.* — `[0%]`
- 🔹 **Mời member qua email** — `→ /p2/users/invite` — *Form invite bulk, tạo token activate.* — `[0%]`
- 🔹 **Multi-role per user (AP-5 compound PK)** — `→ /p2/users/:id/roles` — *UI chọn nhiều role đồng thời.* — `[0%]`
- 🔹 **Gán role MANAGER / OPERATOR / ANALYST / VIEWER** — `→ /p2/users/:id/roles/assign` — *Dropdown chọn role system built-in.* — `[0%]`
- 🔹 **Deactivate member** — `→ /p2/users/:id/deactivate` — *Tắt login + revoke token.* — `[0%]`
- 🔹 **Resend invite** — `→ /p2/users/:id/resend-invite` — *Gửi lại email invite, token mới.* — `[0%]`
- 🔹 **Đổi role** — `→ /p2/users/:id/roles/change` — *Đổi role, log audit.* — `[0%]`
- 🔹 **Enforce ≥1 MANAGER active** — `→ /p2/users/:id/deactivate` — *Deny deactivate manager cuối cùng.* — `[0%]`

---

### 🗄 2.5 Data Architecture — Medallion (Bronze / Silver / Gold) — `→ /p2/data/medallion` — `[0%]`

> *Lưu trữ 3 lớp: Bronze raw → Silver clean → Gold business-ready. Mỗi lớp có mục tiêu, load method, transformation riêng.*

#### 🥉 2.5.1 Bronze Layer — Raw Data (EP-F04) — `→ /p2/data/bronze` — `[0%]`

> *Raw ingest as-is (CSV/Excel/JSON/DB/API), truncate-insert, tracking lineage + retention 90 ngày.*

- 🔹 **Ingestion từ file upload (CSV/Excel/JSON/Parquet)** — `→ /p2/data/bronze/upload` — *Upload multi-file, parse content theo extension.* — `[0%]`
- 🔹 **Ingestion từ data source connect (DB/API/CRM/ERP)** — `→ /p2/data/bronze/connectors` — *Catalog connector (MySQL/Postgres/HubSpot/Salesforce).* — `[0%]`
- 🔹 **Streaming ingestion (webhook/Kafka — Phase 2)** — `→ /p2/data/bronze/streaming` — *Endpoint webhook + Kafka topic ingest event realtime.* — `[0%]`
- 🔹 **Lưu raw data as-is (không transformation)** — `→ /p2/data/bronze/store` — *Parquet lưu nguyên vẹn trên object storage.* — `[0%]`
- 🔹 **Truncate & Insert load method** — `→ /p2/data/bronze/load` — *Cơ chế load full thay vì incremental ở Phase 1.* — `[0%]`
- 🔹 **Gắn metadata source (source_name, ingested_at, file_name)** — `→ /p2/data/bronze/metadata` — *Bảng metadata gắn mỗi file.* — `[0%]`
- 🔹 **Data lineage tracking** — `→ /p2/data/bronze/lineage` — *Record lineage Bronze → Silver → Gold.* — `[0%]`
- 🔹 **Xem lịch sử ingestion** — `→ /p2/data/bronze/history` — *Bảng log ingestion với status + row count.* — `[0%]`
- 🔹 **Rollback ingestion (restore previous raw snapshot)** — `→ /p2/data/bronze/:id/rollback` — *Snapshot trước + restore nếu ingest sai.* — `[0%]`
- 🔹 **Retention policy per tenant (default 90 ngày)** — `→ /p2/data/bronze/retention` — *Config retention days, cron auto-purge.* — `[0%]`

#### 🥈 2.5.2 Silver Layer — Clean & Standardized (EP-F05) — `→ /p2/data/silver` — `[0%]`

> *Silver clean/standardize/normalize + derived column + enrichment, schema validated, log step-by-step.*

- 🔹 **Data Cleaning (remove duplicates, trim whitespace, null handling)** — `→ /p2/data/silver/clean` — *Rule engine clean common issue.* — `[0%]`
- 🔹 **Data Standardization (date format, case, encoding)** — `→ /p2/data/silver/standardize` — *Chuẩn hoá datetime UTC, encoding UTF-8, case.* — `[0%]`
- 🔹 **Data Normalization (unit conversion, category mapping)** — `→ /p2/data/silver/normalize` — *Map unit (kg→g), category lookup table.* — `[0%]`
- 🔹 **Derived Columns (tuổi từ DOB, full_name từ first+last, ...)** — `→ /p2/data/silver/derived` — *Config formula derived column, sandboxed exec.* — `[0%]`
- 🔹 **Data Enrichment (thêm thông tin từ external source / reference table)** — `→ /p2/data/silver/enrich` — *Join với reference table hoặc enrichment service.* — `[0%]`
- 🔹 **Schema validation (type, format, required fields)** — `→ /p2/data/silver/validate` — *JSON schema + Pandera validation.* — `[0%]`
- 🔹 **Xem Before/After mỗi transformation** — `→ /p2/data/silver/diff` — *Preview 20 dòng before/after cạnh nhau.* — `[0%]`
- 🔹 **Log chi tiết transformation (step_log append-only)** — `→ /p2/data/silver/step-log` — *Bảng step_log ghi từng step, immutable.* — `[0%]`
- 🔹 **Quality score NUMERIC(5,4)** — `→ /p2/data/silver/quality-score` — *Compute score 0-1 theo completeness+validity.* — `[0%]`

#### 🥇 2.5.3 Gold Layer — Business-Ready (EP-F06) — `→ /p2/data/gold` — `[0%]`

> *Gold integrate/aggregate/business logic: star schema, materialized view, versioned business rule.*

- 🔹 **Data Integration (join nhiều Silver table thành dimension/fact)** — `→ /p2/data/gold/integrate` — *SQL join builder UI sinh ra dim/fact.* — `[0%]`
- 🔹 **Data Aggregation (SUM/AVG/COUNT theo time/category)** — `→ /p2/data/gold/aggregate` — *Tool pivot SUM/AVG/COUNT theo chiều.* — `[0%]`
- 🔹 **Business Logic & Rules (custom KPI, formula)** — `→ /p2/data/gold/business-rules` — *UI định nghĩa KPI bằng công thức.* — `[0%]`
- 🔹 **Star Schema modeling (dimensions + facts)** — `→ /p2/data/gold/star-schema` — *Designer star schema với fact/dim drag-drop.* — `[0%]`
- 🔹 **Aggregated Objects (daily/weekly/monthly summary)** — `→ /p2/data/gold/aggregates/:period` — *Rollup daily/weekly/monthly precomputed.* — `[0%]`
- 🔹 **Flat Tables (denormalized cho reporting nhanh)** — `→ /p2/data/gold/flat-tables` — *Bảng flat để report truy vấn nhanh.* — `[0%]`
- 🔹 **Materialized Views (cache kết quả nặng)** — `→ /p2/data/gold/materialized-views` — *Create & refresh MV theo schedule.* — `[0%]`
- 🔹 **Version hóa business rules (audit change)** — `→ /p2/data/gold/rules/versions` — *Business rule version + rollback.* — `[0%]`

---

### 🧙 2.6 Data Pipeline Wizard — 5 Bước No-code — `→ /p2/pipelines` — `[0%]`

> *Wizard 5 bước đưa user từ upload → clean → analyze → output. Auto-populate Bronze/Silver/Gold.*

#### 📥 2.6.1 Bước 1 — Tải file (DP-F01) — `→ /p2/pipelines/new/step-1-upload` — `[0%]`

> *Upload file hoặc chọn data source, đặt tên pipeline, preview 10 dòng đầu.*

- 🔹 **Upload CSV (max 50MB)** — `→ /p2/pipelines/new/step-1-upload?type=csv` — *Uploader stream, parse với Papaparse backend.* — `[0%]`
- 🔹 **Upload Excel (XLSX/XLS)** — `→ /p2/pipelines/new/step-1-upload?type=excel` — *SheetJS parse multi-sheet.* — `[0%]`
- 🔹 **Upload JSON / JSON Lines** — `→ /p2/pipelines/new/step-1-upload?type=json` — *Parse JSON object/array, JSONL streaming.* — `[0%]`
- 🔹 **Upload Parquet — Phase 2** — `→ /p2/pipelines/new/step-1-upload?type=parquet` — *PyArrow decode parquet server-side.* — `[0%]`
- 🔹 **Drag-drop file** — `→ /p2/pipelines/new/step-1-upload` — *Drop zone UI + progress.* — `[0%]`
- 🔹 **Progress bar upload realtime** — `→ /p2/pipelines/new/step-1-upload` — *WebSocket progress event.* — `[0%]`
- 🔹 **Connect từ data source đã có (CRM/ERP/DB)** — `→ /p2/pipelines/new/step-1-upload?source=connector` — *Select connector đã config trước.* — `[0%]`
- 🔹 **Template catalog — Retail, Finance, Logistics, HR, Marketing, ...** — `→ /p2/pipelines/new/templates` — *Chọn template pipeline có sẵn theo ngành.* — `[0%]`
- 🔹 **Đặt tên pipeline** — `→ /p2/pipelines/new/step-1-upload` — *Input name + slug auto-generate.* — `[0%]`
- 🔹 **Preview 10 dòng đầu** — `→ /p2/pipelines/new/step-1-upload/preview` — *Table 10 rows đầu tiên.* — `[0%]`
- 🔹 **Step indicator 1●○○○○** — `→ /p2/pipelines/new` — *Stepper UI 5 bước, highlight bước hiện tại.* — `[0%]`

#### 🔬 2.6.2 Bước 2 — Nhận diện cột (DP-F02) — `→ /p2/pipelines/new/step-2-columns` — `[0%]`

> *Auto schema detection + mapping column, quality gauge, warning null_rate cao.*

- 🔹 **Auto phân tích schema** — `→ /p2/pipelines/new/step-2-columns/autodetect` — *Infer type + null_rate + sample từ data.* — `[0%]`
- 🔹 **Phát hiện cột + data type + null_rate** — `→ /p2/pipelines/new/step-2-columns` — *Pandas profiling basic.* — `[0%]`
- 🔹 **Hiển thị sample values** — `→ /p2/pipelines/new/step-2-columns/samples` — *3 giá trị mẫu mỗi cột.* — `[0%]`
- 🔹 **Bảng so sánh "Cột của bạn" vs "Cột cần thiết"** — `→ /p2/pipelines/new/step-2-columns/mapping` — *UI 2 cột compare mapping.* — `[0%]`
- 🔹 **Drag-drop mapping** — `→ /p2/pipelines/new/step-2-columns/mapping` — *Kéo cột user → slot template.* — `[0%]`
- 🔹 **Quality gauge (NUMERIC 5,4)** — `→ /p2/pipelines/new/step-2-columns/quality` — *Gauge 0-1 tổng quality.* — `[0%]`
- 🔹 **Warning null_rate > 30%** — `→ /p2/pipelines/new/step-2-columns/warnings` — *Alert đỏ cột null > 30%.* — `[0%]`
- 🔹 **Warning quality_score < 0.6** — `→ /p2/pipelines/new/step-2-columns/warnings` — *Alert nếu score thấp, suggest clean.* — `[0%]`
- 🔹 **Validate required columns 100%** — `→ /p2/pipelines/new/step-2-columns/validate` — *Chặn next nếu thiếu cột required.* — `[0%]`
- 🔹 **Bỏ qua cột thừa** — `→ /p2/pipelines/new/step-2-columns/skip-columns` — *Checkbox loại bỏ cột không dùng.* — `[0%]`
- 🔹 **Đề xuất type conversion (text → date/number)** — `→ /p2/pipelines/new/step-2-columns/type-suggestion` — *AI gợi ý convert type phù hợp.* — `[0%]`

#### 🧹 2.6.3 Bước 3 — Làm sạch (DP-F03) — `→ /p2/pipelines/new/step-3-clean` — `[0%]`

> *Toggle từng rule làm sạch (AI gợi ý) + preview before/after + step_log immutable.*

- 🔹 **AI suggested cleaning rules list** — `→ /p2/pipelines/new/step-3-clean/rules` — *AI scan data → rules gợi ý xếp hạng.* — `[0%]`
- 🔹 **Toggle on/off từng rule** — `→ /p2/pipelines/new/step-3-clean/rules/toggle` — *Switch bật tắt rule.* — `[0%]`
- 🔹 **Rule: Remove duplicates** — `→ /p2/pipelines/new/step-3-clean/rules/dedup` — *Drop duplicate theo key user chọn.* — `[0%]`
- 🔹 **Rule: Fill missing values** — `→ /p2/pipelines/new/step-3-clean/rules/fillna` — *Fill mean/median/mode/constant.* — `[0%]`
- 🔹 **Rule: Trim whitespace** — `→ /p2/pipelines/new/step-3-clean/rules/trim` — *Strip đầu cuối ký tự trắng.* — `[0%]`
- 🔹 **Rule: Standardize date format** — `→ /p2/pipelines/new/step-3-clean/rules/date-format` — *Convert mọi date sang ISO-8601.* — `[0%]`
- 🔹 **Rule: Normalize case** — `→ /p2/pipelines/new/step-3-clean/rules/case` — *Upper/lower/title case column chọn.* — `[0%]`
- 🔹 **Rule: Remove outliers (IQR/Z-score)** — `→ /p2/pipelines/new/step-3-clean/rules/outliers` — *Chọn IQR hoặc Z-score threshold.* — `[0%]`
- 🔹 **Rule: Validate email/phone format** — `→ /p2/pipelines/new/step-3-clean/rules/format-check` — *Regex check + mark invalid.* — `[0%]`
- 🔹 **Rule: Derive columns (age from DOB, etc.)** — `→ /p2/pipelines/new/step-3-clean/rules/derive` — *Formula DSL derive column.* — `[0%]`
- 🔹 **Rule: Enrich từ reference table** — `→ /p2/pipelines/new/step-3-clean/rules/enrich` — *Lookup reference + append.* — `[0%]`
- 🔹 **Hiển thị rows affected per rule** — `→ /p2/pipelines/new/step-3-clean/rules/stats` — *Counter rows affected cạnh rule.* — `[0%]`
- 🔹 **Hiển thị quality_delta per rule** — `→ /p2/pipelines/new/step-3-clean/rules/delta` — *Chênh lệch quality trước/sau rule.* — `[0%]`
- 🔹 **Preview Before/After 20 dòng sample** — `→ /p2/pipelines/new/step-3-clean/preview` — *2 bảng 20 dòng trước/sau.* — `[0%]`
- 🔹 **Button "Giải thích quyết định" per rule** — `→ /p2/pipelines/new/step-3-clean/rules/:id/explain` — *Gọi LLM explain tại sao rule apply.* — `[0%]`
- 🔹 **Apply all rules** — `→ /p2/pipelines/new/step-3-clean/apply-all` — *Commit mọi rule đã bật.* — `[0%]`
- 🔹 **Undo toàn bộ / Undo từng bước** — `→ /p2/pipelines/new/step-3-clean/undo` — *Undo single-step hoặc reset bước 3.* — `[0%]`
- 🔹 **Final quality_score card** — `→ /p2/pipelines/new/step-3-clean/quality-final` — *Card tổng score sau khi clean.* — `[0%]`
- 🔹 **Step_log append-only (immutable)** — `→ /p2/pipelines/new/step-3-clean/step-log` — *Ghi log append-only cho audit.* — `[0%]`

#### 🧪 2.6.4 Bước 4 — Phân tích (DP-F04) — `→ /p2/pipelines/new/step-4-analyze` — `[0%]`

> *Chọn tier analysis + framework + AI provider, config auto-gen, run với progress realtime.*

- 🔹 **Chọn loại phân tích (Basic / Intermediate / Advanced) — xem Section 2.8** — `→ /p2/pipelines/new/step-4-analyze/tier` — *Tabs 3 tier.* — `[0%]`
- 🔹 **Chọn analysis framework (SWOT/6W2H/Fishbone/MoM) — xem Section 2.9** — `→ /p2/pipelines/new/step-4-analyze/framework` — *Card list framework, preview.* — `[0%]`
- 🔹 **Chọn external AI provider (optional)** — `→ /p2/pipelines/new/step-4-analyze/provider` — *Dropdown Internal/OpenAI/Claude/Gemini (nếu cho phép).* — `[0%]`
- 🔹 **Config form auto-generate từ template** — `→ /p2/pipelines/new/step-4-analyze/config` — *Schema-driven form dựa template.* — `[0%]`
- 🔹 **Run analysis** — `→ /p2/pipelines/new/step-4-analyze/run` — *Submit job, trả job_id.* — `[0%]`
- 🔹 **Realtime progress bar** — `→ /p2/pipelines/new/step-4-analyze/progress` — *SSE progress percent + step log.* — `[0%]`
- 🔹 **Summary stats card sau khi xong** — `→ /p2/pipelines/new/step-4-analyze/summary` — *Card tổng kết rows+time+cost.* — `[0%]`

#### 🎯 2.6.5 Bước 5 — Kết quả (DP-F05) — `→ /p2/pipelines/new/step-5-results` — `[0%]`

> *Dashboard chart + insight What/Why/What-to-do + recommended actions + export đa định dạng + save template.*

- 🔹 **Dashboard 4-panel charts (chọn từ Chart Library — xem Section 2.14)** — `→ /p2/pipelines/new/step-5-results/charts` — *4 panel chart chọn từ gallery.* — `[0%]`
- 🔹 **Widget KPI theo loại phân tích** — `→ /p2/pipelines/new/step-5-results/kpi` — *KPI card theo tier/framework.* — `[0%]`
- 🔹 **Insight panel "Chuyện gì · Tại sao · Nên làm gì" — xem Section 2.10** — `→ /p2/pipelines/new/step-5-results/insights` — *3 section insight engine.* — `[0%]`
- 🔹 **Recommended actions list** — `→ /p2/pipelines/new/step-5-results/actions` — *Danh sách action với priority.* — `[0%]`
- 🔹 **Filter / search result** — `→ /p2/pipelines/new/step-5-results?q=&filter=` — *Filter & search result table.* — `[0%]`
- 🔹 **Export PDF report có branding tổ chức** — `→ /p2/pipelines/new/step-5-results/export/pdf` — *PDF branding org (logo+color).* — `[0%]`
- 🔹 **Export CSV / Excel** — `→ /p2/pipelines/new/step-5-results/export/tabular` — *CSV/XLSX tabular.* — `[0%]`
- 🔹 **Export chart PNG/SVG** — `→ /p2/pipelines/new/step-5-results/export/image` — *Export chart PNG/SVG.* — `[0%]`
- 🔹 **Share link (có quyền)** — `→ /p2/pipelines/new/step-5-results/share` — *Link share có scope access control.* — `[0%]`
- 🔹 **Save analysis as template** — `→ /p2/pipelines/new/step-5-results/save-template` — *Save config thành template reuse.* — `[0%]`

---

### 🔄 2.7 Auto Database Design (Sau Pipeline) (EP-F07) — `→ /p2/auto-db` — `[0%]`

> *Sau wizard, AI phân tích pattern → đề xuất schema 3NF/star, sinh CREATE TABLE, ERD, form nhập liệu, workflow.*

- 🔹 **Phân tích pattern data từ các pipeline đã chạy** — `→ /p2/auto-db/analyze` — *Scan pipeline history tìm pattern chung.* — `[0%]`
- 🔹 **Đề xuất schema tối ưu (chuẩn hóa 3NF hoặc star schema)** — `→ /p2/auto-db/schema-suggestion` — *AI suggest chuẩn hoá hoặc star phù hợp use case.* — `[0%]`
- 🔹 **Auto-generate CREATE TABLE scripts** — `→ /p2/auto-db/ddl` — *Sinh DDL Postgres/MySQL per dialect.* — `[0%]`
- 🔹 **Auto-generate index đề xuất** — `→ /p2/auto-db/indexes` — *Suggest index based on query pattern.* — `[0%]`
- 🔹 **Auto-generate ERD (Entity Relationship Diagram)** — `→ /p2/auto-db/erd` — *ERD render bằng Mermaid/D3.* — `[0%]`
- 🔹 **Đề xuất quy trình quản lý data (workflow recommendation)** — `→ /p2/auto-db/workflow` — *Workflow suggestion approve → enter → validate.* — `[0%]`
- 🔹 **Đề xuất quy trình nhập liệu (form structure, validation rules)** — `→ /p2/auto-db/forms` — *Form structure + validation rule per field.* — `[0%]`
- 🔹 **Tạo data entry form tự động từ schema** — `→ /p2/auto-db/forms/generate` — *Auto-sinh form React từ schema.* — `[0%]`
- 🔹 **Save workflow template cho lần sau** — `→ /p2/auto-db/templates` — *Save cả workflow + schema + form thành template.* — `[0%]`
- 🔹 **Khi upload data theo template → auto-classify Bronze/Silver/Gold** — `→ /p2/auto-db/classify` — *Classifier rule-based tự gán layer.* — `[0%]`
- 🔹 **Đánh giá data quality improvement qua thời gian** — `→ /p2/auto-db/quality-trend` — *Line chart quality_score qua các run.* — `[0%]`
- 🔹 **Version control schema (migration scripts)** — `→ /p2/auto-db/migrations` — *Sinh migration file style Flyway/Liquibase.* — `[0%]`

---

### 🔬 2.8 Multi-tier Data Analysis (EP-F08) — `→ /p2/analysis` — `[0%]`

> *Ba cấp độ Basic / Intermediate / Advanced kèm scope (single/multi/cross-pipeline/time-window/compare).*

#### 📘 2.8.1 Basic Analysis — `→ /p2/analysis/basic` — `[0%]`

> *Thống kê mô tả, phân phối, tần suất, top N, missing, correlation, time-series trend, category breakdown.*

- 🔹 **Descriptive statistics (mean, median, mode, std, range)** — `→ /p2/analysis/basic/descriptive` — *Bảng thống kê mô tả tự động.* — `[0%]`
- 🔹 **Data distribution (histogram, box plot)** — `→ /p2/analysis/basic/distribution` — *Hist + box mỗi cột số.* — `[0%]`
- 🔹 **Frequency count / proportion** — `→ /p2/analysis/basic/frequency` — *Count & % cho cột categorical.* — `[0%]`
- 🔹 **Top N / Bottom N** — `→ /p2/analysis/basic/top-bottom` — *Top/Bottom N theo metric chọn.* — `[0%]`
- 🔹 **Missing data analysis** — `→ /p2/analysis/basic/missing` — *% missing + pattern missingness.* — `[0%]`
- 🔹 **Correlation matrix đơn giản** — `→ /p2/analysis/basic/correlation` — *Pearson/Spearman matrix.* — `[0%]`
- 🔹 **Time-series trend (line chart)** — `→ /p2/analysis/basic/time-series` — *Trend line theo granularity.* — `[0%]`
- 🔹 **Category breakdown (pie/bar)** — `→ /p2/analysis/basic/category-breakdown` — *Pie/bar tỉ lệ category.* — `[0%]`

#### 📗 2.8.2 Intermediate Analysis — `→ /p2/analysis/intermediate` — `[0%]`

> *Segmentation, cohort, funnel, RFM, A/B, hypothesis test, regression, forecasting, MoM/YoY.*

- 🔹 **Segmentation (K-means, hierarchical clustering)** — `→ /p2/analysis/intermediate/segmentation` — *Clustering chọn algorithm + k.* — `[0%]`
- 🔹 **Cohort analysis** — `→ /p2/analysis/intermediate/cohort` — *Cohort retention heatmap.* — `[0%]`
- 🔹 **Funnel analysis** — `→ /p2/analysis/intermediate/funnel` — *Funnel conversion step-by-step.* — `[0%]`
- 🔹 **RFM analysis (Recency/Frequency/Monetary)** — `→ /p2/analysis/intermediate/rfm` — *Compute & segment RFM score.* — `[0%]`
- 🔹 **A/B test statistics** — `→ /p2/analysis/intermediate/ab-test` — *Welch t-test, chi-square proportion.* — `[0%]`
- 🔹 **Hypothesis testing (t-test, chi-square)** — `→ /p2/analysis/intermediate/hypothesis` — *Wizard chọn test + output p-value.* — `[0%]`
- 🔹 **Regression đơn giản (linear/logistic)** — `→ /p2/analysis/intermediate/regression` — *Chạy OLS/logistic với diag.* — `[0%]`
- 🔹 **Forecasting (ARIMA, Prophet)** — `→ /p2/analysis/intermediate/forecasting` — *Forecast time-series, backtest.* — `[0%]`
- 🔹 **MoM / YoY comparison** — `→ /p2/analysis/intermediate/mom-yoy` — *Delta MoM/YoY auto pivot.* — `[0%]`

#### 📕 2.8.3 Advanced Analysis — `→ /p2/analysis/advanced` — `[0%]`

> *ML (XGBoost/RF/NN), NLP, anomaly detection, causal, recommendation, survival, graph + external AI tuỳ chọn.*

- 🔹 **Machine Learning models (XGBoost, Random Forest, NN)** — `→ /p2/analysis/advanced/ml` — *Train/eval ML model supervised.* — `[0%]`
- 🔹 **Deep Learning (CNN/RNN — Phase 2)** — `→ /p2/analysis/advanced/dl` — *DL pipeline phase 2.* — `[0%]`
- 🔹 **NLP text analytics (sentiment, topic modeling)** — `→ /p2/analysis/advanced/nlp` — *Sentiment + LDA topic modeling.* — `[0%]`
- 🔹 **Anomaly detection** — `→ /p2/analysis/advanced/anomaly` — *Isolation Forest, autoencoder.* — `[0%]`
- 🔹 **Causal inference** — `→ /p2/analysis/advanced/causal` — *DoWhy/CausalPy uplift modeling.* — `[0%]`
- 🔹 **Recommendation systems** — `→ /p2/analysis/advanced/recommendation` — *Collaborative/content-based recommender.* — `[0%]`
- 🔹 **Multi-variate analysis** — `→ /p2/analysis/advanced/multivariate` — *PCA, factor analysis.* — `[0%]`
- 🔹 **Survival analysis (churn, lifetime)** — `→ /p2/analysis/advanced/survival` — *Kaplan-Meier, Cox model.* — `[0%]`
- 🔹 **Network / graph analysis — Phase 2** — `→ /p2/analysis/advanced/graph` — *Graph analytics (centrality, community).* — `[0%]`
- 🔹 **Call external AI API (OpenAI/Claude/Gemini) nếu user opt-in** — `→ /p2/analysis/advanced/external-ai` — *Call external để deep analysis.* — `[0%]`
- 🔹 **Privacy toggle: internal LLM vs external AI** — `→ /p2/analysis/advanced/privacy-toggle` — *Switch privacy trước khi run.* — `[0%]`

#### 🔀 2.8.4 Analysis Scope — `→ /p2/analysis/scope` — `[0%]`

> *Chọn phạm vi: single, multi dataset, cross-pipeline, time-window, compare A/B.*

- 🔹 **Phân tích 1 loại dữ liệu (single dataset)** — `→ /p2/analysis/scope/single` — *Chỉ chạy trên 1 dataset.* — `[0%]`
- 🔹 **Phân tích nhiều loại dữ liệu (multi-dataset join)** — `→ /p2/analysis/scope/multi` — *Join nhiều dataset trước analyze.* — `[0%]`
- 🔹 **Phân tích theo workflow (cross-pipeline)** — `→ /p2/analysis/scope/cross-pipeline` — *Cross pipeline aggregate.* — `[0%]`
- 🔹 **Phân tích theo thời gian (time-window)** — `→ /p2/analysis/scope/time-window` — *Giới hạn phân tích time range.* — `[0%]`
- 🔹 **Phân tích so sánh (A vs B)** — `→ /p2/analysis/scope/compare` — *A/B compare 2 tập data.* — `[0%]`

---

### 📐 2.9 Analysis Frameworks (EP-F09) — `→ /p2/frameworks` — `[0%]`

> *Framework kinh doanh (SWOT/6W/2H/Fishbone/MoM) + Custom Framework Builder Phase 2, AI tự fill mỗi ô.*

#### 🔲 2.9.1 SWOT Analysis — `→ /p2/frameworks/swot` — `[0%]`

> *4 ô S/W/O/T AI fill từ data, user edit, export PDF/PPT.*

- 🔹 **Strengths (điểm mạnh) — AI fill từ data** — `→ /p2/frameworks/swot/strengths` — *AI suggest điểm mạnh từ insight.* — `[0%]`
- 🔹 **Weaknesses (điểm yếu)** — `→ /p2/frameworks/swot/weaknesses` — *AI suggest điểm yếu.* — `[0%]`
- 🔹 **Opportunities (cơ hội)** — `→ /p2/frameworks/swot/opportunities` — *AI suggest cơ hội.* — `[0%]`
- 🔹 **Threats (thách thức)** — `→ /p2/frameworks/swot/threats` — *AI suggest rủi ro/threat.* — `[0%]`
- 🔹 **User có thể edit/add từng ô** — `→ /p2/frameworks/swot/edit` — *Inline edit ô.* — `[0%]`
- 🔹 **Export SWOT template PDF/PPT** — `→ /p2/frameworks/swot/export` — *Export PDF/PPT branding.* — `[0%]`

#### 🔢 2.9.2 6W Framework — `→ /p2/frameworks/6w` — `[0%]`

> *What/Where/Why/Who/When/Whom — AI fill + user edit.*

- 🔹 **What — Điều gì đang diễn ra?** — `→ /p2/frameworks/6w/what` — *Ô What câu hỏi chính.* — `[0%]`
- 🔹 **Where — Ở đâu?** — `→ /p2/frameworks/6w/where` — *Ô Where địa điểm.* — `[0%]`
- 🔹 **Why — Tại sao xảy ra?** — `→ /p2/frameworks/6w/why` — *Ô Why nguyên nhân.* — `[0%]`
- 🔹 **Who — Ai liên quan?** — `→ /p2/frameworks/6w/who` — *Ô Who nhân vật.* — `[0%]`
- 🔹 **When — Khi nào?** — `→ /p2/frameworks/6w/when` — *Ô When thời điểm.* — `[0%]`
- 🔹 **Whom — Với ai/cho ai?** — `→ /p2/frameworks/6w/whom` — *Ô Whom đối tượng.* — `[0%]`
- 🔹 **Auto-fill từ data + LLM** — `→ /p2/frameworks/6w/auto-fill` — *Trigger LLM fill 6 ô.* — `[0%]`

#### ⚙️ 2.9.3 2H Framework — `→ /p2/frameworks/2h` — `[0%]`

> *How + How much — tổ hợp thường đi kèm 6W thành 6W2H.*

- 🔹 **How — Làm thế nào?** — `→ /p2/frameworks/2h/how` — *Ô How phương pháp.* — `[0%]`
- 🔹 **How much — Bao nhiêu (cost/impact/effort)?** — `→ /p2/frameworks/2h/how-much` — *Ô How much metric đánh giá.* — `[0%]`
- 🔹 **Auto-fill từ data + LLM** — `→ /p2/frameworks/2h/auto-fill` — *Trigger LLM fill 2 ô.* — `[0%]`

#### 🐟 2.9.4 Fishbone (Ishikawa) Diagram — `→ /p2/frameworks/fishbone` — `[0%]`

> *Root cause analysis 6M (Man/Machine/Method/Material/Measurement/Environment) + drag-drop + export.*

- 🔹 **Root cause analysis canvas** — `→ /p2/frameworks/fishbone/canvas` — *Canvas drag-drop fishbone.* — `[0%]`
- 🔹 **6M branches: Man / Machine / Method / Material / Measurement / Environment** — `→ /p2/frameworks/fishbone/branches` — *6 nhánh chuẩn.* — `[0%]`
- 🔹 **AI đề xuất sub-causes từ data** — `→ /p2/frameworks/fishbone/auto-suggest` — *AI suggest sub-cause mỗi nhánh.* — `[0%]`
- 🔹 **Drag-drop chỉnh sửa** — `→ /p2/frameworks/fishbone/edit` — *Reorder + edit node drag.* — `[0%]`
- 🔹 **Export PDF/PNG** — `→ /p2/frameworks/fishbone/export` — *Export diagram image.* — `[0%]`

#### 📅 2.9.5 MoM / YoY Analysis — `→ /p2/frameworks/mom-yoy` — `[0%]`

> *MoM / YoY / QoQ / WoW compare, drill-down theo metric, highlight bất thường.*

- 🔹 **Month-over-Month % change** — `→ /p2/frameworks/mom-yoy/mom` — *Delta MoM per metric.* — `[0%]`
- 🔹 **Year-over-Year % change** — `→ /p2/frameworks/mom-yoy/yoy` — *Delta YoY per metric.* — `[0%]`
- 🔹 **Quarter-over-Quarter** — `→ /p2/frameworks/mom-yoy/qoq` — *Delta QoQ per metric.* — `[0%]`
- 🔹 **Week-over-Week** — `→ /p2/frameworks/mom-yoy/wow` — *Delta WoW per metric.* — `[0%]`
- 🔹 **Drill-down theo metric bất kỳ** — `→ /p2/frameworks/mom-yoy/drill-down` — *Drill-down chọn metric & dimension.* — `[0%]`
- 🔹 **Highlight bất thường (red/green arrow)** — `→ /p2/frameworks/mom-yoy/highlights` — *Arrow màu lên/xuống.* — `[0%]`
- 🔹 **Chart trend line + % change** — `→ /p2/frameworks/mom-yoy/chart` — *Line chart + overlay % change.* — `[0%]`

#### ➕ 2.9.6 Custom Framework Builder — Phase 2 — `→ /p2/frameworks/custom` — `[0%]`

> *Cho phép tổ chức tự tạo framework N ô, save template, share trong tổ chức.*

- 🔹 **Tạo framework custom (N ô bất kỳ)** — `→ /p2/frameworks/custom/new` — *Builder chọn số ô, đặt tên mỗi ô.* — `[0%]`
- 🔹 **Save framework template** — `→ /p2/frameworks/custom/templates` — *Lưu cấu hình template.* — `[0%]`
- 🔹 **Share framework trong tổ chức** — `→ /p2/frameworks/custom/templates/:id/share` — *Share template theo role.* — `[0%]`

---

### 💡 2.10 Insights Engine — "Chuyện gì · Tại sao · Nên làm gì" (EP-F10) — `→ /p2/insights` — `[0%]`

> *Engine đọc analysis result + knowledge base → sinh 3 trả lời cốt lõi + citation, confidence, export.*

- 🔹 **Input: data analysis result + uploaded documents** — `→ /p2/insights/input` — *Gộp result + document làm context.* — `[0%]`
- 🔹 **"Chuyện gì đang xảy ra?" — What is happening (factual description)** — `→ /p2/insights/what` — *LLM sinh mô tả factual từ data.* — `[0%]`
- 🔹 **"Tại sao xảy ra?" — Why (causal analysis từ correlation + context)** — `→ /p2/insights/why` — *LLM phân tích nguyên nhân + correlation.* — `[0%]`
- 🔹 **"Nên làm gì?" — Recommended actions (action plan từ best practices)** — `→ /p2/insights/what-to-do` — *LLM đề xuất actions ưu tiên.* — `[0%]`
- 🔹 **Confidence score cho mỗi insight** — `→ /p2/insights/:id/confidence` — *Score 0-1 độ tin cậy insight.* — `[0%]`
- 🔹 **Dẫn chứng từ data (data citation)** — `→ /p2/insights/:id/citations/data` — *Reference rows/columns source.* — `[0%]`
- 🔹 **Dẫn chứng từ tài liệu user (document citation)** — `→ /p2/insights/:id/citations/documents` — *Reference tài liệu internal.* — `[0%]`
- 🔹 **Chọn LLM nội bộ hoặc external AI (nếu không sợ lộ data)** — `→ /p2/insights/provider` — *Toggle internal/external theo privacy.* — `[0%]`
- 🔹 **Export insight as PDF report** — `→ /p2/insights/:id/export` — *PDF insight với branding.* — `[0%]`
- 🔹 **Save insight + track acted/not-acted** — `→ /p2/insights/:id/track` — *Trạng thái acted/pending/dismissed.* — `[0%]`
- 🔹 **Feedback loop — user rate insight → improve prompt** — `→ /p2/insights/:id/feedback` — *Thumb up/down feed vào prompt improvement.* — `[0%]`

#### 📁 Knowledge Base cho Insights — `→ /p2/insights/knowledge-base` — `[0%]`

> *Upload tài liệu nội bộ, embed vector, RAG, version control, role-based access.*

- 🔹 **Upload tài liệu nội bộ (PDF, Word, TXT, MD)** — `→ /p2/insights/knowledge-base/upload` — *Uploader đa định dạng.* — `[0%]`
- 🔹 **Vector embedding + index** — `→ /p2/insights/knowledge-base/embed` — *Embed qua Qwen/OpenAI, store pgvector.* — `[0%]`
- 🔹 **RAG (Retrieval-Augmented Generation) cho insights** — `→ /p2/insights/knowledge-base/rag` — *Retrieval top-k chunk + augment prompt.* — `[0%]`
- 🔹 **Quản lý phiên bản tài liệu** — `→ /p2/insights/knowledge-base/versions` — *Version append-only mỗi file.* — `[0%]`
- 🔹 **Kiểm soát quyền truy cập tài liệu (role-based)** — `→ /p2/insights/knowledge-base/access` — *ACL role-based mỗi tài liệu.* — `[0%]`

---

### ⚠️ 2.11 Risk Management (EP-F11) — `→ /p2/risks` — `[0%]`

> *Radar rủi ro heat map, auto-detect từ data, risk score = prob × impact, gán owner, track status, alert escalate.*

- 🔹 **Risk radar dashboard (heat map xác suất × impact)** — `→ /p2/risks/radar` — *Heatmap 5×5 prob × impact.* — `[0%]`
- 🔹 **Auto-detect rủi ro từ data (anomaly, trend negative, threshold breach)** — `→ /p2/risks/auto-detect` — *Rule engine + AI detect rủi ro từ data.* — `[0%]`
- 🔹 **Thêm rủi ro thủ công** — `→ /p2/risks/new` — *Form tạo risk: tên, mô tả, prob, impact.* — `[0%]`
- 🔹 **Phân loại rủi ro (Financial / Operational / Compliance / Reputation / Strategic)** — `→ /p2/risks/categories` — *Dropdown 5 category chuẩn.* — `[0%]`
- 🔹 **Tính risk score = probability × impact** — `→ /p2/risks/:id/score` — *Auto compute score mỗi update.* — `[0%]`
- 🔹 **Đề xuất mitigation từ AI** — `→ /p2/risks/:id/ai-mitigation` — *AI gợi ý chiến lược giảm thiểu.* — `[0%]`
- 🔹 **Gán owner cho rủi ro** — `→ /p2/risks/:id/owner` — *Assign owner & deadline.* — `[0%]`
- 🔹 **Theo dõi trạng thái (OPEN / MITIGATING / CLOSED / ACCEPTED)** — `→ /p2/risks/:id/status` — *State machine 4 trạng thái.* — `[0%]`
- 🔹 **Alert khi rủi ro escalate (risk score tăng)** — `→ /p2/risks/:id/alerts` — *Alert khi score tăng qua ngưỡng.* — `[0%]`
- 🔹 **Export risk register** — `→ /p2/risks/export` — *Export CSV/Excel risk register.* — `[0%]`

### 🎯 2.12 Strategy Builder (EP-F12) — `→ /p2/strategy` — `[0%]`

> *Xây strategy dựa insight + risk + goal (OKR/OGSM), roadmap Gantt, link risk↔action, review meeting, export.*

- 🔹 **Khung OKR (Objectives + Key Results)** — `→ /p2/strategy/okr` — *Canvas OKR với progress tracking.* — `[0%]`
- 🔹 **Khung OGSM (Objective/Goal/Strategy/Measure)** — `→ /p2/strategy/ogsm` — *Canvas OGSM 4 tier.* — `[0%]`
- 🔹 **AI đề xuất strategy từ insights + benchmark** — `→ /p2/strategy/ai-suggest` — *AI sinh strategy + compare benchmark ngành.* — `[0%]`
- 🔹 **Link strategy → risks cần mitigate** — `→ /p2/strategy/:id/risks` — *Liên kết strategy với risks phải xử lý.* — `[0%]`
- 🔹 **Link strategy → actions từ insights** — `→ /p2/strategy/:id/actions` — *Liên kết strategy với action từ insight.* — `[0%]`
- 🔹 **Timeline roadmap (Gantt chart)** — `→ /p2/strategy/:id/timeline` — *Gantt chart với dependencies.* — `[0%]`
- 🔹 **Assign responsible team/person** — `→ /p2/strategy/:id/assignments` — *Gán owner mỗi strategy/milestone.* — `[0%]`
- 🔹 **Track progress theo KR/Measure** — `→ /p2/strategy/:id/progress` — *Progress bar + drill-down measure.* — `[0%]`
- 🔹 **Review meeting template (auto-generate agenda)** — `→ /p2/strategy/:id/review-meetings` — *Auto-gen agenda + minutes template.* — `[0%]`
- 🔹 **Export strategy PDF/PPT** — `→ /p2/strategy/:id/export` — *Export PDF/PPT branding.* — `[0%]`

---

### 📋 2.13 Reports Management (EP-F13) — `→ /p2/reports` — `[0%]`

> *Báo cáo auto (LLM), user-created (builder), template library, distribution đa kênh.*

#### 🤖 2.13.1 Auto-generated Reports — `→ /p2/reports/auto` — `[0%]`

> *Tự sinh báo cáo từ LLM nội bộ hoặc external AI, toggle privacy, tone, ngôn ngữ, schedule.*

- 🔹 **Báo cáo tự động từ file upload (LLM nội bộ)** — `→ /p2/reports/auto/internal` — *Upload file → LLM nội bộ sinh báo cáo.* — `[0%]`
- 🔹 **Báo cáo tự động qua External AI (ChatGPT/Claude/Gemini)** — `→ /p2/reports/auto/external` — *Dùng external AI khi user opt-in.* — `[0%]`
- 🔹 **Toggle privacy mode (internal-only / allow external)** — `→ /p2/reports/auto/privacy` — *Toggle trước khi run.* — `[0%]`
- 🔹 **Toggle privacy mode (internal-only / allow external)** — `→ /p2/reports/auto/privacy/confirm` — *Confirmation modal để lock-in privacy trước khi gửi đi external AI.* — `[0%]`
- 🔹 **Chọn tone báo cáo (professional / casual / executive summary)** — `→ /p2/reports/auto/tone` — *Dropdown tone content.* — `[0%]`
- 🔹 **Chọn ngôn ngữ output (VN / EN)** — `→ /p2/reports/auto/language` — *VN/EN toggle.* — `[0%]`
- 🔹 **Báo cáo hàng tuần / tháng / quý tự động** — `→ /p2/reports/auto/schedule` — *Schedule cron weekly/monthly/quarterly.* — `[0%]`
- 🔹 **Auto-send email báo cáo scheduled** — `→ /p2/reports/auto/email` — *Gửi email khi report sẵn sàng.* — `[0%]`
- 🔹 **Báo cáo so sánh (period comparison)** — `→ /p2/reports/auto/compare` — *Compare period A vs period B.* — `[0%]`

#### ✍️ 2.13.2 User-created Reports — `→ /p2/reports/builder` — `[0%]`

> *Report Builder drag-drop, rich text + LaTeX, chèn chart/KPI/insight, autosave, version, collaborate Phase 2.*

- 🔹 **Report Builder (drag-drop chart, text, table, image)** — `→ /p2/reports/builder/new` — *Canvas builder drag-drop widget.* — `[0%]`
- 🔹 **Rich text editor có công thức LaTeX** — `→ /p2/reports/builder/editor` — *TipTap editor + KaTeX inline.* — `[0%]`
- 🔹 **Insert chart từ Chart Library (Section 2.14)** — `→ /p2/reports/builder/insert/chart` — *Pick chart từ gallery.* — `[0%]`
- 🔹 **Insert KPI card** — `→ /p2/reports/builder/insert/kpi` — *Card KPI widget.* — `[0%]`
- 🔹 **Chèn insight từ Insights Engine** — `→ /p2/reports/builder/insert/insight` — *Embed insight section.* — `[0%]`
- 🔹 **Branding auto (logo, màu tổ chức)** — `→ /p2/reports/builder/branding` — *Auto-apply org brand.* — `[0%]`
- 🔹 **Draft autosave mỗi 30s** — `→ /p2/reports/builder/autosave` — *Autosave debounce 30s.* — `[0%]`
- 🔹 **Version history** — `→ /p2/reports/builder/:id/versions` — *Version snapshot browsing.* — `[0%]`
- 🔹 **Collaborate (multi-user editing) — Phase 2** — `→ /p2/reports/builder/collab` — *Yjs multi-user realtime edit.* — `[0%]`
- 🔹 **Comment / review / approve workflow** — `→ /p2/reports/builder/:id/review` — *Comment thread + approve workflow.* — `[0%]`

#### 📚 2.13.3 Report Templates Library — `→ /p2/reports/templates` — `[0%]`

> *Kho template có sẵn + save own custom template.*

- 🔹 **Executive Summary template** — `→ /p2/reports/templates/executive-summary` — *Template tóm tắt exec.* — `[0%]`
- 🔹 **Monthly Business Review template** — `→ /p2/reports/templates/mbr` — *Template MBR chuẩn.* — `[0%]`
- 🔹 **Sales Report template** — `→ /p2/reports/templates/sales` — *Template Sales report.* — `[0%]`
- 🔹 **Marketing Performance template** — `→ /p2/reports/templates/marketing` — *Template marketing KPI.* — `[0%]`
- 🔹 **Financial Summary template** — `→ /p2/reports/templates/financial` — *Template financial summary.* — `[0%]`
- 🔹 **Customer Health template** — `→ /p2/reports/templates/customer-health` — *Template customer health score.* — `[0%]`
- 🔹 **Operational KPI template** — `→ /p2/reports/templates/operational` — *Template ops KPI.* — `[0%]`
- 🔹 **Custom template (save own)** — `→ /p2/reports/templates/custom` — *Save template riêng org/user.* — `[0%]`

#### 📤 2.13.4 Report Distribution — `→ /p2/reports/distribution` — `[0%]`

> *Export đa định dạng + share link + email + schedule + password + watermark.*

- 🔹 **Export PDF** — `→ /p2/reports/:id/export/pdf` — *Sinh PDF branding.* — `[0%]`
- 🔹 **Export PPT (slide deck)** — `→ /p2/reports/:id/export/pptx` — *Sinh PPTX slide deck.* — `[0%]`
- 🔹 **Export Word (DOCX)** — `→ /p2/reports/:id/export/docx` — *Sinh DOCX editable.* — `[0%]`
- 🔹 **Export Excel (data tables)** — `→ /p2/reports/:id/export/xlsx` — *Export bảng dữ liệu XLSX.* — `[0%]`
- 🔹 **Share link (read-only hoặc edit)** — `→ /p2/reports/:id/share` — *Link share với scope RO/RW.* — `[0%]`
- 🔹 **Send via email** — `→ /p2/reports/:id/send-email` — *Modal nhập email gửi.* — `[0%]`
- 🔹 **Schedule auto-send** — `→ /p2/reports/:id/schedule` — *Schedule cron send định kỳ.* — `[0%]`
- 🔹 **Password-protect PDF** — `→ /p2/reports/:id/password` — *Mật khẩu PDF, user nhập để mở.* — `[0%]`
- 🔹 **Watermark** — `→ /p2/reports/:id/watermark` — *Chèn watermark text + user name.* — `[0%]`

---

### 📈 2.14 Chart & Visualization Library (EP-F14) — `→ /p2/charts` — `[0%]`

> *Kho ~100 loại biểu đồ dùng chung; recommendation engine; customization + interactivity + export + template.*

#### 🎛 2.14.1 Chart Picker & Recommendation Engine — `→ /p2/charts/picker` — `[0%]`

> *Auto recommend chart theo dạng data + use case; modal gallery + filter; pin favorite; đổi chart giữ data binding.*

- 🔹 **Auto-recommend chart type theo dạng data (category × value, time-series, distribution...)** — `→ /p2/charts/picker/recommend` — *Heuristic + rule chọn chart phù hợp.* — `[0%]`
- 🔹 **Chart picker modal (gallery preview)** — `→ /p2/charts/picker/modal` — *Modal gallery preview chart + data mẫu.* — `[0%]`
- 🔹 **Filter chart theo use case (so sánh / xu hướng / phân phối / quan hệ / KPI...)** — `→ /p2/charts/picker?usecase=` — *Filter chips theo use case.* — `[0%]`
- 🔹 **Đổi loại chart on-the-fly (giữ nguyên data binding)** — `→ /p2/charts/picker/swap` — *Swap chart type giữ mapping.* — `[0%]`
- 🔹 **Chart preview với data mẫu** — `→ /p2/charts/picker/preview` — *Preview chart bằng dataset demo.* — `[0%]`
- 🔹 **Pin chart yêu thích** — `→ /p2/charts/picker/favorites` — *Ghim chart hay dùng lên top.* — `[0%]`

#### 📊 2.14.2 Comparison Charts (So sánh) — `→ /p2/charts/comparison` — `[0%]`

> *Bar/column/stacked/grouped/100%/bullet/lollipop/diverging — so sánh giữa category.*

- 🔹 **Bar chart (cột ngang)** — `→ /p2/charts/comparison/bar` — *Horizontal bar chart.* — `[0%]`
- 🔹 **Column chart (cột dọc)** — `→ /p2/charts/comparison/column` — *Vertical column chart.* — `[0%]`
- 🔹 **Stacked bar / column** — `→ /p2/charts/comparison/stacked` — *Stacked bar/column.* — `[0%]`
- 🔹 **Grouped (clustered) bar / column** — `→ /p2/charts/comparison/grouped` — *Grouped clustered.* — `[0%]`
- 🔹 **100% stacked bar / column** — `→ /p2/charts/comparison/100-stacked` — *100% stacked %-breakdown.* — `[0%]`
- 🔹 **Bullet chart (actual vs target)** — `→ /p2/charts/comparison/bullet` — *Bullet chart actual vs target.* — `[0%]`
- 🔹 **Lollipop chart** — `→ /p2/charts/comparison/lollipop` — *Lollipop đơn giản hơn bar.* — `[0%]`
- 🔹 **Diverging bar (positive/negative)** — `→ /p2/charts/comparison/diverging` — *Bar 2 chiều pos/neg.* — `[0%]`

#### 📈 2.14.3 Trend Charts (Xu hướng / Time-series) — `→ /p2/charts/trend` — `[0%]`

> *Line/area/step/spline/candlestick/waterfall/sparkline — biểu diễn xu hướng theo thời gian.*

- 🔹 **Line chart (đường đơn)** — `→ /p2/charts/trend/line` — *Line chart 1 series.* — `[0%]`
- 🔹 **Multi-line chart (nhiều series)** — `→ /p2/charts/trend/multi-line` — *Multi-series line.* — `[0%]`
- 🔹 **Area chart** — `→ /p2/charts/trend/area` — *Area chart.* — `[0%]`
- 🔹 **Stacked area chart** — `→ /p2/charts/trend/stacked-area` — *Stacked area chart.* — `[0%]`
- 🔹 **Step chart** — `→ /p2/charts/trend/step` — *Step chart discrete change.* — `[0%]`
- 🔹 **Spline chart (đường cong)** — `→ /p2/charts/trend/spline` — *Spline smoothed.* — `[0%]`
- 🔹 **Candlestick (nến tài chính)** — `→ /p2/charts/trend/candlestick` — *OHLC candle tài chính.* — `[0%]`
- 🔹 **OHLC chart** — `→ /p2/charts/trend/ohlc` — *OHLC bar chart.* — `[0%]`
- 🔹 **Waterfall chart (thác nước)** — `→ /p2/charts/trend/waterfall` — *Waterfall change breakdown.* — `[0%]`
- 🔹 **Sparkline (mini trend)** — `→ /p2/charts/trend/sparkline` — *Sparkline inline mini.* — `[0%]`

#### 🥧 2.14.4 Proportion Charts (Tỷ lệ / Phần trăm) — `→ /p2/charts/proportion` — `[0%]`

> *Pie/donut/treemap/sunburst/nested — hiển thị tỉ lệ phần trăm.*

- 🔹 **Pie chart (tròn)** — `→ /p2/charts/proportion/pie` — *Pie tròn classical.* — `[0%]`
- 🔹 **Donut chart (bánh rán)** — `→ /p2/charts/proportion/donut` — *Donut rỗng tâm.* — `[0%]`
- 🔹 **Semi-donut / Gauge donut** — `→ /p2/charts/proportion/semi-donut` — *Half donut.* — `[0%]`
- 🔹 **Treemap** — `→ /p2/charts/proportion/treemap` — *Treemap hierarchy.* — `[0%]`
- 🔹 **Sunburst chart** — `→ /p2/charts/proportion/sunburst` — *Sunburst radial hierarchy.* — `[0%]`
- 🔹 **Nested pie** — `→ /p2/charts/proportion/nested-pie` — *Multi-layer pie.* — `[0%]`

#### 🔬 2.14.5 Distribution Charts (Phân phối) — `→ /p2/charts/distribution` — `[0%]`

> *Histogram/box/violin/density/ridgeline/Q-Q/swarm — phân phối dữ liệu số.*

- 🔹 **Histogram** — `→ /p2/charts/distribution/histogram` — *Histogram bin count.* — `[0%]`
- 🔹 **Box plot (hộp râu)** — `→ /p2/charts/distribution/box` — *Box & whisker.* — `[0%]`
- 🔹 **Violin plot** — `→ /p2/charts/distribution/violin` — *Violin hybrid box+density.* — `[0%]`
- 🔹 **Density plot (KDE)** — `→ /p2/charts/distribution/density` — *KDE smoothed density.* — `[0%]`
- 🔹 **Ridgeline plot** — `→ /p2/charts/distribution/ridgeline` — *Ridgeline stacked density.* — `[0%]`
- 🔹 **Q-Q plot** — `→ /p2/charts/distribution/qq` — *Quantile-Quantile plot.* — `[0%]`
- 🔹 **Swarm plot** — `→ /p2/charts/distribution/swarm` — *Swarm không overlap point.* — `[0%]`

#### 🔗 2.14.6 Relationship Charts (Quan hệ) — `→ /p2/charts/relationship` — `[0%]`

> *Scatter/bubble/heatmap/correlation/radar/parallel/polar/chord — biểu diễn quan hệ đa biến.*

- 🔹 **Scatter plot** — `→ /p2/charts/relationship/scatter` — *Scatter 2 biến.* — `[0%]`
- 🔹 **Bubble chart (3 chiều)** — `→ /p2/charts/relationship/bubble` — *Scatter + size bubble.* — `[0%]`
- 🔹 **Heatmap (ma trận nhiệt)** — `→ /p2/charts/relationship/heatmap` — *Heatmap matrix.* — `[0%]`
- 🔹 **Correlation matrix** — `→ /p2/charts/relationship/correlation-matrix` — *Correlation pivot.* — `[0%]`
- 🔹 **Radar / Spider chart** — `→ /p2/charts/relationship/radar` — *Radar multi-metric.* — `[0%]`
- 🔹 **Parallel coordinates** — `→ /p2/charts/relationship/parallel-coordinates` — *Parallel axes multi-d.* — `[0%]`
- 🔹 **Polar chart** — `→ /p2/charts/relationship/polar` — *Polar area.* — `[0%]`
- 🔹 **Chord diagram** — `→ /p2/charts/relationship/chord` — *Chord flow 2-entity.* — `[0%]`

#### 🎯 2.14.7 KPI & Metric Cards — `→ /p2/charts/kpi` — `[0%]`

> *KPI card, gauge, speedometer, progress bar/ring, target vs actual, comparison.*

- 🔹 **KPI card (số + label + delta)** — `→ /p2/charts/kpi/basic` — *Card số + delta vs period.* — `[0%]`
- 🔹 **KPI card với mini trend (sparkline)** — `→ /p2/charts/kpi/with-spark` — *KPI có sparkline đi kèm.* — `[0%]`
- 🔹 **Gauge chart (đồng hồ đo)** — `→ /p2/charts/kpi/gauge` — *Gauge đồng hồ.* — `[0%]`
- 🔹 **Speedometer** — `→ /p2/charts/kpi/speedometer` — *Speedometer-style gauge.* — `[0%]`
- 🔹 **Progress bar** — `→ /p2/charts/kpi/progress-bar` — *Progress horizontal bar.* — `[0%]`
- 🔹 **Progress circle / ring** — `→ /p2/charts/kpi/progress-ring` — *Progress ring dạng vòng.* — `[0%]`
- 🔹 **Target vs Actual card** — `→ /p2/charts/kpi/target-vs-actual` — *Card so sánh target vs actual.* — `[0%]`
- 🔹 **Comparison card (vs previous period)** — `→ /p2/charts/kpi/comparison` — *Card so với kỳ trước.* — `[0%]`

#### 🌳 2.14.8 Hierarchy & Flow Charts — `→ /p2/charts/hierarchy` — `[0%]`

> *Sankey/funnel/pyramid/dendrogram/tree/org/network/flowchart — hệ phân cấp và luồng.*

- 🔹 **Sankey diagram (luồng)** — `→ /p2/charts/hierarchy/sankey` — *Sankey luồng flow.* — `[0%]`
- 🔹 **Funnel chart (phễu)** — `→ /p2/charts/hierarchy/funnel` — *Funnel conversion.* — `[0%]`
- 🔹 **Pyramid chart** — `→ /p2/charts/hierarchy/pyramid` — *Pyramid inverted funnel.* — `[0%]`
- 🔹 **Dendrogram** — `→ /p2/charts/hierarchy/dendrogram` — *Dendrogram hierarchical clustering.* — `[0%]`
- 🔹 **Tree chart (sơ đồ cây)** — `→ /p2/charts/hierarchy/tree` — *Tree diagram.* — `[0%]`
- 🔹 **Organization chart** — `→ /p2/charts/hierarchy/org` — *Org chart node-link.* — `[0%]`
- 🔹 **Network graph** — `→ /p2/charts/hierarchy/network` — *Network force-directed.* — `[0%]`
- 🔹 **Flow chart / Process diagram** — `→ /p2/charts/hierarchy/flowchart` — *Flowchart swim-lane.* — `[0%]`

#### 🗺 2.14.9 Geographic / Map Charts — `→ /p2/charts/geo` — `[0%]`

> *Choropleth Việt Nam 63 tỉnh + quận/huyện drilldown + world + bubble + heat + flow + cluster.*

- 🔹 **Vietnam choropleth (bản đồ 63 tỉnh/thành)** — `→ /p2/charts/geo/vn-provinces` — *Choropleth 63 tỉnh.* — `[0%]`
- 🔹 **Quận/huyện level drill-down** — `→ /p2/charts/geo/vn-districts` — *Drill từ tỉnh → quận/huyện.* — `[0%]`
- 🔹 **World choropleth** — `→ /p2/charts/geo/world` — *Choropleth world country.* — `[0%]`
- 🔹 **Bubble map (điểm trên bản đồ)** — `→ /p2/charts/geo/bubble` — *Bubble lat/lng.* — `[0%]`
- 🔹 **Heatmap geo** — `→ /p2/charts/geo/heatmap` — *Heatmap trên bản đồ.* — `[0%]`
- 🔹 **Flow map (điểm A → điểm B)** — `→ /p2/charts/geo/flow` — *Flow line origin→dest.* — `[0%]`
- 🔹 **Cluster map (marker grouping)** — `→ /p2/charts/geo/cluster` — *Marker cluster.* — `[0%]`

#### 📋 2.14.10 Table & Matrix — `→ /p2/charts/table` — `[0%]`

> *Data table, pivot, crosstab, conditional formatting, data bar.*

- 🔹 **Data table (sortable, filterable)** — `→ /p2/charts/table/data` — *Table sort/filter server-side.* — `[0%]`
- 🔹 **Pivot table** — `→ /p2/charts/table/pivot` — *Pivot drag-drop hàng/cột.* — `[0%]`
- 🔹 **Crosstab (bảng chéo)** — `→ /p2/charts/table/crosstab` — *Crosstab 2-chiều.* — `[0%]`
- 🔹 **Conditional formatting (heatmap cells)** — `→ /p2/charts/table/conditional-format` — *Heat cell theo threshold.* — `[0%]`
- 🔹 **Data bar trong cell (mini bar)** — `→ /p2/charts/table/data-bar` — *Inline mini bar cell.* — `[0%]`

#### 📅 2.14.11 Time & Cohort Charts — `→ /p2/charts/time-cohort` — `[0%]`

> *Cohort retention heatmap, calendar heatmap, Gantt, timeline, swimlane.*

- 🔹 **Cohort retention heatmap** — `→ /p2/charts/time-cohort/cohort-retention` — *Cohort retention grid.* — `[0%]`
- 🔹 **Calendar heatmap (GitHub-style)** — `→ /p2/charts/time-cohort/calendar-heatmap` — *Calendar heatmap.* — `[0%]`
- 🔹 **Gantt chart (timeline)** — `→ /p2/charts/time-cohort/gantt` — *Gantt với dependency.* — `[0%]`
- 🔹 **Timeline chart (sự kiện)** — `→ /p2/charts/time-cohort/timeline` — *Timeline event.* — `[0%]`
- 🔹 **Swimlane chart** — `→ /p2/charts/time-cohort/swimlane` — *Swimlane parallel timeline.* — `[0%]`

#### 🔤 2.14.12 Text & Specialty — `→ /p2/charts/text-specialty` — `[0%]`

> *Wordcloud/sentiment bar/pictograph/rose/fishbone.*

- 🔹 **Word cloud / Tag cloud** — `→ /p2/charts/text-specialty/wordcloud` — *Word cloud kích thước theo tần suất.* — `[0%]`
- 🔹 **Sentiment bar (positive/neutral/negative)** — `→ /p2/charts/text-specialty/sentiment` — *Sentiment stacked bar.* — `[0%]`
- 🔹 **Icon array (pictograph)** — `→ /p2/charts/text-specialty/pictograph` — *Icon array hình hoạ.* — `[0%]`
- 🔹 **Nightingale rose (polar bar)** — `→ /p2/charts/text-specialty/rose` — *Rose polar bar.* — `[0%]`
- 🔹 **Fishbone/Ishikawa (liên kết Section 2.9.4)** — `→ /p2/charts/text-specialty/fishbone` — *Liên kết 2.9.4.* — `[0%]`

#### 🎨 2.14.13 Chart Customization — `→ /p2/charts/customization` — `[0%]`

> *Color palette, theme brand, data label, axis, legend, grid, annotation, reference line, trend line, error bar, dual y-axis.*

- 🔹 **Color palette picker (preset + custom)** — `→ /p2/charts/customization/palette` — *Preset + custom hex.* — `[0%]`
- 🔹 **Theme theo brand tổ chức (auto-apply từ 2.1)** — `→ /p2/charts/customization/brand-theme` — *Auto apply org brand.* — `[0%]`
- 🔹 **Data label on/off, format (%, số, currency)** — `→ /p2/charts/customization/data-label` — *Toggle + format spec.* — `[0%]`
- 🔹 **Axis customization (min/max/tick/log scale)** — `→ /p2/charts/customization/axis` — *Scale custom log/linear.* — `[0%]`
- 🔹 **Legend position (top/right/bottom/hidden)** — `→ /p2/charts/customization/legend` — *Dropdown legend position.* — `[0%]`
- 🔹 **Grid line on/off** — `→ /p2/charts/customization/grid` — *Toggle grid.* — `[0%]`
- 🔹 **Annotation (text, line, area marker)** — `→ /p2/charts/customization/annotation` — *Add annotation lên chart.* — `[0%]`
- 🔹 **Title, subtitle, caption** — `→ /p2/charts/customization/title` — *Edit tiêu đề, caption.* — `[0%]`
- 🔹 **Reference line (trung bình / mục tiêu)** — `→ /p2/charts/customization/reference-line` — *Ref line mean/target.* — `[0%]`
- 🔹 **Trend line (linear/polynomial/exponential)** — `→ /p2/charts/customization/trend-line` — *Trend line regression.* — `[0%]`
- 🔹 **Error bar** — `→ /p2/charts/customization/error-bar` — *Error bar ±σ.* — `[0%]`
- 🔹 **Dual Y-axis** — `→ /p2/charts/customization/dual-axis` — *Dual Y-axis chart combo.* — `[0%]`

#### 🖱 2.14.14 Chart Interactivity — `→ /p2/charts/interactivity` — `[0%]`

> *Tooltip/drill-down/zoom/pan/brush/cross-filter/toggle series/animation.*

- 🔹 **Tooltip khi hover** — `→ /p2/charts/interactivity/tooltip` — *Tooltip hover hiển thị value.* — `[0%]`
- 🔹 **Click to drill-down** — `→ /p2/charts/interactivity/drilldown` — *Click drill-down detail.* — `[0%]`
- 🔹 **Zoom (wheel / pinch)** — `→ /p2/charts/interactivity/zoom` — *Zoom wheel/touch.* — `[0%]`
- 🔹 **Pan / scroll** — `→ /p2/charts/interactivity/pan` — *Pan ngang/dọc.* — `[0%]`
- 🔹 **Brush select range (chart linking)** — `→ /p2/charts/interactivity/brush` — *Brush select data range.* — `[0%]`
- 🔹 **Cross-filter (chọn 1 → filter các chart khác)** — `→ /p2/charts/interactivity/cross-filter` — *Cross filter dashboard.* — `[0%]`
- 🔹 **Toggle series qua legend** — `→ /p2/charts/interactivity/toggle-series` — *Click legend toggle series.* — `[0%]`
- 🔹 **Animation on load / update** — `→ /p2/charts/interactivity/animation` — *Animation transition.* — `[0%]`

#### 💾 2.14.15 Chart Export & Share — `→ /p2/charts/export` — `[0%]`

> *PNG/SVG/PDF, copy clipboard, embed link Phase 2, export data CSV.*

- 🔹 **Export PNG** — `→ /p2/charts/export/png` — *PNG raster.* — `[0%]`
- 🔹 **Export SVG (vector)** — `→ /p2/charts/export/svg` — *SVG vector.* — `[0%]`
- 🔹 **Export PDF** — `→ /p2/charts/export/pdf` — *PDF single chart.* — `[0%]`
- 🔹 **Copy image to clipboard** — `→ /p2/charts/export/clipboard` — *Copy image vào clipboard.* — `[0%]`
- 🔹 **Embed link (iframe) — Phase 2** — `→ /p2/charts/export/embed` — *Link iframe embed external.* — `[0%]`
- 🔹 **Export data underlying chart (CSV)** — `→ /p2/charts/export/data-csv` — *CSV source data.* — `[0%]`

#### 🗂 2.14.16 Chart Template & Saved Charts — `→ /p2/charts/templates` — `[0%]`

> *Save chart cá nhân + share tổ chức + duplicate + version.*

- 🔹 **Lưu chart thành template cá nhân** — `→ /p2/charts/templates/personal` — *Save chart template per user.* — `[0%]`
- 🔹 **Share template trong tổ chức** — `→ /p2/charts/templates/:id/share` — *Share org-wide.* — `[0%]`
- 🔹 **Chart gallery của tổ chức** — `→ /p2/charts/templates/gallery` — *Gallery org templates.* — `[0%]`
- 🔹 **Duplicate chart** — `→ /p2/charts/templates/:id/duplicate` — *Duplicate chart config.* — `[0%]`
- 🔹 **Version chart (khi edit)** — `→ /p2/charts/templates/:id/versions` — *Version history chart.* — `[0%]`

---

### 📝 2.15 AI Decision Log (EP-F15) — `→ /p2/decisions` — `[0%]`

> *Log quyết định AI bất biến: list + filter + search + sort + export CSV, readonly UI.*

- 🔹 **List decisions (pagination 50/page)** — `→ /p2/decisions` — *Danh sách decision pagination 50.* — `[0%]`
- 🔹 **Filter date range / type / confidence** — `→ /p2/decisions?from=&to=&type=` — *Query param filter period + type.* — `[0%]`
- 🔹 **Filter has_override** — `→ /p2/decisions?has_override=true` — *Chỉ các decision bị override.* — `[0%]`
- 🔹 **Full-text search (GIN trigram AP-12)** — `→ /p2/decisions/search` — *GIN trigram full-text.* — `[0%]`
- 🔹 **Sort columns** — `→ /p2/decisions?sort=column:dir` — *Sort multi-column.* — `[0%]`
- 🔹 **Export CSV (max 10,000 records)** — `→ /p2/decisions/export` — *Export CSV với cap.* — `[0%]`
- 🔹 **Immutable UI (no edit/delete)** — `→ /p2/decisions/:id` — *Không cho edit/delete, chỉ override.* — `[0%]`

### 🔍 2.16 Decision Detail & Override (EP-F16) — `→ /p2/decisions/:id` — `[0%]`

> *Xem chi tiết feature/output/confidence + explain top factors + override + feedback retrain.*

- 🔹 **Xem features JSONB + output NUMERIC + confidence** — `→ /p2/decisions/:id/features` — *View JSONB feature + output numeric.* — `[0%]`
- 🔹 **Panel "Tại sao AI quyết định" (top 3 factors)** — `→ /p2/decisions/:id/explain` — *SHAP top 3 factors.* — `[0%]`
- 🔹 **Override form (Operator+)** — `→ /p2/decisions/:id/override` — *Form override với role Operator+.* — `[0%]`
- 🔹 **Nhập lý do override** — `→ /p2/decisions/:id/override/reason` — *Textarea lý do.* — `[0%]`
- 🔹 **Gửi feedback tới pipeline retrain** — `→ /p2/decisions/:id/feedback` — *Feed vào dataset retrain.* — `[0%]`
- 🔹 **Decision gốc immutable** — `→ /p2/decisions/:id` — *Không overwrite quyết định gốc.* — `[0%]`

### 🔄 2.17 Workflow Builder (EP-F17) — Phase 2 — `→ /p2/workflows` — `[0%]`

> *Drag-drop workflow canvas + versioning + rollback + trigger + test mode + action library.*

- 🔹 **Drag-drop canvas** — `→ /p2/workflows/builder` — *Canvas node-link builder.* — `[0%]`
- 🔹 **Config panel per step** — `→ /p2/workflows/builder/:step/config` — *Form config mỗi step.* — `[0%]`
- 🔹 **Auto-versioning** — `→ /p2/workflows/:id/versions` — *Snapshot mỗi publish.* — `[0%]`
- 🔹 **Rollback version (30 ngày)** — `→ /p2/workflows/:id/versions/:v/rollback` — *Rollback trong 30 ngày.* — `[0%]`
- 🔹 **Publish → ACTIVE** — `→ /p2/workflows/:id/publish` — *Move to ACTIVE state.* — `[0%]`
- 🔹 **Trigger: manual / schedule / AI decision / risk escalate** — `→ /p2/workflows/:id/triggers` — *Trigger đa loại.* — `[0%]`
- 🔹 **Test mode với historical data** — `→ /p2/workflows/:id/test` — *Run dry-run với history data.* — `[0%]`
- 🔹 **Action library (email/webhook/CRM/Slack/SMS)** — `→ /p2/workflows/actions` — *Catalog action.* — `[0%]`

### 🔔 2.18 Alert Rules (EP-F18) — `→ /p2/alerts` — `[0%]`

> *CRUD alert rule, nhiều channel, test, rate limit 1/5p/rule, alert risk + quality drop.*

- 🔹 **Tạo rule (tên, condition, threshold)** — `→ /p2/alerts/new` — *Form condition + threshold.* — `[0%]`
- 🔹 **Add channels EMAIL / SLACK / WEBHOOK / SMS (AP-1)** — `→ /p2/alerts/:id/channels` — *Multi-channel per rule.* — `[0%]`
- 🔹 **Test notification** — `→ /p2/alerts/:id/test` — *Send test notif ngay.* — `[0%]`
- 🔹 **Rate limit 1 alert/5 phút/rule** — `→ /p2/alerts/:id/rate-limit` — *Sliding window 5 phút.* — `[0%]`
- 🔹 **Alert cho risk escalate** — `→ /p2/alerts/risk-escalate` — *Alert khi risk score tăng.* — `[0%]`
- 🔹 **Alert cho data quality drop** — `→ /p2/alerts/quality-drop` — *Alert khi quality score giảm.* — `[0%]`

### 💳 2.19 Subscription & Quota (EP-F19) — `→ /p2/subscription` — `[0%]`

> *Tab Quota/Gói/Upgrade + forecast overage + warning 80% + critical 95%, 1-click upgrade, contact sales.*

- 🔹 **Tab Quota — gauge X/Y khách / token LLM** — `→ /p2/subscription/quota` — *Gauge quota usage.* — `[0%]`
- 🔹 **Dự báo overage** — `→ /p2/subscription/quota/forecast` — *Forecast overage cuối tháng.* — `[0%]`
- 🔹 **Warning khi quota >80%** — `→ /p2/subscription/quota/alerts` — *Banner warning 80%.* — `[0%]`
- 🔹 **Critical khi quota >95%** — `→ /p2/subscription/quota/alerts` — *Critical 95% modal block feature.* — `[0%]`
- 🔹 **Tab Gói — tên, giá VND+USD** — `→ /p2/subscription/plan` — *Info plan hiện tại.* — `[0%]`
- 🔹 **Tab Upgrade — comparison 4 gói** — `→ /p2/subscription/upgrade` — *Compare 4 plan side-by-side.* — `[0%]`
- 🔹 **1-click upgrade** — `→ /p2/subscription/upgrade/:plan` — *Flow upgrade 1-click.* — `[0%]`
- 🔹 **Contact sales (ENT ROI tier)** — `→ /p2/subscription/contact-sales` — *Form contact sales ENT tier.* — `[0%]`

### 🧾 2.20 ROI Billing Report (EP-F20) — Phase 2 — `→ /p2/billing/roi` — `[0%]`

> *Chọn billing month + breakdown base + overage + ROI bonus, download PDF/Excel.*

- 🔹 **Chọn billing_month** — `→ /p2/billing/roi?month=` — *Dropdown chọn tháng billing.* — `[0%]`
- 🔹 **Xem breakdown base + overage + ROI bonus** — `→ /p2/billing/roi/breakdown` — *Chi tiết 3 nhóm phí.* — `[0%]`
- 🔹 **Download PDF** — `→ /p2/billing/roi/download/pdf` — *Export PDF.* — `[0%]`
- 🔹 **Export Excel** — `→ /p2/billing/roi/download/xlsx` — *Export XLSX.* — `[0%]`

---

### 🕸 2.21 Data Knowledge Graph (EP-F21) — `→ /p2/knowledge-graph` — `[0%]`

> *Graph nodes/edges toàn bộ asset data, visualize, lineage, semantic search, construction/maintenance, API.*

#### 🗂 2.21.1 Node Types (Entities) — `→ /p2/knowledge-graph/nodes` — `[0%]`

> *11 loại node: Dataset, Column, Pipeline, Transformation, Metric, Report, Dashboard, Model, Insight, Document, User.*

- 🔹 **Node: Dataset (Bronze / Silver / Gold)** — `→ /p2/knowledge-graph/nodes/datasets` — *Node dataset với layer attr.* — `[0%]`
- 🔹 **Node: Column (tên, type, null_rate, sample values, quality_score)** — `→ /p2/knowledge-graph/nodes/columns` — *Node column.* — `[0%]`
- 🔹 **Node: Pipeline (config + lịch sử run)** — `→ /p2/knowledge-graph/nodes/pipelines` — *Node pipeline.* — `[0%]`
- 🔹 **Node: Transformation (cleaning rule, derived formula)** — `→ /p2/knowledge-graph/nodes/transformations` — *Node transformation rule.* — `[0%]`
- 🔹 **Node: Metric / KPI (công thức tính, đơn vị)** — `→ /p2/knowledge-graph/nodes/metrics` — *Node metric/KPI.* — `[0%]`
- 🔹 **Node: Report (auto-gen / user-created / template)** — `→ /p2/knowledge-graph/nodes/reports` — *Node report.* — `[0%]`
- 🔹 **Node: Dashboard / Widget** — `→ /p2/knowledge-graph/nodes/dashboards` — *Node dashboard & widget.* — `[0%]`
- 🔹 **Node: ML Model (version, checksum AP-6)** — `→ /p2/knowledge-graph/nodes/models` — *Node ML model.* — `[0%]`
- 🔹 **Node: Insight (từ Insights Engine 2.10)** — `→ /p2/knowledge-graph/nodes/insights` — *Node insight.* — `[0%]`
- 🔹 **Node: Document / Knowledge Base file (PDF/DOCX/MD)** — `→ /p2/knowledge-graph/nodes/documents` — *Node document KB.* — `[0%]`
- 🔹 **Node: User / Team (owner, consumer)** — `→ /p2/knowledge-graph/nodes/users` — *Node user/team.* — `[0%]`

#### 🔀 2.21.2 Edge Types (Relationships) — `→ /p2/knowledge-graph/edges` — `[0%]`

> *12 loại quan hệ: SOURCED_FROM, DERIVED_FROM, TRANSFORMED_BY, USES_COLUMN, COMPUTED_BY, DISPLAYED_IN, REFERENCED_IN, TRAINED_ON, PREDICTS_TO, CITES, OWNED_BY, CONSUMED_BY.*

- 🔹 **Edge: SOURCED_FROM (Silver ← Bronze)** — `→ /p2/knowledge-graph/edges/sourced-from` — *Silver lấy từ Bronze.* — `[0%]`
- 🔹 **Edge: DERIVED_FROM (Gold ← Silver)** — `→ /p2/knowledge-graph/edges/derived-from` — *Gold lấy từ Silver.* — `[0%]`
- 🔹 **Edge: TRANSFORMED_BY (Dataset ← Pipeline)** — `→ /p2/knowledge-graph/edges/transformed-by` — *Pipeline biến đổi dataset.* — `[0%]`
- 🔹 **Edge: USES_COLUMN (Metric → Column)** — `→ /p2/knowledge-graph/edges/uses-column` — *Metric dùng column.* — `[0%]`
- 🔹 **Edge: COMPUTED_BY (Metric ← Formula)** — `→ /p2/knowledge-graph/edges/computed-by` — *Metric được tính bằng formula.* — `[0%]`
- 🔹 **Edge: DISPLAYED_IN (Metric → Widget → Dashboard)** — `→ /p2/knowledge-graph/edges/displayed-in` — *Metric hiển thị trong widget.* — `[0%]`
- 🔹 **Edge: REFERENCED_IN (Column → Report)** — `→ /p2/knowledge-graph/edges/referenced-in` — *Column referenced trong report.* — `[0%]`
- 🔹 **Edge: TRAINED_ON (Model ← Dataset)** — `→ /p2/knowledge-graph/edges/trained-on` — *Model train trên dataset.* — `[0%]`
- 🔹 **Edge: PREDICTS_TO (Model → Column)** — `→ /p2/knowledge-graph/edges/predicts-to` — *Model dự đoán column.* — `[0%]`
- 🔹 **Edge: CITES (Insight → Document / Data row)** — `→ /p2/knowledge-graph/edges/cites` — *Insight cite data/document.* — `[0%]`
- 🔹 **Edge: OWNED_BY (Dataset/Report → User/Team)** — `→ /p2/knowledge-graph/edges/owned-by` — *Owner mapping.* — `[0%]`
- 🔹 **Edge: CONSUMED_BY (Dashboard → User)** — `→ /p2/knowledge-graph/edges/consumed-by` — *User consume dashboard.* — `[0%]`

#### 🌐 2.21.3 Graph Visualization & Exploration — `→ /p2/knowledge-graph/visualize` — `[0%]`

> *Canvas tương tác zoom/pan, filter, expand, highlight path, minimap, export.*

- 🔹 **Interactive graph canvas (zoom/pan/drag)** — `→ /p2/knowledge-graph/visualize/canvas` — *Canvas D3/Cytoscape.* — `[0%]`
- 🔹 **Toggle visibility theo node type** — `→ /p2/knowledge-graph/visualize/filters` — *Toggle layer node type.* — `[0%]`
- 🔹 **Filter nodes theo owner/tag/layer** — `→ /p2/knowledge-graph/visualize/filters` — *Filter advanced.* — `[0%]`
- 🔹 **Click node → expand surrounding ecosystem** — `→ /p2/knowledge-graph/visualize/node/:id/expand` — *Expand neighbor 1-hop.* — `[0%]`
- 🔹 **Inspect node properties + metadata** — `→ /p2/knowledge-graph/visualize/node/:id/inspect` — *Panel property.* — `[0%]`
- 🔹 **Highlight path giữa 2 nodes** — `→ /p2/knowledge-graph/visualize/path` — *Shortest path 2 node.* — `[0%]`
- 🔹 **Mini-map navigation** — `→ /p2/knowledge-graph/visualize/minimap` — *Mini map góc dưới.* — `[0%]`
- 🔹 **Export graph PNG / SVG / JSON** — `→ /p2/knowledge-graph/visualize/export` — *Export chart/graph.* — `[0%]`

#### 🔎 2.21.4 Data Lineage Tracing — `→ /p2/knowledge-graph/lineage` — `[0%]`

> *Trace upstream/downstream/end-to-end, Sankey/flow, lineage snapshot, export PDF compliance.*

- 🔹 **Trace ngược (upstream lineage): Metric → Column → Dataset → file upload gốc** — `→ /p2/knowledge-graph/lineage/upstream` — *Upstream tới source.* — `[0%]`
- 🔹 **Trace xuôi (downstream lineage): Column → Metric → Widget → Dashboard → Report** — `→ /p2/knowledge-graph/lineage/downstream` — *Downstream tới consumer.* — `[0%]`
- 🔹 **Trace toàn tuyến (end-to-end): file upload → Bronze → Silver → Gold → KPI** — `→ /p2/knowledge-graph/lineage/end-to-end` — *End-to-end path.* — `[0%]`
- 🔹 **Visualize lineage như Sankey/Flow chart** — `→ /p2/knowledge-graph/lineage/visualize` — *Sankey/flow chart.* — `[0%]`
- 🔹 **Lineage snapshot theo thời điểm (time-travel)** — `→ /p2/knowledge-graph/lineage/snapshot` — *Snapshot time-travel.* — `[0%]`
- 🔹 **Export lineage report PDF (compliance/audit)** — `→ /p2/knowledge-graph/lineage/export` — *Export PDF compliance.* — `[0%]`

#### 🧠 2.21.5 Semantic Search on Graph — `→ /p2/knowledge-graph/search` — `[0%]`

> *Vector embedding mỗi node, NL query, GraphRAG, suggested similar, auto-tag concept.*

- 🔹 **Vector embedding mỗi node (dùng SH-F05 Internal LLM)** — `→ /p2/knowledge-graph/search/embeddings` — *Embed node bằng Qwen.* — `[0%]`
- 🔹 **Natural language query ("tìm cột liên quan đến doanh thu")** — `→ /p2/knowledge-graph/search/nl` — *NL query + vector search.* — `[0%]`
- 🔹 **GraphRAG — kết hợp graph traversal + vector similarity** — `→ /p2/knowledge-graph/search/graph-rag` — *GraphRAG combine.* — `[0%]`
- 🔹 **Suggested similar datasets/metrics** — `→ /p2/knowledge-graph/search/similar` — *Gợi ý dataset/metric tương tự.* — `[0%]`
- 🔹 **Auto-tag node với concept (sales, customer, inventory...)** — `→ /p2/knowledge-graph/search/auto-tag` — *Auto-tag theo taxonomy.* — `[0%]`

#### 🏗 2.21.6 Graph Construction & Maintenance — `→ /p2/knowledge-graph/maintenance` — `[0%]`

> *Auto-build khi ingest + update khi pipeline chạy + manual annotation + orphan/cycle detect + version snapshot.*

- 🔹 **Auto-build graph khi ingest data (từ Bronze)** — `→ /p2/knowledge-graph/maintenance/autobuild` — *Trigger autobuild khi ingest.* — `[0%]`
- 🔹 **Auto-update edges khi pipeline chạy** — `→ /p2/knowledge-graph/maintenance/autoupdate` — *Update edges mỗi run.* — `[0%]`
- 🔹 **Manual annotation (user add custom edge/tag)** — `→ /p2/knowledge-graph/maintenance/annotate` — *User annotate manual.* — `[0%]`
- 🔹 **Detect orphan nodes (dataset không ai dùng)** — `→ /p2/knowledge-graph/maintenance/orphans` — *Detect orphan.* — `[0%]`
- 🔹 **Detect cycle / redundant path** — `→ /p2/knowledge-graph/maintenance/cycles` — *Detect cycle redundant.* — `[0%]`
- 🔹 **Graph version history (snapshot hàng ngày)** — `→ /p2/knowledge-graph/maintenance/versions` — *Snapshot daily.* — `[0%]`

#### 🔌 2.21.7 Graph API — `→ /p2/knowledge-graph/api` — `[0%]`

> *REST/GraphQL/Cypher-like + export subgraph + webhook notify.*

- 🔹 **REST API: list nodes/edges, get node detail** — `→ /api/v1/knowledge-graph` — *REST endpoints chuẩn.* — `[0%]`
- 🔹 **GraphQL API: flexible query** — `→ /api/v1/knowledge-graph/graphql` — *GraphQL endpoint.* — `[0%]`
- 🔹 **Cypher-like query language cho power user** — `→ /api/v1/knowledge-graph/cypher` — *Cypher-lite DSL.* — `[0%]`
- 🔹 **Export subgraph as JSON / GraphML** — `→ /api/v1/knowledge-graph/export` — *Export JSON/GraphML.* — `[0%]`
- 🔹 **Webhook: notify khi graph structure thay đổi** — `→ /api/v1/knowledge-graph/webhooks` — *Webhook subscribe event.* — `[0%]`

---

### 💥 2.22 Blast Radius / Impact Analysis (EP-F22) — `→ /p2/blast-radius` — `[0%]`

> *Pre-change impact, change type support, visualization, governance & audit, safe-change assistant.*

#### ⚠️ 2.22.1 Pre-change Impact Report — `→ /p2/blast-radius/pre-change` — `[0%]`

> *Trigger lúc edit, dry-run, list downstream, severity, count user/team affected, tree/Sankey, approval CRITICAL.*

- 🔹 **Trigger khi user mở edit form (cột/metric/pipeline/dataset)** — `→ /p2/blast-radius/pre-change/trigger` — *Trigger khi edit form mở.* — `[0%]`
- 🔹 **Dry-run simulate change** — `→ /p2/blast-radius/pre-change/dry-run` — *Simulate change chưa commit.* — `[0%]`
- 🔹 **List downstream affected: metrics, widgets, dashboards, reports, models** — `→ /p2/blast-radius/pre-change/downstream` — *Bảng downstream item.* — `[0%]`
- 🔹 **Phân loại impact severity (CRITICAL / HIGH / MEDIUM / LOW)** — `→ /p2/blast-radius/pre-change/severity` — *Severity category.* — `[0%]`
- 🔹 **Count affected users / teams** — `→ /p2/blast-radius/pre-change/user-count` — *Số user/team bị ảnh hưởng.* — `[0%]`
- 🔹 **Hiển thị dạng tree hoặc Sankey** — `→ /p2/blast-radius/pre-change/visualize` — *Tree hoặc Sankey UI.* — `[0%]`
- 🔹 **Require approval từ data owner nếu severity CRITICAL** — `→ /p2/blast-radius/pre-change/approval` — *CRITICAL cần approval.* — `[0%]`

#### 🧮 2.22.2 Change Types được support — `→ /p2/blast-radius/change-types` — `[0%]`

> *Change types: rename/drop column, change type, edit formula, delete dataset, deactivate pipeline, change rule, archive model, change source schema.*

- 🔹 **Đổi tên / xóa cột (Silver/Gold layer)** — `→ /p2/blast-radius/change-types/rename-drop-column` — *Change rename/drop column.* — `[0%]`
- 🔹 **Đổi data type cột** — `→ /p2/blast-radius/change-types/change-type` — *Change data type column.* — `[0%]`
- 🔹 **Sửa công thức metric** — `→ /p2/blast-radius/change-types/edit-metric` — *Edit formula metric.* — `[0%]`
- 🔹 **Xóa dataset** — `→ /p2/blast-radius/change-types/delete-dataset` — *Delete dataset.* — `[0%]`
- 🔹 **Deactivate pipeline** — `→ /p2/blast-radius/change-types/deactivate-pipeline` — *Deactivate pipeline.* — `[0%]`
- 🔹 **Thay đổi business rule (Gold)** — `→ /p2/blast-radius/change-types/change-business-rule` — *Change business rule Gold.* — `[0%]`
- 🔹 **Archive ML model version** — `→ /p2/blast-radius/change-types/archive-model` — *Archive model version.* — `[0%]`
- 🔹 **Xóa / đổi schema source file** — `→ /p2/blast-radius/change-types/source-schema` — *Edit schema source file.* — `[0%]`

#### 📊 2.22.3 Impact Visualization — `→ /p2/blast-radius/visualization` — `[0%]`

> *Radar category impact, tree view downstream, heatmap severity, diff before/after, inline comment.*

- 🔹 **Radar chart mức độ ảnh hưởng theo category** — `→ /p2/blast-radius/visualization/radar` — *Radar category impact.* — `[0%]`
- 🔹 **Tree view downstream artifact** — `→ /p2/blast-radius/visualization/tree` — *Tree expand downstream.* — `[0%]`
- 🔹 **Heat map severity** — `→ /p2/blast-radius/visualization/heatmap` — *Heatmap severity.* — `[0%]`
- 🔹 **Diff view before/after (khi đổi công thức)** — `→ /p2/blast-radius/visualization/diff` — *Diff content before/after.* — `[0%]`
- 🔹 **Inline comment trên graph node bị impact** — `→ /p2/blast-radius/visualization/comment` — *Inline comment node.* — `[0%]`

#### 🔔 2.22.4 Change Governance & Audit — `→ /p2/blast-radius/governance` — `[0%]`

> *Log change đề xuất/approve, auto-notify downstream owner, pending approval queue, rollback 30d, export change report.*

- 🔹 **Log mọi change đề xuất + approved/rejected (audit trail)** — `→ /p2/blast-radius/governance/log` — *Audit trail.* — `[0%]`
- 🔹 **Auto-notify downstream owners qua email / Slack** — `→ /p2/blast-radius/governance/notify` — *Auto notify owner.* — `[0%]`
- 🔹 **Pending approval queue cho Data Steward role** — `→ /p2/blast-radius/governance/approvals` — *Queue cho Data Steward.* — `[0%]`
- 🔹 **Rollback change trong 30 ngày** — `→ /p2/blast-radius/governance/rollback` — *Rollback window 30d.* — `[0%]`
- 🔹 **Export change report (cho compliance)** — `→ /p2/blast-radius/governance/export` — *Export change report.* — `[0%]`

#### 🛡 2.22.5 Safe-change Assistants — `→ /p2/blast-radius/assistant` — `[0%]`

> *AI refactor suggestion, auto-gen migration script, test impact history, real-time banner user đang mở dashboard.*

- 🔹 **AI đề xuất cách refactor (VD: deprecate cột cũ + thêm cột mới song song 60 ngày)** — `→ /p2/blast-radius/assistant/refactor` — *AI suggest refactor safe.* — `[0%]`
- 🔹 **Auto-generate migration script** — `→ /p2/blast-radius/assistant/migration-script` — *Gen migration script.* — `[0%]`
- 🔹 **Test impact với historical data trước khi apply** — `→ /p2/blast-radius/assistant/test-history` — *Test impact history.* — `[0%]`
- 🔹 **Notify user đang mở dashboard bị ảnh hưởng (real-time banner)** — `→ /p2/blast-radius/assistant/live-banner` — *Live banner WS push.* — `[0%]`

---

## 🎓 3. P3 — Studio — `→ /p3` — `[0%]`

> *Studio dành cho Kaori Staff + Enterprise Analyst: quản lý project, model registry, training log, compose report, tuning prompt.*

### 🔐 3.0 Authentication (P3) — `→ /p3/auth` — `[0%]`

> *Login Kaori Staff / Enterprise Analyst; MFA bắt buộc cho staff admin.*

- 🔹 **Đăng nhập Studio User (Kaori Staff / Enterprise Analyst)** — `→ /p3/auth/login` — *Form email+password với detect role type.* — `[0%]`
- 🔹 **Kích hoạt tài khoản qua email invite (Studio Admin mời)** — `→ /p3/auth/activate/:token` — *Token invite, set password lần đầu.* — `[0%]`
- 🔹 **Quên / Reset mật khẩu** — `→ /p3/auth/forgot-password` — *Email reset link TTL 1h.* — `[0%]`
- 🔹 **Đăng xuất** — `→ /p3/auth/logout` — *Revoke session.* — `[0%]`
- 🔹 **Đổi mật khẩu** — `→ /p3/auth/change-password` — *Đổi password nhập old+new.* — `[0%]`
- 🔹 **First Login (force change password)** — `→ /p3/auth/first-login` — *Force change lần đầu.* — `[0%]`
- 🔹 **MFA / 2FA bắt buộc cho Kaori Staff Admin** — `→ /p3/auth/mfa` — *TOTP enforce cho admin.* — `[0%]`
- 🔹 **Session Management (JWT + Refresh)** — `→ /p3/auth/sessions` — *Manage sessions.* — `[0%]`
- 🔹 **Rate Limit (5 lần → lock 15 phút)** — `→ /p3/auth/login` — *Sliding window rate limit.* — `[0%]`

### 🏠 3.1 Studio Home (ST-F01) — `→ /p3/home` — `[0%]`

> *Home Studio: project assigned, activity feed, shortcut, role badge, isolation analyst.*

- 🔹 **Xem projects được assign** — `→ /p3/home/projects` — *List project mà user được assign.* — `[0%]`
- 🔹 **Activity feed (50 records)** — `→ /p3/home/activity` — *Feed 50 action gần nhất.* — `[0%]`
- 🔹 **Shortcut tạo project** — `→ /p3/home/create-project` — *Button tạo project.* — `[0%]`
- 🔹 **Shortcut compose report** — `→ /p3/home/compose-report` — *Button mở report composer.* — `[0%]`
- 🔹 **Role badge hiển thị** — `→ /p3/home/profile-badge` — *Hiển thị role KAORI_STAFF/ENTERPRISE_ANALYST.* — `[0%]`
- 🔹 **Isolation: Analyst chỉ thấy enterprise mình** — `→ /p3/home?scope=own` — *Filter scope theo enterprise user.* — `[0%]`

### 📂 3.2 Project List (ST-F02) — `→ /p3/projects` — `[0%]`

> *List project + filter enterprise/status + tạo/archive + auto-assign creator lead.*

- 🔹 **List projects table** — `→ /p3/projects` — *Table projects.* — `[0%]`
- 🔹 **Filter theo enterprise (Kaori Staff)** — `→ /p3/projects?enterprise=` — *Filter by enterprise.* — `[0%]`
- 🔹 **Filter theo status (ACTIVE/ARCHIVED/DRAFT)** — `→ /p3/projects?status=` — *Filter by status.* — `[0%]`
- 🔹 **Tạo project mới** — `→ /p3/projects/new` — *Wizard tạo project.* — `[0%]`
- 🔹 **Archive project** — `→ /p3/projects/:id/archive` — *Archive project (soft).* — `[0%]`
- 🔹 **Auto-assign creator as lead** — `→ /p3/projects/new` — *Auto gán creator role LEAD.* — `[0%]`

### 📋 3.3 Project Detail (ST-F03) — `→ /p3/projects/:id` — `[0%]`

> *Chi tiết project: info + members + models + reports + datasets snapshot + edit (chỉ lead).*

- 🔹 **Xem info project** — `→ /p3/projects/:id` — *View info metadata.* — `[0%]`
- 🔹 **Tab Members (junction AP-1)** — `→ /p3/projects/:id/members` — *Tab member N-N junction.* — `[0%]`
- 🔹 **Add/remove members** — `→ /p3/projects/:id/members/manage` — *Add/remove user trong project.* — `[0%]`
- 🔹 **Assign role (LEAD/MEMBER/REVIEWER)** — `→ /p3/projects/:id/members/:uid/role` — *Role trong project.* — `[0%]`
- 🔹 **Tab Models** — `→ /p3/projects/:id/models` — *Model liên quan project.* — `[0%]`
- 🔹 **Tab Reports** — `→ /p3/projects/:id/reports` — *Report trong project.* — `[0%]`
- 🔹 **Tab Datasets (Bronze/Silver/Gold snapshot)** — `→ /p3/projects/:id/datasets` — *Dataset snapshot.* — `[0%]`
- 🔹 **Edit (chỉ lead)** — `→ /p3/projects/:id/edit` — *Edit info chỉ cho LEAD.* — `[0%]`

### 🤖 3.4 Model Registry & Version (ST-F04) — `→ /p3/models` — `[0%]`

> *Registry model, version detail, checksum, metrics, training log, state machine, promote, rollback.*

- 🔹 **List models** — `→ /p3/models` — *Table models.* — `[0%]`
- 🔹 **Click → version detail** — `→ /p3/models/:id/versions/:ver` — *Version detail page.* — `[0%]`
- 🔹 **Xem checksum CHAR(64) AP-6** — `→ /p3/models/:id/versions/:ver/checksum` — *SHA-256 hash weights.* — `[0%]`
- 🔹 **Xem metrics NUMERIC(5,4) AP-7** — `→ /p3/models/:id/versions/:ver/metrics` — *Metrics accuracy/precision/recall.* — `[0%]`
- 🔹 **Tab Training Log** — `→ /p3/models/:id/versions/:ver/training-log` — *Training log version.* — `[0%]`
- 🔹 **State machine DRAFT → STAGING → DEPLOYED → ARCHIVED** — `→ /p3/models/:id/versions/:ver/state` — *State machine chuyển trạng thái.* — `[0%]`
- 🔹 **Promote DEPLOYED (yêu cầu +2% accuracy)** — `→ /p3/models/:id/versions/:ver/promote` — *Promote DEPLOYED gate +2% acc.* — `[0%]`
- 🔹 **Rollback version** — `→ /p3/models/:id/versions/:ver/rollback` — *Rollback DEPLOYED.* — `[0%]`

### 📉 3.5 Training Log (ST-F05) — `→ /p3/training-log` — `[0%]`

> *Readonly chart loss/accuracy epoch, compare, hyperparam, dataset info.*

- 🔹 **Chart loss/accuracy by epoch** — `→ /p3/training-log/:runId/chart` — *Line chart loss/acc.* — `[0%]`
- 🔹 **Compare epochs** — `→ /p3/training-log/:runId/compare` — *Compare epoch table.* — `[0%]`
- 🔹 **Xem hyperparameters** — `→ /p3/training-log/:runId/hyperparams` — *Bảng hyperparam.* — `[0%]`
- 🔹 **Xem dataset info** — `→ /p3/training-log/:runId/dataset` — *Dataset info.* — `[0%]`
- 🔹 **Readonly (immutable)** — `→ /p3/training-log/:runId` — *Immutable UI readonly.* — `[0%]`

### ✍️ 3.6 Report Composer & Delivery (ST-F06) — `→ /p3/reports/composer` — `[0%]`

> *Rich text editor + attach + chart từ Gold + chọn enterprise nhận + draft autosave + fan-out delivery + preview + isolation.*

- 🔹 **Rich text editor** — `→ /p3/reports/composer/editor` — *TipTap editor.* — `[0%]`
- 🔹 **Attach files** — `→ /p3/reports/composer/attachments` — *Attach file multi.* — `[0%]`
- 🔹 **Insert chart/analysis từ Gold layer (dùng Chart Library 2.14)** — `→ /p3/reports/composer/insert/chart` — *Chèn chart từ Gold.* — `[0%]`
- 🔹 **Chọn enterprise nhận** — `→ /p3/reports/composer/recipients` — *Enterprise recipient picker.* — `[0%]`
- 🔹 **Draft autosave 30s** — `→ /p3/reports/composer/autosave` — *Autosave 30s.* — `[0%]`
- 🔹 **Send report** — `→ /p3/reports/composer/send` — *Send report action.* — `[0%]`
- 🔹 **Fan-out delivery** — `→ /p3/reports/composer/send/fan-out` — *Fan-out multi-enterprise parallel.* — `[0%]`
- 🔹 **Preview trước khi gửi** — `→ /p3/reports/composer/preview` — *Preview trước send.* — `[0%]`
- 🔹 **Isolation: Analyst chỉ enterprise mình** — `→ /p3/reports/composer?scope=own` — *Chặn analyst gửi ra ngoài enterprise mình.* — `[0%]`

### 🤖 3.7 Custom LLM Prompt Tuning (ST-F07) — `→ /p3/prompts` — `[0%]`

> *Tạo prompt template cho ngành/tác vụ, test với sample, version, share enterprise, A/B test.*

- 🔹 **Tạo prompt template cho ngành/tác vụ** — `→ /p3/prompts/new` — *Wizard tạo prompt cho ngành.* — `[0%]`
- 🔹 **Test prompt với sample data** — `→ /p3/prompts/:id/test` — *Run prompt trên sample.* — `[0%]`
- 🔹 **Version prompt** — `→ /p3/prompts/:id/versions` — *Version lịch sử.* — `[0%]`
- 🔹 **Share prompt với enterprise** — `→ /p3/prompts/:id/share` — *Share enterprise chọn.* — `[0%]`
- 🔹 **A/B test 2 prompt versions** — `→ /p3/prompts/:id/ab` — *A/B test 2 version.* — `[0%]`

### ⚙️ 3.8 Studio Settings (ST-F08) — `→ /p3/settings` — `[0%]`

> *List members, invite, change type staff/analyst, scope enterprise cho analyst, deactivate, enforce 1 staff admin.*

- 🔹 **List all members** — `→ /p3/settings/members` — *List members studio.* — `[0%]`
- 🔹 **Invite new member** — `→ /p3/settings/members/invite` — *Invite email.* — `[0%]`
- 🔹 **Change type KAORI_STAFF / ENTERPRISE_ANALYST** — `→ /p3/settings/members/:id/type` — *Đổi type member.* — `[0%]`
- 🔹 **Scope enterprise_id cho Analyst** — `→ /p3/settings/members/:id/scope` — *Gán enterprise scope cho analyst.* — `[0%]`
- 🔹 **Deactivate member** — `→ /p3/settings/members/:id/deactivate` — *Deactivate member.* — `[0%]`
- 🔹 **Enforce ≥1 KAORI_STAFF admin active** — `→ /p3/settings/members/:id/deactivate` — *Block deactivate khi còn 1 staff admin.* — `[0%]`

---

## 👤 4. P4 — Personal Portal — `→ /p4` — `[0%]`

> *Portal cá nhân: self-signup, upload data, pipeline cá nhân, goals/plans, performance, AI suggestion, customization.*

### 🔐 4.0 Authentication (P4) — `→ /p4/auth` — `[0%]`

> *Self-signup email/phone/OAuth, email/SMS OTP, MFA optional, delete account GDPR.*

- 🔹 **Đăng nhập Personal User** — `→ /p4/auth/login` — *Login email/phone + password.* — `[0%]`
- 🔹 **Đăng ký tài khoản cá nhân (self-signup email/phone)** — `→ /p4/auth/signup` — *Self-signup form email/phone.* — `[0%]`
- 🔹 **Đăng ký qua Google / Facebook / Apple (OAuth)** — `→ /p4/auth/oauth/:provider` — *OAuth register 3 provider.* — `[0%]`
- 🔹 **Xác thực email / SMS OTP khi đăng ký** — `→ /p4/auth/verify` — *OTP email/SMS verify.* — `[0%]`
- 🔹 **Quên / Reset mật khẩu** — `→ /p4/auth/forgot-password` — *Reset link/OTP.* — `[0%]`
- 🔹 **Đăng xuất** — `→ /p4/auth/logout` — *Logout client.* — `[0%]`
- 🔹 **Đổi mật khẩu** — `→ /p4/auth/change-password` — *Đổi password.* — `[0%]`
- 🔹 **MFA / 2FA optional** — `→ /p4/auth/mfa` — *TOTP optional user tự bật.* — `[0%]`
- 🔹 **Session Management (JWT + Refresh)** — `→ /p4/auth/sessions` — *List + revoke session.* — `[0%]`
- 🔹 **Rate Limit (5 lần → lock 15 phút)** — `→ /p4/auth/login` — *Rate limit sliding.* — `[0%]`
- 🔹 **Xóa tài khoản (GDPR-style data erasure)** — `→ /p4/auth/delete-account` — *Delete GDPR erase data.* — `[0%]`

### 🏠 4.1 Personal Dashboard (PE-F01) — `→ /p4/dashboard` — `[0%]`

> *KPI goals, streak, stats, AI suggestions, chart 7 ngày, progress overview.*

- 🔹 **KPI goals active** — `→ /p4/dashboard/goals` — *Số goal active + progress.* — `[0%]`
- 🔹 **Streak badge (consecutive days)** — `→ /p4/dashboard/streak` — *Badge streak days.* — `[0%]`
- 🔹 **Stats hôm nay NUMERIC(12,4)** — `→ /p4/dashboard/today` — *Stats today precise 12,4.* — `[0%]`
- 🔹 **AI suggestions unread panel** — `→ /p4/dashboard/suggestions` — *Panel unread suggestions.* — `[0%]`
- 🔹 **Chart 7 ngày (dùng Chart Library 2.14)** — `→ /p4/dashboard/chart-7d` — *7-day trend chart.* — `[0%]`
- 🔹 **Progress overview** — `→ /p4/dashboard/progress` — *Overview progress tổng.* — `[0%]`

### 📤 4.2 Data Upload (PE-F02) — `→ /p4/uploads` — `[0%]`

> *Upload theo type (HEALTH/FINANCE/PRODUCTIVITY/GENERIC), drag-drop, progress, checksum, virus scan, status lifecycle.*

- 🔹 **Chọn type HEALTH / FINANCE / PRODUCTIVITY / GENERIC** — `→ /p4/uploads/new?type=` — *Radio list type.* — `[0%]`
- 🔹 **Drag-drop upload** — `→ /p4/uploads/new` — *Drop zone upload.* — `[0%]`
- 🔹 **Progress bar realtime** — `→ /p4/uploads/new/progress` — *WebSocket progress.* — `[0%]`
- 🔹 **Checksum SHA-256 (AP-6)** — `→ /p4/uploads/checksum` — *Tính SHA-256 sau upload.* — `[0%]`
- 🔹 **Virus scan** — `→ /p4/uploads/virus-scan` — *ClamAV scan.* — `[0%]`
- 🔹 **Status lifecycle PENDING → PROCESSING → READY/ERROR** — `→ /p4/uploads/:id/status` — *State machine status.* — `[0%]`

### 📚 4.3 Data Library (PE-F03) — `→ /p4/library` — `[0%]`

> *List file, filter type/status, preview, soft-delete 30d + restore.*

- 🔹 **List files** — `→ /p4/library` — *List file upload.* — `[0%]`
- 🔹 **Filter type / status** — `→ /p4/library?type=&status=` — *Filter query.* — `[0%]`
- 🔹 **Preview 10 dòng** — `→ /p4/library/:id/preview` — *Preview 10 dòng đầu.* — `[0%]`
- 🔹 **Soft-delete (giữ 30 ngày) + Restore** — `→ /p4/library/:id/restore` — *Soft delete window 30d, restore được.* — `[0%]`

### 🧙 4.4 Personal Data Pipeline (PE-F04) — `→ /p4/pipelines` — `[0%]`

> *Wizard 5 bước (cá nhân), chỉ basic analysis, insight cá nhân hóa.*

- 🔹 **Wizard 5 bước (Tải → Nhận diện → Làm sạch → Phân tích → Kết quả)** — `→ /p4/pipelines/new` — *Wizard giống P2 nhưng cá nhân.* — `[0%]`
- 🔹 **Basic analysis only (nâng cấp để unlock Intermediate/Advanced)** — `→ /p4/pipelines/new/step-4-analyze` — *Chỉ Basic tier, upgrade unlock.* — `[0%]`
- 🔹 **Insights cá nhân hóa** — `→ /p4/pipelines/new/step-5-results/insights` — *Insight theo bối cảnh cá nhân.* — `[0%]`

### 🎯 4.5 Goals & Plans Hierarchy (PE-F05) — `→ /p4/goals` — `[0%]`

> *Tree Goal → Plan → Strategy, CRUD, drag-drop reorder, progress circle, max 10 goals active.*

- 🔹 **Tree view Goal → Plan → Strategy** — `→ /p4/goals/tree` — *Tree 3 tầng.* — `[0%]`
- 🔹 **Tạo Goal (target_value NUMERIC(12,4))** — `→ /p4/goals/new` — *Form tạo goal + target value.* — `[0%]`
- 🔹 **Add Plan dưới Goal** — `→ /p4/goals/:id/plans/new` — *Add plan con.* — `[0%]`
- 🔹 **Add Strategy dưới Plan** — `→ /p4/goals/:id/plans/:pid/strategies/new` — *Add strategy con.* — `[0%]`
- 🔹 **Drag-drop reorder (persist ngay)** — `→ /p4/goals/tree/reorder` — *DnD reorder lưu ngay.* — `[0%]`
- 🔹 **Edit inline** — `→ /p4/goals/:id/edit` — *Inline edit node.* — `[0%]`
- 🔹 **Progress circle auto-compute** — `→ /p4/goals/:id/progress` — *Ring progress auto tính.* — `[0%]`
- 🔹 **Max 10 goals active per user** — `→ /p4/goals` — *Enforce max 10 active.* — `[0%]`

### 🔎 4.6 Goal Detail & Tracking (PE-F06) — `→ /p4/goals/:id` — `[0%]`

> *Chart target vs progress, plans accordion, checklist strategy, inline edit, archive.*

- 🔹 **Target vs progress chart** — `→ /p4/goals/:id/chart` — *Chart target vs actual.* — `[0%]`
- 🔹 **Plans accordion** — `→ /p4/goals/:id/plans` — *Plans expand accordion.* — `[0%]`
- 🔹 **Strategy checklist** — `→ /p4/goals/:id/strategies` — *Checklist strategy.* — `[0%]`
- 🔹 **Edit inline** — `→ /p4/goals/:id/edit` — *Inline edit.* — `[0%]`
- 🔹 **Archive goal** — `→ /p4/goals/:id/archive` — *Archive goal (soft).* — `[0%]`

### 📅 4.7 Performance Tracking (PE-F07) — `→ /p4/tracking` — `[0%]`

> *Quick-log + line chart target vs actual + calendar heatmap + partition by user+month.*

- 🔹 **Quick-log value + note** — `→ /p4/tracking/quick-log` — *Form nhanh value + note.* — `[0%]`
- 🔹 **measured_value NUMERIC(12,4)** — `→ /p4/tracking/quick-log/value` — *Precise 12,4.* — `[0%]`
- 🔹 **1 log/goal/day (update nếu đã có)** — `→ /p4/tracking/quick-log/constraint` — *Unique log per day per goal, upsert.* — `[0%]`
- 🔹 **Line chart target vs actual** — `→ /p4/tracking/chart` — *Line chart compare.* — `[0%]`
- 🔹 **Calendar heatmap** — `→ /p4/tracking/calendar` — *Calendar heatmap.* — `[0%]`
- 🔹 **Partition by (user, month)** — `→ /p4/tracking/partitioning` — *DB partition theo user+month.* — `[0%]`

### 🤖 4.8 AI Suggestions (PE-F08) — `→ /p4/suggestions` — `[0%]`

> *List sort relevance, action accept/dismiss/later, filter type, unread badge.*

- 🔹 **List suggestions sort relevance DESC** — `→ /p4/suggestions?sort=relevance:desc` — *List suggestion theo relevance.* — `[0%]`
- 🔹 **relevance_score NUMERIC(5,4) AP-7** — `→ /p4/suggestions/:id/score` — *Score precise 5,4.* — `[0%]`
- 🔹 **Action Accept / Dismiss / Later** — `→ /p4/suggestions/:id/action` — *3 action state.* — `[0%]`
- 🔹 **Filter by type** — `→ /p4/suggestions?type=` — *Filter type suggestion.* — `[0%]`
- 🔹 **Unread badge** — `→ /p4/suggestions/badge` — *Unread count badge.* — `[0%]`

### 🎨 4.9 Personal Customization (PE-F09) — `→ /p4/customize` — `[0%]`

> *Avatar upload, theme light/dark, accent color, language VN/EN.*

- 🔹 **Avatar upload** — `→ /p4/customize/avatar` — *Upload avatar + crop.* — `[0%]`
- 🔹 **Theme sáng/tối** — `→ /p4/customize/theme` — *Toggle light/dark.* — `[0%]`
- 🔹 **Chọn màu accent yêu thích** — `→ /p4/customize/accent-color` — *Color picker accent.* — `[0%]`
- 🔹 **Ngôn ngữ (VN/EN)** — `→ /p4/customize/language` — *Dropdown VN/EN.* — `[0%]`

---

## 🔧 5. Shared / System Features — `→ /shared` — `[0%]`

> *Infra dùng chung cross-portal: Billing, Isolation, Explainability, Audit, LLM stack, Medallion engine, Chart engine, ROI billing, MCP server.*

### 💳 5.1 Unique Billing Engine (SH-F01) — `→ /shared/billing-engine` — `[0%]`

> *Cron daily aggregate unique customer distinct, partition billing_month, chống split-batch gaming.*

- 🔹 **Cron daily aggregate** — `→ /shared/billing-engine/cron` — *Cron 0 2 * * * aggregate.* — `[0%]`
- 🔹 **COUNT(DISTINCT customer_external_id) per month** — `→ /shared/billing-engine/unique-count` — *Count distinct per tháng.* — `[0%]`
- 🔹 **Lưu vào enterprise_monthly_billing** — `→ /shared/billing-engine/store` — *Lưu vào table billing tháng.* — `[0%]`
- 🔹 **Trigger alert khi >80% quota** — `→ /shared/billing-engine/alerts` — *Alert >80% quota.* — `[0%]`
- 🔹 **Partition by billing_month** — `→ /shared/billing-engine/partitioning` — *Partition DB per tháng.* — `[0%]`
- 🔹 **Chống gaming split-batch** — `→ /shared/billing-engine/anti-gaming` — *Detect split batch, merge unique.* — `[0%]`

### 🔒 5.2 Multi-tenant Isolation (SH-F02) — `→ /shared/isolation` — `[0%]`

> *Middleware extract tenant_id, inject WHERE enterprise_id, deny 403, audit access denied, row-level isolation API.*

- 🔹 **Middleware extract tenant_id từ JWT** — `→ /shared/isolation/middleware` — *Middleware parse JWT tenant claim.* — `[0%]`
- 🔹 **Inject WHERE enterprise_id = X** — `→ /shared/isolation/query-guard` — *Auto inject WHERE clause.* — `[0%]`
- 🔹 **Deny 403 nếu mismatch** — `→ /shared/isolation/deny` — *Trả 403 cross-tenant access.* — `[0%]`
- 🔹 **Audit log mọi access denied** — `→ /shared/isolation/audit` — *Log denied vào audit.* — `[0%]`
- 🔹 **Row-level isolation tại API layer** — `→ /shared/isolation/row-level` — *RLS áp tại API layer.* — `[0%]`

### 🔍 5.3 Explainability Layer (SH-F03) — `→ /shared/explainability` — `[0%]`

> *Compute SHAP + translate top 3 factors tiếng Việt + business language + store JSONB + public API.*

- 🔹 **Compute SHAP values tại inference** — `→ /shared/explainability/shap` — *SHAP values mỗi inference.* — `[0%]`
- 🔹 **Translate thành top 3 factors tiếng Việt** — `→ /shared/explainability/top-factors` — *Top 3 dịch tiếng Việt.* — `[0%]`
- 🔹 **Business language (không số kỹ thuật)** — `→ /shared/explainability/business-language` — *Ngôn ngữ business-friendly.* — `[0%]`
- 🔹 **Lưu top_factors JSONB** — `→ /shared/explainability/store` — *Store JSONB top_factors.* — `[0%]`
- 🔹 **API explainability public** — `→ /api/v1/explainability` — *Public API explain endpoint.* — `[0%]`

### 📜 5.4 Audit Log (SH-F04) — `→ /shared/audit` — `[0%]`

> *Async write audit, immutable, partition monthly, retention 2 năm, query indexed.*

- 🔹 **Async write audit_logs** — `→ /shared/audit/writer` — *Async Kafka producer.* — `[0%]`
- 🔹 **Include actor_id, action, resource, timestamp, IP** — `→ /shared/audit/schema` — *Schema chuẩn 5 field.* — `[0%]`
- 🔹 **Immutable (no edit/delete)** — `→ /shared/audit/immutable` — *No edit/delete endpoint.* — `[0%]`
- 🔹 **Partition monthly + Retention 2 năm** — `→ /shared/audit/partitioning` — *Partition tháng, retention 24m.* — `[0%]`
- 🔹 **Query indexed** — `→ /shared/audit/search` — *Search indexed (GIN+timestamp).* — `[0%]`

### 🤖 5.5 Internal LLM Infrastructure — Qwen + vLLM (SH-F05) — `→ /shared/llm/internal` — `[0%]`

> *Qwen 2.5 + vLLM deployment, model variants, inference optimization, logging, fine-tuning Phase 3.*

#### 🦙 5.5.1 vLLM Deployment — `→ /shared/llm/internal/vllm` — `[0%]`

> *Docker vLLM, GPU L40S, OpenAI-compat API, probes, Prometheus, tensor parallel, batching, prefix cache, chunked prefill.*

- 🔹 **Docker container vllm/vllm-openai:latest** — `→ /shared/llm/internal/vllm/docker` — *Docker image chính thức.* — `[0%]`
- 🔹 **GPU provisioning (L40S 48GB cho Qwen 14B AWQ)** — `→ /shared/llm/internal/vllm/gpu` — *Provision L40S GPU.* — `[0%]`
- 🔹 **OpenAI-compatible API endpoint** — `→ /shared/llm/internal/vllm/api` — *Endpoint /v1/chat/completions.* — `[0%]`
- 🔹 **Health check + readiness probes** — `→ /shared/llm/internal/vllm/probes` — *Kubernetes probes.* — `[0%]`
- 🔹 **Prometheus /metrics scrape** — `→ /shared/llm/internal/vllm/metrics` — *Prometheus scrape metrics.* — `[0%]`
- 🔹 **Tensor parallelism (Phase 2: Qwen 32B multi-GPU)** — `→ /shared/llm/internal/vllm/tensor-parallel` — *Tensor parallel multi-GPU.* — `[0%]`
- 🔹 **Continuous batching config (--max-num-seqs)** — `→ /shared/llm/internal/vllm/batching` — *Config --max-num-seqs.* — `[0%]`
- 🔹 **Prefix caching enabled (--enable-prefix-caching)** — `→ /shared/llm/internal/vllm/prefix-cache` — *Bật prefix caching.* — `[0%]`
- 🔹 **Chunked prefill (--enable-chunked-prefill)** — `→ /shared/llm/internal/vllm/chunked-prefill` — *Chunked prefill mode.* — `[0%]`

#### 🧠 5.5.2 Qwen Model Variants — `→ /shared/llm/internal/qwen` — `[0%]`

> *Qwen 2.5-3B/7B/14B/32B/72B, checksum, HF download cache.*

- 🔹 **Qwen 2.5-3B-Instruct-AWQ (dev)** — `→ /shared/llm/internal/qwen/3b-awq` — *3B AWQ cho dev.* — `[0%]`
- 🔹 **Qwen 2.5-7B-Instruct-AWQ (staging)** — `→ /shared/llm/internal/qwen/7b-awq` — *7B AWQ cho staging.* — `[0%]`
- 🔹 **Qwen 2.5-14B-Instruct-AWQ (prod Phase 1)** — `→ /shared/llm/internal/qwen/14b-awq` — *14B AWQ prod P1.* — `[0%]`
- 🔹 **Qwen 2.5-32B-Instruct-AWQ (prod Phase 2)** — `→ /shared/llm/internal/qwen/32b-awq` — *32B AWQ prod P2.* — `[0%]`
- 🔹 **Qwen 2.5-72B-Instruct-FP8 (prod Phase 3)** — `→ /shared/llm/internal/qwen/72b-fp8` — *72B FP8 prod P3.* — `[0%]`
- 🔹 **Model weights integrity check (checksum AP-6)** — `→ /shared/llm/internal/qwen/checksum` — *SHA-256 kiểm integrity.* — `[0%]`
- 🔹 **HuggingFace Hub download + cache volume** — `→ /shared/llm/internal/qwen/download` — *Cache volume HF hub.* — `[0%]`

#### ⚡ 5.5.3 Inference Optimization — `→ /shared/llm/internal/optimize` — `[0%]`

> *Quantization AWQ/GPTQ, prefix cache, Redis response cache, structured output, streaming SSE, LoRA multi-adapter.*

- 🔹 **Quantization AWQ/GPTQ (60-80% cost reduction)** — `→ /shared/llm/internal/optimize/quantization` — *Quantization 4-bit.* — `[0%]`
- 🔹 **Prefix cache cho system prompts chung** — `→ /shared/llm/internal/optimize/prefix-cache` — *Cache prefix prompts.* — `[0%]`
- 🔹 **Response cache Redis TTL 1h (identical prompts)** — `→ /shared/llm/internal/optimize/response-cache` — *Redis TTL 1h cache.* — `[0%]`
- 🔹 **Structured output (xgrammar/guidance) cho JSON schema** — `→ /shared/llm/internal/optimize/structured-output` — *Grammar-constrained output.* — `[0%]`
- 🔹 **Streaming output (Server-Sent Events)** — `→ /shared/llm/internal/optimize/streaming` — *SSE streaming.* — `[0%]`
- 🔹 **LoRA multi-adapter (Phase 3: per-industry fine-tune)** — `→ /shared/llm/internal/optimize/lora` — *LoRA adapter per industry.* — `[0%]`

#### 📊 5.5.4 Inference Logging — `→ /shared/llm/internal/logs` — `[0%]`

> *Inference log partition monthly, token count cost, trace W3C, latency, cache hit rate, retention S3.*

- 🔹 **inference_logs PARTITIONED monthly** — `→ /shared/llm/internal/logs/partitioning` — *Partition monthly.* — `[0%]`
- 🔹 **Token counting + cost computation** — `→ /shared/llm/internal/logs/tokens` — *Count token + cost USD/VND.* — `[0%]`
- 🔹 **Trace ID propagation (W3C)** — `→ /shared/llm/internal/logs/tracing` — *W3C traceparent header.* — `[0%]`
- 🔹 **Latency tracking (p50/p95/p99, TTFT)** — `→ /shared/llm/internal/logs/latency` — *Latency histogram TTFT.* — `[0%]`
- 🔹 **Cache hit rate analytics** — `→ /shared/llm/internal/logs/cache-hit` — *Metric hit rate cache.* — `[0%]`
- 🔹 **Retention 90 ngày → archive S3** — `→ /shared/llm/internal/logs/retention` — *Archive S3 sau 90d.* — `[0%]`

#### 🎓 5.5.5 Fine-tuning (Phase 3) — `→ /shared/llm/internal/fine-tune` — `[0%]`

> *Collect training data opt-in, LoRA fine-tune pipeline, eval MMLU-vi, staged rollout 5%.*

- 🔹 **Collect training data từ inference_logs (opt-in)** — `→ /shared/llm/internal/fine-tune/collect` — *Opt-in collect data.* — `[0%]`
- 🔹 **LoRA fine-tune pipeline** — `→ /shared/llm/internal/fine-tune/lora-pipeline` — *Pipeline LoRA.* — `[0%]`
- 🔹 **Evaluation vs baseline (MMLU-vi, business QA)** — `→ /shared/llm/internal/fine-tune/eval` — *Eval harness MMLU-vi.* — `[0%]`
- 🔹 **Staged rollout (5% traffic test)** — `→ /shared/llm/internal/fine-tune/rollout` — *Staged rollout 5% → 100%.* — `[0%]`

---

### 🔌 5.6 External AI Gateway (SH-F06) — `→ /shared/llm/external` — `[0%]`

> *Wrapper external AI: provider integration, fallback reliability, privacy & data masking, cost tracking.*

#### 🌐 5.6.1 Provider Integrations — `→ /shared/llm/external/providers` — `[0%]`

> *OpenAI/Claude/Gemini/Azure + unified OpenAI-compat qua LiteLLM optional.*

- 🔹 **OpenAI API (GPT-4o, GPT-4o-mini)** — `→ /shared/llm/external/providers/openai` — *OpenAI GPT-4o client.* — `[0%]`
- 🔹 **Anthropic Claude API (Haiku, Sonnet, Opus)** — `→ /shared/llm/external/providers/anthropic` — *Anthropic Claude client.* — `[0%]`
- 🔹 **Google Gemini API (2-Flash, 2-Pro)** — `→ /shared/llm/external/providers/gemini` — *Google Gemini client.* — `[0%]`
- 🔹 **Azure OpenAI Service** — `→ /shared/llm/external/providers/azure` — *Azure OpenAI client.* — `[0%]`
- 🔹 **Unified OpenAI-compatible interface (qua LiteLLM proxy optional)** — `→ /shared/llm/external/providers/unified` — *LiteLLM proxy tương thích OpenAI.* — `[0%]`

#### 🔄 5.6.2 Fallback & Reliability — `→ /shared/llm/external/reliability` — `[0%]`

> *Fallback chain, circuit breaker, retry exponential, rate limit respect provider.*

- 🔹 **Fallback chain khi primary timeout (OpenAI → Claude → Gemini)** — `→ /shared/llm/external/reliability/fallback` — *Chain fallback.* — `[0%]`
- 🔹 **Circuit breaker (stop calling bad provider 5 phút)** — `→ /shared/llm/external/reliability/circuit-breaker` — *Circuit breaker 5 phút.* — `[0%]`
- 🔹 **Retry với exponential backoff (5 lần, 1-30s)** — `→ /shared/llm/external/reliability/retry` — *Exp backoff 5 lần.* — `[0%]`
- 🔹 **Rate limit handling (respect provider quota)** — `→ /shared/llm/external/reliability/rate-limit` — *Respect RPM provider.* — `[0%]`

#### 🔐 5.6.3 Privacy & Data Masking — `→ /shared/llm/external/privacy` — `[0%]`

> *PII detection + mask + un-mask owner, enterprise privacy toggle, per-analysis override, per-user force internal, DPA tracking.*

- 🔹 **PII detection (Guardrails DetectPII) trước khi gọi external** — `→ /shared/llm/external/privacy/detect` — *Guardrails DetectPII.* — `[0%]`
- 🔹 **Mask PII (name, email, phone, CCCD VN) in situ** — `→ /shared/llm/external/privacy/mask` — *Mask in-place.* — `[0%]`
- 🔹 **Un-masking response khi trả user (nếu user là owner)** — `→ /shared/llm/external/privacy/unmask` — *Un-mask cho owner.* — `[0%]`
- 🔹 **Enterprise privacy toggle (INTERNAL/HYBRID/EXTERNAL)** — `→ /shared/llm/external/privacy/toggle` — *Enterprise-level mode.* — `[0%]`
- 🔹 **Per-analysis override (user chọn provider)** — `→ /shared/llm/external/privacy/override` — *Per-run chọn provider.* — `[0%]`
- 🔹 **Per-user force INTERNAL (trump enterprise default)** — `→ /shared/llm/external/privacy/user-force` — *User force INTERNAL.* — `[0%]`
- 🔹 **Data Processing Agreement (DPA) tracking per provider** — `→ /shared/llm/external/privacy/dpa` — *Track DPA per provider.* — `[0%]`

#### 💵 5.6.4 Cost Tracking — `→ /shared/llm/external/cost` — `[0%]`

> *Real-time cost USD+VND, per-enterprise budget, cost allocation, compare internal vs external.*

- 🔹 **Real-time cost per call (USD + VND)** — `→ /shared/llm/external/cost/realtime` — *Compute cost realtime.* — `[0%]`
- 🔹 **Per-enterprise budget limit** — `→ /shared/llm/external/cost/budget` — *Budget limit per enterprise.* — `[0%]`
- 🔹 **Cost allocation report monthly** — `→ /shared/llm/external/cost/report` — *Report phân bổ cost tháng.* — `[0%]`
- 🔹 **Compare cost internal vs external (ROI analysis)** — `→ /shared/llm/external/cost/compare` — *Compare ROI internal vs external.* — `[0%]`

---

### 🛡 5.6a Guardrails Validation Layer (SH-F06a) — `→ /shared/llm/guardrails` — `[0%]`

> *Input/Output validation qua Guardrails AI: input guards, output guards, on-fail action, violation log, custom validators Kaori.*

#### 🚧 5.6a.1 Input Guards (chạy trước LLM call) — `→ /shared/llm/guardrails/input` — `[0%]`

> *DetectPII, PromptInjection, TopicRestriction, ToxicLanguage, rate limit, input length.*

- 🔹 **DetectPII (mask EMAIL/PHONE/PERSON/CCCD_VN/CREDIT_CARD)** — `→ /shared/llm/guardrails/input/pii` — *Mask PII types.* — `[0%]`
- 🔹 **PromptInjectionDetector (jailbreak detection)** — `→ /shared/llm/guardrails/input/prompt-injection` — *Detect jailbreak.* — `[0%]`
- 🔹 **TopicRestriction (business context only)** — `→ /shared/llm/guardrails/input/topic-restriction` — *Chặn topic ngoài business.* — `[0%]`
- 🔹 **ToxicLanguage threshold 0.7** — `→ /shared/llm/guardrails/input/toxic` — *Toxic threshold 0.7.* — `[0%]`
- 🔹 **Rate limit per-user per-enterprise (Redis token bucket)** — `→ /shared/llm/guardrails/input/rate-limit` — *Token bucket Redis.* — `[0%]`
- 🔹 **Input length check (< context window limit)** — `→ /shared/llm/guardrails/input/length-check` — *Check length < context.* — `[0%]`

#### ✅ 5.6a.2 Output Guards (chạy sau LLM response) — `→ /shared/llm/guardrails/output` — `[0%]`

> *Valid JSON schema, valid length, toxic, profanity, competitor check, Kaori custom (TopFactors/CitationRequired/BusinessLanguage/NumericPrecision/Hallucination).*

- 🔹 **ValidJson schema enforcement (Pydantic)** — `→ /shared/llm/guardrails/output/json-schema` — *Pydantic schema validate.* — `[0%]`
- 🔹 **ValidLength (min/max chars)** — `→ /shared/llm/guardrails/output/length` — *Min/max length.* — `[0%]`
- 🔹 **ToxicLanguage threshold 0.5 (stricter than input)** — `→ /shared/llm/guardrails/output/toxic` — *Toxic output 0.5.* — `[0%]`
- 🔹 **ProfanityFree check** — `→ /shared/llm/guardrails/output/profanity` — *Profanity filter.* — `[0%]`
- 🔹 **CompetitorCheck (không mention competitor)** — `→ /shared/llm/guardrails/output/competitor` — *Block competitor mention.* — `[0%]`
- 🔹 **Kaori: TopFactorsMinLength (array ≥3)** — `→ /shared/llm/guardrails/output/top-factors` — *Array ≥ 3 factor.* — `[0%]`
- 🔹 **Kaori: CitationRequired (citations array ≥1)** — `→ /shared/llm/guardrails/output/citations` — *≥ 1 citation required.* — `[0%]`
- 🔹 **Kaori: BusinessLanguage (banned: SHAP/ETL/API calls/tokens)** — `→ /shared/llm/guardrails/output/business-language` — *Ban jargon.* — `[0%]`
- 🔹 **Kaori: NumericPrecisionCheck (probability [0,1])** — `→ /shared/llm/guardrails/output/numeric-precision` — *Check probability bounds.* — `[0%]`
- 🔹 **Kaori: HallucinationDetector (cross-check with data citations)** — `→ /shared/llm/guardrails/output/hallucination` — *Hallucination detector.* — `[0%]`

#### ⚙️ 5.6a.3 On-fail Actions — `→ /shared/llm/guardrails/on-fail` — `[0%]`

> *EXCEPTION block, REASK retry với feedback, FIX auto-correct, NOOP log only.*

- 🔹 **EXCEPTION — block request/response hoàn toàn** — `→ /shared/llm/guardrails/on-fail/exception` — *Block hoàn toàn.* — `[0%]`
- 🔹 **REASK — retry LLM với feedback** — `→ /shared/llm/guardrails/on-fail/reask` — *Retry reask feedback.* — `[0%]`
- 🔹 **FIX — auto-correct (mask PII, replace jargon)** — `→ /shared/llm/guardrails/on-fail/fix` — *Auto-correct output.* — `[0%]`
- 🔹 **NOOP — log only, không block** — `→ /shared/llm/guardrails/on-fail/noop` — *Log only no-op.* — `[0%]`

#### 📝 5.6a.4 Violation Logging — `→ /shared/llm/guardrails/violations` — `[0%]`

> *Partition monthly, dashboard top violations, alert CRITICAL, retention 180d.*

- 🔹 **guardrail_violations PARTITIONED monthly** — `→ /shared/llm/guardrails/violations/partitioning` — *Partition monthly.* — `[0%]`
- 🔹 **Dashboard patterns: top violations, policy fail rate** — `→ /shared/llm/guardrails/violations/dashboard` — *Dashboard patterns.* — `[0%]`
- 🔹 **Alert ops khi CRITICAL violation** — `→ /shared/llm/guardrails/violations/alerts` — *Alert ops CRITICAL.* — `[0%]`
- 🔹 **Retention 180 ngày** — `→ /shared/llm/guardrails/violations/retention` — *Retention 180d.* — `[0%]`

#### 🔧 5.6a.5 Custom Validators (Kaori-specific) — `→ /shared/llm/guardrails/custom` — `[0%]`

> *Implement trong app/llm_gateway/guardrails/, contribute Guardrails Hub Phase 3.*

- 🔹 **Implement trong app/llm_gateway/guardrails/** — `→ /shared/llm/guardrails/custom/code` — *Package path trong repo.* — `[0%]`
- 🔹 **Contribute lên Guardrails Hub (Phase 3)** — `→ /shared/llm/guardrails/custom/hub` — *Contribute OSS hub.* — `[0%]`

---

### 🤝 5.6b Agent Framework (SH-F06b) — Phase 2 — `→ /shared/agents` — `[0%]`

> *Microsoft Agent Framework: agent configs, workflows pre-built, session management, tools, AutoGen Studio alternative UI.*

#### 🤖 5.6b.1 Agent Configs — `→ /shared/agents/configs` — `[0%]`

> *Planner, Retriever, Analyzer, Critic, Explainer, Strategy, BA agents.*

- 🔹 **Planner Agent (phân tách task phức tạp)** — `→ /shared/agents/configs/planner` — *Planner chunk task.* — `[0%]`
- 🔹 **Retriever Agent (RAG + graph query)** — `→ /shared/agents/configs/retriever` — *Retrieve RAG + graph.* — `[0%]`
- 🔹 **Analyzer Agent (run Basic/Intermediate/Advanced analysis)** — `→ /shared/agents/configs/analyzer` — *Analyzer 3 tier.* — `[0%]`
- 🔹 **Critic Agent (validate output schema + citations)** — `→ /shared/agents/configs/critic` — *Critic validate output.* — `[0%]`
- 🔹 **Explainer Agent (translate en → tiếng Việt business)** — `→ /shared/agents/configs/explainer` — *Translate EN→VN.* — `[0%]`
- 🔹 **Strategy Agent (generate action plan)** — `→ /shared/agents/configs/strategy` — *Strategy gen action plan.* — `[0%]`
- 🔹 **BA Agent (ideas → requirement specs)** — `→ /shared/agents/configs/ba` — *BA ideas → spec.* — `[0%]`

#### 🎬 5.6b.2 Agent Workflows (pre-built) — `→ /shared/agents/workflows` — `[0%]`

> *Insight gen, Auto DB design, Framework fill, Report composition, MCP tool call.*

- 🔹 **Insight Generation (Planner→Retriever→Analyzer→Explainer→Critic)** — `→ /shared/agents/workflows/insight-gen` — *Insight gen pipeline.* — `[0%]`
- 🔹 **Auto DB Design (SchemaAnalyzer→Normalization→Validator→MigrationGen)** — `→ /shared/agents/workflows/auto-db` — *Auto DB pipeline.* — `[0%]`
- 🔹 **Framework Fill (SWOT/6W/2H/Fishbone — multi-step fill each cell)** — `→ /shared/agents/workflows/framework-fill` — *Framework fill multi-step.* — `[0%]`
- 🔹 **Report Composition (Draft → Review → Polish agents)** — `→ /shared/agents/workflows/report-compose` — *Report composer 3 stage.* — `[0%]`
- 🔹 **MCP Tool Call (AuthCheck → Retrieve → Mask → Return)** — `→ /shared/agents/workflows/mcp-tool-call` — *MCP tool call chain.* — `[0%]`

#### 💬 5.6b.3 Session Management — `→ /shared/agents/sessions` — `[0%]`

> *Session tracking, append-only messages, max iterations, memory, cancel API, cost tracking.*

- 🔹 **agent_sessions tracking (RUNNING/SUCCESS/FAILED/CANCELED)** — `→ /shared/agents/sessions/tracking` — *Session state tracking.* — `[0%]`
- 🔹 **agent_session_messages append-only (compound PK AP-1)** — `→ /shared/agents/sessions/messages` — *Append-only messages.* — `[0%]`
- 🔹 **Max iterations limit per agent (default 10)** — `→ /shared/agents/sessions/max-iterations` — *Cap iterations 10.* — `[0%]`
- 🔹 **Memory optional per agent** — `→ /shared/agents/sessions/memory` — *Memory opt-in per agent.* — `[0%]`
- 🔹 **Cancel running session qua API** — `→ /shared/agents/sessions/:id/cancel` — *Cancel endpoint.* — `[0%]`
- 🔹 **Total cost tracking per session** — `→ /shared/agents/sessions/:id/cost` — *Total cost LLM session.* — `[0%]`

#### 🛠 5.6b.4 Tools Available cho Agents — `→ /shared/agents/tools` — `[0%]`

> *fetch_gold_data, rag_query, run_analysis, blast_radius, generate_chart, graph_traverse, mcp_proxy.*

- 🔹 **fetch_gold_data (query Gold layer views)** — `→ /shared/agents/tools/fetch-gold-data` — *Tool fetch Gold view.* — `[0%]`
- 🔹 **rag_query (semantic search knowledge_base_chunks)** — `→ /shared/agents/tools/rag-query` — *Tool rag_query KB.* — `[0%]`
- 🔹 **run_analysis (trigger analysis_runs)** — `→ /shared/agents/tools/run-analysis` — *Tool trigger analysis run.* — `[0%]`
- 🔹 **blast_radius (check impact before change)** — `→ /shared/agents/tools/blast-radius` — *Tool blast radius check.* — `[0%]`
- 🔹 **generate_chart (từ Chart Library 2.14)** — `→ /shared/agents/tools/generate-chart` — *Tool gen chart.* — `[0%]`
- 🔹 **graph_traverse (Knowledge Graph lineage)** — `→ /shared/agents/tools/graph-traverse` — *Tool graph traversal.* — `[0%]`
- 🔹 **mcp_proxy (relay to external MCP servers)** — `→ /shared/agents/tools/mcp-proxy` — *Tool relay MCP external.* — `[0%]`

#### 🎨 5.6b.5 AutoGen Studio Alternative UI (Phase 3) — `→ /shared/agents/studio` — `[0%]`

> *Visual workflow builder, test agent, deploy custom agents.*

- 🔹 **Visual agent workflow builder** — `→ /shared/agents/studio/builder` — *Visual builder drag-drop.* — `[0%]`
- 🔹 **Test agent responses** — `→ /shared/agents/studio/test` — *Test agent sandbox.* — `[0%]`
- 🔹 **Deploy custom agents** — `→ /shared/agents/studio/deploy` — *Deploy custom agent endpoint.* — `[0%]`

### 🗄 5.7 Medallion Data Warehouse Engine (SH-F07) — `→ /shared/medallion` — `[0%]`

> *Storage Bronze object storage, Silver columnar DB, Gold views+MV, lineage graph, incremental Phase 2, time travel Phase 2.*

- 🔹 **Bronze layer storage (object storage / S3-compatible)** — `→ /shared/medallion/bronze-storage` — *S3 object storage.* — `[0%]`
- 🔹 **Silver layer storage (columnar DB)** — `→ /shared/medallion/silver-storage` — *Columnar DB (ClickHouse/DuckDB).* — `[0%]`
- 🔹 **Gold layer storage (views + materialized views)** — `→ /shared/medallion/gold-storage` — *Views & materialized views.* — `[0%]`
- 🔹 **Data lineage graph** — `→ /shared/medallion/lineage` — *Lineage graph backbone.* — `[0%]`
- 🔹 **Incremental load support (Phase 2)** — `→ /shared/medallion/incremental` — *Incremental CDC load.* — `[0%]`
- 🔹 **Time travel (query snapshot cũ) — Phase 2** — `→ /shared/medallion/time-travel` — *Time travel snapshot.* — `[0%]`

### 📈 5.8 Chart Rendering Engine (SH-F08) — `→ /shared/chart-engine` — `[0%]`

> *Backend render server-side, JSON spec chuẩn, theme brand, cache, Recharts/ECharts/D3 integration.*

- 🔹 **Backend chart rendering (server-side cho PDF/PPT export)** — `→ /shared/chart-engine/render` — *Server-side render PDF/PPT.* — `[0%]`
- 🔹 **Chart spec JSON schema (chuẩn hóa) — base cho Section 2.14** — `→ /shared/chart-engine/spec` — *JSON spec schema.* — `[0%]`
- 🔹 **Theme engine (brand colors auto-apply)** — `→ /shared/chart-engine/theme` — *Theme engine apply brand.* — `[0%]`
- 🔹 **Cache chart render** — `→ /shared/chart-engine/cache` — *Cache render kết quả.* — `[0%]`
- 🔹 **Library: Recharts / ECharts / D3 integration** — `→ /shared/chart-engine/libraries` — *Tích hợp 3 lib.* — `[0%]`

### 💎 5.9 ROI Hybrid Billing Engine (SH-F09) — Phase 2 — `→ /shared/roi-billing` — `[0%]`

> *Cron monthly aggregate ROI bonus = 1.5% revenue_at_risk actioned, cap 20M/tháng, chỉ ENT MAX opt-in, ≥3 tháng data.*

- 🔹 **Cron monthly aggregate** — `→ /shared/roi-billing/cron` — *Cron monthly aggregate.* — `[0%]`
- 🔹 **0.015 × SUM(revenue_at_risk WHERE is_actioned=true)** — `→ /shared/roi-billing/formula` — *Formula ROI bonus.* — `[0%]`
- 🔹 **Cap 20M/tháng** — `→ /shared/roi-billing/cap` — *Cap bonus 20M VND.* — `[0%]`
- 🔹 **Chỉ áp dụng ENT MAX opt-in** — `→ /shared/roi-billing/eligibility` — *Chỉ ENT MAX opt-in.* — `[0%]`
- 🔹 **Yêu cầu ≥3 tháng data** — `→ /shared/roi-billing/min-data` — *Min 3 tháng data.* — `[0%]`

### 🔌 5.10 Kaori MCP Server (SH-F10) — `→ /mcp` — `[0%]`

> *Expose Knowledge Graph + tools qua MCP JSON-RPC 2.0 cho Claude/Cursor/ChatGPT. Core + tools + resources + prompts + security + clients + analytics.*

#### 🌐 5.10.1 MCP Server Core — `→ /mcp/core` — `[0%]`

> *MCP spec JSON-RPC stdio/HTTP/SSE, auth API key, rate limit plan, tenant isolation, audit, probes.*

- 🔹 **Implement MCP spec (JSON-RPC 2.0 over stdio/HTTP/SSE)** — `→ /mcp/core/transport` — *JSON-RPC 2.0 3 transport.* — `[0%]`
- 🔹 **Auth bằng API key per enterprise/user** — `→ /mcp/core/auth` — *API key auth per user.* — `[0%]`
- 🔹 **Rate limit theo gói subscription** — `→ /mcp/core/rate-limit` — *Rate limit theo plan.* — `[0%]`
- 🔹 **Enforce row-level isolation (tenant_id)** — `→ /mcp/core/isolation` — *Tenant isolation.* — `[0%]`
- 🔹 **Audit log mọi MCP call** — `→ /mcp/core/audit` — *Audit log MCP call.* — `[0%]`
- 🔹 **Health check + metrics endpoint** — `→ /mcp/core/health` — *Health + metrics.* — `[0%]`

#### 🛠 5.10.2 MCP Tools (Functions) Exposed — `→ /mcp/tools` — `[0%]`

> *query_dataset, get_metric, trace_lineage, semantic_search, run_analysis, get_insight, list_reports, get_report, blast_radius, list_risks, generate_chart.*

- 🔹 **Tool: `query_dataset` — truy vấn Bronze/Silver/Gold** — `→ /mcp/tools/query-dataset` — *Tool query dataset 3 layer.* — `[0%]`
- 🔹 **Tool: `get_metric` — lấy giá trị metric theo period** — `→ /mcp/tools/get-metric` — *Tool get metric.* — `[0%]`
- 🔹 **Tool: `trace_lineage` — upstream/downstream cho 1 node** — `→ /mcp/tools/trace-lineage` — *Tool trace lineage.* — `[0%]`
- 🔹 **Tool: `semantic_search` — tìm dataset/column bằng ngôn ngữ tự nhiên** — `→ /mcp/tools/semantic-search` — *Tool semantic search NL.* — `[0%]`
- 🔹 **Tool: `run_analysis` — chạy Basic/Intermediate analysis** — `→ /mcp/tools/run-analysis` — *Tool run analysis.* — `[0%]`
- 🔹 **Tool: `get_insight` — gọi Insights Engine (What/Why/What-to-do)** — `→ /mcp/tools/get-insight` — *Tool get insight.* — `[0%]`
- 🔹 **Tool: `list_reports` — list reports user có quyền xem** — `→ /mcp/tools/list-reports` — *Tool list report.* — `[0%]`
- 🔹 **Tool: `get_report` — fetch report content + charts** — `→ /mcp/tools/get-report` — *Tool get report content.* — `[0%]`
- 🔹 **Tool: `blast_radius` — impact analysis cho 1 node (từ 2.22)** — `→ /mcp/tools/blast-radius` — *Tool blast radius.* — `[0%]`
- 🔹 **Tool: `list_risks` — lấy risk register** — `→ /mcp/tools/list-risks` — *Tool list risks.* — `[0%]`
- 🔹 **Tool: `generate_chart` — sinh chart từ Chart Library 2.14** — `→ /mcp/tools/generate-chart` — *Tool gen chart.* — `[0%]`

#### 📚 5.10.3 MCP Resources (Data Exposed) — `→ /mcp/resources` — `[0%]`

> *Graph subset, report library, metric catalog, document KB, branding.*

- 🔹 **Resource: Data Knowledge Graph subset (filter by role)** — `→ /mcp/resources/graph` — *Subset graph theo role.* — `[0%]`
- 🔹 **Resource: Report library (markdown + metadata)** — `→ /mcp/resources/reports` — *Report library resource.* — `[0%]`
- 🔹 **Resource: Metric catalog (definitions + formula)** — `→ /mcp/resources/metrics` — *Metric catalog.* — `[0%]`
- 🔹 **Resource: Document knowledge base (RAG corpus)** — `→ /mcp/resources/documents` — *RAG corpus.* — `[0%]`
- 🔹 **Resource: Organization branding (logo/color cho auto-style chart)** — `→ /mcp/resources/branding` — *Branding resource auto-style.* — `[0%]`

#### 💬 5.10.4 MCP Prompts (Pre-defined Workflows) — `→ /mcp/prompts` — `[0%]`

> *monthly_review, risk_briefing, data_health_check, onboard_new_dataset, explain_metric.*

- 🔹 **Prompt: `monthly_review` — sinh báo cáo tháng từ data mới nhất** — `→ /mcp/prompts/monthly-review` — *Prompt monthly review.* — `[0%]`
- 🔹 **Prompt: `risk_briefing` — summary rủi ro tuần này** — `→ /mcp/prompts/risk-briefing` — *Risk briefing tuần.* — `[0%]`
- 🔹 **Prompt: `data_health_check` — quality score Bronze/Silver/Gold** — `→ /mcp/prompts/data-health-check` — *Data quality check.* — `[0%]`
- 🔹 **Prompt: `onboard_new_dataset` — guide user import + clean dataset mới** — `→ /mcp/prompts/onboard-new-dataset` — *Onboard dataset mới.* — `[0%]`
- 🔹 **Prompt: `explain_metric` — giải thích metric X là gì, tính từ đâu** — `→ /mcp/prompts/explain-metric` — *Explain metric guide.* — `[0%]`

#### 🔐 5.10.5 MCP Security & Privacy — `→ /mcp/security` — `[0%]`

> *OAuth 2.1, scoped API key, PII masking, whitelist/blacklist per role, request signing, key rotation.*

- 🔹 **OAuth 2.1 flow cho browser-based MCP clients** — `→ /mcp/security/oauth` — *OAuth 2.1 flow browser.* — `[0%]`
- 🔹 **Scoped API keys (read-only / read-write / admin)** — `→ /mcp/security/scoped-keys` — *Scope RO/RW/Admin.* — `[0%]`
- 🔹 **PII masking trước khi trả về (tùy enterprise config)** — `→ /mcp/security/pii-masking` — *PII mask response.* — `[0%]`
- 🔹 **Whitelist/blacklist tool per user role** — `→ /mcp/security/tool-acl` — *Whitelist/blacklist tool.* — `[0%]`
- 🔹 **Request signing + replay protection** — `→ /mcp/security/signing` — *Sign HMAC + nonce.* — `[0%]`
- 🔹 **Rotation API key** — `→ /mcp/security/rotation` — *Key rotation flow.* — `[0%]`

#### 🖥 5.10.6 MCP Client Support & Distribution — `→ /mcp/clients` — `[0%]`

> *Claude Desktop, Cursor, Windsurf/Antigravity, VSCode+Copilot, web-based, wizard config, troubleshooting.*

- 🔹 **Official support: Claude Desktop** — `→ /mcp/clients/claude-desktop` — *Claude Desktop config guide.* — `[0%]`
- 🔹 **Official support: Cursor IDE** — `→ /mcp/clients/cursor` — *Cursor config guide.* — `[0%]`
- 🔹 **Official support: Windsurf / Antigravity** — `→ /mcp/clients/windsurf` — *Windsurf config.* — `[0%]`
- 🔹 **Official support: VSCode + Copilot MCP** — `→ /mcp/clients/vscode` — *VSCode MCP config.* — `[0%]`
- 🔹 **Web-based MCP client (built-in Kaori portal)** — `→ /mcp/clients/web` — *Web client trong portal.* — `[0%]`
- 🔹 **Install wizard + config generator** — `→ /mcp/clients/wizard` — *Wizard config generator.* — `[0%]`
- 🔹 **Troubleshooting dashboard (connection/tool errors)** — `→ /mcp/clients/troubleshoot` — *Dashboard lỗi kết nối.* — `[0%]`

#### 📈 5.10.7 MCP Analytics & Observability — `→ /mcp/analytics` — `[0%]`

> *Top tool calls, token usage cross-link, alert abuse pattern, latency per tool.*

- 🔹 **Dashboard: top tool calls per enterprise** — `→ /mcp/analytics/top-tools` — *Top tool call dashboard.* — `[0%]`
- 🔹 **Dashboard: token usage qua MCP (cross với SH-F05/SH-F06)** — `→ /mcp/analytics/tokens` — *Token usage via MCP.* — `[0%]`
- 🔹 **Alert: unusual pattern (possible abuse)** — `→ /mcp/analytics/alerts` — *Alert abuse pattern.* — `[0%]`
- 🔹 **Latency tracking per tool** — `→ /mcp/analytics/latency` — *Latency per tool.* — `[0%]`

---

## 💳 6. Payment & Subscription (Cross-portal) — `→ /billing` — `[0%]`

> *Payment methods, invoice, subscription lifecycle. Cross-portal flow áp dụng cho enterprise + personal.*

### 💰 6.1 Payment Methods — `→ /billing/methods` — `[0%]`

> *Thẻ tín dụng/ghi nợ, chuyển khoản VietQR, ví điện tử (Momo/VNPay/ZaloPay), view/remove/default.*

- 🔹 **Thêm thẻ tín dụng / ghi nợ (Visa/Master/JCB)** — `→ /billing/methods/card/new` — *Form add thẻ Stripe/Midtrans.* — `[0%]`
- 🔹 **Chuyển khoản ngân hàng (VietQR / MBQR)** — `→ /billing/methods/bank-transfer` — *VietQR/MBQR QR code.* — `[0%]`
- 🔹 **Ví điện tử (Momo / VNPay / ZaloPay)** — `→ /billing/methods/e-wallet` — *Momo/VNPay/ZaloPay SDK.* — `[0%]`
- 🔹 **Xem phương thức hiện tại** — `→ /billing/methods` — *List current methods.* — `[0%]`
- 🔹 **Xóa phương thức** — `→ /billing/methods/:id/delete` — *Delete payment method.* — `[0%]`
- 🔹 **Đặt mặc định** — `→ /billing/methods/:id/default` — *Set default payment method.* — `[0%]`

### 🧾 6.2 Invoice & Billing — `→ /billing/invoices` — `[0%]`

> *Auto invoice PDF monthly, email, history, pay, tax report, e-invoice theo Nghị định 123.*

- 🔹 **Tự động sinh invoice PDF hàng tháng** — `→ /billing/invoices/auto` — *Cron sinh invoice PDF.* — `[0%]`
- 🔹 **Gửi invoice qua email** — `→ /billing/invoices/:id/email` — *Email invoice cho khách.* — `[0%]`
- 🔹 **Xem lịch sử hóa đơn** — `→ /billing/invoices` — *List invoice history.* — `[0%]`
- 🔹 **Thanh toán invoice** — `→ /billing/invoices/:id/pay` — *Pay action.* — `[0%]`
- 🔹 **Xuất báo cáo thuế** — `→ /billing/invoices/tax-report` — *Tax report export.* — `[0%]`
- 🔹 **Hỗ trợ xuất hóa đơn điện tử Việt Nam (theo Nghị định 123)** — `→ /billing/invoices/e-invoice-vn` — *E-invoice VN theo NĐ 123.* — `[0%]`

### 🔁 6.3 Subscription Lifecycle — `→ /billing/subscription` — `[0%]`

> *Auto-renewal, upgrade/downgrade, pause, cancel, refund process.*

- 🔹 **Auto-renewal monthly** — `→ /billing/subscription/auto-renewal` — *Cron auto-renew subscription.* — `[0%]`
- 🔹 **Upgrade plan (1-click, data migrate)** — `→ /billing/subscription/upgrade` — *1-click upgrade data migrate.* — `[0%]`
- 🔹 **Downgrade plan** — `→ /billing/subscription/downgrade` — *Downgrade flow.* — `[0%]`
- 🔹 **Pause subscription** — `→ /billing/subscription/pause` — *Pause subscription temporary.* — `[0%]`
- 🔹 **Cancel subscription** — `→ /billing/subscription/cancel` — *Cancel với reason.* — `[0%]`
- 🔹 **Refund process** — `→ /billing/subscription/refund` — *Refund workflow.* — `[0%]`

---

## 📊 Tóm tắt Router Namespace

| Namespace | Tổng số route (UI) | API | Ghi chú |
|-----------|-------------------|-----|---------|
| `/p1` | ~60 | `/api/v1/platform/*` | Back-office Admin |
| `/p2` | ~620 | `/api/v1/enterprise/*` | Core Data Intelligence |
| `/p3` | ~55 | `/api/v1/studio/*` | Studio |
| `/p4` | ~55 | `/api/v1/personal/*` | Personal portal |
| `/shared` | ~170 | `/api/v1/shared/*` | System/Infra |
| `/mcp` | ~50 | JSON-RPC 2.0 | MCP Server |
| `/billing` | ~20 | `/api/v1/billing/*` | Cross-portal payment |
| **TỔNG** | **~1,055** | | |

## 📝 Gợi ý cho Dev team

1. **Mỗi leaf route nên có 1 component React/Vue** — dễ code-split.
2. **Route guard** — kiểm tra permission tại middleware (gọi PDP §2.0a.4).
3. **Lazy loading** — các area lớn (Chart Library 2.14, Knowledge Graph 2.21) nên dynamic import.
4. **Breadcrumb auto-generate** — từ đường dẫn route map sang tên group trong file này.
5. **API namespace song song UI** — mỗi UI route có 1 REST endpoint tương ứng tại `/api/v1/<portal>/<area>/<action>`.
6. **Versioning URL** — nếu có breaking change, mount `/v2/<...>` song song với legacy.

---

*Tạo bởi Business Analyst Team · v2.5 · 2026-04-19 · Router + Definition layer trên v2.4*







