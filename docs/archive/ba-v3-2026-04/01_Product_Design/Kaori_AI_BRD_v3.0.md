# KAORI AI PLATFORM
## Business Requirements Document (BRD) — Version 3.0

> **Phát hiện rủi ro · Bảo vệ doanh thu · Ra quyết định bằng dữ liệu**
>
> Dành cho: Khách hàng tiềm năng & Team nội bộ
> Version: 3.0 · Ngày: 2026-04-21 · Trạng thái: Active
>
> **⚠ Lưu ý quan trọng về phiên bản:** BRD v3.0 này được viết lại hoàn toàn để đồng bộ với Feature Tree v2.5 (Excel). Feature Tree là **nguồn sự thật duy nhất (Single Source of Truth)**. Mọi mâu thuẫn giữa tài liệu này và Feature Tree phải được giải quyết theo Feature Tree.

---

## Thay đổi từ v2.0 → v3.0

| # | Nội dung thay đổi | Lý do |
|---|-------------------|-------|
| 1 | Đổi tên sản phẩm: KISE AI → **KAORI AI** | Rebranding đã hoàn tất. Mọi tài liệu phải dùng tên KAORI AI. |
| 2 | Mở rộng tầm nhìn: Churn-only → **Data Intelligence Platform** | Sản phẩm đã phát triển vượt bài toán churn ban đầu. |
| 3 | Bổ sung 20+ module còn thiếu trong BRD v2 | Feature Tree đã mở rộng đáng kể so với BRD cũ. |
| 4 | Sửa Phase: AI Agent System **Ph2 → Ph3** | BRD v2 để sai; Feature Tree gốc là Ph3. |
| 5 | Thêm 7 tính năng bị thiếu hoàn toàn | is_actioned, Sales Forecast, LTV, Inventory Opt, North Star Engine, Feedback Loop, HR Vertical |
| 6 | Thêm toàn bộ Payment & Subscription UI | BRD v2 không có UI payment flow |
| 7 | Thêm MCP Server như product surface Ph2 | 44-leaf module không có BRD backing |
| 8 | Thêm SOC2/GDPR compliance group Ph3 | Phải có BRD để track & assign engineering |

---

## I. Tóm tắt điều hành (Executive Summary)

**Kaori AI Platform** là nền tảng SaaS B2B dùng AI để chuyển đổi dữ liệu thô thành quyết định kinh doanh có thể hành động ngay, dành cho doanh nghiệp vừa và nhỏ (SME) tại Việt Nam.

**Tầm nhìn cốt lõi:** Mọi doanh nghiệp đều có thể tận dụng AI để hiểu dữ liệu của mình — không cần data engineer, không cần kiến thức kỹ thuật — và đưa ra quyết định kinh doanh được hỗ trợ bởi bằng chứng trong một buổi làm việc.

**Từ Upload đến Insight trong 5 bước:** Tải dữ liệu → Nhận diện schema → Làm sạch no-code → Phân tích đa cấp → Insight có thể hành động (What · Why · What-to-do).

**Khác biệt cốt lõi:**
1. **No-code Pipeline Wizard** dẫn dắt người dùng từ dữ liệu thô đến insight AI trong 1 buổi
2. **Explainability bắt buộc** — mọi dự đoán AI đều đi kèm ≥3 nhân tố giải thích bằng ngôn ngữ kinh doanh tiếng Việt
3. **Privacy-first LLM** — Qwen nội bộ mặc định, external AI là opt-in có xác nhận
4. **ROI-Hybrid Billing** — doanh nghiệp trả tiền cho "khách được phát hiện rủi ro", không phải API call
5. **MCP Integration** — kết nối Knowledge Graph với Claude/Cursor/ChatGPT qua JSON-RPC 2.0
6. **Data Knowledge Graph** — toàn bộ asset data (dataset, metric, model, insight, report) được liên kết và truy vết

**Bài toán thực tế:** 60-80% SME Việt Nam có dữ liệu bán hàng nhưng không chuẩn, không có đội data nội bộ → không thể tận dụng AI. Kaori AI giải quyết điều đó.

---

## II. Thị trường, Người dùng & Mô hình định giá

### II.1 Market Sizing (Vietnam)

| Segment | Ước tính | Revenue tiềm năng (MRR) | Ghi chú |
|---------|----------|-------------------------|---------|
| TAM | ~800,000 SME bán lẻ | — | Toàn bộ SME bán lẻ VN, doanh thu 5–500 tỷ VND/năm |
| SAM | ~80,000 SME (10%) | ~160 tỷ VND/tháng | SME đã có phần mềm quản lý (ERP/POS/CRM), có dữ liệu cơ bản |
| SOM | ~500 khách (1%) | ~1 tỷ VND/tháng | SME tại HN + HCM, có team marketing/data, sẵn sàng thử AI |
| Phase 1 Target | 5 pilot customers | 10–40M VND MRR | Chứng minh 30-day ROI |

### II.2 Mô hình định giá — ROI-Hybrid Pricing (v2)

**Nguyên tắc:** Người dùng trả tiền cho "khách được phát hiện rủi ro" — không phải API calls hay rows_output. Price floor đảm bảo margin không giảm quá sâu khi scale.

**Billing logic (rule bất biến):**
```
unique_customers_billed = COUNT(DISTINCT customer_external_id)
    PER enterprise PER billing_month
    STORED IN enterprise_monthly_billing
```
→ Không tính rows_output (dễ bị gaming). Refresh cùng 1,000 khách unique vẫn tính 1,000.

| Plan | Tên | VND/tháng | Users | Models | Kh/tháng | Floor giá/kh | Overage |
|------|-----|-----------|-------|--------|----------|--------------|---------|
| PILOT | Dùng thử 30 ngày | 1,000,000 đ | 3 | 2 | 500 max | 2,000 đ/kh | Không. Hết quota → upgrade |
| ENT BASIC | DN Cơ bản | 2,000,000 đ | 5 | 5 | 1,000 | 2,000 đ/kh | +500,000đ per 1,000 kh thêm |
| ENT MID | DN Trung cấp | 5,000,000 đ | 20 | 15 | 4,000 | 1,250 đ/kh | +400,000đ per 1,000 kh thêm |
| ENT MAX | DN Tối đa | 8,000,000 đ | Unlimited | Unlimited | 10,000 | 800 đ/kh | +250,000đ per 1,000 kh thêm |
| ENT ROI | ROI Hybrid (Ph2 add-on) | 8M + 1.5% revenue saved | Unlimited | Unlimited | 10,000+ | Biến động | Cap 20M/tháng. Điều kiện: ENT MAX + ≥3 tháng data |

**ROI Hybrid narrative (Phase 2):** "Tôi trả 15M extra nhưng bảo vệ được 1 tỷ doanh thu → ROI = 66x"

**North Star Metric:**
```
SUM(revenue_at_risk WHERE churn_risk_label = 'HIGH' AND is_actioned = true)
```
Đây là KPI duy nhất kết nối giá trị Kaori AI với kết quả kinh doanh thực tế. Khi số này tăng tháng sau so với tháng trước → proof of value mạnh nhất → churn thấp, upsell cao.

### II.3 User Personas

| Persona | Chức danh | Pain Point | Goal với Kaori AI | Success Metric |
|---------|-----------|-----------|-------------------|----------------|
| Enterprise Manager | Giám đốc Marketing / CMO / CEO SME | Không biết bao nhiêu khách sắp rời. Report mất 2 tuần. Không có budget thuê data engineer. | Xem dashboard AI. Biết Revenue at risk mỗi tuần. Quyết định retention campaign nhanh hơn. | Login ≥3 lần/tuần. ≥1 retention action từ churn insights. |
| Enterprise Analyst | Marketing Executive / Data Analyst | Data bẩn. Không biết Python/SQL. Boss muốn AI nhưng không biết bắt đầu từ đâu. | Chạy pipeline không cần code. Tự làm clean data. Xem insights. | Chạy pipeline thành công ≥1 lần. Tạo segment khách hàng đầu tiên. |
| Kaori AI Analyst (Studio) | Data Scientist / ML Engineer (Kaori nội bộ) | Mỗi client có data format khác nhau. Khó scale custom model. Cần giải thích AI đơn giản cho SME. | Dùng Studio build model cho enterprise. Gửi báo cáo. Không phải dạy client IT. | Build & deploy model cho ≥3 enterprises trong 1 sprint. |
| Platform Admin | Kaori AI CTO / Tech Lead | Monitor toàn bộ platform. Biết enterprise nào gần vượt quota. Billing accurate. | PM portal: tạo workspace, sinh key, monitor unique_customers_billed, alert vượt quota. | 0 billing error. Onboard new enterprise ≤30 phút. |
| Personal User | Individual — Freelancer / Người đi làm | Không có tools tốt để track sức khỏe, tài chính cá nhân và productivity cùng lúc. | Upload data cá nhân, track goals, nhận AI suggestions. | Login ≥4 lần/tuần. 1 goal completed với AI support. |

---

## III. Feature Catalog — Full Platform

> Tổ chức theo 6 Portal/Segment, 67 module nhóm, 986 leaf features (xem Feature Tree v2.5 để có full leaf list kèm route).
>
> **Quy ước phase:** Ph1 = MVP (Retail, T1–T4) · Ph2 = Scale & Expand (T5–T12) · Ph3 = Full Platform (T13–T24)
>
> **Quy ước priority:** P0 = Blocking/MVP · P1 = Required Phase · P2 = Important · P3 = Nice-to-have

---

### 🎛 PORTAL 1 — PLATFORM MANAGER (`/p1`)

> Back-office dành cho đội Kaori AI nội bộ. Không có self-signup. Quản lý toàn bộ workspace khách hàng, billing, health, LLM, và conversion pipeline.

#### PM-Auth — Authentication P1 | Ph1 | P0
**Mục đích:** Xác thực SUPER_ADMIN/ADMIN/SUPPORT với bảo mật tầng cao nhất — MFA bắt buộc cho SUPER_ADMIN, rate limit, IP whitelist.

**Capabilities chính:**
- Đăng nhập/đăng xuất với JWT 1h + Refresh 30d
- Quên/reset mật khẩu qua email (HMAC-signed link TTL 1h)
- MFA bắt buộc TOTP cho SUPER_ADMIN (Google Authenticator + backup codes)
- Rate limit: 5 lần thất bại → lock 15 phút (Redis sliding-window per IP+email)
- Session management: danh sách phiên active + revoke từng phiên
- Force logout all sessions (SUPER_ADMIN cho admin bất kỳ)
- IP Whitelist tùy chọn (CIDR range)

**Business rule:** SUPER_ADMIN không thể đăng nhập nếu chưa bật MFA.

---

#### PM-F01 — Quản lý Workspace | Ph1 | P0
**Mục đích:** Tạo và quản lý workspace cho từng doanh nghiệp khách hàng — mỗi workspace là 1 tenant độc lập với schema riêng trong PostgreSQL.

**Capabilities chính:**
- CRUD workspace: tạo mới (tên, plan, industry, khởi tạo schema tenant), sửa (plan, notes), xem chi tiết (info + quota usage + recent activity)
- Activate / Deactivate (soft disable: block login nhưng giữ data, có thể reactivate)
- Filter theo status + plan, search full-text (GIN trigram)
- Export danh sách CSV/Excel theo filter hiện tại

**Business rule:** Deactivate workspace không xóa data. Reactivate phải được ADMIN+.

---

#### PM-F02 — Quản lý Private Key | Ph1 | P0
**Mục đích:** Sinh và quản lý khóa onboarding KAORI-XXXX-XXXX-XXXX dùng cho enterprise self-service activation. Bảo mật theo chuẩn AP-6 (hash SHA-256, không lưu plaintext).

**Capabilities chính:**
- Generate key 16 ký tự (KAORI-XXXX-XXXX-XXXX), lưu hash SHA-256 trong DB, hiển thị plaintext 1 lần duy nhất qua modal
- Copy to clipboard (modal show-once)
- Revoke key (revoked=true, từ chối mọi onboarding dùng key này)
- Xem lịch sử sử dụng (used_at, used_by_ip)

**Security rule (AP-6):** Không bao giờ lưu plaintext key trong DB. Nếu admin mất key, phải revoke và generate mới.

---

#### PM-F03 — Quản lý Platform Admin | Ph1 | P0
**Mục đích:** Onboard và manage đội Kaori AI nội bộ với phân quyền 3 tầng (SUPER_ADMIN / ADMIN / SUPPORT).

**Capabilities chính:**
- Invite admin qua email (link kích hoạt TTL 72h)
- Gán / đổi role (SUPER_ADMIN / ADMIN / SUPPORT) với diff permissions
- Deactivate, Reset password, Force logout từng admin
- Enforce MFA bắt buộc cho SUPER_ADMIN (policy-level, không thể tắt)

**Business rule:** Không thể deactivate admin cuối cùng có role SUPER_ADMIN.

---

#### PM-F04 — Billing Monitor | Ph1 | P0
**Mục đích:** Giám sát doanh thu và quota theo workspace theo thời gian thực — đảm bảo billing chính xác và phát hiện enterprise sắp vượt quota.

**Capabilities chính:**
- Dashboard tổng quan billing theo tháng (MRR, breakdown plan, trend 12 tháng)
- Drill-down theo enterprise: invoice lịch sử + quota usage
- Xem quota usage % (gauge dashboard theo enterprise)
- **Aggregate DISTINCT customer_external_id** — pipeline count duy nhất để tính unit billing (chống gaming bằng split-batch)
- Alert tự động khi enterprise >80% quota (email Sales + in-app)
- Tính overage cost tự động (cron: usage − quota × unit_price)
- Export báo cáo CSV/Excel cho accounting team

**Business rule (Fix 5):** Billing unit = `unique_customers_billed` — không phải rows_output. Cron tổng hợp cuối tháng ghi vào `enterprise_monthly_billing`.

---

#### PM-F05 — Pilot Conversion Tracking | Ph1 | P0
**Mục đích:** Theo dõi tỉ lệ chuyển đổi Pilot → Enterprise — KPI quan trọng nhất Phase 1 (target ≥60%).

**Capabilities chính:**
- Tổng quan conversion rate (KPI card % Pilot→ENT overall)
- Drill-down theo tháng (bar chart conversion theo cohort tháng)
- Pipeline view 3 giai đoạn: Prospect → Pilot → ENT (funnel kanban)
- Filter theo ngành (RETAIL/FINANCE/LOGISTICS/...)
- **Auto-trigger D25:** cron ngày 25 gửi email nhắc sắp hết pilot
- **Auto-trigger D30:** cron ngày 30 hiển thị modal upgrade trong app
- 1-click upgrade flow: gắn payment + chuyển plan, migrate data seamless

**Business rule (Fix 4):** D25 reminder và D30 upgrade prompt là bắt buộc trong flow pilot. 1-click upgrade không được gây mất data.

---

#### PM-F06 — Platform Health Dashboard | Ph1 | P0
**Mục đích:** Visibility realtime toàn bộ platform — KPI, trends, alerts, quick-link đến workspace có vấn đề.

**Capabilities chính:**
- KPI cards headline: Workspace active, MRR, Customers billed
- Multi-line chart 30 ngày (new workspace + revenue trend)
- Alert widget real-time (WebSocket stream critical alerts)
- Quick link từ alert → workspace detail
- Auto-refresh 5 phút (toggle pause)

---

#### PM-F07 — Cấu hình Subscription Plans | Ph1 | P1
**Mục đích:** CRUD các subscription plan (giá, quota, tính năng) theo chuẩn AP-8 soft update — không overwrite record cũ, không ảnh hưởng khách đang dùng plan hiện tại.

**Capabilities chính:**
- Xem danh sách plans (tên, giá VND+USD, quota, status)
- Sửa giá plan: tạo version mới thay vì overwrite (AP-8)
- Sửa quota (customers_per_month): tách slider, auto apply version mới
- Deactivate plan cũ (soft): ẩn khỏi upgrade UI, khách legacy vẫn active
- Tạo plan mới: wizard nhập tên, giá, quota, features

**Business rule (AP-8 soft update):** Mỗi lần sửa plan tạo version mới. Khách đang dùng plan cũ không bị ảnh hưởng cho đến kỳ gia hạn tiếp theo.

---

#### PM-F08 — LLM & AI Provider Management | Ph1 | P1
**Mục đích:** Quản lý toàn bộ LLM stack — Qwen nội bộ (vLLM) + external providers (OpenAI/Claude/Gemini/Azure) — bao gồm model catalog, API key, token quota, privacy policy, và prompt templates.

**Sub-modules:**

**PM-F08.1 Provider & Model Catalog** — Catalog provider & model + pricing + trạng thái. Deploy version mới qua YAML config. Model checksum SHA-256 (AP-6) verify weights integrity. Model status machine: AVAILABLE/DEPRECATED/MAINTENANCE.

**PM-F08.2 External AI API Key Management** — AES-GCM encrypted storage (không bao giờ decrypt tại frontend). Hỗ trợ: OpenAI, Anthropic (Claude), Google Gemini, Azure OpenAI. Key rotation quarterly (schedule reminder 90 ngày). Test connection trước khi enable. Per-enterprise key override (enterprise dùng API key của họ → cost về ví họ).

**PM-F08.3 Token Quota & Cost Monitor** — Config `max_llm_tokens_per_month` per plan. Cost tracking real-time (Prometheus + Grafana embed). Daily aggregation → `token_usage_daily`. Alert >80% token quota. Cost breakdown: provider × model × enterprise. Monthly feed vào `enterprise_monthly_billing.llm_tokens_used`.

**PM-F08.4 Privacy Mode Default** — Default `INTERNAL_ONLY` cho all new enterprises. Platform Admin toggle global default (INTERNAL/HYBRID/EXTERNAL). Enterprise Manager override per-analysis. User-level force INTERNAL_ONLY (trumps enterprise config). Audit log mọi privacy decision.

**PM-F08.5 Prompt Template Management** — Catalog template (scope GLOBAL hoặc ENTERPRISE_ID). Versioned append-only. Rollback = tạo version mới copy từ version cũ. Similarity search (pgvector ANN). **Phase 2:** Visual prompt editor + A/B testing (`prompt_ab_experiments`).

**Business rule:** Default privacy = INTERNAL_ONLY. External AI chỉ được dùng khi user xác nhận opt-in rõ ràng.

---

### 🏢 PORTAL 2 — ENTERPRISE PORTAL (`/p2`)

> Portal chính cho doanh nghiệp. Flow cốt lõi: Ingest → Medallion → Pipeline Wizard → Multi-tier Analysis → Frameworks → Insights Engine → Knowledge Graph → Reports. Phân quyền 3 tầng RBAC/ABAC/Hybrid.

#### P2-Auth — Authentication P2 | Ph1 | P0
**Mục đích:** Enterprise User đăng nhập qua invite hoặc private key activation.

**Capabilities chính:**
- Đăng nhập (email + password + remember me, JWT + refresh)
- Kích hoạt tài khoản qua email invite (set password lần đầu)
- Quên/reset mật khẩu (HMAC-signed link TTL 1h)
- Đăng xuất (revoke refresh + clear cookie)
- Đổi mật khẩu (policy: min 10 ký tự + ký tự đặc biệt)
- First Login: force change password cho invited user
- MFA/2FA optional (user tự bật TOTP; manager có thể enforce theo org policy)
- Session management (list phiên + revoke từng phiên)
- Rate limit: 5 lần thất bại → lock 15 phút
- **Phase 2:** SSO OAuth (Google/Microsoft) — link account theo email domain

---

#### EP-F00a — Authorization: RBAC + ABAC + Hybrid PDP | Ph1 (RBAC) / Ph2 (ABAC) / Ph3 (Delegated) | P0
**Mục đích:** Hệ thống phân quyền 3 tầng bảo vệ toàn bộ platform — cross-portal P1/P2/P3/P4.

**Sub-modules:**

**EP-F00a.1 RBAC (Phase 1):** Catalog ~80 atomic permissions (resource:action). 10 system roles cố định không xóa được (SUPER_ADMIN, MANAGER, ANALYST, VIEWER, ...). Junction tables AP-1 (role_permissions, user_role_assignments). Assign/revoke/expiry role per user. Multi-role per user (union permissions). Min 1 MANAGER active per enterprise (DB trigger). Cache Redis 15 phút, invalidate qua Kafka event.

**EP-F00a.2 Custom Roles per Enterprise (Phase 2):** Manager tự tạo custom role từ permission catalog. Clone existing role. Limit: 20 custom roles/ENT BASIC, unlimited ENT MAX. Warning khi role >50 permissions.

**EP-F00a.3 ABAC (Phase 2):** Policy DSL + compiled JSON AST. Attribute sources: SUBJECT (user attributes)/RESOURCE (confidentiality, tags)/ACTION/ENVIRONMENT (time, IP, device). Combining algorithm: DENY_OVERRIDES (default). Built-in policies: cross-tenant deny (priority 1000), pilot expiry block, PII masking external AI, business-hours override.

**EP-F00a.4 Hybrid PDP Engine:** Java Spring Boot service. Step 1: RBAC gate (~1ms Redis cache). Step 2: ABAC eval (policies + AST). Fail-secure: DENY khi PDP timeout/error. SLO: p99 <5ms RBAC-only, p99 <20ms Hybrid (≤3 policies), p99 <50ms Hybrid (>3 policies — alert nếu vượt). Async decision log → Kafka → audit sink.

**EP-F00a.5 Policy Builder UI (Phase 2):** Visual rule builder drag-drop. DSL editor (Monaco + Tree-sitter grammar). Policy simulation với sample subject/resource. Version history + rollback. Policy impact analysis (dry-run). 10 pre-built template policies.

**EP-F00a.6 Delegated Permissions (Phase 3):** User A ủy quyền tạm User B (max 30d TTL, không recursive, reason bắt buộc). Revoke anytime. Audit log đầy đủ.

**EP-F00a.7 Authorization Decision Audit:** Bảng `authorization_decisions` PARTITIONED monthly. Log mọi ALLOW/DENY với reason + attributes snapshot. Retention 90 ngày. DENY dashboard. "Why was I denied?" explainability cho user. Sampled logging khi volume cao (10% ALLOW + 100% DENY).

**EP-F00a.8 Compliance & Reporting:** Role matrix report (user × permission, export PDF/XLSX). Permission drift detection. Privilege creep analysis. Export permission audit PDF (cho SOC 2). Policy coverage report.

**Business rule:** Mọi API endpoint phải đi qua PDP middleware. Fail-secure = DENY.

---

#### EP-F00 — Organization Branding & Customization | Ph1 | P1
**Mục đích:** Mỗi enterprise tự tuỳ chỉnh thương hiệu — tên, logo, màu sắc, theme — áp dụng nhất quán lên toàn bộ portal, email, PDF reports, và charts.

**Capabilities chính:**
- Đặt tên tổ chức + upload logo (resize + S3 + CDN)
- Chọn màu thương hiệu (primary/secondary/accent + preview realtime)
- Chọn theme sáng/tối (lưu per org)
- **Phase 2:** Custom subdomain (CNAME + Let's Encrypt auto-cert)
- Custom email template branding (MJML template với logo + màu)
- Custom PDF report header branding (logo + tên org trong header/footer)

---

#### EP-F01 — Onboarding + Pilot Flow | Ph1 | P0
**Mục đích:** Flow activation end-to-end từ lúc enterprise nhận private key đến khi sử dụng đầy đủ — bao gồm pilot 30 ngày và upgrade seamless.

**Capabilities chính:**
- Nhập private key (KAORI-XXXX-XXXX-XXXX): auto-format, validate hash, rate limit 5 lần/phút
- Điền thông tin công ty (tên, industry, timezone IANA)
- Upload logo công ty (2MB max, auto crop square)
- Chọn industry: quyết định dashboard template mặc định
- Mời thành viên đầu tiên (bulk CSV hoặc form; có thể skip)
- **Pilot D25 notification:** banner countdown + email nhắc 5 ngày cuối
- **Pilot D30 upgrade prompt:** modal CTA upgrade (blocking)
- **1-click upgrade:** gắn payment + đổi plan, data giữ nguyên, seamless migration

---

#### EP-F02 — Enterprise Dashboard | Ph1 | P0
**Mục đích:** Trang chủ tổng quan cho Manager/Operator — KPI, quota, alert, quick actions — customizable theo ngành và user.

**Capabilities chính:**
- Widget KPI chính tự động theo ngành (retail: churn %, revenue at risk, HIGH risk count)
- **Widget "Doanh thu đang được bảo vệ"** — tổng `revenue_at_risk` đang được AI mitigate
- Widget AI decisions today + quota gauge ("X/Y khách được phát hiện")
- Alert list real-time (WebSocket stream)
- Quick link → Data Pipeline Wizard (1-click đến workflow chính)
- Auto-refresh 60 giây
- Mobile responsive (tablet ≥768px)
- Customize layout widget (drag-drop reorder + resize, lưu per user)

---

#### EP-F03 — User & Role Management | Ph1 | P1
**Mục đích:** CRUD thành viên enterprise, phân quyền role, enforce tính liên tục quản lý (min 1 MANAGER).

**Capabilities chính:**
- Danh sách members (search + filter)
- Mời member qua email (bulk invite, token activate)
- Multi-role per user (AP-5 compound PK)
- Gán role: MANAGER / OPERATOR / ANALYST / VIEWER
- Deactivate, resend invite, đổi role (audit log)
- **Guardrail:** Deny deactivate manager cuối cùng

---

#### EP-F04/05/06 — Data Architecture Medallion (Bronze/Silver/Gold) | Ph1 | P0
**Mục đích:** Kiến trúc lưu trữ dữ liệu 3 lớp — đảm bảo data quality tăng dần và lineage đầy đủ từ raw đến business-ready.

**Bronze Layer (raw, as-is):**
- Ingestion từ file (CSV/Excel/JSON/Parquet) hoặc connector (MySQL/Postgres/HubSpot/Salesforce)
- **Phase 2:** Streaming ingestion (webhook/Kafka realtime)
- Lưu raw không transformation, truncate-insert load (Phase 1)
- Gắn metadata source (source_name, ingested_at, file_name)
- Data lineage tracking, rollback ingestion (restore previous raw snapshot)
- Retention 90 ngày

**Silver Layer (cleaned, validated):**
- Transformation rules từ Pipeline Wizard (cleaning step)
- Validation và schema enforcement
- Quality score NUMERIC(5,4) per column, null_rate
- Partitioned by enterprise + ingestion_month
- **Phase 2:** Incremental load (CDC-based)

**Gold Layer (business-ready views):**
- Business metric views + materialized views
- Aggregation rules business-defined (không raw SQL)
- Auto-populate từ Pipeline Wizard Step 5
- Data lineage từ Gold → Silver → Bronze đầy đủ

---

#### EP-F06 — Data Pipeline Wizard — 5 Bước No-code | Ph1 | P0
**Mục đích:** Wizard hướng dẫn end-to-end từ upload đến output không cần kỹ năng kỹ thuật — đây là tính năng cốt lõi nhất của Kaori AI.

**5 bước của wizard:**

**Bước 1 — Upload & Import:**
- Upload file (CSV/Excel/JSON) — drag-drop, multi-file, progress bar, virus scan (ClamAV)
- Kết nối data source (CRM/POS/ERP connector catalog)
- Chọn Retail template hoặc template ngành
- Checksum SHA-256 (AP-6) sau upload
- Messaging: *"Bạn sắp phát hiện khách có nguy cơ rời bỏ trong bộ dữ liệu này."*

**Bước 2 — Schema Detection & Column Mapping:**
- AI tự động phát hiện schema (column name, data type, null_rate, quality_score NUMERIC(5,4))
- User map cột bắt buộc (customer_id, transaction_date, amount)
- Validate encoding (charset-normalizer auto-detect)
- Missing required columns → guided error với suggestion

**Bước 3 — No-code Data Cleaning:**
- AI gợi ý cleaning rules (remove duplicate, fill null, standardize format)
- User bật/tắt từng rule
- Preview Before/After với sample 10 dòng
- **`step_log` append-only** — mọi cleaning action ghi lại, không thể xóa (audit trail)
- Cleaning output → Silver layer

**Bước 4 — Analysis Selection:**
- Chọn loại phân tích (xem Section EP-F08)
- Chọn scope (single dataset, multi, time-window...)
- Privacy toggle: internal LLM vs external AI (opt-in với xác nhận)
- Churn Prediction + Customer Segmentation là default cho Retail template

**Bước 5 — Results & Output:**
- **Churn Prediction output:** `churn_probability NUMERIC(5,4)`, `risk_label` (HIGH/MEDIUM/LOW), `revenue_at_risk NUMERIC(12,2)`, `top_factors` ≥3 (tiếng Việt business language), `recommended_action`
- Widget *"X triệu doanh thu đang có nguy cơ mất"*
- **Customer Segmentation output:** VIP / At Risk / Dormant / New với actionable labels
- Recommended actions list
- Export PDF (branding org) / CSV / Excel / chart PNG/SVG
- Share link (scoped access control)
- Save analysis as template

**Phase 2 — Pipeline Scheduling:**
- Auto-chạy weekly/monthly
- Tracking `unique_customers_billed` mỗi run
- Action trigger khi có kết quả mới

**Business rule:** Mọi output phải có `top_factors` ≥3 bằng tiếng Việt business language. Black-box output không được phép.

---

#### EP-F07 — Auto Database Design (Sau Pipeline) | Ph1 | P1
**Mục đích:** Sau khi wizard chạy, AI phân tích pattern data → đề xuất schema tối ưu → auto-generate DDL, ERD, form nhập liệu, migration scripts.

**Capabilities chính:**
- Phân tích pattern từ pipeline history
- Đề xuất schema chuẩn hóa 3NF hoặc star schema tùy use case
- Auto-generate CREATE TABLE scripts (Postgres/MySQL dialects)
- Auto-generate index đề xuất (based on query pattern)
- Auto-generate ERD (Mermaid/D3 render)
- Đề xuất workflow + form nhập liệu (form structure + validation rules)
- Tạo data entry form tự động từ schema (React form auto-gen)
- Save workflow template
- Khi upload data theo template → auto-classify Bronze/Silver/Gold
- Version control schema (migration style Flyway/Liquibase)
- Đánh giá data quality improvement qua thời gian (line chart quality_score)

---

#### EP-F08 — Multi-tier Data Analysis | Ph1 | P0
**Mục đích:** Ba cấp độ phân tích với scope linh hoạt — từ thống kê cơ bản đến ML và external AI.

**Basic Analysis (Ph1, P0):**
- Descriptive statistics (mean, median, mode, std, range)
- Data distribution (histogram, box plot)
- Frequency count / proportion
- Top N / Bottom N
- Missing data analysis
- Correlation matrix (Pearson/Spearman)
- Time-series trend (line chart)
- Category breakdown (pie/bar)

**Intermediate Analysis (Ph1, P1):**
- Segmentation (K-means, hierarchical clustering)
- Cohort analysis (retention heatmap)
- Funnel analysis (conversion step-by-step)
- RFM analysis (Recency/Frequency/Monetary)
- A/B test statistics (Welch t-test, chi-square)
- Hypothesis testing wizard
- Regression (linear/logistic OLS)
- Forecasting (ARIMA, Prophet)
- MoM / YoY comparison

**Advanced Analysis (Ph1 P1 core / Ph2 P1 expanded):**
- ML models: XGBoost, Random Forest, Neural Network
- **Phase 2:** Deep Learning (CNN/RNN)
- NLP text analytics (sentiment, topic modeling LDA)
- Anomaly detection (Isolation Forest, autoencoder)
- Causal inference (DoWhy/CausalPy uplift)
- Recommendation systems (collaborative/content-based)
- Survival analysis / churn lifetime (Kaplan-Meier, Cox)
- **Phase 2:** Network/graph analysis
- Call external AI API (opt-in với privacy toggle)

**Sales Forecast (Phase 2, P1):**
- Dự báo doanh thu 4 tuần tới từ lịch sử
- Output NUMERIC(12,4) với confidence interval
- Backtest validation tự động
- Route: `/p2/analysis/intermediate/forecasting`

**Inventory Optimization (Phase 2, P1):**
- Gợi ý tồn kho tối ưu, giảm overstock/stockout
- Tích hợp với sales forecast
- Route: `/p2/analysis/advanced/inventory-optimization` *(cần thêm vào Feature Tree)*

**LTV Score / Customer Lifetime Value (Phase 2, P1):**
- Prediction LTV per customer (NUMERIC(12,4))
- Input: RFM history, transaction patterns
- Route: `/p2/analysis/advanced/ltv` *(cần thêm vào Feature Tree)*

**Analysis Scope Options:**
- Single dataset / Multi-dataset join / Cross-pipeline / Time-window / Compare A vs B

**is_actioned Confirmation UI (Phase 2, P2):** *(critical — North Star basis)*
- Button "Đã xử lý" per HIGH risk customer trong kết quả analysis
- Ghi `is_actioned = true` vào `decision_events`
- Audit log bắt buộc (immutable)
- **Đây là cơ sở để tính ROI Hybrid billing:** `SUM(revenue_at_risk WHERE is_actioned=true)`
- Route: `/p2/decisions/:id/action`

---

#### EP-F09 — Analysis Frameworks | Ph1 | P1
**Mục đích:** Framework kinh doanh được AI tự điền từ data — giúp analyst và manager ra quyết định chiến lược nhanh hơn mà không cần tự tổng hợp.

**Frameworks có sẵn (Ph1):**
- **SWOT:** 4 ô (Strengths/Weaknesses/Opportunities/Threats) — AI fill từ data, user edit, export PDF/PPT
- **6W Framework:** What/Where/Why/Who/When/Whom — AI auto-fill từ data + LLM
- **2H Framework:** How/How much — thường đi kèm 6W thành 6W2H
- **Fishbone (Ishikawa):** Root cause analysis 6M (Man/Machine/Method/Material/Measurement/Environment) — drag-drop canvas, AI đề xuất sub-causes, export PDF/PNG
- **MoM/YoY Analysis:** MoM/YoY/QoQ/WoW compare, drill-down theo metric, highlight bất thường (arrow màu), chart trend + % change

**Phase 2:**
- **Custom Framework Builder:** Enterprise tự tạo framework N ô, save template, share trong org

---

#### EP-F10 — Insights Engine | Ph1 | P0
**Mục đích:** Engine cốt lõi chuyển analysis result thành 3 câu trả lời business có thể hành động ngay — "Chuyện gì · Tại sao · Nên làm gì" — với citation, confidence score, và export.

**Capabilities chính:**
- Input: analysis result + uploaded knowledge base documents
- **"Chuyện gì đang xảy ra?"** — LLM sinh mô tả factual từ data
- **"Tại sao xảy ra?"** — LLM phân tích nguyên nhân + correlation
- **"Nên làm gì?"** — LLM đề xuất actions ưu tiên từ best practices
- Confidence score (0–1) cho mỗi insight
- Data citation (reference rows/columns source)
- Document citation (reference tài liệu internal upload)
- Privacy toggle: internal LLM vs external AI (opt-in)
- Export insight as PDF report (branding)
- Save insight + track acted/not-acted
- Feedback loop: thumb up/down → improve prompt

**Knowledge Base (RAG):**
- Upload tài liệu nội bộ (PDF, Word, TXT, MD)
- Vector embedding + index (Qwen/OpenAI, store pgvector)
- RAG retrieval: top-k chunk augment prompt
- Version control tài liệu (append-only)
- ACL role-based per tài liệu

---

#### EP-F11 — Risk Management | Ph1 | P1
**Mục đích:** Quản lý rủi ro kinh doanh từ đầu vào data AI — tự động phát hiện, score, gán owner, và escalate alert.

**Capabilities chính:**
- Risk radar dashboard (heatmap 5×5 probability × impact)
- **Auto-detect rủi ro từ data** (anomaly, trend negative, threshold breach — rule engine + AI)
- Thêm rủi ro thủ công (tên, mô tả, probability, impact)
- Phân loại: Financial / Operational / Compliance / Reputation / Strategic
- Risk score = probability × impact (auto-compute mỗi update)
- AI đề xuất mitigation strategy
- Gán owner + deadline
- State machine: OPEN / MITIGATING / CLOSED / ACCEPTED
- Alert khi risk score escalate (tăng qua ngưỡng)
- Export risk register (CSV/Excel)

---

#### EP-F12 — Strategy Builder | Ph1 | P1
**Mục đích:** Xây dựng chiến lược có cơ sở từ insights + risks + goals — theo framework OKR/OGSM với roadmap Gantt và review meeting template.

**Capabilities chính:**
- Canvas OKR (Objectives + Key Results + progress tracking)
- Canvas OGSM (Objective/Goal/Strategy/Measure — 4 tier)
- AI đề xuất strategy từ insights + benchmark ngành
- Link strategy → risks cần mitigate
- Link strategy → actions từ insights
- Timeline roadmap (Gantt chart với dependencies)
- Assign responsible team/person per milestone
- Track progress theo KR/Measure
- Review meeting template (auto-gen agenda + minutes)
- Export strategy PDF/PPT (branding)

---

#### EP-F13 — Reports Management | Ph1 | P1
**Mục đích:** Tổng hợp, tạo và phân phối báo cáo đa định dạng — từ auto-generated bởi LLM đến user-built theo builder — với distribution đa kênh.

**Auto-generated Reports:**
- Báo cáo từ LLM nội bộ (Qwen) hoặc external AI (opt-in)
- Confirmation modal trước khi gửi data ra external AI
- Chọn tone: professional / casual / executive summary
- Chọn ngôn ngữ: VN / EN
- Schedule weekly/monthly/quarterly, auto-send email

**User-created Reports (Report Builder):**
- Canvas drag-drop (chart, text, table, image)
- Rich text editor + LaTeX inline (TipTap + KaTeX)
- Insert chart từ Chart Library (Section 2.14)
- Insert KPI card, embed insight từ Insights Engine
- Branding auto (logo + màu org)
- Draft autosave 30s, version history
- **Phase 2:** Collaborate multi-user (Yjs realtime)
- Comment / review / approve workflow

**Report Templates Library:**
- Executive Summary, Monthly Business Review, Sales Report, Marketing Performance, Financial Summary, Customer Health, Operational KPI
- Custom template (save per org/user)

**Report Distribution:**
- Export: PDF, PPT (PPTX), Word (DOCX), Excel (XLSX)
- Share link (read-only hoặc edit)
- Send via email
- Schedule auto-send
- Password-protect PDF + watermark

---

#### EP-F14 — Chart & Visualization Library | Ph1 | P0
**Mục đích:** Kho ~100 loại biểu đồ dùng chung toàn platform — với recommendation engine, customization đầy đủ, và export đa định dạng.

**Chart categories:**
- **So sánh:** Bar, Column, Stacked, Grouped, 100% Stacked, Bullet, Lollipop, Diverging bar
- **Xu hướng / Time-series:** Line, Multi-line, Area, Stacked area, Step, Spline, Candlestick, OHLC, Waterfall, Sparkline
- **Tỷ lệ / Phần trăm:** Pie, Donut, Semi-donut/Gauge, Treemap, Sunburst, Nested pie
- **Phân phối:** Histogram, Box plot, Violin, Density (KDE), Ridgeline, Q-Q, Swarm
- **Quan hệ đa biến:** Scatter, Bubble, Heatmap, Correlation matrix, Radar/Spider, Parallel coordinates, Polar, Chord diagram
- **KPI & Metric Cards:** KPI card, KPI+sparkline, Gauge, Speedometer, Progress bar/ring, Target vs Actual, Comparison card
- **Hierarchy & Flow:** Sankey, Funnel, Pyramid, Dendrogram, Tree chart, Org chart, Network graph, Flowchart/swimlane
- **Geographic (Vietnam focus):** Choropleth 63 tỉnh/thành, Quận/huyện drill-down, World choropleth, Bubble map, Heatmap geo, Flow map, Cluster map
- **Table & Matrix:** Data table (sortable/filterable), Pivot table, Crosstab, Conditional formatting, Data bar inline
- **Time & Cohort:** Cohort retention heatmap, Calendar heatmap (GitHub-style), Gantt, Timeline, Swimlane
- **Text & Specialty:** Word cloud, Sentiment bar, Pictograph, Nightingale rose, Fishbone (link 2.9.4)

**Chart features toàn cục:**
- Auto-recommend chart type theo dạng data
- Chart picker modal (gallery preview + filter theo use case)
- Đổi chart type on-the-fly (giữ nguyên data binding)
- Customization: color palette, brand theme, data label, axis (log/linear), legend, grid, annotation, reference line, trend line, error bar, dual Y-axis
- Interactivity: tooltip, drill-down, zoom/pan, brush select, cross-filter, toggle series, animation
- Export: PNG / SVG / PDF / clipboard / CSV data
- **Phase 2:** Embed link (iframe)
- Template: save chart cá nhân + share org + gallery + version history

**Library integration:** Recharts / ECharts / D3 (server-side render cho PDF/PPT export)

---

#### EP-F15 — AI Decision Log | Ph1 | P1
**Mục đích:** Log bất biến (immutable) tất cả quyết định AI — audit trail đầy đủ, searchable, exportable.

**Capabilities chính:**
- List decisions (pagination 50/page)
- Filter: date range / type / confidence / has_override
- Full-text search (GIN trigram AP-12)
- Sort multi-column
- Export CSV (max 10,000 records)
- **Immutable:** không có edit/delete trong UI — chỉ có override

---

#### EP-F16 — Decision Detail & Override | Ph1 | P1
**Mục đích:** Xem chi tiết một quyết định AI — explain tại sao AI quyết định — và cho phép Operator+ override với lý do có audit trail.

**Capabilities chính:**
- Xem features JSONB + output NUMERIC + confidence score
- **Panel "Tại sao AI quyết định"** — SHAP top 3 factors tiếng Việt
- Override form (role Operator+): nhập lý do bắt buộc
- Gửi feedback tới pipeline retrain
- Decision gốc immutable (override tạo record riêng)

---

#### EP-F17 — Workflow Builder | Ph2 | P2
**Mục đích:** No-code automation cho enterprise — kết nối AI decision triggers với actions thực tế (email, CRM, Slack, webhook).

**Capabilities chính:**
- Drag-drop canvas (node-link builder)
- Config panel per step
- Auto-versioning (snapshot mỗi publish)
- Rollback version (30 ngày)
- Publish → ACTIVE state machine
- Trigger types: manual / schedule / AI decision / risk escalate
- Test mode với historical data (dry-run)
- Action library: email / webhook / CRM sync / Slack / SMS

---

#### EP-F18 — Alert Rules | Ph2 | P2
**Mục đích:** Threshold-based alert rules tự động thông báo khi có sự kiện bất thường trong data hoặc AI output.

**Capabilities chính:**
- CRUD alert rule (tên, condition, threshold)
- Multi-channel per rule (EMAIL / SLACK / WEBHOOK / SMS — AP-1 junction)
- Test notification (send ngay)
- Rate limit: 1 alert/5 phút/rule (sliding window)
- Alert chuyên biệt: risk score escalate, data quality drop

---

#### EP-F19 — Subscription & Quota | Ph1 | P0
**Mục đích:** Cho enterprise tự xem và quản lý quota / plan / upgrade — transparency về billing.

**Capabilities chính:**
- Tab Quota: gauge X/Y khách unique + token LLM consumed
- Dự báo overage cuối tháng
- Warning >80%, Critical >95% (modal block feature tạm thời)
- Tab Gói: thông tin plan hiện tại (tên, giá VND+USD, features)
- Tab Upgrade: comparison 4 plan side-by-side
- 1-click upgrade flow
- Contact sales cho ENT ROI tier

---

#### EP-F20 — ROI Billing Report | Ph2 | P1
**Mục đích:** Báo cáo billing tháng cho enterprise — minh bạch về base fee, overage, và ROI bonus.

**Capabilities chính:**
- Chọn billing_month (dropdown)
- Breakdown: base fee + overage charges + ROI bonus (nếu opt-in ENT ROI)
- Download PDF / Export Excel

---

#### EP-F21 — Data Knowledge Graph | Ph2 | P0
**Mục đích:** Liên kết toàn bộ asset data (dataset, column, metric, model, insight, report, dashboard) thành graph có thể query, visualize, và search bằng ngôn ngữ tự nhiên — nền tảng cho lineage tracing, blast radius, và MCP Server.

**11 loại Node:** Dataset (Bronze/Silver/Gold), Column, Pipeline, Transformation, Metric/KPI, Report, Dashboard/Widget, ML Model, Insight, Document/KB, User/Team

**12 loại Edge:** SOURCED_FROM, DERIVED_FROM, TRANSFORMED_BY, USES_COLUMN, COMPUTED_BY, DISPLAYED_IN, REFERENCED_IN, TRAINED_ON, PREDICTS_TO, CITES, OWNED_BY, CONSUMED_BY

**Graph Visualization & Exploration:** Canvas tương tác (D3/Cytoscape — zoom/pan/drag). Toggle visibility theo node type. Filter theo owner/tag/layer. Click → expand 1-hop neighbor. Inspect properties. Highlight shortest path 2 nodes. Mini-map. Export PNG/SVG/JSON.

**Data Lineage Tracing:** Upstream (Metric → Column → Dataset → upload gốc). Downstream (Column → Metric → Widget → Dashboard → Report). End-to-end (file upload → Bronze → Silver → Gold → KPI). Sankey/flow visualization. Lineage snapshot (time-travel). Export lineage PDF (compliance/audit).

**Semantic Search:** Vector embedding mỗi node (Qwen Internal LLM). NL query ("tìm cột liên quan đến doanh thu"). GraphRAG (graph traversal + vector similarity). Suggested similar datasets/metrics. Auto-tag node với concept taxonomy.

**Graph Construction & Maintenance:** Auto-build khi ingest (Bronze trigger). Auto-update edges khi pipeline chạy. Manual annotation. Detect orphan nodes + cycles. Daily version snapshot.

**Graph API:** REST (list nodes/edges, get detail). GraphQL (flexible query). Cypher-like DSL cho power user. Export subgraph JSON/GraphML. Webhook khi graph structure thay đổi.

---

#### EP-F22 — Blast Radius / Impact Analysis | Ph2 | P0
**Mục đích:** Trước khi thực hiện bất kỳ thay đổi schema/metric/pipeline nào, hệ thống tự động đánh giá impact downstream — ngăn ngừa breaking changes vô tình.

**Pre-change Impact Report:** Trigger khi mở edit form. Dry-run simulate change. List downstream: metrics, widgets, dashboards, reports, models bị ảnh hưởng. Severity: CRITICAL/HIGH/MEDIUM/LOW. Count affected users/teams. Visualize tree hoặc Sankey. Require approval từ data owner nếu CRITICAL.

**Change Types supported:** Đổi tên/xóa cột (Silver/Gold), đổi data type, sửa công thức metric, xóa dataset, deactivate pipeline, thay business rule (Gold), archive ML model version, xóa/đổi source schema.

**Impact Visualization:** Radar chart theo category. Tree view downstream artifact. Heatmap severity. Diff view before/after (công thức). Inline comment trên graph node bị impact.

**Governance & Audit:** Log change đề xuất + approved/rejected (audit trail). Auto-notify downstream owners (email/Slack). Pending approval queue cho Data Steward role. Rollback change trong 30 ngày. Export change report (compliance).

**Safe-change Assistants:** AI đề xuất cách refactor an toàn (deprecated cột cũ + thêm cột mới song song 60 ngày). Auto-generate migration script. Test với historical data trước khi apply. Live banner cho user đang mở dashboard bị ảnh hưởng (WebSocket push).

---

### 🎓 PORTAL 3 — STUDIO (`/p3`)

> Môi trường làm việc cho Kaori Staff và Enterprise Analyst — quản lý project, model registry, training log, compose report, prompt tuning.

#### P3-Auth — Authentication P3 | Ph1 | P0
**Mục đích:** Đăng nhập cho Kaori Staff và Enterprise Analyst với phân biệt role type.

**Capabilities:** Đăng nhập (detect role type: KAORI_STAFF vs ENTERPRISE_ANALYST). Activate qua email invite. Quên/reset mật khẩu. First Login (force change password). **MFA bắt buộc cho Kaori Staff Admin.** Session management. Rate limit.

---

#### ST-F01 — Studio Home | Ph1 | P0
**Mục đích:** Trang chủ Studio với overview projects, activity feed, và isolation cho analyst.

**Capabilities:** List projects được assign. Activity feed (50 records gần nhất). Shortcut tạo project / compose report. Role badge hiển thị (KAORI_STAFF/ENTERPRISE_ANALYST). **Isolation:** Enterprise Analyst chỉ thấy enterprise của mình.

---

#### ST-F02 — Project List | Ph1 | P0
**Mục đích:** Quản lý danh sách projects với filter và auto-assign lead.

**Capabilities:** List projects table. Filter theo enterprise (Kaori Staff) / status (ACTIVE/ARCHIVED/DRAFT). Tạo project mới (wizard). Archive project (soft). Auto-assign creator as LEAD.

---

#### ST-F03 — Project Detail | Ph1 | P0
**Mục đích:** Chi tiết project với tabs Members/Models/Reports/Datasets — edit chỉ dành cho LEAD.

**Capabilities:** View info metadata. Tab Members (junction AP-1 — add/remove, assign role LEAD/MEMBER/REVIEWER). Tab Models, Reports, Datasets (Bronze/Silver/Gold snapshot). Edit chỉ LEAD.

---

#### ST-F04 — Model Registry & Version | Ph1 | P0
**Mục đích:** Registry quản lý phiên bản model ML với checksum, metrics, và state machine deployment.

**Capabilities:**
- List models → click → version detail
- Checksum CHAR(64) SHA-256 (AP-6) — verify integrity weights
- Metrics NUMERIC(5,4) (AP-7) — accuracy, precision, recall, F1
- Tab Training Log per version
- State machine: **DRAFT → STAGING → DEPLOYED → ARCHIVED**
- Promote DEPLOYED: yêu cầu +2% accuracy so với current DEPLOYED
- Rollback DEPLOYED về version trước

---

#### ST-F05 — Training Log | Ph1 | P1
**Mục đích:** Immutable log training run — charts loss/accuracy, hyperparameters, dataset info.

**Capabilities:** Chart loss/accuracy by epoch (line chart). Compare epochs. Xem hyperparameters table. Xem dataset info. **Readonly/immutable.**

---

#### ST-F06 — Report Composer & Delivery | Ph1 | P0
**Mục đích:** Tạo và phân phối báo cáo chuyên nghiệp từ Studio đến enterprise — với fan-out delivery và isolation.

**Capabilities:**
- Rich text editor (TipTap)
- Attach files
- Insert chart/analysis từ Gold layer (dùng Chart Library EP-F14)
- Chọn enterprise nhận (picker)
- Draft autosave 30s
- Fan-out delivery (gửi song song nhiều enterprise)
- Preview trước khi gửi
- **Isolation:** Enterprise Analyst chỉ được gửi đến enterprise của mình

---

#### ST-F07 — Custom LLM Prompt Tuning | Ph1 | P1
**Mục đích:** Tạo prompt template chuyên ngành / tác vụ, test, version, và A/B test — không cần mở code.

**Capabilities:** Tạo prompt template (ngành/tác vụ wizard). Test với sample data. Version lịch sử. Share với enterprise cụ thể. A/B test 2 version.

---

#### ST-F08 — Studio Settings | Ph1 | P1
**Mục đích:** Quản lý thành viên Studio — phân loại role type và scope isolation.

**Capabilities:** List all members. Invite. Đổi type KAORI_STAFF/ENTERPRISE_ANALYST. Scope enterprise_id cho Analyst. Deactivate. Guardrail: enforce ≥1 KAORI_STAFF admin active.

---

### 👤 PORTAL 4 — PERSONAL PORTAL (`/p4`)

> Portal cá nhân: B2C self-signup, mobile-first, goals/plans tracking, data upload, AI suggestions cá nhân hóa, GDPR-compliant.

#### P4-Auth — Authentication P4 | Ph1 | P0
**Mục đích:** Self-signup đa kênh với OTP verification và GDPR erasure.

**Capabilities:** Đăng nhập (email/phone + password). Self-signup (email/phone). OAuth (Google/Facebook/Apple). Email/SMS OTP verification. Quên/reset mật khẩu. First Login. MFA/2FA optional (user tự bật). Session management. Rate limit. **Xóa tài khoản (GDPR-style data erasure).**

---

#### PE-F01 — Personal Dashboard | Ph1 | P0
**Mục đích:** Trang chủ cá nhân với overview goals, streak, stats, và suggestions unread.

**Capabilities:** KPI goals active (số goal + progress). Streak badge (consecutive days logged). Stats hôm nay NUMERIC(12,4). AI suggestions unread panel. Chart 7 ngày (Chart Library EP-F14). Progress overview tổng.

---

#### PE-F02 — Data Upload | Ph1 | P0
**Mục đích:** Upload dữ liệu cá nhân theo 4 type với checksum và virus scan.

**Capabilities:** Chọn type: HEALTH / FINANCE / PRODUCTIVITY / GENERIC. Drag-drop upload. Progress bar realtime (WebSocket). Checksum SHA-256 (AP-6). Virus scan (ClamAV). Status lifecycle: PENDING → PROCESSING → READY/ERROR.

---

#### PE-F03 — Data Library | Ph1 | P1
**Mục đích:** Quản lý thư viện file cá nhân với soft-delete và restore.

**Capabilities:** List files. Filter type/status. Preview 10 dòng đầu. Soft-delete (giữ 30 ngày) + restore.

---

#### PE-F04 — Personal Data Pipeline | Ph1 | P0
**Mục đích:** Wizard 5 bước cá nhân hóa — giống Enterprise nhưng đơn giản hơn, chỉ Basic analysis.

**Capabilities:** Wizard 5 bước (Tải → Nhận diện → Làm sạch → Phân tích → Kết quả). **Basic analysis only** — upgrade plan để unlock Intermediate/Advanced. Insights cá nhân hóa theo bối cảnh user.

---

#### PE-F05 — Goals & Plans Hierarchy | Ph1 | P0
**Mục đích:** Cấu trúc mục tiêu 3 tầng (Goal → Plan → Strategy) với tracking tự động.

**Capabilities:** Tree view Goal → Plan → Strategy. Tạo Goal (target_value NUMERIC(12,4)). Add Plan/Strategy dưới Goal. Drag-drop reorder (persist ngay). Edit inline. Progress circle auto-compute. **Max 10 goals active per user** (server-side enforce).

---

#### PE-F06 — Goal Detail & Tracking | Ph1 | P0
**Mục đích:** Chi tiết một goal với chart target vs actual, plans accordion, và strategy checklist.

**Capabilities:** Chart target vs progress (line chart). Plans accordion expand. Strategy checklist. Edit inline. Archive goal (soft).

---

#### PE-F07 — Performance Tracking | Ph1 | P0
**Mục đích:** Quick-log giá trị hàng ngày với chart trend và calendar heatmap.

**Capabilities:** Quick-log value + note (form nhanh). `measured_value NUMERIC(12,4)` (precision chuẩn AP-7). **1 log/goal/day** (upsert nếu đã có). Line chart target vs actual. Calendar heatmap (GitHub-style). Partition by user+month.

---

#### PE-F08 — AI Suggestions | Ph1 | P1
**Mục đích:** Gợi ý AI cá nhân hóa dựa trên data và pattern của user.

**Capabilities:** List suggestions sorted theo relevance_score NUMERIC(5,4). Action: Accept / Dismiss / Later. Filter theo type. Unread badge.

---

#### PE-F09 — Personal Customization | Ph1 | P2
**Mục đích:** Tuỳ chỉnh giao diện cá nhân.

**Capabilities:** Avatar upload. Theme light/dark. Accent color picker. Language VN/EN.

---

### ⚙️ SHARED / SYSTEM FEATURES (`/shared`)

> Infrastructure dùng chung cross-portal — billing engine, isolation, LLM, agents, audit, MCP server.

#### SH-F01 — Unique Billing Engine | Ph1 | P0
**Mục đích:** Tính toán `unique_customers_billed` chính xác và chống gaming — cơ sở của mô hình billing.

**Capabilities chính:**
- Cron daily aggregate DISTINCT customer_external_id per enterprise per billing_month
- Partition table `enterprise_monthly_billing` by billing_month (append-only)
- Chống split-batch gaming: refresh cùng 1,000 customer unique vẫn tính 1,000
- Anti-gaming rule: COUNT(DISTINCT) không COUNT(rows_output)
- Feed vào billing system cuối tháng

**Business rule (Fix 5):** Billing = `unique_customers_billed`. Không bao giờ dùng rows_output.

---

#### SH-F02 — Multi-tenant Isolation | Ph1 | P0
**Mục đích:** Đảm bảo tuyệt đối không có data cross-tenant — từ middleware đến API response.

**Capabilities chính:**
- Middleware extract tenant_id từ JWT
- Inject `WHERE enterprise_id = :tenant` vào mọi query
- Deny 403 nếu resource không thuộc tenant
- Audit log access denied events
- Row-level isolation API (không bao giờ expose data của tenant khác)

**Business rule:** Mọi query đến DB phải có `enterprise_id` filter. API không có filter này bị từ chối tại middleware.

---

#### SH-F03 — Explainability Layer | Ph1 | P0
**Mục đích:** Mọi prediction AI phải đi kèm giải thích bằng ngôn ngữ kinh doanh tiếng Việt — không cho phép black-box output.

**Capabilities chính:**
- Compute SHAP values per prediction
- Translate top ≥3 SHAP factors → tiếng Việt business language (không dùng tên biến kỹ thuật)
- Store JSONB `top_factors` trong `decision_events`
- Public API cho frontend để fetch explanation

**Business rule:** Mọi prediction output phải có `top_factors` ≥3. Black-box output = không chấp nhận.

---

#### SH-F04 — Audit Log | Ph1 | P0
**Mục đích:** Immutable audit trail toàn platform — compliance, forensic, và debugging.

**Capabilities chính:**
- Async write qua Kafka (không block main flow)
- Immutable: không có UPDATE/DELETE
- PARTITION BY RANGE MONTHLY
- Retention 2 năm
- Index để query nhanh (GIN trên action types, B-tree trên created_at + tenant_id)

---

#### SH-F05 — Internal LLM Infrastructure (Qwen + vLLM) | Ph1 | P0
**Mục đích:** Hạ tầng LLM nội bộ privacy-first — Qwen 2.5 qua vLLM deployment, mặc định cho mọi enterprise.

**Capabilities chính:**
- Qwen model variants: 7B / 14B / 32B / 72B (config-based selection)
- vLLM deployment với continuous batching, PagedAttention
- Inference optimization (KV cache, tensor parallelism)
- Inference logging (latency, tokens, cost per enterprise)
- Rate limiting per enterprise theo plan quota
- Model health check + auto-restart
- **Phase 3:** Fine-tuning infrastructure (LoRA adapter training)

**Business rule:** Default là INTERNAL LLM. External AI phải opt-in explicit.

---

#### SH-F06 — External AI Gateway | Ph1 | P1
**Mục đích:** Wrapper thống nhất cho external AI providers — routing, fallback, privacy masking, cost tracking.

**Capabilities chính:**
- Provider integration: OpenAI, Anthropic (Claude), Google Gemini, Azure OpenAI
- Retry với exponential backoff
- Fallback chain: primary → secondary provider khi lỗi
- PII masking bắt buộc trước khi gửi data ra external
- Rate limiting phòng quota abuse
- Cost tracking real-time per call

---

#### SH-F06a — Guardrails Validation Layer | Ph1 | P0
**Mục đích:** Validate input/output của mọi LLM call — phòng prompt injection, PII leak, hallucination, và off-topic output.

**Input Guards (trước khi gửi đến LLM):**
- PII detection (tên, CCCD, số điện thoại, email, địa chỉ) → mask hoặc block
- Prompt injection detection
- Toxic/harmful language filter
- Data size limit (prevent context overflow)

**Output Guards (sau khi nhận response từ LLM):**
- Hallucination detection (fact-check với source data)
- Off-topic / irrelevant output detection
- Citation validation (mọi claim phải có source)
- Sensitive data leakage check

**On-fail Actions:** BLOCK (từ chối hoàn toàn), MASK (che thông tin), WARN (log + tiếp tục), FIX (tự sửa).

**Custom Validators (Kaori-specific):**
- `revenue_at_risk` phải là NUMERIC, không text
- `top_factors` phải có ≥3 items bằng tiếng Việt
- Recommendation actions phải có priority

---

#### SH-F06b — Agent Framework | Ph3 | P2
**Mục đích:** Multi-agent orchestration cho các tác vụ phức tạp đòi hỏi nhiều bước reasoning — Kaori nội bộ dùng để build advanced workflows.

> **⚠ Phase Assignment:** BRD v2 ghi sai Phase 2. Đúng là **Phase 3** theo roadmap chiến lược (T13+). Basic agent infra scaffold có thể ở Phase 2 nhưng production deployment là Phase 3.

**Agent Types:** Planner, Retriever, Analyzer, Critic, Explainer, Strategy, BA (Business Analyst).

**Agent Workflows (pre-built):**
- Insight Generation (Planner→Retriever→Analyzer→Explainer→Critic)
- Auto DB Design
- Framework Fill (SWOT/6W/2H/Fishbone)
- Report Composition (Draft→Review→Polish)
- MCP Tool Call chain

**Session Management:** State tracking (RUNNING/SUCCESS/FAILED/CANCELED). Append-only messages (AP-1). Max 10 iterations per session. Memory optional. Cancel API. Cost tracking per session.

**Agent Tools:** `fetch_gold_data`, `rag_query`, `run_analysis`, `blast_radius`, `generate_chart`, `graph_traverse`, `mcp_proxy`.

**Phase 3:** Visual agent workflow builder (AutoGen Studio alternative), test sandbox, deploy custom agents.

---

#### SH-F07 — Medallion Data Warehouse Engine | Ph1 | P0
**Mục đích:** Storage backend cho 3 lớp Medallion — Bronze (raw), Silver (columnar), Gold (views).

**Capabilities chính:**
- Bronze: object storage S3-compatible (MinIO)
- Silver: columnar DB (ClickHouse/DuckDB)
- Gold: PostgreSQL views + materialized views
- Data lineage graph backbone
- **Phase 2:** Incremental load (CDC-based)
- **Phase 2:** Time travel (query snapshot cũ)

---

#### SH-F08 — Chart Rendering Engine | Ph1 | P0
**Mục đích:** Backend server-side rendering cho charts trong PDF/PPT export — đảm bảo chart đồng nhất giữa UI và export.

**Capabilities chính:**
- Backend render server-side (Puppeteer/Node headless)
- Chart spec JSON schema chuẩn hóa (base cho EP-F14)
- Theme engine (brand colors auto-apply per enterprise)
- Cache render results (tránh re-render)
- Library integration: Recharts / ECharts / D3

---

#### SH-F09 — ROI Hybrid Billing Engine | Ph2 | P1
**Mục đích:** Tính toán ROI bonus cho enterprise ENT MAX opt-in Phase 2 — align billing với business value thực tế.

**Billing formula:**
```
ROI_bonus = 0.015 × SUM(revenue_at_risk WHERE is_actioned = true)
    CAPPED AT 20,000,000 VND/tháng
    CONDITIONS:
        - enterprise.plan = 'ENT_MAX' AND roi_hybrid_opted_in = true
        - ≥3 tháng data lịch sử
```

**Capabilities chính:**
- Cron monthly aggregate (chạy ngày 1 của tháng tiếp theo)
- Apply formula per enterprise
- Cap 20M/tháng per enterprise
- Eligibility check (ENT MAX + opt-in + ≥3 tháng data)
- Feed vào `enterprise_monthly_billing.roi_bonus`

**Business rule:** ROI bonus chỉ tính trên `is_actioned = true` — enterprise phải thực sự hành động dựa trên AI recommendation. Đây là cơ chế chống gaming: không action → không ROI bonus.

---

#### SH-F10 — Kaori MCP Server | Ph2 | P1
**Mục đích:** Expose Knowledge Graph + tools Kaori qua Model Context Protocol (JSON-RPC 2.0) — cho phép Claude/Cursor/ChatGPT/VSCode Copilot kết nối trực tiếp với dữ liệu enterprise của Kaori.

**MCP Server Core:**
- JSON-RPC 2.0 qua stdio / HTTP / SSE (3 transport)
- Auth bằng API key per enterprise/user
- Rate limit theo subscription plan
- Enforce tenant isolation (row-level per tenant_id)
- Audit log mọi MCP call
- Health check + metrics endpoint

**MCP Tools (Functions Exposed):**
- `query_dataset` — query Bronze/Silver/Gold layer
- `get_metric` — lấy giá trị metric theo period
- `trace_lineage` — upstream/downstream cho 1 node
- `semantic_search` — tìm dataset/column bằng ngôn ngữ tự nhiên
- `run_analysis` — chạy Basic/Intermediate analysis
- `get_insight` — gọi Insights Engine (What/Why/What-to-do)
- `list_reports` / `get_report` — list và fetch report content
- `blast_radius` — impact analysis cho 1 node
- `list_risks` — lấy risk register
- `generate_chart` — sinh chart từ Chart Library

**MCP Resources:**
- Data Knowledge Graph subset (filter by role)
- Report library (markdown + metadata)
- Metric catalog (definitions + formula)
- Document knowledge base (RAG corpus)
- Organization branding (logo/color cho auto-style chart)

**MCP Prompts (Pre-defined Workflows):**
- `monthly_review` — sinh báo cáo tháng từ data mới nhất
- `risk_briefing` — summary rủi ro tuần này
- `data_health_check` — quality score Bronze/Silver/Gold
- `onboard_new_dataset` — guide import + clean dataset mới
- `explain_metric` — giải thích metric X là gì, tính từ đâu

**MCP Security:**
- OAuth 2.1 flow (browser-based clients)
- Scoped API keys: read-only / read-write / admin
- PII masking trước khi trả về (theo enterprise config)
- Whitelist/blacklist tool per user role
- Request signing + replay protection (HMAC + nonce)
- Key rotation

**MCP Clients hỗ trợ:** Claude Desktop, Cursor IDE, Windsurf/Antigravity, VSCode + Copilot MCP, Web-based client (trong Kaori portal). Install wizard + config generator. Troubleshooting dashboard.

**MCP Analytics:** Top tool calls per enterprise. Token usage via MCP. Alert: unusual pattern (possible abuse). Latency tracking per tool.

---

#### SH-F11 — Compliance & Certification | Ph3 | P3 *(mới — không có trong BRD v2)*
**Mục đích:** Đạt các chứng chỉ bảo mật cần thiết để mở rộng sang Finance vertical và quốc tế.

> **Timeline quan trọng:** SOC 2 Type II audit cần 6–12 tháng lead time. **Phải bắt đầu T7** để đạt chứng chỉ tại T13+.

**Capabilities:**
- **SOC 2 Type II:** Audit trail đầy đủ, access control documentation, incident response procedures, change management log
- **GDPR Compliance:** Data erasure endpoint (`DELETE /p4/auth/delete-account`), consent management, DPA documentation, data residency controls
- **ISO 27001:** Information security management system policies, risk assessment framework, vendor management
- **EU AI Act Package (Finance vertical):** AI transparency documentation, human-in-loop controls for high-risk AI decisions, model explainability records, bias testing framework
- **Compliance Dashboard:** Real-time compliance score, audit readiness checklist, evidence collection automation

---

#### SH-F12 — Partner / ISV API Marketplace | Ph3 | P3 *(mới — không có trong BRD v2)*
**Mục đích:** Mở nền tảng cho partner và ISV tích hợp Kaori AI vào sản phẩm của họ.

**Capabilities:**
- Partner API (REST + webhook): expose pipeline, analysis, insight endpoints
- API key management cho partner (rate limit theo tier)
- API marketplace listing (partner catalog)
- Revenue sharing model với partners
- Developer documentation + sandbox environment
- Partner dashboard: usage, billing, support

---

### 💳 PAYMENT & SUBSCRIPTION (Cross-portal) (`/billing`)

#### 6.1 Payment Methods | Ph1 | P0
**Mục đích:** Hỗ trợ đa hình thức thanh toán phù hợp thị trường Việt Nam.

**Capabilities:**
- Thêm thẻ tín dụng/ghi nợ (Visa/Master/JCB) — qua Stripe/Midtrans
- Chuyển khoản ngân hàng (VietQR/MBQR — QR code)
- Ví điện tử: Momo / VNPay / ZaloPay (SDK integration)
- Xem / Xóa / Đặt mặc định phương thức thanh toán

---

#### 6.2 Invoice & Billing | Ph1 | P0
**Mục đích:** Sinh và quản lý hóa đơn tự động theo chuẩn Việt Nam.

**Capabilities:**
- Tự động sinh invoice PDF hàng tháng (cron)
- Gửi invoice qua email
- Xem lịch sử hóa đơn
- Thanh toán invoice trực tiếp
- Xuất báo cáo thuế
- **Hóa đơn điện tử Việt Nam (theo Nghị định 123/2020/NĐ-CP)**

---

#### 6.3 Subscription Lifecycle | Ph1 | P0
**Mục đích:** Quản lý vòng đời subscription — auto-renewal, upgrade/downgrade, cancel.

**Capabilities:**
- Auto-renewal monthly (cron)
- Upgrade plan (1-click, data migrate seamless)
- Downgrade plan
- Pause subscription (temporary)
- Cancel subscription (với reason capture)
- Refund process

---

## IV. Phát triển theo Phase — Roadmap Chi tiết

### Phase 1 — Retail MVP (T1–T4)

**Mục tiêu:** 5 khách hàng trả tiền. Prove 30-day ROI. Pipeline wizard E2E. Pilot→ENT conversion ≥60%.

**Scope Phase 1 (các tính năng P0+P1 được đánh dấu Ph1):**

| Module | Features Phase 1 |
|--------|-----------------|
| Platform Manager | Auth, Workspace Mgmt, Private Key, Admin Mgmt, Billing Monitor, Pilot Conversion Dashboard, Health Dashboard, Plans Config, LLM Mgmt |
| Enterprise Portal | Auth, RBAC (system roles), Onboarding+Pilot Flow, Enterprise Dashboard, User Mgmt, Medallion Architecture, Pipeline Wizard 5 bước (Upload→Schema→Clean→Analyze→Output), Basic+Intermediate Analysis, Insights Engine, AI Decision Log, Decision Detail, Subscription & Quota |
| Studio | Auth, Home, Project List+Detail, Model Registry, Training Log (readonly), Report Composer |
| Personal Portal | Auth, Dashboard, Data Upload, Data Library, Personal Pipeline, Goals & Plans, Goal Detail, Performance Tracking, AI Suggestions |
| Shared | Unique Billing Engine, Multi-tenant Isolation, Explainability Layer, Audit Log, Internal LLM Infra (Qwen), Medallion Engine, Chart Rendering Engine |
| Payment | Payment Methods, Invoice, Subscription Lifecycle |

**KPIs Phase 1:**
- 5 paying customers tháng T4
- ≥80% customers thấy ROI metric trong 30 ngày
- Churn model accuracy ≥70%
- NPS ≥7 sau 30 ngày dùng
- MRR ≥10M VND
- Pilot→ENT conversion rate ≥60%

**Risks Phase 1:**
- [HIGH] Data quá bẩn → pipeline fail: Kaori Analyst hỗ trợ manual
- [MED] Customer không chạy pipeline: Customer Success Manager check-in tuần 1–2
- [MED] Model accuracy thấp với data ít: Set expectation ≥500 customers, 3 tháng lịch sử

---

### Phase 2 — Scale & Expand (T5–T12)

**Mục tiêu:** 25 khách hàng. MRR ≥100M VND. ROI Hybrid pricing. Expand analytics + HR vertical.

**Scope Phase 2 (features mới so với Phase 1):**

| Module | Features Phase 2 |
|--------|-----------------|
| Data Pipeline | **Sales Forecast** (4 tuần), **Inventory Optimization**, **LTV Score**, **Pipeline Scheduling** (weekly/monthly), **is_actioned Confirmation UI** |
| Enterprise Portal | ABAC (attribute-based policies), Custom Roles, Policy Builder UI, Subscription & Quota (SSO), Advanced Analysis (DL, Network/Graph), Auto DB Design, Analysis Frameworks, Risk Management, Strategy Builder, Reports Management (full), Chart Library (full ~100 charts), Decision Override, Workflow Builder, Alert Rules, ROI Billing Report, Data Knowledge Graph, Blast Radius |
| Platform Manager | LLM Visual Prompt Editor, A/B Testing prompts |
| Shared | External AI Gateway, Guardrails Layer, ROI Hybrid Billing Engine, MCP Server, Medallion incremental load |
| Platform Manager | Custom Subdomain, Visual Prompt Editor |
| HR Vertical | Pipeline template cho HR data (nhân viên churn) — **1 HR pilot customer target** |

**Thêm mới Phase 2:**
- **Feedback loop auto-retrain:** Model accuracy target ≥80% (từ Phase 1 ≥70%). Auto-retrain từ `is_actioned` outcomes + decision feedback. Route: `/shared/llm/internal/retrain` *(cần thêm vào Feature Tree dưới SH-F05)*
- **Free trial 14 ngày, 100 khách** (xem xét)

**KPIs Phase 2:**
- 25 paying customers
- MRR ≥100M VND
- Churn accuracy ≥80% (sau feedback loop)
- 1 HR pilot customer
- Customer retention ≥85%
- Pilot→ENT conversion ≥70%

**Risks Phase 2:**
- [HIGH] Scale infra: Kafka + partitioned tables cần tuning
- [MED] HR data structure khác retail: cần separate templates
- [MED] Sales forecast cần ≥6 tháng lịch sử: khách mới khó dùng ngay
- [MED] ROI Hybrid: risk gaming is_actioned — audit trail + spot check

---

### Phase 3 — Full Platform (T13–T24)

**Mục tiêu:** 100 khách hàng. MRR ≥500M VND. Multi-vertical + compliance.

**Scope Phase 3:**
- Finance vertical: Credit Scoring, Fraud Detection
- **AI Agent System (Planner/Executor/Critic)** — SH-F06b production
- **Compliance:** SOC 2 Type II, ISO 27001 — SH-F11
- **EU AI Act package** (Finance EU customers)
- **Partner/ISV API Marketplace** — SH-F12
- Model template marketplace (community)
- Logistics vertical
- Multi-region deployment (SEA expansion)
- ABAC Delegated Permissions — EP-F00a.6
- AutoGen Studio alternative UI cho agents

**KPIs Phase 3:**
- 100 paying customers
- MRR ≥500M VND
- ≥3 verticals
- SOC 2 Type II certified
- ≥5 partner integrations

**Risks Phase 3:**
- Finance compliance = 12–18 tháng lead time → **Bắt đầu SOC 2 audit T7**
- Big Tech có thể phản ứng bằng giảm giá SME tier → Differentiate by local + simplicity
- Team scale: cần hire ML engineers cho AI Agent system

---

## V. Go-to-Market Strategy — Phase 1

### V.1 Target ICP (Ideal Customer Profile)

| Tiêu chí | Mô tả |
|---------|-------|
| Ngành | Bán lẻ: chuỗi cửa hàng, thời trang, F&B, FMCG, beauty, online/offline hybrid |
| Quy mô | Doanh thu 10–500 tỷ VND/năm. 20–500 nhân viên. Đang có ≥1 phần mềm quản lý (POS/ERP/CRM). |
| Data | ≥500 customer records. Lịch sử giao dịch ≥3 tháng. Có thể export CSV từ POS. |
| Team | Có ≥1 người Marketing/Sales quan tâm retention. Không bắt buộc có data engineer. |
| Địa lý Phase 1 | Hà Nội + TP.HCM (Tier 1 cities trước để support onsite khi cần). |
| Budget | Sẵn sàng chi 1–8M VND/tháng nếu thấy ROI rõ trong 30 ngày. |
| Entry point | Có thể bắt đầu PILOT (1M, 30 ngày) trước khi commit ENT. |

### V.2 Sales Process

| Bước | Stage | Timeline | Action | Exit Criteria |
|------|-------|----------|--------|---------------|
| 1 | Prospecting | W1–W2 | Tìm CMO/Marketing Manager retail SME qua LinkedIn/networking/referral. Hook: *"Bạn có biết X% khách của bạn sắp rời không? Chúng tôi phát hiện được trong 30 phút."* | Prospect agree to demo call |
| 2 | Discovery | W2 | Call 30 phút: hỏi về pain (churn, data, reporting). Confirm có data CSV export. Xác nhận budget ≥1M/tháng. | Confirm data + budget + pain point phù hợp |
| 3 | Demo | W2–W3 | Demo live với data demo ngành họ. Show wizard 5 bước. Show widget *"Doanh thu đang được bảo vệ"*. | Họ excited, hỏi về pricing + next steps |
| 4 | PILOT (30 ngày) | W3–W7 | Mở PILOT plan 1M/tháng. Setup workspace. Gửi private key. Onboarding call 1h. Check-in tuần 2 + tuần 4. Ngày 25: reminder. Ngày 30: upgrade prompt 1-click. | Họ thấy ≥1 ROI metric + tự upgrade hoặc confirm ENT |
| 5 | Close + Upsell | W7–W8 | Upgrade PILOT→ENT BASIC/MID/MAX theo customer count. Upsell: analyst seat, tăng quota. Phase 2: Offer ROI Hybrid tier khi đủ 3 tháng data. | Hợp đồng ký, billing setup |

---

## VI. Risk Register

| # | Rủi ro | Khả năng | Impact | Giải pháp |
|---|--------|----------|--------|-----------|
| R1 | Data quá bẩn → pipeline fail | Cao | Cao | Kaori Analyst hỗ trợ manual Phase 1. Wizard hiển thị error message rõ. Low-code escape hatch. |
| R2 | Churn model accuracy thấp (<60%) | TB | Cao | Set expectation: cần ≥500 customers, 3 tháng. Hiển thị confidence interval. Feedback loop Phase 2. |
| R3 | Customer không dùng sau onboard | TB | Cao | Customer Success check-in tuần 1–2. Pipeline xong phải hiển thị ROI widget ngay. |
| R4 | Big Tech giảm giá SME tier | Thấp | TB | Differentiate: tiếng Việt, workflow SME-specific, local support, simplicity. Pilot entry giữ friction thấp. |
| R5 | Unit economics âm | TB | Cao | Monitor cost per unique_customer_billed. Nếu cost >50% revenue → tăng giá overage hoặc tối ưu infra. |
| R6 | Team thiếu ML capacity | Cao | TB | Standardize 5 retail templates. Studio workflow rõ ràng. |
| R7 | Compliance mất thời gian | Thấp Ph1 | TB | Phase 1–2: Retail only (rủi ro thấp). Bắt đầu SOC 2 audit T7. |
| R8 | Gaming billing logic | Thấp | TB | Billing = DISTINCT customer. Refresh cùng khách vẫn tính đúng. Audit trail chống split-batch. |
| R9 | is_actioned gaming (Ph2) | TB | TB | Audit trail bắt buộc. Spot check manual qua CS team. Không allow bulk mark-actioned mà không có evidence. |

---

## VII. Success Metrics & KPIs — Platform Level

### VII.1 North Star Metric

```sql
North Star = SUM(revenue_at_risk)
WHERE churn_risk_label = 'HIGH'
  AND is_actioned = true
```

Khi số này tăng tháng sau so với tháng trước (vì customer action nhiều hơn dựa trên AI) → đó là proof of value mạnh nhất → churn thấp, upsell cao. Đây cũng là cơ sở tính ROI Hybrid billing Phase 2.

**Requirement:** North Star Metric phải được tính và hiển thị trong:
- EP-F02 Enterprise Dashboard (widget "Doanh thu đang được bảo vệ")
- SH-F01 Billing Engine (feed vào `enterprise_monthly_billing`)
- PM-F04 Billing Monitor (Platform Admin visibility)

### VII.2 KPI Dashboard

| Metric | Định nghĩa | Phase 1 | Phase 2 | Phase 3 |
|--------|-----------|---------|---------|---------|
| MRR | Monthly Recurring Revenue | 10–40M VND | ≥100M VND | ≥500M VND |
| Paying Customers | Enterprise đang trả tiền | 5 customers | 25 customers | 100 customers |
| 30-day ROI Rate | % customer thấy ≥1 ROI metric trong 30 ngày đầu | ≥80% | ≥85% | ≥90% |
| Pilot→ENT Conv | % PILOT upgrade sang ENT | ≥60% | ≥70% | ≥75% |
| Churn Model Accuracy | Accuracy trên held-out test set | ≥70% | ≥80% | ≥85% |
| Customer NPS | Net Promoter Score | ≥7 | ≥8 | ≥9 |
| Onboarding Time | Từ signup → pipeline run đầu tiên hoàn thành | ≤2 giờ | ≤1 giờ | ≤30 phút |
| Customer Retention | % customers gia hạn sau 3 tháng | ≥80% | ≥85% | ≥90% |
| North Star Growth | MoM growth của North Star Metric | Track & report | Grow MoM 20% | Grow MoM 10% |

---

## VIII. Business Rules Tổng hợp

> Tham khảo chi tiết: [Validation Rules v1.0](../02_Contracts_and_Rules/Validation_Rules_Kaori_AI_v1.0.docx)

| Rule | Code | Mô tả | Áp dụng tại |
|------|------|-------|------------|
| DISTINCT billing | AP-Billing-1 | Billing = COUNT(DISTINCT customer_external_id) per enterprise per month. Không bao giờ dùng rows_output. | SH-F01, PM-F04 |
| Explainability bắt buộc | AP-Explain-1 | Mọi prediction phải có top_factors ≥3 bằng tiếng Việt business language. Black-box không được phép. | SH-F03, EP-F08 |
| Privacy default | AP-Privacy-1 | Default = INTERNAL_ONLY. External AI chỉ dùng khi user opt-in có xác nhận modal. | PM-F08.4, EP-F10, EP-F08 |
| Immutable logs | AP-Immute-1 | audit_logs, decision_events, step_log, agent_session_messages: không có UPDATE/DELETE. | SH-F04, EP-F15 |
| Min Manager | AP-Mgr-1 | Mỗi enterprise phải có ≥1 MANAGER active. Không cho deactivate manager cuối cùng. | EP-F03, EP-F00a.1 |
| SHA-256 checksum | AP-6 | Keys: hash SHA-256. ML model weights: SHA-256 checksum. Không lưu plaintext. | PM-F02, ST-F04 |
| NUMERIC precision | AP-7 | Tất cả probability, score, price, revenue dùng NUMERIC(p,s). Không bao giờ dùng FLOAT. | Toàn bộ codebase |
| Soft update lookup | AP-8 | Sửa plan/pricing tạo version mới thay vì overwrite. Record cũ active với khách legacy. | PM-F07 |
| Compound PK junction | AP-1 | Junction tables (role_permissions, user_roles, project_members) dùng compound PK (a_id+b_id), không auto-increment. | EP-F00a, EP-F03, ST-F02 |
| Fail-secure PDP | AP-Authz-1 | PDP timeout/error = DENY. Không bao giờ default ALLOW khi không chắc. | EP-F00a.4 |
| is_actioned audit | AP-Billing-2 | is_actioned = true phải được audit trail bắt buộc. Không cho bulk mark-actioned không có evidence. | EP-F08 (is_actioned) |
| Partition by month | AP-Partition-1 | decision_events, audit_logs, pipeline_runs, authorization_decisions: PARTITION BY RANGE MONTHLY. | SH-F04, EP-F08 |

---

## IX. Dependencies & Integration Map

```
Private Key (PM-F02)
    └→ Onboarding (EP-F01)
         └→ Pipeline Wizard (EP-F06)
              ├→ Bronze/Silver/Gold (EP-F04/05/06)
              │    └→ Knowledge Graph (EP-F21)
              │         └→ Blast Radius (EP-F22)
              │         └→ MCP Server (SH-F10)
              ├→ Multi-tier Analysis (EP-F08)
              │    ├→ Churn Prediction → is_actioned
              │    ├→ Insights Engine (EP-F10) ← Knowledge Base
              │    ├→ Analysis Frameworks (EP-F09)
              │    └→ Chart Library (EP-F14)
              └→ Reports (EP-F13) ← Chart Library + Insights

is_actioned (EP-F08)
    └→ North Star Metric
    └→ ROI Hybrid Billing Engine (SH-F09)
    └→ Unique Billing (SH-F01)
    └→ Billing Monitor (PM-F04)

LLM Infrastructure (SH-F05)
    ├→ Insights Engine (EP-F10)
    ├→ Analysis Advanced (EP-F08)
    ├→ Knowledge Graph Embeddings (EP-F21.5)
    └→ Report Auto-gen (EP-F13)

Guardrails (SH-F06a)
    └→ All LLM calls (internal + external)

Authorization PDP (EP-F00a.4)
    └→ Every API endpoint (cross-portal)

Audit Log (SH-F04)
    └→ Every write action (cross-platform)
         ← Kafka async publish
```

---

## X. Glossary

| Thuật ngữ | Định nghĩa |
|-----------|-----------|
| `unique_customers_billed` | COUNT(DISTINCT customer_external_id) per enterprise per billing_month — unit billing của Kaori AI |
| `revenue_at_risk` | Tổng doanh thu dự kiến mất nếu HIGH risk customers churn. NUMERIC(12,2). |
| `is_actioned` | Boolean: enterprise đã thực hiện action (retention/mitigate) với customer HIGH risk. Cơ sở ROI Hybrid. |
| `churn_probability` | NUMERIC(5,4) — xác suất customer rời bỏ. Output từ churn model. |
| `top_factors` | JSONB — ≥3 nhân tố giải thích quyết định AI bằng tiếng Việt business language. |
| `quality_score` | NUMERIC(5,4) — điểm chất lượng data per column. |
| `North Star Metric` | SUM(revenue_at_risk WHERE is_actioned=true) — KPI duy nhất đo value thực tế của Kaori AI. |
| Bronze/Silver/Gold | 3 lớp Medallion Architecture: Bronze (raw), Silver (cleaned+validated), Gold (business-ready views). |
| Knowledge Graph | Graph liên kết toàn bộ data assets: Dataset, Column, Metric, Model, Insight, Report, User. |
| Blast Radius | Pre-change impact analysis — cảnh báo downstream effect trước khi thay đổi schema/metric. |
| MCP | Model Context Protocol — JSON-RPC 2.0 protocol cho AI tools (Claude/Cursor/ChatGPT) kết nối với Kaori. |
| PDP | Policy Decision Point — service đưa ra quyết định ALLOW/DENY cho mọi request. |
| RBAC | Role-Based Access Control — phân quyền theo role cố định. |
| ABAC | Attribute-Based Access Control — phân quyền theo attribute động (department, time, IP...). |
| PILOT Plan | Plan thử nghiệm 30 ngày, 1M VND, 500 khách. Entry wedge sales process. |
| ROI Hybrid | Pricing model Phase 2: Base fee + 1.5% × revenue_at_risk actioned (capped 20M/tháng). |
| Guardrails | Layer validate input/output LLM — chặn PII leak, hallucination, prompt injection. |
| fan-out delivery | Gửi report song song đến nhiều enterprise cùng lúc từ Studio. |

---

*Tạo bởi: Principal Product Owner · v3.0 · 2026-04-21*
*Source of Truth: Feature Tree v2.5 (Feature_Tree_Kaori_AI_with_Routes.xlsx / .md)*
*Thay thế hoàn toàn: Kaori_AI_BRD_v2.0.docx (tên cũ: KISE AI Platform BRD)*
