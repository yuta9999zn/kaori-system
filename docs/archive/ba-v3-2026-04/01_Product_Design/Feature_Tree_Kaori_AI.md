---
sidebar_position: 1
title: Feature Tree & Progress Tracker
description: Cây tính năng đầy đủ Kaori AI Platform với progress tracker [0%] per leaf action
tags: [feature, roadmap, progress, rbac, abac, knowledge-graph, mcp]
---

# 🌸 KAORI AI PLATFORM — Feature Tree & Progress Tracker

> **Data Intelligence Platform** — Đưa bất kỳ dữ liệu nào lên → Làm sạch → Phân tích 3 cấp → Insight "Chuyện gì · Tại sao · Nên làm gì"
>
> Version: 2.4 · Ngày: 2026-04-19 · Trạng thái: Draft
>
> **Tổng tiến độ dự án: 0%**

Ghi chú: `[0%]` = tiến độ hoàn thành của từng node. Cập nhật khi có work thực tế. Parent node hiển thị average % của children.

**Thay đổi trong v2.2:**
- Tách Authentication theo từng portal (không còn shared chung)
- Thêm Medallion Architecture (Bronze/Silver/Gold layers) cho data
- Thêm LLM riêng + kết nối External AI (ChatGPT/Claude/Gemini)
- Thêm Auto-DB Design sau khi chạy workflow
- Thêm 3-tier analysis (Basic/Intermediate/Advanced)
- Thêm Analysis Frameworks (SWOT, 6W2H, Fishbone, MoM)
- Thêm Insights Engine (What/Why/What-to-do)
- Thêm Risk Management + Strategy Builder
- Thêm Organization Branding (tên, avatar, màu sắc)
- **[v2.1] Thêm Chart & Visualization Library** — bộ ~100 loại biểu đồ + customization + interactivity + export + template
- **[v2.2] Thêm Data Knowledge Graph (2.21)** — nodes/edges, lineage tracing, semantic search trên graph (lấy cảm hứng từ Grapuco)
- **[v2.2] Thêm Blast Radius / Impact Analysis (2.22)** — cảnh báo downstream trước khi sửa schema/công thức/pipeline
- **[v2.2] Thêm Kaori MCP Server (5.10)** — expose Knowledge Graph + analysis tools qua Model Context Protocol cho Claude/Cursor/ChatGPT
- **[v2.3] Thêm Authorization 3-tầng (2.0a)** — RBAC (Phase 1) + ABAC (Phase 2) + Hybrid PDP, cross-portal, audit đầy đủ
- **[v2.4] Expand LLM stack (1.8, 5.5, 5.6, 5.6a, 5.6b)** — Qwen + vLLM serving + Microsoft Agent Framework + Guardrails validation, public deployment guide
- Reposition: từ "SaaS dự đoán churn" → "Data Intelligence Platform với Knowledge Graph + MCP + 3-tier Authz + Self-hosted Qwen LLM"

---

## 🗂 Kaori AI Platform (Root) — `[0%]`

---

## 🎛 1. P1 — Platform Manager — `[0%]`

### 🔐 1.0 Authentication (P1) — `[0%]`
- 🔹 **Đăng nhập Platform Admin** — `[0%]`
- 🔹 **Quên mật khẩu → email reset** — `[0%]`
- 🔹 **Reset mật khẩu (link 1h)** — `[0%]`
- 🔹 **Đăng xuất (invalidate session)** — `[0%]`
- 🔹 **Đổi mật khẩu** — `[0%]`
- 🔹 **MFA / 2FA bắt buộc cho SUPER_ADMIN** — `[0%]`
- 🔹 **Session Management (JWT 1h + Refresh 30d)** — `[0%]`
- 🔹 **Rate Limit Login (5 lần → lock 15 phút)** — `[0%]`
- 🔹 **Force logout all sessions (SUPER_ADMIN)** — `[0%]`
- 🔹 **IP Whitelist (tùy chọn)** — `[0%]`

> Ghi chú: P1 KHÔNG có Đăng ký tự do — admin account được mời bởi SUPER_ADMIN.

### 📁 1.1 Quản lý Workspace (PM-F01) — `[0%]`
- 🔹 **Tạo workspace mới** — `[0%]`
- 🔹 **Sửa thông tin workspace (plan, notes)** — `[0%]`
- 🔹 **Xem chi tiết workspace** — `[0%]`
- 🔹 **Activate / Deactivate workspace** — `[0%]`
- 🔹 **Filter workspaces (status, plan)** — `[0%]`
- 🔹 **Search workspaces** — `[0%]`
- 🔹 **Export danh sách workspace** — `[0%]`

### 🔑 1.2 Quản lý Private Key (PM-F02) — `[0%]`
- 🔹 **Generate key mới (KAORI-XXXX-XXXX-XXXX)** — `[0%]`
- 🔹 **Copy key (hiện 1 lần duy nhất)** — `[0%]`
- 🔹 **Revoke key** — `[0%]`
- 🔹 **Xem lịch sử sử dụng (used_at, used_by_ip)** — `[0%]`
- 🔹 **Hash SHA-256 lưu DB (AP-6)** — `[0%]`

### 👤 1.3 Quản lý Platform Admin (PM-F03) — `[0%]`
- 🔹 **Invite admin qua email** — `[0%]`
- 🔹 **Gán role (SUPER_ADMIN / ADMIN / SUPPORT)** — `[0%]`
- 🔹 **Deactivate admin** — `[0%]`
- 🔹 **Reset password admin** — `[0%]`
- 🔹 **Force logout admin** — `[0%]`
- 🔹 **Enforce MFA cho SUPER_ADMIN** — `[0%]`

### 💰 1.4 Billing Monitor (PM-F04) — `[0%]`
- 🔹 **Xem tổng quan billing theo tháng** — `[0%]`
- 🔹 **Drill-down theo enterprise** — `[0%]`
- 🔹 **Xem quota usage %** — `[0%]`
- 🔹 **Aggregate DISTINCT customer_external_id** — `[0%]`
- 🔹 **Alert khi enterprise >80% quota** — `[0%]`
- 🔹 **Tính overage cost tự động** — `[0%]`
- 🔹 **Export báo cáo billing** — `[0%]`

### 📈 1.5 Pilot Conversion Tracking (PM-F05) — `[0%]`
- 🔹 **Xem conversion rate tổng** — `[0%]`
- 🔹 **Drill-down theo tháng** — `[0%]`
- 🔹 **Pipeline view (Prospect → Pilot → ENT)** — `[0%]`
- 🔹 **Filter theo ngành** — `[0%]`
- 🔹 **Auto-trigger reminder D25** — `[0%]`
- 🔹 **Auto-trigger upgrade prompt D30** — `[0%]`
- 🔹 **1-click upgrade flow** — `[0%]`

### 📊 1.6 Platform Health Dashboard (PM-F06) — `[0%]`
- 🔹 **KPI cards (Workspace, MRR, Customers billed)** — `[0%]`
- 🔹 **Chart 30 ngày (trend)** — `[0%]`
- 🔹 **Alert widget real-time** — `[0%]`
- 🔹 **Quick link tới workspace vấn đề** — `[0%]`
- 🔹 **Auto-refresh 5 phút** — `[0%]`

### ⚙️ 1.7 Cấu hình Subscription Plans (PM-F07) — `[0%]`
- 🔹 **Xem danh sách plans** — `[0%]`
- 🔹 **Sửa giá plan (AP-8 soft update)** — `[0%]`
- 🔹 **Sửa quota (customers_per_month)** — `[0%]`
- 🔹 **Deactivate plan cũ (soft)** — `[0%]`
- 🔹 **Tạo plan mới** — `[0%]`

### 🤖 1.8 LLM & AI Provider Management (PM-F08) — `[0%]`

Stack: **Qwen 2.5** (internal) + **vLLM** serving + **Microsoft Agent Framework** (successor của AutoGen) + **Guardrails AI** validation. Chi tiết: [LLM_Architecture.md](./LLM_Architecture.md).

#### 🎛 1.8.1 Provider & Model Catalog — `[0%]`
- 🔹 **llm_providers lookup (AP-8): KAORI_VLLM_QWEN/OPENAI/ANTHROPIC/GEMINI/AZURE** — `[0%]`
- 🔹 **llm_models catalog: Qwen 7B/14B/32B/72B + external models** — `[0%]`
- 🔹 **Model pricing config (USD + VND auto-convert)** — `[0%]`
- 🔹 **Model status machine (AVAILABLE/DEPRECATED/MAINTENANCE)** — `[0%]`
- 🔹 **Deploy new model version qua config** — `[0%]`
- 🔹 **Model checksum AP-6 (verify weights integrity)** — `[0%]`

#### 🔑 1.8.2 External AI API Key Management — `[0%]`
- 🔹 **Thêm OpenAI API key (AES-GCM encrypted)** — `[0%]`
- 🔹 **Thêm Anthropic API key** — `[0%]`
- 🔹 **Thêm Google Gemini API key** — `[0%]`
- 🔹 **Thêm Azure OpenAI endpoint + key** — `[0%]`
- 🔹 **API key rotation (quarterly)** — `[0%]`
- 🔹 **Test connection trước khi enable** — `[0%]`
- 🔹 **Per-enterprise key override (họ dùng API key của họ)** — `[0%]`

#### 💰 1.8.3 Token Quota & Cost Monitor — `[0%]`
- 🔹 **Token quota per plan (max_llm_tokens_per_month)** — `[0%]`
- 🔹 **Cost tracking real-time (Prometheus + Grafana)** — `[0%]`
- 🔹 **Daily aggregation → token_usage_daily** — `[0%]`
- 🔹 **Alert khi enterprise >80% token quota** — `[0%]`
- 🔹 **Cost breakdown dashboard: provider × model × enterprise** — `[0%]`
- 🔹 **Monthly cost feed vào enterprise_monthly_billing.llm_tokens_used** — `[0%]`

#### 🛡 1.8.4 Privacy Mode Default — `[0%]`
- 🔹 **Default INTERNAL_ONLY cho all new enterprises** — `[0%]`
- 🔹 **Platform Admin toggle default mode (INTERNAL/HYBRID/EXTERNAL)** — `[0%]`
- 🔹 **Enterprise Manager override per-analysis** — `[0%]`
- 🔹 **User-level force INTERNAL_ONLY (trumps enterprise config)** — `[0%]`
- 🔹 **Audit log mọi privacy decision** — `[0%]`

#### 📝 1.8.5 Prompt Template Management — `[0%]`
- 🔹 **prompt_templates catalog (global + per-enterprise)** — `[0%]`
- 🔹 **Versioned prompts (append-only versions)** — `[0%]`
- 🔹 **Rollback to previous version** — `[0%]`
- 🔹 **Similarity search (pgvector) — tìm prompt tương tự** — `[0%]`
- 🔹 **Phase 2: Visual prompt editor UI** — `[0%]`
- 🔹 **Phase 2: A/B testing prompts (prompt_ab_experiments)** — `[0%]`

---

## 🏢 2. P2 — Enterprise Portal (Data Intelligence Core) — `[0%]`

### 🔐 2.0 Authentication (P2) — `[0%]`
- 🔹 **Đăng nhập Enterprise User** — `[0%]`
- 🔹 **Kích hoạt tài khoản qua email invite** — `[0%]`
- 🔹 **Quên mật khẩu → email reset** — `[0%]`
- 🔹 **Reset mật khẩu (link 1h)** — `[0%]`
- 🔹 **Đăng xuất** — `[0%]`
- 🔹 **Đổi mật khẩu** — `[0%]`
- 🔹 **First Login (force change password cho invited user)** — `[0%]`
- 🔹 **MFA / 2FA optional** — `[0%]`
- 🔹 **Session Management (JWT + Refresh Token)** — `[0%]`
- 🔹 **Rate Limit (5 lần → lock 15 phút)** — `[0%]`
- 🔹 **SSO (OAuth Google/Microsoft — Phase 2)** — `[0%]`

> Ghi chú: Enterprise User KHÔNG tự đăng ký — được mời bởi Enterprise Manager hoặc tự setup bằng private key.

---

### 🛡 2.0a Authorization — RBAC + ABAC + Hybrid (EP-F00a) — `[0%]`

Phân quyền 3 tầng: RBAC (vai trò, Phase 1) + ABAC (attribute-based, Phase 2) + Hybrid PDP (Policy Decision Point) kết hợp cả 2. Áp dụng cross-portal (P1/P2/P3/P4).

#### 🎭 2.0a.1 RBAC — Role-Based Access Control (Phase 1) — `[0%]`
- 🔹 **Catalog permissions (~80 atomic permissions: resource:action)** — `[0%]`
- 🔹 **SYSTEM roles cố định (10 roles cross-portal)** — `[0%]`
- 🔹 **role_permissions junction (AP-1)** — `[0%]`
- 🔹 **user_role_assignments junction (AP-1) cross-portal** — `[0%]`
- 🔹 **Assign role cho user (by Manager/Admin)** — `[0%]`
- 🔹 **Revoke role** — `[0%]`
- 🔹 **Multi-role per user (MANAGER + ANALYST cùng lúc)** — `[0%]`
- 🔹 **Role expiry (temporary role — TTL)** — `[0%]`
- 🔹 **Min 1 MANAGER active per enterprise** — `[0%]`
- 🔹 **Permission check middleware (Java + Python)** — `[0%]`
- 🔹 **Redis cache role-permission TTL 15 phút** — `[0%]`
- 🔹 **Invalidate cache qua Kafka event khi role update** — `[0%]`

#### 🎯 2.0a.2 Custom Roles per Enterprise (Phase 2) — `[0%]`
- 🔹 **Enterprise Manager tự tạo custom role** — `[0%]`
- 🔹 **Pick permissions từ catalog** — `[0%]`
- 🔹 **Clone existing role làm starting point** — `[0%]`
- 🔹 **Max 20 custom roles/enterprise (ENT BASIC), unlimited ENT MAX** — `[0%]`
- 🔹 **Warning khi role over-privileged (> 50 permissions)** — `[0%]`

#### 🧩 2.0a.3 ABAC — Attribute-Based Access Control (Phase 2) — `[0%]`
- 🔹 **abac_policies table với condition DSL + compiled JSON AST** — `[0%]`
- 🔹 **Policy effect: ALLOW / DENY** — `[0%]`
- 🔹 **Combining algorithm: DENY_OVERRIDES (default), PERMIT_OVERRIDES, FIRST_APPLICABLE** — `[0%]`
- 🔹 **Attribute sources: SUBJECT (user) / RESOURCE / ACTION / ENVIRONMENT** — `[0%]`
- 🔹 **Subject attributes: role, department, region, clearance_level, custom** — `[0%]`
- 🔹 **Resource attributes: owner_id, confidentiality, team, tags (JSONB)** — `[0%]`
- 🔹 **Environment attributes: current_time, ip_address, device_type, day_of_week** — `[0%]`
- 🔹 **Operators: EQ, NEQ, IN, NOT_IN, GT, LT, CONTAINS, MATCHES_REGEX** — `[0%]`
- 🔹 **Built-in policy: "Deny cross-tenant access" priority 1000** — `[0%]`
- 🔹 **Built-in policy: "Pilot expiry block"** — `[0%]`
- 🔹 **Built-in policy: "PII masking External AI"** — `[0%]`
- 🔹 **Built-in policy: "Business-hours decision override"** — `[0%]`

#### 🏗 2.0a.4 Policy Decision Point (PDP) — Hybrid Engine — `[0%]`
- 🔹 **PDP service (Java Spring Boot bean)** — `[0%]`
- 🔹 **Step 1: RBAC gate check (~1ms với Redis cache)** — `[0%]`
- 🔹 **Step 2: ABAC evaluation (policies fetch + AST eval)** — `[0%]`
- 🔹 **Attribute resolver (fetch từ user/resource/env context)** — `[0%]`
- 🔹 **Combining algorithm implementation** — `[0%]`
- 🔹 **Fail-secure default: DENY khi PDP timeout/error** — `[0%]`
- 🔹 **p99 < 5ms RBAC-only** — `[0%]`
- 🔹 **p99 < 20ms Hybrid (≤3 policies)** — `[0%]`
- 🔹 **p99 < 50ms Hybrid (>3 policies) — alert nếu vượt** — `[0%]`
- 🔹 **Async decision log qua Kafka** — `[0%]`

#### 🎨 2.0a.5 Policy Builder UI (Phase 2) — `[0%]`
- 🔹 **Visual rule builder (drag-drop conditions)** — `[0%]`
- 🔹 **DSL editor với syntax highlighting** — `[0%]`
- 🔹 **Policy simulation (test với sample subject/resource)** — `[0%]`
- 🔹 **Policy version history + rollback** — `[0%]`
- 🔹 **Policy impact analysis (xem có bao nhiêu user/resource affected)** — `[0%]`
- 🔹 **Template policies (10 pre-built: tenant isolation, PII, time-based, ...)** — `[0%]`

#### 🔄 2.0a.6 Delegated Permissions (Phase 3) — `[0%]`
- 🔹 **User A ủy quyền user B hành động tạm thời** — `[0%]`
- 🔹 **Max 30 ngày TTL** — `[0%]`
- 🔹 **Không recursive (B không delegate tiếp)** — `[0%]`
- 🔹 **Reason bắt buộc** — `[0%]`
- 🔹 **Revoke anytime** — `[0%]`
- 🔹 **Audit log đầy đủ** — `[0%]`

#### 📊 2.0a.7 Authorization Decision Audit — `[0%]`
- 🔹 **authorization_decisions PARTITIONED monthly** — `[0%]`
- 🔹 **Log mọi ALLOW/DENY với reason + attributes snapshot** — `[0%]`
- 🔹 **Retention 90 ngày** — `[0%]`
- 🔹 **DENY dashboard (monitor denied access patterns)** — `[0%]`
- 🔹 **Explainability: "Why was I denied?" cho user view own** — `[0%]`
- 🔹 **Sampled logging khi volume cao (10% ALLOW + 100% DENY)** — `[0%]`

#### 🔍 2.0a.8 Compliance & Reporting — `[0%]`
- 🔹 **Role matrix report (ai có quyền gì)** — `[0%]`
- 🔹 **Permission drift detection (role bị thay đổi bất thường)** — `[0%]`
- 🔹 **Privilege creep analysis (user tích lũy nhiều roles theo thời gian)** — `[0%]`
- 🔹 **Export permission audit (PDF cho SOC 2)** — `[0%]`
- 🔹 **Policy coverage report (resource nào chưa có policy)** — `[0%]`

> **Kiến trúc:** PEP (API middleware) → PDP (Policy Decision Point, Java service) → Step 1 RBAC → Step 2 ABAC → ALLOW/DENY + audit log. Chi tiết: [Domain Entity → 16_Authorization.md](./Domain%20Entity/16_Authorization.md).

---

### 🏛 2.1 Organization Branding & Customization (EP-F00) — `[0%]`
- 🔹 **Đặt tên tổ chức** — `[0%]`
- 🔹 **Upload logo / avatar tổ chức** — `[0%]`
- 🔹 **Chọn màu sắc thương hiệu (primary / secondary / accent)** — `[0%]`
- 🔹 **Chọn theme sáng/tối** — `[0%]`
- 🔹 **Preview trước khi áp dụng** — `[0%]`
- 🔹 **Custom subdomain (vd: mycompany.kaori.ai) — Phase 2** — `[0%]`
- 🔹 **Custom email template branding (logo trong email invite)** — `[0%]`
- 🔹 **Custom PDF report header branding** — `[0%]`

### 🚪 2.2 Onboarding + Pilot Flow (EP-F01) — `[0%]`
- 🔹 **Nhập private key** — `[0%]`
- 🔹 **Auto-format key input** — `[0%]`
- 🔹 **Validate key hash** — `[0%]`
- 🔹 **Rate limit 5 lần thử/phút** — `[0%]`
- 🔹 **Điền thông tin công ty (tên, industry, timezone)** — `[0%]`
- 🔹 **Upload logo công ty** — `[0%]`
- 🔹 **Chọn industry (RETAIL, FINANCE, LOGISTICS, F&B, EDUCATION, ...)** — `[0%]`
- 🔹 **Mời thành viên đầu tiên** — `[0%]`
- 🔹 **Skip invite step** — `[0%]`
- 🔹 **Pilot countdown D25 notification** — `[0%]`
- 🔹 **Pilot countdown D30 upgrade prompt** — `[0%]`
- 🔹 **1-click upgrade với data migrate seamless** — `[0%]`

### 📊 2.3 Enterprise Dashboard (EP-F02) — `[0%]`
- 🔹 **Widget KPI chính theo ngành (tùy chỉnh)** — `[0%]`
- 🔹 **Widget "Doanh thu đang được bảo vệ"** — `[0%]`
- 🔹 **Widget HIGH risk count** — `[0%]`
- 🔹 **Widget AI decisions today** — `[0%]`
- 🔹 **Quota gauge "X/Y khách được phát hiện"** — `[0%]`
- 🔹 **Alert list real-time** — `[0%]`
- 🔹 **Quick link → Data Pipeline Wizard** — `[0%]`
- 🔹 **Auto-refresh 60s** — `[0%]`
- 🔹 **Mobile responsive (tablet)** — `[0%]`
- 🔹 **Customize widget layout (drag-drop)** — `[0%]`

### 👥 2.4 User & Role Management (EP-F03) — `[0%]`
- 🔹 **Danh sách members** — `[0%]`
- 🔹 **Mời member qua email** — `[0%]`
- 🔹 **Multi-role per user (AP-5 compound PK)** — `[0%]`
- 🔹 **Gán role MANAGER / OPERATOR / ANALYST / VIEWER** — `[0%]`
- 🔹 **Deactivate member** — `[0%]`
- 🔹 **Resend invite** — `[0%]`
- 🔹 **Đổi role** — `[0%]`
- 🔹 **Enforce ≥1 MANAGER active** — `[0%]`

---

### 🗄 2.5 Data Architecture — Medallion (Bronze / Silver / Gold) — `[0%]`

Data được lưu trữ theo 3 lớp chuẩn công nghiệp: Bronze (raw) → Silver (clean) → Gold (business-ready). Mỗi lớp có mục đích, phương pháp load, và đối tượng sử dụng khác nhau.

#### 🥉 2.5.1 Bronze Layer — Raw Data (EP-F04) — `[0%]`
*Mục tiêu: Traceability & Debugging · Object: Tables · Load: Full Load (Truncate & Insert) · Transformation: None (as-is)*

- 🔹 **Ingestion từ file upload (CSV/Excel/JSON/Parquet)** — `[0%]`
- 🔹 **Ingestion từ data source connect (DB/API/CRM/ERP)** — `[0%]`
- 🔹 **Streaming ingestion (webhook/Kafka — Phase 2)** — `[0%]`
- 🔹 **Lưu raw data as-is (không transformation)** — `[0%]`
- 🔹 **Truncate & Insert load method** — `[0%]`
- 🔹 **Gắn metadata source (source_name, ingested_at, file_name)** — `[0%]`
- 🔹 **Data lineage tracking** — `[0%]`
- 🔹 **Xem lịch sử ingestion** — `[0%]`
- 🔹 **Rollback ingestion (restore previous raw snapshot)** — `[0%]`
- 🔹 **Retention policy per tenant (default 90 ngày)** — `[0%]`

#### 🥈 2.5.2 Silver Layer — Clean & Standardized (EP-F05) — `[0%]`
*Mục tiêu: Prepare Data for Analysis · Object: Tables · Load: Full Load · Transformation: Cleaning/Standardization/Normalization/Derived Columns/Enrichment*

- 🔹 **Data Cleaning (remove duplicates, trim whitespace, null handling)** — `[0%]`
- 🔹 **Data Standardization (date format, case, encoding)** — `[0%]`
- 🔹 **Data Normalization (unit conversion, category mapping)** — `[0%]`
- 🔹 **Derived Columns (tuổi từ DOB, full_name từ first+last, ...)** — `[0%]`
- 🔹 **Data Enrichment (thêm thông tin từ external source / reference table)** — `[0%]`
- 🔹 **Schema validation (type, format, required fields)** — `[0%]`
- 🔹 **Xem Before/After mỗi transformation** — `[0%]`
- 🔹 **Log chi tiết transformation (step_log append-only)** — `[0%]`
- 🔹 **Quality score NUMERIC(5,4)** — `[0%]`

#### 🥇 2.5.3 Gold Layer — Business-Ready (EP-F06) — `[0%]`
*Mục tiêu: Reporting & Analytics · Object: Views · Load: None (on-demand compute) · Transformation: Integration/Aggregation/Business Logic*

- 🔹 **Data Integration (join nhiều Silver table thành dimension/fact)** — `[0%]`
- 🔹 **Data Aggregation (SUM/AVG/COUNT theo time/category)** — `[0%]`
- 🔹 **Business Logic & Rules (custom KPI, formula)** — `[0%]`
- 🔹 **Star Schema modeling (dimensions + facts)** — `[0%]`
- 🔹 **Aggregated Objects (daily/weekly/monthly summary)** — `[0%]`
- 🔹 **Flat Tables (denormalized cho reporting nhanh)** — `[0%]`
- 🔹 **Materialized Views (cache kết quả nặng)** — `[0%]`
- 🔹 **Version hóa business rules (audit change)** — `[0%]`

---

### 🧙 2.6 Data Pipeline Wizard — 5 Bước No-code — `[0%]`

Wizard dẫn dắt user qua 5 bước: Tải file → Nhận diện cột → Làm sạch → Phân tích → Kết quả. Output Bronze → Silver → Gold tự động.

#### 📥 2.6.1 Bước 1 — Tải file (DP-F01) — `[0%]`
- 🔹 **Upload CSV (max 50MB)** — `[0%]`
- 🔹 **Upload Excel (XLSX/XLS)** — `[0%]`
- 🔹 **Upload JSON / JSON Lines** — `[0%]`
- 🔹 **Upload Parquet — Phase 2** — `[0%]`
- 🔹 **Drag-drop file** — `[0%]`
- 🔹 **Progress bar upload realtime** — `[0%]`
- 🔹 **Connect từ data source đã có (CRM/ERP/DB)** — `[0%]`
- 🔹 **Template catalog — Retail, Finance, Logistics, HR, Marketing, ...** — `[0%]`
- 🔹 **Đặt tên pipeline** — `[0%]`
- 🔹 **Preview 10 dòng đầu** — `[0%]`
- 🔹 **Step indicator 1●○○○○** — `[0%]`

#### 🔬 2.6.2 Bước 2 — Nhận diện cột (DP-F02) — `[0%]`
- 🔹 **Auto phân tích schema** — `[0%]`
- 🔹 **Phát hiện cột + data type + null_rate** — `[0%]`
- 🔹 **Hiển thị sample values** — `[0%]`
- 🔹 **Bảng so sánh "Cột của bạn" vs "Cột cần thiết"** — `[0%]`
- 🔹 **Drag-drop mapping** — `[0%]`
- 🔹 **Quality gauge (NUMERIC 5,4)** — `[0%]`
- 🔹 **Warning null_rate > 30%** — `[0%]`
- 🔹 **Warning quality_score < 0.6** — `[0%]`
- 🔹 **Validate required columns 100%** — `[0%]`
- 🔹 **Bỏ qua cột thừa** — `[0%]`
- 🔹 **Đề xuất type conversion (text → date/number)** — `[0%]`

#### 🧹 2.6.3 Bước 3 — Làm sạch (DP-F03) — `[0%]`
- 🔹 **AI suggested cleaning rules list** — `[0%]`
- 🔹 **Toggle on/off từng rule** — `[0%]`
- 🔹 **Rule: Remove duplicates** — `[0%]`
- 🔹 **Rule: Fill missing values** — `[0%]`
- 🔹 **Rule: Trim whitespace** — `[0%]`
- 🔹 **Rule: Standardize date format** — `[0%]`
- 🔹 **Rule: Normalize case** — `[0%]`
- 🔹 **Rule: Remove outliers (IQR/Z-score)** — `[0%]`
- 🔹 **Rule: Validate email/phone format** — `[0%]`
- 🔹 **Rule: Derive columns (age from DOB, etc.)** — `[0%]`
- 🔹 **Rule: Enrich từ reference table** — `[0%]`
- 🔹 **Hiển thị rows affected per rule** — `[0%]`
- 🔹 **Hiển thị quality_delta per rule** — `[0%]`
- 🔹 **Preview Before/After 20 dòng sample** — `[0%]`
- 🔹 **Button "Giải thích quyết định" per rule** — `[0%]`
- 🔹 **Apply all rules** — `[0%]`
- 🔹 **Undo toàn bộ / Undo từng bước** — `[0%]`
- 🔹 **Final quality_score card** — `[0%]`
- 🔹 **Step_log append-only (immutable)** — `[0%]`

#### 🧪 2.6.4 Bước 4 — Phân tích (DP-F04) — `[0%]`
- 🔹 **Chọn loại phân tích (Basic / Intermediate / Advanced) — xem Section 2.8** — `[0%]`
- 🔹 **Chọn analysis framework (SWOT/6W2H/Fishbone/MoM) — xem Section 2.9** — `[0%]`
- 🔹 **Chọn external AI provider (optional)** — `[0%]`
- 🔹 **Config form auto-generate từ template** — `[0%]`
- 🔹 **Run analysis** — `[0%]`
- 🔹 **Realtime progress bar** — `[0%]`
- 🔹 **Summary stats card sau khi xong** — `[0%]`

#### 🎯 2.6.5 Bước 5 — Kết quả (DP-F05) — `[0%]`
- 🔹 **Dashboard 4-panel charts (chọn từ Chart Library — xem Section 2.14)** — `[0%]`
- 🔹 **Widget KPI theo loại phân tích** — `[0%]`
- 🔹 **Insight panel "Chuyện gì · Tại sao · Nên làm gì" — xem Section 2.10** — `[0%]`
- 🔹 **Recommended actions list** — `[0%]`
- 🔹 **Filter / search result** — `[0%]`
- 🔹 **Export PDF report có branding tổ chức** — `[0%]`
- 🔹 **Export CSV / Excel** — `[0%]`
- 🔹 **Export chart PNG/SVG** — `[0%]`
- 🔹 **Share link (có quyền)** — `[0%]`
- 🔹 **Save analysis as template** — `[0%]`

---

### 🔄 2.7 Auto Database Design (Sau Pipeline) (EP-F07) — `[0%]`

Sau khi user hoàn thành workflow 5 bước, hệ thống tự động đề xuất và tạo database schema tối ưu trong workspace của họ, kèm theo quy trình quản lý & nhập liệu.

- 🔹 **Phân tích pattern data từ các pipeline đã chạy** — `[0%]`
- 🔹 **Đề xuất schema tối ưu (chuẩn hóa 3NF hoặc star schema)** — `[0%]`
- 🔹 **Auto-generate CREATE TABLE scripts** — `[0%]`
- 🔹 **Auto-generate index đề xuất** — `[0%]`
- 🔹 **Auto-generate ERD (Entity Relationship Diagram)** — `[0%]`
- 🔹 **Đề xuất quy trình quản lý data (workflow recommendation)** — `[0%]`
- 🔹 **Đề xuất quy trình nhập liệu (form structure, validation rules)** — `[0%]`
- 🔹 **Tạo data entry form tự động từ schema** — `[0%]`
- 🔹 **Save workflow template cho lần sau** — `[0%]`
- 🔹 **Khi upload data theo template → auto-classify Bronze/Silver/Gold** — `[0%]`
- 🔹 **Đánh giá data quality improvement qua thời gian** — `[0%]`
- 🔹 **Version control schema (migration scripts)** — `[0%]`

---

### 🔬 2.8 Multi-tier Data Analysis (EP-F08) — `[0%]`

Phân tích 3 cấp độ, từ cơ bản đến nâng cao. User chọn cấp độ phù hợp với nhu cầu + quota gói.

#### 📘 2.8.1 Basic Analysis — `[0%]`
- 🔹 **Descriptive statistics (mean, median, mode, std, range)** — `[0%]`
- 🔹 **Data distribution (histogram, box plot)** — `[0%]`
- 🔹 **Frequency count / proportion** — `[0%]`
- 🔹 **Top N / Bottom N** — `[0%]`
- 🔹 **Missing data analysis** — `[0%]`
- 🔹 **Correlation matrix đơn giản** — `[0%]`
- 🔹 **Time-series trend (line chart)** — `[0%]`
- 🔹 **Category breakdown (pie/bar)** — `[0%]`

#### 📗 2.8.2 Intermediate Analysis — `[0%]`
- 🔹 **Segmentation (K-means, hierarchical clustering)** — `[0%]`
- 🔹 **Cohort analysis** — `[0%]`
- 🔹 **Funnel analysis** — `[0%]`
- 🔹 **RFM analysis (Recency/Frequency/Monetary)** — `[0%]`
- 🔹 **A/B test statistics** — `[0%]`
- 🔹 **Hypothesis testing (t-test, chi-square)** — `[0%]`
- 🔹 **Regression đơn giản (linear/logistic)** — `[0%]`
- 🔹 **Forecasting (ARIMA, Prophet)** — `[0%]`
- 🔹 **MoM / YoY comparison** — `[0%]`

#### 📕 2.8.3 Advanced Analysis — `[0%]`
- 🔹 **Machine Learning models (XGBoost, Random Forest, NN)** — `[0%]`
- 🔹 **Deep Learning (CNN/RNN — Phase 2)** — `[0%]`
- 🔹 **NLP text analytics (sentiment, topic modeling)** — `[0%]`
- 🔹 **Anomaly detection** — `[0%]`
- 🔹 **Causal inference** — `[0%]`
- 🔹 **Recommendation systems** — `[0%]`
- 🔹 **Multi-variate analysis** — `[0%]`
- 🔹 **Survival analysis (churn, lifetime)** — `[0%]`
- 🔹 **Network / graph analysis — Phase 2** — `[0%]`
- 🔹 **Call external AI API (OpenAI/Claude/Gemini) nếu user opt-in** — `[0%]`
- 🔹 **Privacy toggle: internal LLM vs external AI** — `[0%]`

#### 🔀 2.8.4 Analysis Scope — `[0%]`
- 🔹 **Phân tích 1 loại dữ liệu (single dataset)** — `[0%]`
- 🔹 **Phân tích nhiều loại dữ liệu (multi-dataset join)** — `[0%]`
- 🔹 **Phân tích theo workflow (cross-pipeline)** — `[0%]`
- 🔹 **Phân tích theo thời gian (time-window)** — `[0%]`
- 🔹 **Phân tích so sánh (A vs B)** — `[0%]`

---

### 📐 2.9 Analysis Frameworks (EP-F09) — `[0%]`

Công cụ phân tích theo mô hình chuẩn kinh doanh. AI tự động fill mỗi ô trong framework dựa trên data + tài liệu user.

#### 🔲 2.9.1 SWOT Analysis — `[0%]`
- 🔹 **Strengths (điểm mạnh) — AI fill từ data** — `[0%]`
- 🔹 **Weaknesses (điểm yếu)** — `[0%]`
- 🔹 **Opportunities (cơ hội)** — `[0%]`
- 🔹 **Threats (thách thức)** — `[0%]`
- 🔹 **User có thể edit/add từng ô** — `[0%]`
- 🔹 **Export SWOT template PDF/PPT** — `[0%]`

#### 🔢 2.9.2 6W Framework — `[0%]`
- 🔹 **What — Điều gì đang diễn ra?** — `[0%]`
- 🔹 **Where — Ở đâu?** — `[0%]`
- 🔹 **Why — Tại sao xảy ra?** — `[0%]`
- 🔹 **Who — Ai liên quan?** — `[0%]`
- 🔹 **When — Khi nào?** — `[0%]`
- 🔹 **Whom — Với ai/cho ai?** — `[0%]`
- 🔹 **Auto-fill từ data + LLM** — `[0%]`

#### ⚙️ 2.9.3 2H Framework — `[0%]`
- 🔹 **How — Làm thế nào?** — `[0%]`
- 🔹 **How much — Bao nhiêu (cost/impact/effort)?** — `[0%]`
- 🔹 **Auto-fill từ data + LLM** — `[0%]`

#### 🐟 2.9.4 Fishbone (Ishikawa) Diagram — `[0%]`
- 🔹 **Root cause analysis canvas** — `[0%]`
- 🔹 **6M branches: Man / Machine / Method / Material / Measurement / Environment** — `[0%]`
- 🔹 **AI đề xuất sub-causes từ data** — `[0%]`
- 🔹 **Drag-drop chỉnh sửa** — `[0%]`
- 🔹 **Export PDF/PNG** — `[0%]`

#### 📅 2.9.5 MoM / YoY Analysis — `[0%]`
- 🔹 **Month-over-Month % change** — `[0%]`
- 🔹 **Year-over-Year % change** — `[0%]`
- 🔹 **Quarter-over-Quarter** — `[0%]`
- 🔹 **Week-over-Week** — `[0%]`
- 🔹 **Drill-down theo metric bất kỳ** — `[0%]`
- 🔹 **Highlight bất thường (red/green arrow)** — `[0%]`
- 🔹 **Chart trend line + % change** — `[0%]`

#### ➕ 2.9.6 Custom Framework Builder — Phase 2 — `[0%]`
- 🔹 **Tạo framework custom (N ô bất kỳ)** — `[0%]`
- 🔹 **Save framework template** — `[0%]`
- 🔹 **Share framework trong tổ chức** — `[0%]`

---

### 💡 2.10 Insights Engine — "Chuyện gì · Tại sao · Nên làm gì" (EP-F10) — `[0%]`

Engine đọc data + kết quả phân tích + tài liệu user → trả lời 3 câu hỏi cốt lõi của business.

- 🔹 **Input: data analysis result + uploaded documents** — `[0%]`
- 🔹 **"Chuyện gì đang xảy ra?" — What is happening (factual description)** — `[0%]`
- 🔹 **"Tại sao xảy ra?" — Why (causal analysis từ correlation + context)** — `[0%]`
- 🔹 **"Nên làm gì?" — Recommended actions (action plan từ best practices)** — `[0%]`
- 🔹 **Confidence score cho mỗi insight** — `[0%]`
- 🔹 **Dẫn chứng từ data (data citation)** — `[0%]`
- 🔹 **Dẫn chứng từ tài liệu user (document citation)** — `[0%]`
- 🔹 **Chọn LLM nội bộ hoặc external AI (nếu không sợ lộ data)** — `[0%]`
- 🔹 **Export insight as PDF report** — `[0%]`
- 🔹 **Save insight + track acted/not-acted** — `[0%]`
- 🔹 **Feedback loop — user rate insight → improve prompt** — `[0%]`

#### 📁 Knowledge Base cho Insights — `[0%]`
- 🔹 **Upload tài liệu nội bộ (PDF, Word, TXT, MD)** — `[0%]`
- 🔹 **Vector embedding + index** — `[0%]`
- 🔹 **RAG (Retrieval-Augmented Generation) cho insights** — `[0%]`
- 🔹 **Quản lý phiên bản tài liệu** — `[0%]`
- 🔹 **Kiểm soát quyền truy cập tài liệu (role-based)** — `[0%]`

---

### ⚠️ 2.11 Risk Management (EP-F11) — `[0%]`

Phát hiện, đánh giá và xử lý rủi ro từ data.

- 🔹 **Risk radar dashboard (heat map xác suất × impact)** — `[0%]`
- 🔹 **Auto-detect rủi ro từ data (anomaly, trend negative, threshold breach)** — `[0%]`
- 🔹 **Thêm rủi ro thủ công** — `[0%]`
- 🔹 **Phân loại rủi ro (Financial / Operational / Compliance / Reputation / Strategic)** — `[0%]`
- 🔹 **Tính risk score = probability × impact** — `[0%]`
- 🔹 **Đề xuất mitigation từ AI** — `[0%]`
- 🔹 **Gán owner cho rủi ro** — `[0%]`
- 🔹 **Theo dõi trạng thái (OPEN / MITIGATING / CLOSED / ACCEPTED)** — `[0%]`
- 🔹 **Alert khi rủi ro escalate (risk score tăng)** — `[0%]`
- 🔹 **Export risk register** — `[0%]`

### 🎯 2.12 Strategy Builder (EP-F12) — `[0%]`

Lên chiến lược dựa trên insights + risks + goals.

- 🔹 **Khung OKR (Objectives + Key Results)** — `[0%]`
- 🔹 **Khung OGSM (Objective/Goal/Strategy/Measure)** — `[0%]`
- 🔹 **AI đề xuất strategy từ insights + benchmark** — `[0%]`
- 🔹 **Link strategy → risks cần mitigate** — `[0%]`
- 🔹 **Link strategy → actions từ insights** — `[0%]`
- 🔹 **Timeline roadmap (Gantt chart)** — `[0%]`
- 🔹 **Assign responsible team/person** — `[0%]`
- 🔹 **Track progress theo KR/Measure** — `[0%]`
- 🔹 **Review meeting template (auto-generate agenda)** — `[0%]`
- 🔹 **Export strategy PDF/PPT** — `[0%]`

---

### 📋 2.13 Reports Management (EP-F13) — `[0%]`

Hệ thống báo cáo: tự động sinh bởi LLM, tự tạo bởi user, hoặc template có sẵn.

#### 🤖 2.13.1 Auto-generated Reports — `[0%]`
- 🔹 **Báo cáo tự động từ file upload (LLM nội bộ)** — `[0%]`
- 🔹 **Báo cáo tự động qua External AI (ChatGPT/Claude/Gemini)** — `[0%]`
- 🔹 **Toggle privacy mode (internal-only / allow external)** — `[0%]`
- 🔹 **Toggle privacy mode (internal-only / allow external)** — `[0%]`
- 🔹 **Chọn tone báo cáo (professional / casual / executive summary)** — `[0%]`
- 🔹 **Chọn ngôn ngữ output (VN / EN)** — `[0%]`
- 🔹 **Báo cáo hàng tuần / tháng / quý tự động** — `[0%]`
- 🔹 **Auto-send email báo cáo scheduled** — `[0%]`
- 🔹 **Báo cáo so sánh (period comparison)** — `[0%]`

#### ✍️ 2.13.2 User-created Reports — `[0%]`
- 🔹 **Report Builder (drag-drop chart, text, table, image)** — `[0%]`
- 🔹 **Rich text editor có công thức LaTeX** — `[0%]`
- 🔹 **Insert chart từ Chart Library (Section 2.14)** — `[0%]`
- 🔹 **Insert KPI card** — `[0%]`
- 🔹 **Chèn insight từ Insights Engine** — `[0%]`
- 🔹 **Branding auto (logo, màu tổ chức)** — `[0%]`
- 🔹 **Draft autosave mỗi 30s** — `[0%]`
- 🔹 **Version history** — `[0%]`
- 🔹 **Collaborate (multi-user editing) — Phase 2** — `[0%]`
- 🔹 **Comment / review / approve workflow** — `[0%]`

#### 📚 2.13.3 Report Templates Library — `[0%]`
- 🔹 **Executive Summary template** — `[0%]`
- 🔹 **Monthly Business Review template** — `[0%]`
- 🔹 **Sales Report template** — `[0%]`
- 🔹 **Marketing Performance template** — `[0%]`
- 🔹 **Financial Summary template** — `[0%]`
- 🔹 **Customer Health template** — `[0%]`
- 🔹 **Operational KPI template** — `[0%]`
- 🔹 **Custom template (save own)** — `[0%]`

#### 📤 2.13.4 Report Distribution — `[0%]`
- 🔹 **Export PDF** — `[0%]`
- 🔹 **Export PPT (slide deck)** — `[0%]`
- 🔹 **Export Word (DOCX)** — `[0%]`
- 🔹 **Export Excel (data tables)** — `[0%]`
- 🔹 **Share link (read-only hoặc edit)** — `[0%]`
- 🔹 **Send via email** — `[0%]`
- 🔹 **Schedule auto-send** — `[0%]`
- 🔹 **Password-protect PDF** — `[0%]`
- 🔹 **Watermark** — `[0%]`

---

### 📈 2.14 Chart & Visualization Library (EP-F14) — `[0%]`

Kho biểu đồ dùng chung cho toàn bộ nền tảng: khi user xem kết quả phân tích (2.6.5), tạo báo cáo (2.13), hoặc customize dashboard (2.3), họ có thể chọn loại biểu đồ hiển thị phù hợp với data + mục đích kinh doanh. Engine auto-recommend chart type tối ưu, user có thể đổi sang loại khác bất cứ lúc nào.

#### 🎛 2.14.1 Chart Picker & Recommendation Engine — `[0%]`
- 🔹 **Auto-recommend chart type theo dạng data (category × value, time-series, distribution...)** — `[0%]`
- 🔹 **Chart picker modal (gallery preview)** — `[0%]`
- 🔹 **Filter chart theo use case (so sánh / xu hướng / phân phối / quan hệ / KPI...)** — `[0%]`
- 🔹 **Đổi loại chart on-the-fly (giữ nguyên data binding)** — `[0%]`
- 🔹 **Chart preview với data mẫu** — `[0%]`
- 🔹 **Pin chart yêu thích** — `[0%]`

#### 📊 2.14.2 Comparison Charts (So sánh) — `[0%]`
- 🔹 **Bar chart (cột ngang)** — `[0%]`
- 🔹 **Column chart (cột dọc)** — `[0%]`
- 🔹 **Stacked bar / column** — `[0%]`
- 🔹 **Grouped (clustered) bar / column** — `[0%]`
- 🔹 **100% stacked bar / column** — `[0%]`
- 🔹 **Bullet chart (actual vs target)** — `[0%]`
- 🔹 **Lollipop chart** — `[0%]`
- 🔹 **Diverging bar (positive/negative)** — `[0%]`

#### 📈 2.14.3 Trend Charts (Xu hướng / Time-series) — `[0%]`
- 🔹 **Line chart (đường đơn)** — `[0%]`
- 🔹 **Multi-line chart (nhiều series)** — `[0%]`
- 🔹 **Area chart** — `[0%]`
- 🔹 **Stacked area chart** — `[0%]`
- 🔹 **Step chart** — `[0%]`
- 🔹 **Spline chart (đường cong)** — `[0%]`
- 🔹 **Candlestick (nến tài chính)** — `[0%]`
- 🔹 **OHLC chart** — `[0%]`
- 🔹 **Waterfall chart (thác nước)** — `[0%]`
- 🔹 **Sparkline (mini trend)** — `[0%]`

#### 🥧 2.14.4 Proportion Charts (Tỷ lệ / Phần trăm) — `[0%]`
- 🔹 **Pie chart (tròn)** — `[0%]`
- 🔹 **Donut chart (bánh rán)** — `[0%]`
- 🔹 **Semi-donut / Gauge donut** — `[0%]`
- 🔹 **Treemap** — `[0%]`
- 🔹 **Sunburst chart** — `[0%]`
- 🔹 **Nested pie** — `[0%]`

#### 🔬 2.14.5 Distribution Charts (Phân phối) — `[0%]`
- 🔹 **Histogram** — `[0%]`
- 🔹 **Box plot (hộp râu)** — `[0%]`
- 🔹 **Violin plot** — `[0%]`
- 🔹 **Density plot (KDE)** — `[0%]`
- 🔹 **Ridgeline plot** — `[0%]`
- 🔹 **Q-Q plot** — `[0%]`
- 🔹 **Swarm plot** — `[0%]`

#### 🔗 2.14.6 Relationship Charts (Quan hệ) — `[0%]`
- 🔹 **Scatter plot** — `[0%]`
- 🔹 **Bubble chart (3 chiều)** — `[0%]`
- 🔹 **Heatmap (ma trận nhiệt)** — `[0%]`
- 🔹 **Correlation matrix** — `[0%]`
- 🔹 **Radar / Spider chart** — `[0%]`
- 🔹 **Parallel coordinates** — `[0%]`
- 🔹 **Polar chart** — `[0%]`
- 🔹 **Chord diagram** — `[0%]`

#### 🎯 2.14.7 KPI & Metric Cards — `[0%]`
- 🔹 **KPI card (số + label + delta)** — `[0%]`
- 🔹 **KPI card với mini trend (sparkline)** — `[0%]`
- 🔹 **Gauge chart (đồng hồ đo)** — `[0%]`
- 🔹 **Speedometer** — `[0%]`
- 🔹 **Progress bar** — `[0%]`
- 🔹 **Progress circle / ring** — `[0%]`
- 🔹 **Target vs Actual card** — `[0%]`
- 🔹 **Comparison card (vs previous period)** — `[0%]`

#### 🌳 2.14.8 Hierarchy & Flow Charts — `[0%]`
- 🔹 **Sankey diagram (luồng)** — `[0%]`
- 🔹 **Funnel chart (phễu)** — `[0%]`
- 🔹 **Pyramid chart** — `[0%]`
- 🔹 **Dendrogram** — `[0%]`
- 🔹 **Tree chart (sơ đồ cây)** — `[0%]`
- 🔹 **Organization chart** — `[0%]`
- 🔹 **Network graph** — `[0%]`
- 🔹 **Flow chart / Process diagram** — `[0%]`

#### 🗺 2.14.9 Geographic / Map Charts — `[0%]`
- 🔹 **Vietnam choropleth (bản đồ 63 tỉnh/thành)** — `[0%]`
- 🔹 **Quận/huyện level drill-down** — `[0%]`
- 🔹 **World choropleth** — `[0%]`
- 🔹 **Bubble map (điểm trên bản đồ)** — `[0%]`
- 🔹 **Heatmap geo** — `[0%]`
- 🔹 **Flow map (điểm A → điểm B)** — `[0%]`
- 🔹 **Cluster map (marker grouping)** — `[0%]`

#### 📋 2.14.10 Table & Matrix — `[0%]`
- 🔹 **Data table (sortable, filterable)** — `[0%]`
- 🔹 **Pivot table** — `[0%]`
- 🔹 **Crosstab (bảng chéo)** — `[0%]`
- 🔹 **Conditional formatting (heatmap cells)** — `[0%]`
- 🔹 **Data bar trong cell (mini bar)** — `[0%]`

#### 📅 2.14.11 Time & Cohort Charts — `[0%]`
- 🔹 **Cohort retention heatmap** — `[0%]`
- 🔹 **Calendar heatmap (GitHub-style)** — `[0%]`
- 🔹 **Gantt chart (timeline)** — `[0%]`
- 🔹 **Timeline chart (sự kiện)** — `[0%]`
- 🔹 **Swimlane chart** — `[0%]`

#### 🔤 2.14.12 Text & Specialty — `[0%]`
- 🔹 **Word cloud / Tag cloud** — `[0%]`
- 🔹 **Sentiment bar (positive/neutral/negative)** — `[0%]`
- 🔹 **Icon array (pictograph)** — `[0%]`
- 🔹 **Nightingale rose (polar bar)** — `[0%]`
- 🔹 **Fishbone/Ishikawa (liên kết Section 2.9.4)** — `[0%]`

#### 🎨 2.14.13 Chart Customization — `[0%]`
- 🔹 **Color palette picker (preset + custom)** — `[0%]`
- 🔹 **Theme theo brand tổ chức (auto-apply từ 2.1)** — `[0%]`
- 🔹 **Data label on/off, format (%, số, currency)** — `[0%]`
- 🔹 **Axis customization (min/max/tick/log scale)** — `[0%]`
- 🔹 **Legend position (top/right/bottom/hidden)** — `[0%]`
- 🔹 **Grid line on/off** — `[0%]`
- 🔹 **Annotation (text, line, area marker)** — `[0%]`
- 🔹 **Title, subtitle, caption** — `[0%]`
- 🔹 **Reference line (trung bình / mục tiêu)** — `[0%]`
- 🔹 **Trend line (linear/polynomial/exponential)** — `[0%]`
- 🔹 **Error bar** — `[0%]`
- 🔹 **Dual Y-axis** — `[0%]`

#### 🖱 2.14.14 Chart Interactivity — `[0%]`
- 🔹 **Tooltip khi hover** — `[0%]`
- 🔹 **Click to drill-down** — `[0%]`
- 🔹 **Zoom (wheel / pinch)** — `[0%]`
- 🔹 **Pan / scroll** — `[0%]`
- 🔹 **Brush select range (chart linking)** — `[0%]`
- 🔹 **Cross-filter (chọn 1 → filter các chart khác)** — `[0%]`
- 🔹 **Toggle series qua legend** — `[0%]`
- 🔹 **Animation on load / update** — `[0%]`

#### 💾 2.14.15 Chart Export & Share — `[0%]`
- 🔹 **Export PNG** — `[0%]`
- 🔹 **Export SVG (vector)** — `[0%]`
- 🔹 **Export PDF** — `[0%]`
- 🔹 **Copy image to clipboard** — `[0%]`
- 🔹 **Embed link (iframe) — Phase 2** — `[0%]`
- 🔹 **Export data underlying chart (CSV)** — `[0%]`

#### 🗂 2.14.16 Chart Template & Saved Charts — `[0%]`
- 🔹 **Lưu chart thành template cá nhân** — `[0%]`
- 🔹 **Share template trong tổ chức** — `[0%]`
- 🔹 **Chart gallery của tổ chức** — `[0%]`
- 🔹 **Duplicate chart** — `[0%]`
- 🔹 **Version chart (khi edit)** — `[0%]`

---

### 📝 2.15 AI Decision Log (EP-F15) — `[0%]`
- 🔹 **List decisions (pagination 50/page)** — `[0%]`
- 🔹 **Filter date range / type / confidence** — `[0%]`
- 🔹 **Filter has_override** — `[0%]`
- 🔹 **Full-text search (GIN trigram AP-12)** — `[0%]`
- 🔹 **Sort columns** — `[0%]`
- 🔹 **Export CSV (max 10,000 records)** — `[0%]`
- 🔹 **Immutable UI (no edit/delete)** — `[0%]`

### 🔍 2.16 Decision Detail & Override (EP-F16) — `[0%]`
- 🔹 **Xem features JSONB + output NUMERIC + confidence** — `[0%]`
- 🔹 **Panel "Tại sao AI quyết định" (top 3 factors)** — `[0%]`
- 🔹 **Override form (Operator+)** — `[0%]`
- 🔹 **Nhập lý do override** — `[0%]`
- 🔹 **Gửi feedback tới pipeline retrain** — `[0%]`
- 🔹 **Decision gốc immutable** — `[0%]`

### 🔄 2.17 Workflow Builder (EP-F17) — Phase 2 — `[0%]`
- 🔹 **Drag-drop canvas** — `[0%]`
- 🔹 **Config panel per step** — `[0%]`
- 🔹 **Auto-versioning** — `[0%]`
- 🔹 **Rollback version (30 ngày)** — `[0%]`
- 🔹 **Publish → ACTIVE** — `[0%]`
- 🔹 **Trigger: manual / schedule / AI decision / risk escalate** — `[0%]`
- 🔹 **Test mode với historical data** — `[0%]`
- 🔹 **Action library (email/webhook/CRM/Slack/SMS)** — `[0%]`

### 🔔 2.18 Alert Rules (EP-F18) — `[0%]`
- 🔹 **Tạo rule (tên, condition, threshold)** — `[0%]`
- 🔹 **Add channels EMAIL / SLACK / WEBHOOK / SMS (AP-1)** — `[0%]`
- 🔹 **Test notification** — `[0%]`
- 🔹 **Rate limit 1 alert/5 phút/rule** — `[0%]`
- 🔹 **Alert cho risk escalate** — `[0%]`
- 🔹 **Alert cho data quality drop** — `[0%]`

### 💳 2.19 Subscription & Quota (EP-F19) — `[0%]`
- 🔹 **Tab Quota — gauge X/Y khách / token LLM** — `[0%]`
- 🔹 **Dự báo overage** — `[0%]`
- 🔹 **Warning khi quota >80%** — `[0%]`
- 🔹 **Critical khi quota >95%** — `[0%]`
- 🔹 **Tab Gói — tên, giá VND+USD** — `[0%]`
- 🔹 **Tab Upgrade — comparison 4 gói** — `[0%]`
- 🔹 **1-click upgrade** — `[0%]`
- 🔹 **Contact sales (ENT ROI tier)** — `[0%]`

### 🧾 2.20 ROI Billing Report (EP-F20) — Phase 2 — `[0%]`
- 🔹 **Chọn billing_month** — `[0%]`
- 🔹 **Xem breakdown base + overage + ROI bonus** — `[0%]`
- 🔹 **Download PDF** — `[0%]`
- 🔹 **Export Excel** — `[0%]`

---

### 🕸 2.21 Data Knowledge Graph (EP-F21) — `[0%]`

Lấy cảm hứng từ Grapuco (graph code cho AI coding), Kaori xây **Data Knowledge Graph** — bản đồ toàn bộ tài sản dữ liệu của tổ chức. Nodes là datasets/columns/pipelines/metrics/reports, edges là dependency/lineage/usage. AI query graph để hiểu context toàn cục trước khi trả lời — không "ảo" ra bảng/cột không tồn tại, tiết kiệm token.

#### 🗂 2.21.1 Node Types (Entities) — `[0%]`
- 🔹 **Node: Dataset (Bronze / Silver / Gold)** — `[0%]`
- 🔹 **Node: Column (tên, type, null_rate, sample values, quality_score)** — `[0%]`
- 🔹 **Node: Pipeline (config + lịch sử run)** — `[0%]`
- 🔹 **Node: Transformation (cleaning rule, derived formula)** — `[0%]`
- 🔹 **Node: Metric / KPI (công thức tính, đơn vị)** — `[0%]`
- 🔹 **Node: Report (auto-gen / user-created / template)** — `[0%]`
- 🔹 **Node: Dashboard / Widget** — `[0%]`
- 🔹 **Node: ML Model (version, checksum AP-6)** — `[0%]`
- 🔹 **Node: Insight (từ Insights Engine 2.10)** — `[0%]`
- 🔹 **Node: Document / Knowledge Base file (PDF/DOCX/MD)** — `[0%]`
- 🔹 **Node: User / Team (owner, consumer)** — `[0%]`

#### 🔀 2.21.2 Edge Types (Relationships) — `[0%]`
- 🔹 **Edge: SOURCED_FROM (Silver ← Bronze)** — `[0%]`
- 🔹 **Edge: DERIVED_FROM (Gold ← Silver)** — `[0%]`
- 🔹 **Edge: TRANSFORMED_BY (Dataset ← Pipeline)** — `[0%]`
- 🔹 **Edge: USES_COLUMN (Metric → Column)** — `[0%]`
- 🔹 **Edge: COMPUTED_BY (Metric ← Formula)** — `[0%]`
- 🔹 **Edge: DISPLAYED_IN (Metric → Widget → Dashboard)** — `[0%]`
- 🔹 **Edge: REFERENCED_IN (Column → Report)** — `[0%]`
- 🔹 **Edge: TRAINED_ON (Model ← Dataset)** — `[0%]`
- 🔹 **Edge: PREDICTS_TO (Model → Column)** — `[0%]`
- 🔹 **Edge: CITES (Insight → Document / Data row)** — `[0%]`
- 🔹 **Edge: OWNED_BY (Dataset/Report → User/Team)** — `[0%]`
- 🔹 **Edge: CONSUMED_BY (Dashboard → User)** — `[0%]`

#### 🌐 2.21.3 Graph Visualization & Exploration — `[0%]`
- 🔹 **Interactive graph canvas (zoom/pan/drag)** — `[0%]`
- 🔹 **Toggle visibility theo node type** — `[0%]`
- 🔹 **Filter nodes theo owner/tag/layer** — `[0%]`
- 🔹 **Click node → expand surrounding ecosystem** — `[0%]`
- 🔹 **Inspect node properties + metadata** — `[0%]`
- 🔹 **Highlight path giữa 2 nodes** — `[0%]`
- 🔹 **Mini-map navigation** — `[0%]`
- 🔹 **Export graph PNG / SVG / JSON** — `[0%]`

#### 🔎 2.21.4 Data Lineage Tracing — `[0%]`
- 🔹 **Trace ngược (upstream lineage): Metric → Column → Dataset → file upload gốc** — `[0%]`
- 🔹 **Trace xuôi (downstream lineage): Column → Metric → Widget → Dashboard → Report** — `[0%]`
- 🔹 **Trace toàn tuyến (end-to-end): file upload → Bronze → Silver → Gold → KPI** — `[0%]`
- 🔹 **Visualize lineage như Sankey/Flow chart** — `[0%]`
- 🔹 **Lineage snapshot theo thời điểm (time-travel)** — `[0%]`
- 🔹 **Export lineage report PDF (compliance/audit)** — `[0%]`

#### 🧠 2.21.5 Semantic Search on Graph — `[0%]`
- 🔹 **Vector embedding mỗi node (dùng SH-F05 Internal LLM)** — `[0%]`
- 🔹 **Natural language query ("tìm cột liên quan đến doanh thu")** — `[0%]`
- 🔹 **GraphRAG — kết hợp graph traversal + vector similarity** — `[0%]`
- 🔹 **Suggested similar datasets/metrics** — `[0%]`
- 🔹 **Auto-tag node với concept (sales, customer, inventory...)** — `[0%]`

#### 🏗 2.21.6 Graph Construction & Maintenance — `[0%]`
- 🔹 **Auto-build graph khi ingest data (từ Bronze)** — `[0%]`
- 🔹 **Auto-update edges khi pipeline chạy** — `[0%]`
- 🔹 **Manual annotation (user add custom edge/tag)** — `[0%]`
- 🔹 **Detect orphan nodes (dataset không ai dùng)** — `[0%]`
- 🔹 **Detect cycle / redundant path** — `[0%]`
- 🔹 **Graph version history (snapshot hàng ngày)** — `[0%]`

#### 🔌 2.21.7 Graph API — `[0%]`
- 🔹 **REST API: list nodes/edges, get node detail** — `[0%]`
- 🔹 **GraphQL API: flexible query** — `[0%]`
- 🔹 **Cypher-like query language cho power user** — `[0%]`
- 🔹 **Export subgraph as JSON / GraphML** — `[0%]`
- 🔹 **Webhook: notify khi graph structure thay đổi** — `[0%]`

---

### 💥 2.22 Blast Radius / Impact Analysis (EP-F22) — `[0%]`

Trước khi user sửa schema, đổi công thức metric, xóa cột, hoặc deactivate pipeline → Kaori trace qua Data Knowledge Graph để cảnh báo **mọi downstream artifact** sẽ bị ảnh hưởng. Lấy cảm hứng trực tiếp từ "Blast Radius Detector" của Grapuco cho code.

#### ⚠️ 2.22.1 Pre-change Impact Report — `[0%]`
- 🔹 **Trigger khi user mở edit form (cột/metric/pipeline/dataset)** — `[0%]`
- 🔹 **Dry-run simulate change** — `[0%]`
- 🔹 **List downstream affected: metrics, widgets, dashboards, reports, models** — `[0%]`
- 🔹 **Phân loại impact severity (CRITICAL / HIGH / MEDIUM / LOW)** — `[0%]`
- 🔹 **Count affected users / teams** — `[0%]`
- 🔹 **Hiển thị dạng tree hoặc Sankey** — `[0%]`
- 🔹 **Require approval từ data owner nếu severity CRITICAL** — `[0%]`

#### 🧮 2.22.2 Change Types được support — `[0%]`
- 🔹 **Đổi tên / xóa cột (Silver/Gold layer)** — `[0%]`
- 🔹 **Đổi data type cột** — `[0%]`
- 🔹 **Sửa công thức metric** — `[0%]`
- 🔹 **Xóa dataset** — `[0%]`
- 🔹 **Deactivate pipeline** — `[0%]`
- 🔹 **Thay đổi business rule (Gold)** — `[0%]`
- 🔹 **Archive ML model version** — `[0%]`
- 🔹 **Xóa / đổi schema source file** — `[0%]`

#### 📊 2.22.3 Impact Visualization — `[0%]`
- 🔹 **Radar chart mức độ ảnh hưởng theo category** — `[0%]`
- 🔹 **Tree view downstream artifact** — `[0%]`
- 🔹 **Heat map severity** — `[0%]`
- 🔹 **Diff view before/after (khi đổi công thức)** — `[0%]`
- 🔹 **Inline comment trên graph node bị impact** — `[0%]`

#### 🔔 2.22.4 Change Governance & Audit — `[0%]`
- 🔹 **Log mọi change đề xuất + approved/rejected (audit trail)** — `[0%]`
- 🔹 **Auto-notify downstream owners qua email / Slack** — `[0%]`
- 🔹 **Pending approval queue cho Data Steward role** — `[0%]`
- 🔹 **Rollback change trong 30 ngày** — `[0%]`
- 🔹 **Export change report (cho compliance)** — `[0%]`

#### 🛡 2.22.5 Safe-change Assistants — `[0%]`
- 🔹 **AI đề xuất cách refactor (VD: deprecate cột cũ + thêm cột mới song song 60 ngày)** — `[0%]`
- 🔹 **Auto-generate migration script** — `[0%]`
- 🔹 **Test impact với historical data trước khi apply** — `[0%]`
- 🔹 **Notify user đang mở dashboard bị ảnh hưởng (real-time banner)** — `[0%]`

---

## 🎓 3. P3 — Studio — `[0%]`

### 🔐 3.0 Authentication (P3) — `[0%]`
- 🔹 **Đăng nhập Studio User (Kaori Staff / Enterprise Analyst)** — `[0%]`
- 🔹 **Kích hoạt tài khoản qua email invite (Studio Admin mời)** — `[0%]`
- 🔹 **Quên / Reset mật khẩu** — `[0%]`
- 🔹 **Đăng xuất** — `[0%]`
- 🔹 **Đổi mật khẩu** — `[0%]`
- 🔹 **First Login (force change password)** — `[0%]`
- 🔹 **MFA / 2FA bắt buộc cho Kaori Staff Admin** — `[0%]`
- 🔹 **Session Management (JWT + Refresh)** — `[0%]`
- 🔹 **Rate Limit (5 lần → lock 15 phút)** — `[0%]`

### 🏠 3.1 Studio Home (ST-F01) — `[0%]`
- 🔹 **Xem projects được assign** — `[0%]`
- 🔹 **Activity feed (50 records)** — `[0%]`
- 🔹 **Shortcut tạo project** — `[0%]`
- 🔹 **Shortcut compose report** — `[0%]`
- 🔹 **Role badge hiển thị** — `[0%]`
- 🔹 **Isolation: Analyst chỉ thấy enterprise mình** — `[0%]`

### 📂 3.2 Project List (ST-F02) — `[0%]`
- 🔹 **List projects table** — `[0%]`
- 🔹 **Filter theo enterprise (Kaori Staff)** — `[0%]`
- 🔹 **Filter theo status (ACTIVE/ARCHIVED/DRAFT)** — `[0%]`
- 🔹 **Tạo project mới** — `[0%]`
- 🔹 **Archive project** — `[0%]`
- 🔹 **Auto-assign creator as lead** — `[0%]`

### 📋 3.3 Project Detail (ST-F03) — `[0%]`
- 🔹 **Xem info project** — `[0%]`
- 🔹 **Tab Members (junction AP-1)** — `[0%]`
- 🔹 **Add/remove members** — `[0%]`
- 🔹 **Assign role (LEAD/MEMBER/REVIEWER)** — `[0%]`
- 🔹 **Tab Models** — `[0%]`
- 🔹 **Tab Reports** — `[0%]`
- 🔹 **Tab Datasets (Bronze/Silver/Gold snapshot)** — `[0%]`
- 🔹 **Edit (chỉ lead)** — `[0%]`

### 🤖 3.4 Model Registry & Version (ST-F04) — `[0%]`
- 🔹 **List models** — `[0%]`
- 🔹 **Click → version detail** — `[0%]`
- 🔹 **Xem checksum CHAR(64) AP-6** — `[0%]`
- 🔹 **Xem metrics NUMERIC(5,4) AP-7** — `[0%]`
- 🔹 **Tab Training Log** — `[0%]`
- 🔹 **State machine DRAFT → STAGING → DEPLOYED → ARCHIVED** — `[0%]`
- 🔹 **Promote DEPLOYED (yêu cầu +2% accuracy)** — `[0%]`
- 🔹 **Rollback version** — `[0%]`

### 📉 3.5 Training Log (ST-F05) — `[0%]`
- 🔹 **Chart loss/accuracy by epoch** — `[0%]`
- 🔹 **Compare epochs** — `[0%]`
- 🔹 **Xem hyperparameters** — `[0%]`
- 🔹 **Xem dataset info** — `[0%]`
- 🔹 **Readonly (immutable)** — `[0%]`

### ✍️ 3.6 Report Composer & Delivery (ST-F06) — `[0%]`
- 🔹 **Rich text editor** — `[0%]`
- 🔹 **Attach files** — `[0%]`
- 🔹 **Insert chart/analysis từ Gold layer (dùng Chart Library 2.14)** — `[0%]`
- 🔹 **Chọn enterprise nhận** — `[0%]`
- 🔹 **Draft autosave 30s** — `[0%]`
- 🔹 **Send report** — `[0%]`
- 🔹 **Fan-out delivery** — `[0%]`
- 🔹 **Preview trước khi gửi** — `[0%]`
- 🔹 **Isolation: Analyst chỉ enterprise mình** — `[0%]`

### 🤖 3.7 Custom LLM Prompt Tuning (ST-F07) — `[0%]`
- 🔹 **Tạo prompt template cho ngành/tác vụ** — `[0%]`
- 🔹 **Test prompt với sample data** — `[0%]`
- 🔹 **Version prompt** — `[0%]`
- 🔹 **Share prompt với enterprise** — `[0%]`
- 🔹 **A/B test 2 prompt versions** — `[0%]`

### ⚙️ 3.8 Studio Settings (ST-F08) — `[0%]`
- 🔹 **List all members** — `[0%]`
- 🔹 **Invite new member** — `[0%]`
- 🔹 **Change type KAORI_STAFF / ENTERPRISE_ANALYST** — `[0%]`
- 🔹 **Scope enterprise_id cho Analyst** — `[0%]`
- 🔹 **Deactivate member** — `[0%]`
- 🔹 **Enforce ≥1 KAORI_STAFF admin active** — `[0%]`

---

## 👤 4. P4 — Personal Portal — `[0%]`

### 🔐 4.0 Authentication (P4) — `[0%]`
- 🔹 **Đăng nhập Personal User** — `[0%]`
- 🔹 **Đăng ký tài khoản cá nhân (self-signup email/phone)** — `[0%]`
- 🔹 **Đăng ký qua Google / Facebook / Apple (OAuth)** — `[0%]`
- 🔹 **Xác thực email / SMS OTP khi đăng ký** — `[0%]`
- 🔹 **Quên / Reset mật khẩu** — `[0%]`
- 🔹 **Đăng xuất** — `[0%]`
- 🔹 **Đổi mật khẩu** — `[0%]`
- 🔹 **MFA / 2FA optional** — `[0%]`
- 🔹 **Session Management (JWT + Refresh)** — `[0%]`
- 🔹 **Rate Limit (5 lần → lock 15 phút)** — `[0%]`
- 🔹 **Xóa tài khoản (GDPR-style data erasure)** — `[0%]`

> Ghi chú: P4 là portal DUY NHẤT cho phép tự đăng ký (self-signup).

### 🏠 4.1 Personal Dashboard (PE-F01) — `[0%]`
- 🔹 **KPI goals active** — `[0%]`
- 🔹 **Streak badge (consecutive days)** — `[0%]`
- 🔹 **Stats hôm nay NUMERIC(12,4)** — `[0%]`
- 🔹 **AI suggestions unread panel** — `[0%]`
- 🔹 **Chart 7 ngày (dùng Chart Library 2.14)** — `[0%]`
- 🔹 **Progress overview** — `[0%]`

### 📤 4.2 Data Upload (PE-F02) — `[0%]`
- 🔹 **Chọn type HEALTH / FINANCE / PRODUCTIVITY / GENERIC** — `[0%]`
- 🔹 **Drag-drop upload** — `[0%]`
- 🔹 **Progress bar realtime** — `[0%]`
- 🔹 **Checksum SHA-256 (AP-6)** — `[0%]`
- 🔹 **Virus scan** — `[0%]`
- 🔹 **Status lifecycle PENDING → PROCESSING → READY/ERROR** — `[0%]`

### 📚 4.3 Data Library (PE-F03) — `[0%]`
- 🔹 **List files** — `[0%]`
- 🔹 **Filter type / status** — `[0%]`
- 🔹 **Preview 10 dòng** — `[0%]`
- 🔹 **Soft-delete (giữ 30 ngày) + Restore** — `[0%]`

### 🧙 4.4 Personal Data Pipeline (PE-F04) — `[0%]`
- 🔹 **Wizard 5 bước (Tải → Nhận diện → Làm sạch → Phân tích → Kết quả)** — `[0%]`
- 🔹 **Basic analysis only (nâng cấp để unlock Intermediate/Advanced)** — `[0%]`
- 🔹 **Insights cá nhân hóa** — `[0%]`

### 🎯 4.5 Goals & Plans Hierarchy (PE-F05) — `[0%]`
- 🔹 **Tree view Goal → Plan → Strategy** — `[0%]`
- 🔹 **Tạo Goal (target_value NUMERIC(12,4))** — `[0%]`
- 🔹 **Add Plan dưới Goal** — `[0%]`
- 🔹 **Add Strategy dưới Plan** — `[0%]`
- 🔹 **Drag-drop reorder (persist ngay)** — `[0%]`
- 🔹 **Edit inline** — `[0%]`
- 🔹 **Progress circle auto-compute** — `[0%]`
- 🔹 **Max 10 goals active per user** — `[0%]`

### 🔎 4.6 Goal Detail & Tracking (PE-F06) — `[0%]`
- 🔹 **Target vs progress chart** — `[0%]`
- 🔹 **Plans accordion** — `[0%]`
- 🔹 **Strategy checklist** — `[0%]`
- 🔹 **Edit inline** — `[0%]`
- 🔹 **Archive goal** — `[0%]`

### 📅 4.7 Performance Tracking (PE-F07) — `[0%]`
- 🔹 **Quick-log value + note** — `[0%]`
- 🔹 **measured_value NUMERIC(12,4)** — `[0%]`
- 🔹 **1 log/goal/day (update nếu đã có)** — `[0%]`
- 🔹 **Line chart target vs actual** — `[0%]`
- 🔹 **Calendar heatmap** — `[0%]`
- 🔹 **Partition by (user, month)** — `[0%]`

### 🤖 4.8 AI Suggestions (PE-F08) — `[0%]`
- 🔹 **List suggestions sort relevance DESC** — `[0%]`
- 🔹 **relevance_score NUMERIC(5,4) AP-7** — `[0%]`
- 🔹 **Action Accept / Dismiss / Later** — `[0%]`
- 🔹 **Filter by type** — `[0%]`
- 🔹 **Unread badge** — `[0%]`

### 🎨 4.9 Personal Customization (PE-F09) — `[0%]`
- 🔹 **Avatar upload** — `[0%]`
- 🔹 **Theme sáng/tối** — `[0%]`
- 🔹 **Chọn màu accent yêu thích** — `[0%]`
- 🔹 **Ngôn ngữ (VN/EN)** — `[0%]`

---

## 🔧 5. Shared / System Features — `[0%]`

### 💳 5.1 Unique Billing Engine (SH-F01) — `[0%]`
- 🔹 **Cron daily aggregate** — `[0%]`
- 🔹 **COUNT(DISTINCT customer_external_id) per month** — `[0%]`
- 🔹 **Lưu vào enterprise_monthly_billing** — `[0%]`
- 🔹 **Trigger alert khi >80% quota** — `[0%]`
- 🔹 **Partition by billing_month** — `[0%]`
- 🔹 **Chống gaming split-batch** — `[0%]`

### 🔒 5.2 Multi-tenant Isolation (SH-F02) — `[0%]`
- 🔹 **Middleware extract tenant_id từ JWT** — `[0%]`
- 🔹 **Inject WHERE enterprise_id = X** — `[0%]`
- 🔹 **Deny 403 nếu mismatch** — `[0%]`
- 🔹 **Audit log mọi access denied** — `[0%]`
- 🔹 **Row-level isolation tại API layer** — `[0%]`

### 🔍 5.3 Explainability Layer (SH-F03) — `[0%]`
- 🔹 **Compute SHAP values tại inference** — `[0%]`
- 🔹 **Translate thành top 3 factors tiếng Việt** — `[0%]`
- 🔹 **Business language (không số kỹ thuật)** — `[0%]`
- 🔹 **Lưu top_factors JSONB** — `[0%]`
- 🔹 **API explainability public** — `[0%]`

### 📜 5.4 Audit Log (SH-F04) — `[0%]`
- 🔹 **Async write audit_logs** — `[0%]`
- 🔹 **Include actor_id, action, resource, timestamp, IP** — `[0%]`
- 🔹 **Immutable (no edit/delete)** — `[0%]`
- 🔹 **Partition monthly + Retention 2 năm** — `[0%]`
- 🔹 **Query indexed** — `[0%]`

### 🤖 5.5 Internal LLM Infrastructure — Qwen + vLLM (SH-F05) — `[0%]`

Stack: **Qwen 2.5 series** (Alibaba, Apache 2.0) serving qua **vLLM** engine. Chi tiết: [LLM_Architecture.md](../LLM_Architecture.md).

#### 🦙 5.5.1 vLLM Deployment — `[0%]`
- 🔹 **Docker container vllm/vllm-openai:latest** — `[0%]`
- 🔹 **GPU provisioning (L40S 48GB cho Qwen 14B AWQ)** — `[0%]`
- 🔹 **OpenAI-compatible API endpoint** — `[0%]`
- 🔹 **Health check + readiness probes** — `[0%]`
- 🔹 **Prometheus /metrics scrape** — `[0%]`
- 🔹 **Tensor parallelism (Phase 2: Qwen 32B multi-GPU)** — `[0%]`
- 🔹 **Continuous batching config (--max-num-seqs)** — `[0%]`
- 🔹 **Prefix caching enabled (--enable-prefix-caching)** — `[0%]`
- 🔹 **Chunked prefill (--enable-chunked-prefill)** — `[0%]`

#### 🧠 5.5.2 Qwen Model Variants — `[0%]`
- 🔹 **Qwen 2.5-3B-Instruct-AWQ (dev)** — `[0%]`
- 🔹 **Qwen 2.5-7B-Instruct-AWQ (staging)** — `[0%]`
- 🔹 **Qwen 2.5-14B-Instruct-AWQ (prod Phase 1)** — `[0%]`
- 🔹 **Qwen 2.5-32B-Instruct-AWQ (prod Phase 2)** — `[0%]`
- 🔹 **Qwen 2.5-72B-Instruct-FP8 (prod Phase 3)** — `[0%]`
- 🔹 **Model weights integrity check (checksum AP-6)** — `[0%]`
- 🔹 **HuggingFace Hub download + cache volume** — `[0%]`

#### ⚡ 5.5.3 Inference Optimization — `[0%]`
- 🔹 **Quantization AWQ/GPTQ (60-80% cost reduction)** — `[0%]`
- 🔹 **Prefix cache cho system prompts chung** — `[0%]`
- 🔹 **Response cache Redis TTL 1h (identical prompts)** — `[0%]`
- 🔹 **Structured output (xgrammar/guidance) cho JSON schema** — `[0%]`
- 🔹 **Streaming output (Server-Sent Events)** — `[0%]`
- 🔹 **LoRA multi-adapter (Phase 3: per-industry fine-tune)** — `[0%]`

#### 📊 5.5.4 Inference Logging — `[0%]`
- 🔹 **inference_logs PARTITIONED monthly** — `[0%]`
- 🔹 **Token counting + cost computation** — `[0%]`
- 🔹 **Trace ID propagation (W3C)** — `[0%]`
- 🔹 **Latency tracking (p50/p95/p99, TTFT)** — `[0%]`
- 🔹 **Cache hit rate analytics** — `[0%]`
- 🔹 **Retention 90 ngày → archive S3** — `[0%]`

#### 🎓 5.5.5 Fine-tuning (Phase 3) — `[0%]`
- 🔹 **Collect training data từ inference_logs (opt-in)** — `[0%]`
- 🔹 **LoRA fine-tune pipeline** — `[0%]`
- 🔹 **Evaluation vs baseline (MMLU-vi, business QA)** — `[0%]`
- 🔹 **Staged rollout (5% traffic test)** — `[0%]`

---

### 🔌 5.6 External AI Gateway (SH-F06) — `[0%]`

Wrapper đồng nhất cho OpenAI/Claude/Gemini/Azure. Privacy-aware routing. Chi tiết: [LLM_Architecture.md](../LLM_Architecture.md).

#### 🌐 5.6.1 Provider Integrations — `[0%]`
- 🔹 **OpenAI API (GPT-4o, GPT-4o-mini)** — `[0%]`
- 🔹 **Anthropic Claude API (Haiku, Sonnet, Opus)** — `[0%]`
- 🔹 **Google Gemini API (2-Flash, 2-Pro)** — `[0%]`
- 🔹 **Azure OpenAI Service** — `[0%]`
- 🔹 **Unified OpenAI-compatible interface (qua LiteLLM proxy optional)** — `[0%]`

#### 🔄 5.6.2 Fallback & Reliability — `[0%]`
- 🔹 **Fallback chain khi primary timeout (OpenAI → Claude → Gemini)** — `[0%]`
- 🔹 **Circuit breaker (stop calling bad provider 5 phút)** — `[0%]`
- 🔹 **Retry với exponential backoff (5 lần, 1-30s)** — `[0%]`
- 🔹 **Rate limit handling (respect provider quota)** — `[0%]`

#### 🔐 5.6.3 Privacy & Data Masking — `[0%]`
- 🔹 **PII detection (Guardrails DetectPII) trước khi gọi external** — `[0%]`
- 🔹 **Mask PII (name, email, phone, CCCD VN) in situ** — `[0%]`
- 🔹 **Un-masking response khi trả user (nếu user là owner)** — `[0%]`
- 🔹 **Enterprise privacy toggle (INTERNAL/HYBRID/EXTERNAL)** — `[0%]`
- 🔹 **Per-analysis override (user chọn provider)** — `[0%]`
- 🔹 **Per-user force INTERNAL (trump enterprise default)** — `[0%]`
- 🔹 **Data Processing Agreement (DPA) tracking per provider** — `[0%]`

#### 💵 5.6.4 Cost Tracking — `[0%]`
- 🔹 **Real-time cost per call (USD + VND)** — `[0%]`
- 🔹 **Per-enterprise budget limit** — `[0%]`
- 🔹 **Cost allocation report monthly** — `[0%]`
- 🔹 **Compare cost internal vs external (ROI analysis)** — `[0%]`

---

### 🛡 5.6a Guardrails Validation Layer (SH-F06a) — `[0%]`

Input/Output validation dùng [guardrails-ai/guardrails](https://github.com/guardrails-ai/guardrails). Chi tiết: [LLM_Architecture.md §6](../LLM_Architecture.md).

#### 🚧 5.6a.1 Input Guards (chạy trước LLM call) — `[0%]`
- 🔹 **DetectPII (mask EMAIL/PHONE/PERSON/CCCD_VN/CREDIT_CARD)** — `[0%]`
- 🔹 **PromptInjectionDetector (jailbreak detection)** — `[0%]`
- 🔹 **TopicRestriction (business context only)** — `[0%]`
- 🔹 **ToxicLanguage threshold 0.7** — `[0%]`
- 🔹 **Rate limit per-user per-enterprise (Redis token bucket)** — `[0%]`
- 🔹 **Input length check (< context window limit)** — `[0%]`

#### ✅ 5.6a.2 Output Guards (chạy sau LLM response) — `[0%]`
- 🔹 **ValidJson schema enforcement (Pydantic)** — `[0%]`
- 🔹 **ValidLength (min/max chars)** — `[0%]`
- 🔹 **ToxicLanguage threshold 0.5 (stricter than input)** — `[0%]`
- 🔹 **ProfanityFree check** — `[0%]`
- 🔹 **CompetitorCheck (không mention competitor)** — `[0%]`
- 🔹 **Kaori: TopFactorsMinLength (array ≥3)** — `[0%]`
- 🔹 **Kaori: CitationRequired (citations array ≥1)** — `[0%]`
- 🔹 **Kaori: BusinessLanguage (banned: SHAP/ETL/API calls/tokens)** — `[0%]`
- 🔹 **Kaori: NumericPrecisionCheck (probability [0,1])** — `[0%]`
- 🔹 **Kaori: HallucinationDetector (cross-check with data citations)** — `[0%]`

#### ⚙️ 5.6a.3 On-fail Actions — `[0%]`
- 🔹 **EXCEPTION — block request/response hoàn toàn** — `[0%]`
- 🔹 **REASK — retry LLM với feedback** — `[0%]`
- 🔹 **FIX — auto-correct (mask PII, replace jargon)** — `[0%]`
- 🔹 **NOOP — log only, không block** — `[0%]`

#### 📝 5.6a.4 Violation Logging — `[0%]`
- 🔹 **guardrail_violations PARTITIONED monthly** — `[0%]`
- 🔹 **Dashboard patterns: top violations, policy fail rate** — `[0%]`
- 🔹 **Alert ops khi CRITICAL violation** — `[0%]`
- 🔹 **Retention 180 ngày** — `[0%]`

#### 🔧 5.6a.5 Custom Validators (Kaori-specific) — `[0%]`
- 🔹 **Implement trong app/llm_gateway/guardrails/** — `[0%]`
- 🔹 **Contribute lên Guardrails Hub (Phase 3)** — `[0%]`

---

### 🤝 5.6b Agent Framework (SH-F06b) — Phase 2 `[0%]`

Stack chính: **Microsoft Agent Framework** (successor của AutoGen). AutoGen giữ làm reference. Chi tiết: [LLM_Architecture.md §5](../LLM_Architecture.md).

#### 🤖 5.6b.1 Agent Configs — `[0%]`
- 🔹 **Planner Agent (phân tách task phức tạp)** — `[0%]`
- 🔹 **Retriever Agent (RAG + graph query)** — `[0%]`
- 🔹 **Analyzer Agent (run Basic/Intermediate/Advanced analysis)** — `[0%]`
- 🔹 **Critic Agent (validate output schema + citations)** — `[0%]`
- 🔹 **Explainer Agent (translate en → tiếng Việt business)** — `[0%]`
- 🔹 **Strategy Agent (generate action plan)** — `[0%]`
- 🔹 **BA Agent (ideas → requirement specs)** — `[0%]`

#### 🎬 5.6b.2 Agent Workflows (pre-built) — `[0%]`
- 🔹 **Insight Generation (Planner→Retriever→Analyzer→Explainer→Critic)** — `[0%]`
- 🔹 **Auto DB Design (SchemaAnalyzer→Normalization→Validator→MigrationGen)** — `[0%]`
- 🔹 **Framework Fill (SWOT/6W/2H/Fishbone — multi-step fill each cell)** — `[0%]`
- 🔹 **Report Composition (Draft → Review → Polish agents)** — `[0%]`
- 🔹 **MCP Tool Call (AuthCheck → Retrieve → Mask → Return)** — `[0%]`

#### 💬 5.6b.3 Session Management — `[0%]`
- 🔹 **agent_sessions tracking (RUNNING/SUCCESS/FAILED/CANCELED)** — `[0%]`
- 🔹 **agent_session_messages append-only (compound PK AP-1)** — `[0%]`
- 🔹 **Max iterations limit per agent (default 10)** — `[0%]`
- 🔹 **Memory optional per agent** — `[0%]`
- 🔹 **Cancel running session qua API** — `[0%]`
- 🔹 **Total cost tracking per session** — `[0%]`

#### 🛠 5.6b.4 Tools Available cho Agents — `[0%]`
- 🔹 **fetch_gold_data (query Gold layer views)** — `[0%]`
- 🔹 **rag_query (semantic search knowledge_base_chunks)** — `[0%]`
- 🔹 **run_analysis (trigger analysis_runs)** — `[0%]`
- 🔹 **blast_radius (check impact before change)** — `[0%]`
- 🔹 **generate_chart (từ Chart Library 2.14)** — `[0%]`
- 🔹 **graph_traverse (Knowledge Graph lineage)** — `[0%]`
- 🔹 **mcp_proxy (relay to external MCP servers)** — `[0%]`

#### 🎨 5.6b.5 AutoGen Studio Alternative UI (Phase 3) — `[0%]`
- 🔹 **Visual agent workflow builder** — `[0%]`
- 🔹 **Test agent responses** — `[0%]`
- 🔹 **Deploy custom agents** — `[0%]`

### 🗄 5.7 Medallion Data Warehouse Engine (SH-F07) — `[0%]`
- 🔹 **Bronze layer storage (object storage / S3-compatible)** — `[0%]`
- 🔹 **Silver layer storage (columnar DB)** — `[0%]`
- 🔹 **Gold layer storage (views + materialized views)** — `[0%]`
- 🔹 **Data lineage graph** — `[0%]`
- 🔹 **Incremental load support (Phase 2)** — `[0%]`
- 🔹 **Time travel (query snapshot cũ) — Phase 2** — `[0%]`

### 📈 5.8 Chart Rendering Engine (SH-F08) — `[0%]`
- 🔹 **Backend chart rendering (server-side cho PDF/PPT export)** — `[0%]`
- 🔹 **Chart spec JSON schema (chuẩn hóa) — base cho Section 2.14** — `[0%]`
- 🔹 **Theme engine (brand colors auto-apply)** — `[0%]`
- 🔹 **Cache chart render** — `[0%]`
- 🔹 **Library: Recharts / ECharts / D3 integration** — `[0%]`

### 💎 5.9 ROI Hybrid Billing Engine (SH-F09) — Phase 2 — `[0%]`
- 🔹 **Cron monthly aggregate** — `[0%]`
- 🔹 **0.015 × SUM(revenue_at_risk WHERE is_actioned=true)** — `[0%]`
- 🔹 **Cap 20M/tháng** — `[0%]`
- 🔹 **Chỉ áp dụng ENT MAX opt-in** — `[0%]`
- 🔹 **Yêu cầu ≥3 tháng data** — `[0%]`

### 🔌 5.10 Kaori MCP Server (SH-F10) — `[0%]`

Giống Grapuco expose code graph qua Model Context Protocol, Kaori expose **Data Knowledge Graph + analysis tools** qua MCP. User dùng Claude Desktop, Cursor, ChatGPT, hoặc bất kỳ MCP client nào kết nối trực tiếp đến Kaori → hỏi về data tổ chức từ chính IDE/chat interface quen thuộc.

#### 🌐 5.10.1 MCP Server Core — `[0%]`
- 🔹 **Implement MCP spec (JSON-RPC 2.0 over stdio/HTTP/SSE)** — `[0%]`
- 🔹 **Auth bằng API key per enterprise/user** — `[0%]`
- 🔹 **Rate limit theo gói subscription** — `[0%]`
- 🔹 **Enforce row-level isolation (tenant_id)** — `[0%]`
- 🔹 **Audit log mọi MCP call** — `[0%]`
- 🔹 **Health check + metrics endpoint** — `[0%]`

#### 🛠 5.10.2 MCP Tools (Functions) Exposed — `[0%]`
- 🔹 **Tool: `query_dataset` — truy vấn Bronze/Silver/Gold** — `[0%]`
- 🔹 **Tool: `get_metric` — lấy giá trị metric theo period** — `[0%]`
- 🔹 **Tool: `trace_lineage` — upstream/downstream cho 1 node** — `[0%]`
- 🔹 **Tool: `semantic_search` — tìm dataset/column bằng ngôn ngữ tự nhiên** — `[0%]`
- 🔹 **Tool: `run_analysis` — chạy Basic/Intermediate analysis** — `[0%]`
- 🔹 **Tool: `get_insight` — gọi Insights Engine (What/Why/What-to-do)** — `[0%]`
- 🔹 **Tool: `list_reports` — list reports user có quyền xem** — `[0%]`
- 🔹 **Tool: `get_report` — fetch report content + charts** — `[0%]`
- 🔹 **Tool: `blast_radius` — impact analysis cho 1 node (từ 2.22)** — `[0%]`
- 🔹 **Tool: `list_risks` — lấy risk register** — `[0%]`
- 🔹 **Tool: `generate_chart` — sinh chart từ Chart Library 2.14** — `[0%]`

#### 📚 5.10.3 MCP Resources (Data Exposed) — `[0%]`
- 🔹 **Resource: Data Knowledge Graph subset (filter by role)** — `[0%]`
- 🔹 **Resource: Report library (markdown + metadata)** — `[0%]`
- 🔹 **Resource: Metric catalog (definitions + formula)** — `[0%]`
- 🔹 **Resource: Document knowledge base (RAG corpus)** — `[0%]`
- 🔹 **Resource: Organization branding (logo/color cho auto-style chart)** — `[0%]`

#### 💬 5.10.4 MCP Prompts (Pre-defined Workflows) — `[0%]`
- 🔹 **Prompt: `monthly_review` — sinh báo cáo tháng từ data mới nhất** — `[0%]`
- 🔹 **Prompt: `risk_briefing` — summary rủi ro tuần này** — `[0%]`
- 🔹 **Prompt: `data_health_check` — quality score Bronze/Silver/Gold** — `[0%]`
- 🔹 **Prompt: `onboard_new_dataset` — guide user import + clean dataset mới** — `[0%]`
- 🔹 **Prompt: `explain_metric` — giải thích metric X là gì, tính từ đâu** — `[0%]`

#### 🔐 5.10.5 MCP Security & Privacy — `[0%]`
- 🔹 **OAuth 2.1 flow cho browser-based MCP clients** — `[0%]`
- 🔹 **Scoped API keys (read-only / read-write / admin)** — `[0%]`
- 🔹 **PII masking trước khi trả về (tùy enterprise config)** — `[0%]`
- 🔹 **Whitelist/blacklist tool per user role** — `[0%]`
- 🔹 **Request signing + replay protection** — `[0%]`
- 🔹 **Rotation API key** — `[0%]`

#### 🖥 5.10.6 MCP Client Support & Distribution — `[0%]`
- 🔹 **Official support: Claude Desktop** — `[0%]`
- 🔹 **Official support: Cursor IDE** — `[0%]`
- 🔹 **Official support: Windsurf / Antigravity** — `[0%]`
- 🔹 **Official support: VSCode + Copilot MCP** — `[0%]`
- 🔹 **Web-based MCP client (built-in Kaori portal)** — `[0%]`
- 🔹 **Install wizard + config generator** — `[0%]`
- 🔹 **Troubleshooting dashboard (connection/tool errors)** — `[0%]`

#### 📈 5.10.7 MCP Analytics & Observability — `[0%]`
- 🔹 **Dashboard: top tool calls per enterprise** — `[0%]`
- 🔹 **Dashboard: token usage qua MCP (cross với SH-F05/SH-F06)** — `[0%]`
- 🔹 **Alert: unusual pattern (possible abuse)** — `[0%]`
- 🔹 **Latency tracking per tool** — `[0%]`

---

## 💳 6. Payment & Subscription (Cross-portal) — `[0%]`

### 💰 6.1 Payment Methods — `[0%]`
- 🔹 **Thêm thẻ tín dụng / ghi nợ (Visa/Master/JCB)** — `[0%]`
- 🔹 **Chuyển khoản ngân hàng (VietQR / MBQR)** — `[0%]`
- 🔹 **Ví điện tử (Momo / VNPay / ZaloPay)** — `[0%]`
- 🔹 **Xem phương thức hiện tại** — `[0%]`
- 🔹 **Xóa phương thức** — `[0%]`
- 🔹 **Đặt mặc định** — `[0%]`

### 🧾 6.2 Invoice & Billing — `[0%]`
- 🔹 **Tự động sinh invoice PDF hàng tháng** — `[0%]`
- 🔹 **Gửi invoice qua email** — `[0%]`
- 🔹 **Xem lịch sử hóa đơn** — `[0%]`
- 🔹 **Thanh toán invoice** — `[0%]`
- 🔹 **Xuất báo cáo thuế** — `[0%]`
- 🔹 **Hỗ trợ xuất hóa đơn điện tử Việt Nam (theo Nghị định 123)** — `[0%]`

### 🔁 6.3 Subscription Lifecycle — `[0%]`
- 🔹 **Auto-renewal monthly** — `[0%]`
- 🔹 **Upgrade plan (1-click, data migrate)** — `[0%]`
- 🔹 **Downgrade plan** — `[0%]`
- 🔹 **Pause subscription** — `[0%]`
- 🔹 **Cancel subscription** — `[0%]`
- 🔹 **Refund process** — `[0%]`

---

## 📊 Tóm tắt tiến độ theo Portal

| Portal | Tên | Số feature groups | Sub-actions | Tiến độ |
|--------|-----|-------------------|-------------|---------|
| 🎛 P1 | Platform Manager (8 groups + Auth) | 9 | ~50 | `0%` |
| 🏢 P2 | Enterprise Portal (23 groups + Auth + Authorization, gồm Chart Library + Knowledge Graph + Blast Radius) | 24 | ~620 | `0%` |
| 🎓 P3 | Studio (8 groups + Auth) | 9 | ~55 | `0%` |
| 👤 P4 | Personal Portal (9 groups + Auth) | 10 | ~55 | `0%` |
| 🔧 SH | Shared / System (gồm Chart Rendering + MCP + Qwen vLLM + Guardrails + Agents) | 13 | ~250 | `0%` |
| 💳 PM | Payment & Subscription | 3 | ~20 | `0%` |
| **TỔNG** | | **68** | **~1,055 actions** | **`0%`** |

## 📊 Tóm tắt tiến độ theo Phase

| Phase | Tên | Thời gian | Tiến độ |
|-------|-----|-----------|---------|
| Phase 1 | Data Platform MVP | T1–T4 (4 tháng) | `0%` |
| Phase 2 | Scale & Advanced AI + Knowledge Graph + MCP | T5–T12 (8 tháng) | `0%` |
| Phase 3 | Enterprise-grade & Compliance | T13–T24 (12 tháng) | `0%` |

## 📊 Tóm tắt theo Năng lực Data Platform

| Năng lực | Vị trí trong Feature Tree | Tiến độ |
|----------|--------------------------|---------|
| 🗄 Data Ingestion & Storage (Bronze) | 2.5.1 | `0%` |
| 🧹 Data Cleaning & Standardization (Silver) | 2.5.2 + 2.6.3 | `0%` |
| 📊 Business-ready Modeling (Gold) | 2.5.3 | `0%` |
| 🧙 No-code Pipeline Wizard (5 bước) | 2.6 | `0%` |
| 🔄 Auto Database Design | 2.7 | `0%` |
| 🔬 Multi-tier Analysis (Basic/Intermediate/Advanced) | 2.8 | `0%` |
| 📐 Analysis Frameworks (SWOT/6W2H/Fishbone/MoM) | 2.9 | `0%` |
| 💡 Insights Engine (What/Why/What-to-do) | 2.10 | `0%` |
| ⚠️ Risk Management | 2.11 | `0%` |
| 🎯 Strategy Builder | 2.12 | `0%` |
| 📋 Reports (Auto + Manual + Templates) | 2.13 | `0%` |
| 📈 Chart & Visualization Library (~100 chart types) | 2.14 + 5.8 | `0%` |
| 🕸 Data Knowledge Graph (nodes + edges + lineage) | 2.21 | `0%` |
| 💥 Blast Radius / Impact Analysis | 2.22 | `0%` |
| 🔌 MCP Server (expose graph + tools cho Claude/Cursor/ChatGPT) | 5.10 | `0%` |
| 🤖 LLM Stack — Qwen + vLLM + Agents + Guardrails | 1.8 + 5.5 + 5.6 + 5.6a + 5.6b | `0%` |
| 🛡 Authorization 3-tier (RBAC + ABAC + Hybrid PDP) | 2.0a | `0%` |
| 🏛 Organization Branding | 2.1 | `0%` |

---

## 📝 Ghi chú cập nhật tiến độ

- **Cách cập nhật:** Sửa `[0%]` → tỉ lệ thực tế. Gợi ý quy ước: `[25%]` spec xong, `[50%]` backend xong, `[75%]` frontend + test xong, `[100%]` deploy production.
- **Parent node:** Tiến độ parent = trung bình cộng children (có thể tự tính bằng script).
- **Emoji guide:** 🔹 = leaf feature (action thực hiện được); Emoji category (🎛🏢🎓👤🔧💳) giúp navigate nhanh.

---

## 🎨 Positioning Statement v2.2

**Kaori AI là Data Intelligence Platform cho mọi ngành, với Knowledge Graph + MCP như xương sống.**

Lấy cảm hứng từ **Grapuco** (graph your code, empower your AI), Kaori xây **Data Knowledge Graph** — bản đồ toàn bộ tài sản dữ liệu của tổ chức — và expose qua **MCP Server** để AI client bất kỳ (Claude/Cursor/ChatGPT) có thể truy cập context của tổ chức mà không cần upload data.

Bất kỳ dữ liệu nào khách hàng đưa lên → Kaori sẽ:
1. **Ingest** vào Bronze layer (raw, traceable)
2. **Clean & Standardize** sang Silver layer (no-code wizard)
3. **Model thành Gold layer** business-ready (views, star schema)
4. **Auto-design DB schema + workflow** tối ưu cho lần upload sau
5. **Build Data Knowledge Graph** (nodes + edges + lineage) — xương sống của Kaori
6. **Phân tích 3 cấp** (Basic / Intermediate / Advanced) với LLM nội bộ HOẶC external AI tùy privacy preference
7. **Áp dụng frameworks chuẩn** (SWOT / 6W2H / Fishbone / MoM)
8. **Visualize bằng ~100 loại biểu đồ** trong Chart Library với brand tùy chỉnh
9. **Trả lời 3 câu hỏi cốt lõi:** Chuyện gì đang xảy ra · Tại sao xảy ra · Nên làm gì
10. **Blast Radius cảnh báo** downstream impact trước khi sửa schema/công thức
11. **Quản lý rủi ro + lên chiến lược** dựa trên insights
12. **Sinh báo cáo tự động** hoặc **user tự build report** với branding tổ chức
13. **Expose qua MCP Server** cho Claude/Cursor/ChatGPT truy cập trực tiếp — AI coding/chat client của user trở nên "có bản đồ" data tổ chức

---

*Tạo bởi Business Analyst Team · Based on FDD v1.0 + Grapuco-inspired Knowledge Graph & MCP · 2026-04-19 · v2.2*
