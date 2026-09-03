# KAORI AI PLATFORM
# Business Requirements Document — Version 3.2

---

**Phát hiện rủi ro · Bảo vệ doanh thu · Ra quyết định bằng dữ liệu**

| Thuộc tính | Giá trị |
|-----------|---------|
| Phiên bản | 3.2 — Unified Edition |
| Ngày phát hành | 2026-04-21 |
| Trạng thái | Active |
| Thay thế | BRD v3.0 + BRD v3.1 (System-Ready Supplement) |
| Dành cho | CEO · Product · Tech Lead · Business Analyst |
| Source of Truth | Feature Tree v2.5 (Feature_Tree_Kaori_AI_with_Routes.xlsx) |

---

## Lịch sử phiên bản

| Version | Ngày | Thay đổi chính |
|---------|------|---------------|
| v1.0 | 2025 | BRD ban đầu — KISE AI, churn-only |
| v2.0 | 2025 | Mở rộng feature set, thêm Studio & Personal Portal |
| v3.0 | 2026-04-21 | Rebranding KAORI AI, đồng bộ Feature Tree v2.5, thêm 20+ module |
| v3.1 | 2026-04-21 | System-Ready Supplement — 5 dimensions kỹ thuật |
| **v3.2** | **2026-04-21** | **Unified Edition — merge v3.0 + v3.1, tối ưu cho Word export** |

---

# I. Tóm Tắt Điều Hành

## Kaori AI là gì?

**Kaori AI Platform** là nền tảng SaaS B2B giúp doanh nghiệp vừa và nhỏ (SME) tại Việt Nam chuyển đổi dữ liệu thô thành quyết định kinh doanh có thể hành động ngay — không cần data engineer, không cần kiến thức kỹ thuật.

**Tagline:** *"Upload dữ liệu sáng, biết khách nào sắp rời chiều."*

## Bài toán

- 60–80% SME Việt Nam có dữ liệu bán hàng nhưng không được tổ chức tốt
- Không có đội data nội bộ để phân tích
- Report thủ công mất 1–2 tuần, lỗi thời khi đến tay Manager
- Không biết bao nhiêu khách sắp rời, bao nhiêu doanh thu đang mất

**Hậu quả:** Quyết định dựa trên cảm tính, không có bằng chứng → churn cao, doanh thu giảm, chi phí tăng.

## Giải pháp: 5 bước từ Upload đến Insight

Kaori AI hướng dẫn người dùng qua **Pipeline Wizard 5 bước** không cần code:

**Bước 1 — Tải dữ liệu** · Kéo thả file CSV/Excel/JSON vào hệ thống.

**Bước 2 — Nhận diện schema** · AI tự động phát hiện cấu trúc dữ liệu, mapping cột.

**Bước 3 — Làm sạch no-code** · AI gợi ý các quy tắc làm sạch, user bật/tắt, xem trước kết quả.

**Bước 4 — Chọn phân tích** · Chọn loại phân tích (churn, segmentation, forecast...) và chạy.

**Bước 5 — Nhận kết quả** · Xem danh sách khách HIGH risk, doanh thu đang có nguy cơ, và "Nên làm gì" từ AI.

## Khác biệt cốt lõi

| Đặc điểm | Kaori AI | Thị trường hiện tại |
|----------|----------|---------------------|
| No-code Wizard | Wizard 5 bước dẫn dắt từ đầu đến cuối | Cần SQL / Python / kỹ sư |
| Explainability | Mọi dự đoán có ≥3 lý do bằng tiếng Việt | Black-box output |
| Privacy LLM | Qwen nội bộ mặc định, external AI là opt-in | Gửi toàn bộ data ra ngoài |
| ROI Billing | Trả tiền cho "khách được bảo vệ", không phải API calls | Trả theo rows / API call |
| Knowledge Graph | Toàn bộ data asset liên kết, traceable | Silos dữ liệu |
| MCP Integration | Claude / Cursor / ChatGPT kết nối trực tiếp | Không có |

## ROI Narrative

Một enterprise bán lẻ có 3,000 khách và doanh thu trung bình 1,5 triệu/khách/tháng:

- Kaori AI phát hiện 150 khách HIGH risk (doanh thu at risk = 225M VND)
- Enterprise thực hiện retention campaign với 100 trong số đó
- Giả sử giữ lại được 40% → bảo vệ 90M VND doanh thu
- Chi phí plan ENT MID: 5M VND/tháng
- **ROI tháng đó: 18x**

---

# II. Thị Trường, Định Giá & Người Dùng

## II.1 Market Sizing — Vietnam

| Phân khúc | Ước tính | Ghi chú |
|-----------|---------|---------|
| TAM | ~800,000 SME bán lẻ | Doanh thu 5–500 tỷ VND/năm |
| SAM | ~80,000 SME (10%) | Đã có ERP/POS/CRM, có dữ liệu cơ bản |
| SOM | ~500 khách (năm 1) | HN + HCM, team marketing/data |
| Phase 1 Target | 5 pilot customers | Chứng minh 30-day ROI |
| Phase 2 Target | 25 customers | MRR ≥100M VND |
| Phase 3 Target | 100 customers | MRR ≥500M VND |

## II.2 Mô Hình Định Giá — ROI-Hybrid Pricing

### Nguyên tắc billing

Đơn vị tính tiền của Kaori AI là **unique_customers_billed** — số khách hàng *duy nhất* của doanh nghiệp được hệ thống phân tích trong tháng. Cùng một khách chạy phân tích 10 lần vẫn chỉ tính 1 lần — không thể bị gaming.

> **Quy tắc bất biến:** Billing = số khách unique, không phải số lần API call hay số dòng dữ liệu.

### Bảng giá

| Plan | Tên gọi | Giá/tháng (VND) | Users | Khách tối đa | Overage |
|------|---------|-----------------|-------|--------------|---------|
| PILOT | Dùng thử 30 ngày | 1,000,000 | 3 | 500 | Không — hết quota thì upgrade |
| ENT BASIC | Doanh nghiệp cơ bản | 2,000,000 | 5 | 1,000 | +500,000 / 1,000 khách thêm |
| ENT MID | Doanh nghiệp trung cấp | 5,000,000 | 20 | 4,000 | +400,000 / 1,000 khách thêm |
| ENT MAX | Doanh nghiệp tối đa | 8,000,000 | Không giới hạn | 10,000 | +250,000 / 1,000 khách thêm |
| ENT ROI | ROI Hybrid (Phase 2) | 8M + 1.5% doanh thu bảo vệ | Không giới hạn | 10,000+ | Cap 20M/tháng |

### ROI Hybrid (Phase 2)

ENT ROI là tier cao cấp dành cho enterprise đã có ≥3 tháng dữ liệu và muốn align billing với kết quả thực tế:

- **Phí cố định:** 8,000,000 VND/tháng (bằng ENT MAX)
- **Phí ROI:** 1.5% × tổng doanh thu được bảo vệ trong tháng
- **Cap tối đa:** 20,000,000 VND/tháng tổng
- **Điều kiện:** Phải ở ENT MAX, đã dùng ≥3 tháng, phải opt-in

**Ví dụ:** Enterprise bảo vệ được 1 tỷ VND doanh thu → phí ROI = 15M → tổng hóa đơn = 23M → cap tại 20M → **ROI = 50x**.

## II.3 Người Dùng (User Personas)

| Persona | Chức danh | Pain Point chính | Goal với Kaori AI |
|---------|-----------|-----------------|-------------------|
| **Enterprise Manager** | CMO / CEO SME | Không biết khách nào sắp rời. Report chậm. | Dashboard AI, biết revenue at risk mỗi tuần |
| **Enterprise Analyst** | Marketing Exec / Data Analyst | Data bẩn. Không biết Python/SQL. | Chạy pipeline no-code, xem insights |
| **Kaori Staff** | Data Scientist / ML Engineer | Mỗi client có format khác. Khó scale. | Studio: build model, gửi báo cáo cho enterprise |
| **Platform Admin** | Kaori CTO / Tech Lead | Monitor platform. Billing accurate. | Tạo workspace, theo dõi quota, health dashboard |
| **Personal User** | Freelancer / Người đi làm | Không có tool track goals + data cá nhân. | Upload data, track goals, AI suggestions |

---

# III. Tổng Quan Nền Tảng

## III.1 Kiến Trúc 4 Portal

Kaori AI được tổ chức thành 4 portal độc lập, mỗi portal phục vụ một nhóm người dùng riêng:

| Portal | URL | Đối tượng | Mô tả |
|--------|-----|-----------|-------|
| **P1 — Platform Manager** | /p1 | Kaori AI nội bộ | Back-office quản lý toàn bộ platform — workspace, billing, health, LLM |
| **P2 — Enterprise Portal** | /p2 | Doanh nghiệp khách hàng | Portal chính — pipeline, phân tích, insights, reports, knowledge graph |
| **P3 — Studio** | /p3 | Kaori Staff + Enterprise Analyst | Môi trường làm việc — model registry, project, report composer, prompt tuning |
| **P4 — Personal Portal** | /p4 | Cá nhân (B2C) | Self-signup, upload data cá nhân, goals/plans, AI suggestions |

## III.2 Luồng Giá Trị Cốt Lõi

Luồng chính đi qua P2 — Enterprise Portal:

**Dữ liệu thô** → Bronze Layer (lưu nguyên bản) → Silver Layer (làm sạch, validate) → Gold Layer (business-ready views) → **Phân tích AI** → **Insights có thể hành động** → **Quyết định được ghi nhận** → **Billing & ROI đo lường**.

## III.3 Hạ Tầng Kỹ Thuật Chính

| Thành phần | Công nghệ | Vai trò |
|-----------|-----------|---------|
| Frontend | Next.js 14 + TypeScript + Tailwind | 4 portal (P1–P4) |
| Backend Java | Spring Boot 3 + Java 21 | Identity, Auth, Billing, Workflow, Audit |
| Backend Python | FastAPI + Python 3.12 | Pipeline, Analysis, LLM, Insights, Knowledge Graph, MCP |
| Database | PostgreSQL 16 | Schema riêng per tenant (DDD bounded context) |
| Cache | Redis 7 | Session, rate limit, quota flags, real-time |
| Messaging | Apache Kafka | Async events giữa services |
| File Storage | MinIO (S3-compatible) | File upload, Bronze layer |
| LLM Nội bộ | Qwen 2.5 qua vLLM | Privacy-first inference mặc định |
| LLM Ngoài | OpenAI / Claude / Gemini | Opt-in, PII masking, user confirmation |

---

# IV. Danh Mục Tính Năng

> Tài liệu này liệt kê các module và nhóm tính năng chính. Danh sách đầy đủ 986 tính năng và route URL xem tại **Feature Tree v2.5** (Feature_Tree_Kaori_AI_with_Routes.xlsx).
>
> **Ký hiệu Phase:** Ph1 = MVP (T1–T4) · Ph2 = Scale (T5–T12) · Ph3 = Full Platform (T13–T24)

## IV.1 Portal 1 — Platform Manager (P1)

Dành cho đội Kaori AI nội bộ. Không có self-signup. Toàn bộ action đều để audit log.

| Module | Mô tả | Tính năng chính | Roles | Phase |
|--------|-------|-----------------|-------|-------|
| **Authentication** | Đăng nhập nội bộ, bảo mật cao | MFA bắt buộc SUPER_ADMIN, rate limit 5 lần, IP whitelist, session management | SUPER_ADMIN, ADMIN, SUPPORT | Ph1 |
| **Workspace Management** | CRUD workspace cho từng enterprise | Tạo / sửa / deactivate / reactivate workspace; gắn plan; filter; export CSV | SUPER_ADMIN, ADMIN | Ph1 |
| **Private Key Management** | Sinh key onboarding cho enterprise | Generate key (hiển thị 1 lần duy nhất), revoke, xem lịch sử dùng | SUPER_ADMIN, ADMIN | Ph1 |
| **Platform Admin Management** | Quản lý đội nội bộ | Invite admin, gán role, deactivate, enforce MFA, force logout | SUPER_ADMIN | Ph1 |
| **Billing Monitor** | Giám sát doanh thu toàn platform | Dashboard MRR, drill-down per workspace, quota usage, auto-alert >80%, export | SUPER_ADMIN, ADMIN, SUPPORT (read) | Ph1 |
| **Pilot Conversion Tracking** | Theo dõi Pilot → ENT conversion | Funnel kanban, conversion rate, D25/D30 auto-trigger, 1-click upgrade | SUPER_ADMIN, ADMIN | Ph1 |
| **Platform Health Dashboard** | Visibility toàn platform realtime | KPI cards, trend 30 ngày, alert widget, auto-refresh 5 phút | SUPER_ADMIN, ADMIN, SUPPORT | Ph1 |
| **Subscription Plans Config** | CRUD plan (giá, quota, features) | Sửa plan tạo version mới (không overwrite), deactivate plan cũ | SUPER_ADMIN, ADMIN | Ph1 |
| **LLM Provider Management** | Quản lý toàn bộ LLM stack | Model catalog, API key (encrypted), token quota, privacy default, prompt templates | SUPER_ADMIN, ADMIN | Ph1 |

## IV.2 Portal 2 — Enterprise Portal (P2)

Portal lớn nhất — 24 module. Đây là nơi enterprise tạo ra giá trị từ dữ liệu của họ.

| Module | Mô tả | Tính năng chính | Roles | Phase |
|--------|-------|-----------------|-------|-------|
| **Authentication** | Đăng nhập enterprise | Invite activation, JWT, MFA optional, SSO (Ph2), rate limit | MANAGER, ANALYST, OPERATOR, VIEWER | Ph1 |
| **Authorization (RBAC/ABAC)** | Phân quyền đa tầng | RBAC system roles, custom roles (Ph2), ABAC attribute-based (Ph2), Policy Builder UI (Ph2), Hybrid PDP, audit log | All roles | Ph1 (RBAC) / Ph2 (ABAC) |
| **Organization Branding** | Tuỳ chỉnh thương hiệu | Logo, màu sắc, theme, custom subdomain (Ph2), email/PDF branding | MANAGER | Ph1 |
| **Onboarding & Pilot Flow** | Activation end-to-end | Nhập private key, điền info, upload logo, invite team, D25/D30 upgrade prompt | MANAGER | Ph1 |
| **Enterprise Dashboard** | Trang chủ tổng quan | KPI ngành, widget "Doanh thu đang được bảo vệ", quota gauge, alert, quick actions | All roles | Ph1 |
| **User & Role Management** | CRUD thành viên | Invite, multi-role, deactivate, enforce min 1 MANAGER | MANAGER | Ph1 |
| **Medallion Architecture** | Lưu trữ 3 lớp Bronze/Silver/Gold | Bronze (raw), Silver (cleaned), Gold (business-ready views), lineage tracking | Hệ thống | Ph1 |
| **Data Pipeline Wizard** | Wizard 5 bước no-code | Upload → Schema → Clean → Analyze → Results; pipeline scheduling (Ph2) | MANAGER, ANALYST | Ph1 |
| **Auto Database Design** | AI thiết kế schema từ data pattern | Đề xuất schema, DDL, ERD, form nhập liệu, migration scripts | MANAGER, ANALYST | Ph1 |
| **Multi-tier Analysis** | Phân tích 3 cấp | Basic (thống kê), Intermediate (segmentation, cohort, RFM, A/B test), Advanced (ML churn, XGBoost), Sales Forecast, LTV, Inventory Opt (Ph2) | MANAGER, ANALYST | Ph1/Ph2 |
| **Analysis Frameworks** | Framework kinh doanh AI-filled | SWOT, 6W2H, Fishbone, MoM/YoY; custom framework builder (Ph2) | MANAGER, ANALYST | Ph1 |
| **Insights Engine** | "Chuyện gì · Tại sao · Nên làm gì" | LLM sinh 3 tầng insight, citation, confidence score, knowledge base RAG, export PDF | MANAGER, ANALYST | Ph1 |
| **Risk Management** | Quản lý rủi ro từ data AI | Risk radar, auto-detect anomaly, score, assign owner, state machine, alert escalate | MANAGER, ANALYST | Ph1 |
| **Strategy Builder** | Xây dựng chiến lược từ insights | OKR canvas, OGSM, AI đề xuất strategy, Gantt roadmap, export PDF/PPT | MANAGER | Ph1 |
| **Reports Management** | Tạo và phân phối báo cáo | Auto-gen (LLM), Report Builder drag-drop, template library, export PDF/PPT/DOCX/XLSX | MANAGER, ANALYST | Ph1 |
| **Chart & Visualization Library** | ~100 loại biểu đồ | So sánh, xu hướng, tỷ lệ, phân phối, quan hệ, KPI cards, bản đồ Việt Nam, Gantt, cohort; customization, export | All roles | Ph1 |
| **AI Decision Log** | Log bất biến quyết định AI | List/filter/search/sort/export CSV; immutable — không edit/delete | All roles | Ph1 |
| **Decision Detail & Override** | Chi tiết quyết định + override | SHAP top 3 factors tiếng Việt, override form (Operator+), feedback retrain, is_actioned | MANAGER, OPERATOR, ANALYST | Ph1/Ph2 |
| **Workflow Builder** | Automation no-code | Canvas drag-drop, trigger đa loại, action library (email/webhook/CRM/Slack), versioning, rollback | MANAGER | Ph2 |
| **Alert Rules** | Threshold-based alerts | CRUD rule, multi-channel, test notification, rate limit 1/5 phút/rule | MANAGER | Ph2 |
| **Subscription & Quota** | Tự quản lý quota/plan | Gauge quota, overage forecast, warning 80%/critical 95%, upgrade 1-click, contact sales | MANAGER, ANALYST (view) | Ph1 |
| **ROI Billing Report** | Báo cáo billing ROI | Breakdown base + overage + ROI bonus, download PDF/Excel | MANAGER | Ph2 |
| **Data Knowledge Graph** | Graph asset data toàn doanh nghiệp | 11 node types, 12 edge types, visualize, lineage tracing, semantic search NL, API GraphQL/REST | MANAGER, ANALYST | Ph2 |
| **Blast Radius Analysis** | Pre-change impact analysis | Dry-run simulate, downstream list, severity scoring, approval workflow CRITICAL, safe-change AI assistant | MANAGER, DATA STEWARD | Ph2 |

## IV.3 Portal 3 — Studio (P3)

Dành cho Kaori Staff và Enterprise Analyst được gán scope. Isolation theo enterprise.

| Module | Mô tả | Tính năng chính | Roles | Phase |
|--------|-------|-----------------|-------|-------|
| **Authentication** | Đăng nhập Studio | MFA bắt buộc Kaori Staff Admin, detect role type, rate limit | KAORI_STAFF, ENTERPRISE_ANALYST | Ph1 |
| **Studio Home** | Trang chủ | Projects được assign, activity feed 50 records, shortcuts, isolation per analyst | All Studio roles | Ph1 |
| **Project Management** | Quản lý project | List/filter/create/archive project, auto-assign creator as LEAD | KAORI_STAFF, ANALYST (own) | Ph1 |
| **Project Detail** | Chi tiết project | Tabs: Members (N-N), Models, Reports, Datasets snapshot; edit chỉ LEAD | KAORI_STAFF, LEAD | Ph1 |
| **Model Registry & Version** | Quản lý phiên bản model ML | Checksum SHA-256, metrics NUMERIC, state machine DRAFT→STAGING→DEPLOYED→ARCHIVED, promote (+2% accuracy gate), rollback | KAORI_STAFF | Ph1 |
| **Training Log** | Log training bất biến | Chart loss/accuracy, compare epoch, hyperparameters, dataset info; readonly | KAORI_STAFF, ANALYST | Ph1 |
| **Report Composer & Delivery** | Tạo và gửi báo cáo cho enterprise | TipTap editor, attach, insert chart từ Gold layer, fan-out delivery, isolation analyst | KAORI_STAFF, ANALYST (own scope) | Ph1 |
| **Custom LLM Prompt Tuning** | Tuỳ chỉnh prompt chuyên ngành | Template per ngành/tác vụ, test, version, share enterprise, A/B test 2 version | KAORI_STAFF | Ph1 |
| **Studio Settings** | Cài đặt thành viên Studio | Invite, đổi type KAORI_STAFF/ANALYST, scope enterprise, deactivate, enforce ≥1 admin | KAORI_STAFF Admin | Ph1 |

## IV.4 Portal 4 — Personal Portal (P4)

B2C, self-signup, mobile-first, GDPR-compliant.

| Module | Mô tả | Tính năng chính | Phase |
|--------|-------|-----------------|-------|
| **Authentication** | Self-signup đa kênh | Email/phone, OAuth Google/Facebook/Apple, OTP, GDPR delete account | Ph1 |
| **Personal Dashboard** | Tổng quan cá nhân | KPI goals, streak badge, stats NUMERIC(12,4), AI suggestions unread, chart 7 ngày | Ph1 |
| **Data Upload** | Upload dữ liệu cá nhân | 4 type: HEALTH/FINANCE/PRODUCTIVITY/GENERIC, virus scan, checksum SHA-256, status lifecycle | Ph1 |
| **Data Library** | Thư viện file | List/filter, preview 10 dòng, soft-delete 30 ngày + restore | Ph1 |
| **Personal Pipeline** | Wizard cá nhân | Wizard 5 bước, chỉ Basic analysis; upgrade để mở thêm tầng | Ph1 |
| **Goals & Plans** | Mục tiêu 3 tầng | Goal → Plan → Strategy tree, drag-drop reorder, progress circle, max 10 goals active | Ph1 |
| **Goal Detail & Tracking** | Chi tiết + tracking | Chart target vs actual, plans accordion, strategy checklist, archive | Ph1 |
| **Performance Tracking** | Quick-log hàng ngày | Quick-log value + note, 1 log/goal/day, line chart, calendar heatmap GitHub-style | Ph1 |
| **AI Suggestions** | Gợi ý cá nhân hóa | List sorted relevance, Accept/Dismiss/Later, filter, unread badge | Ph1 |
| **Personal Customization** | Tuỳ chỉnh giao diện | Avatar, theme light/dark, accent color, language VN/EN | Ph1 |

## IV.5 Shared / Hệ Thống Dùng Chung

| Module | Mô tả | Phase |
|--------|-------|-------|
| **Unique Billing Engine** | Aggregate DISTINCT customers, chống gaming, feed invoice | Ph1 |
| **Multi-tenant Isolation** | Inject enterprise_id mọi query, fail-secure 403 | Ph1 |
| **Explainability Layer** | SHAP → top ≥3 factors tiếng Việt, mọi prediction | Ph1 |
| **Audit Log** | Immutable, Kafka async, partition monthly, retention 2 năm | Ph1 |
| **Internal LLM (Qwen + vLLM)** | Privacy-first LLM mặc định, rate limit per plan | Ph1 |
| **External AI Gateway** | OpenAI/Claude/Gemini, PII masking, retry/fallback, cost tracking | Ph1 |
| **Guardrails Validation** | Input/output guards: PII, prompt injection, hallucination, citation check | Ph1 |
| **Medallion Data Warehouse** | Bronze/Silver/Gold storage engine, lineage backbone | Ph1 |
| **Chart Rendering Engine** | Server-side render cho PDF/PPT export, brand theme | Ph1 |
| **ROI Hybrid Billing Engine** | Tính ROI bonus = 1.5% × revenue_protected, cap 20M/tháng | Ph2 |
| **MCP Server** | Expose Knowledge Graph + tools qua JSON-RPC 2.0 cho Claude/Cursor/ChatGPT | Ph2 |
| **Agent Framework** | Multi-agent orchestration (Planner/Analyzer/Critic/Explainer...) | Ph3 |
| **Compliance & Certification** | SOC 2 Type II, GDPR, ISO 27001, EU AI Act | Ph3 |
| **Partner / ISV API Marketplace** | Partner API, marketplace, revenue sharing | Ph3 |

## IV.6 Payment & Subscription (Cross-portal)

| Module | Tính năng chính | Phase |
|--------|-----------------|-------|
| **Payment Methods** | Thẻ Visa/Master (Stripe), VietQR, Momo / VNPay / ZaloPay, set default | Ph1 |
| **Invoice & Billing** | Auto-generate invoice PDF hàng tháng, gửi email, hóa đơn điện tử (NĐ 123/2020), thanh toán, export thuế | Ph1 |
| **Subscription Lifecycle** | Auto-renewal, upgrade/downgrade seamless, pause, cancel, refund | Ph1 |

---

# V. Các Luồng Hệ Thống Cốt Lõi

## V.1 Luồng Pipeline → Billing → Invoice

Đây là luồng tạo ra doanh thu cho Kaori AI — từ khi enterprise chạy phân tích đến khi hóa đơn được thanh toán.

**Bước 1 — Chạy Pipeline Wizard:** Enterprise Analyst kéo thả file, hoàn thành 5 bước wizard. Khi Step 5 kết thúc, hệ thống ghi nhận toàn bộ khách hàng được phân tích vào một bảng trung gian.

**Bước 2 — Đếm khách unique:** Mỗi ngày, một tiến trình nền tự động đếm số khách hàng *duy nhất* của từng enterprise trong tháng hiện tại. Đây là con số `unique_customers_billed` — chỉ tính theo khách unique, không tính số lần chạy hay số dòng dữ liệu.

**Bước 3 — Kiểm tra quota:** Nếu số khách unique vượt 80% hạn mức của plan, hệ thống tự động gửi cảnh báo cho Platform Admin và hiển thị banner trong Enterprise Portal. Khi vượt 95%, tính năng phân tích mới bị tạm dừng và Enterprise thấy modal yêu cầu nâng cấp.

**Bước 4 — Tính hóa đơn cuối tháng:** Ngày 1 của tháng tiếp theo, hệ thống tính: Phí cơ bản (theo plan) + Overage (nếu vượt quota) + Chi phí LLM token + ROI bonus (nếu opt-in ENT ROI). Hóa đơn PDF được sinh tự động và gửi email.

**Bước 5 — Thanh toán:** Hệ thống tự động charge phương thức thanh toán mặc định. Nếu thất bại, retry 3 lần (ngày 1, 3, 7). Sau ngày 14 không thanh toán, workspace chuyển sang trạng thái quá hạn.

```
Pipeline Run Hoàn thành
    → Ghi nhận khách unique vào bảng trung gian
    → Cron ngày 1 tháng: tính hóa đơn (base + overage + LLM + ROI bonus)
    → Sinh Invoice PDF → gửi email
    → Charge payment method → ghi nhận thanh toán
```

## V.2 Luồng is_actioned → North Star → ROI Billing

Đây là luồng tạo ra **giá trị có thể đo lường** của Kaori AI — kết nối hành động của enterprise với doanh thu được bảo vệ.

**is_actioned là gì?** Sau khi AI phát hiện khách hàng HIGH risk (có nguy cơ rời cao), Enterprise Manager hoặc Analyst nhấn nút "Đã xử lý" và nhập mô tả hành động đã thực hiện (ví dụ: "Gửi voucher giảm giá 20%"). Đây là xác nhận rằng enterprise đã hành động dựa trên gợi ý của AI.

**North Star Metric được tính như thế nào?** Mỗi ngày, hệ thống tổng hợp: tổng `revenue_at_risk` của tất cả khách HIGH risk đã được đánh dấu "Đã xử lý" trong tháng đó. Con số này — gọi là `revenue_protected` — là North Star Metric của Kaori AI.

**Tại sao quan trọng với Billing?** Đối với enterprise opt-in ENT ROI (Phase 2), phí ROI bonus được tính dựa trên `revenue_protected`. Điều này tạo ra alignment hoàn toàn: Kaori AI chỉ thu thêm tiền khi enterprise thực sự hành động và bảo vệ doanh thu.

```
Khách HIGH risk được phát hiện (churn_probability cao)
    → Enterprise nhấn "Đã xử lý" + nhập lý do hành động
    → is_actioned = true, ghi vào Decision Events (immutable)
    → Cron hàng ngày: tổng hợp revenue_protected = Σ revenue_at_risk (is_actioned=true, HIGH)
    → Dashboard widget cập nhật: "X triệu VND đang được bảo vệ tháng này"
    → Cuối tháng: ROI billing = 1.5% × revenue_protected (cap 20M)
```

**Anti-gaming:** Mỗi lần đánh dấu "Đã xử lý" phải nhập lý do (tối thiểu 10 ký tự). Không cho phép đánh dấu hàng loạt không có bằng chứng. Toàn bộ action được ghi vào audit log immutable.

## V.3 Luồng Subscription → Quota → Feature Blocking

Luồng này đảm bảo enterprise không sử dụng vượt quota mà không biết — và có đường nâng cấp rõ ràng.

**Trạng thái bình thường (dưới 80%):** Enterprise dùng bình thường. Quota gauge hiển thị màu xanh. Dashboard và pipeline chạy không giới hạn.

**Cảnh báo (80–94%):** Banner cam xuất hiện trong Enterprise Portal với thông báo đã dùng X% quota và CTA "Nâng cấp để tiếp tục phân tích". Email cảnh báo cũng được gửi tự động cho Platform Admin.

**Ngưỡng nguy kịch (95–99%):** Modal đỏ xuất hiện khi load trang, thông báo sắp hết quota. Tính năng tạo phân tích mới bị tạm dừng. Enterprise có thể xem kết quả cũ nhưng không tạo mới.

**Hết quota (100%):** Mọi tính năng phân tích mới bị block hoàn toàn cho đến khi nâng cấp hoặc bước sang tháng mới.

**Nâng cấp 1-click:** Enterprise chọn plan mới, thanh toán, hệ thống ngay lập tức: cập nhật quota limit, xóa các cờ block, enterprise tiếp tục dùng được ngay. Không mất data.

```
Cron daily tính quota usage
    → Dưới 80%: không làm gì
    → 80–94%: hiển thị banner cam + email cảnh báo
    → 95–99%: hiển thị modal đỏ + block phân tích mới
    → 100%: block hoàn toàn cho đến khi nâng cấp hoặc sang tháng mới
```

---

# VI. Chỉ Số & Logic Dữ Liệu Quan Trọng

## VI.1 Ba Chỉ Số Cốt Lõi

### unique_customers_billed

**Định nghĩa:** Số khách hàng *duy nhất* của một enterprise được hệ thống phân tích trong một tháng.

**Cách tính:** Đếm distinct `customer_external_id` trong tháng hiện tại, bất kể khách đó đã được chạy phân tích bao nhiêu lần.

**Tại sao quan trọng:** Đây là đơn vị billing duy nhất của Kaori AI. Refresh cùng 1,000 khách 10 lần vẫn chỉ tính 1,000 — không thể bị gaming bằng cách chia nhỏ batch hoặc chạy lại nhiều lần.

**Cập nhật:** Mỗi ngày bởi tiến trình nền tự động.

---

### revenue_at_risk

**Định nghĩa:** Tổng doanh thu dự kiến bị mất nếu các khách hàng HIGH risk thực sự rời bỏ doanh nghiệp.

**Cách ước tính:** Doanh thu trung bình/tháng của khách × xác suất churn × số tháng tới (mặc định 3 tháng).

**Hiển thị tại:** Kết quả Pipeline Step 5 (per khách hàng) + Dashboard widget (tổng hợp) + Decision Detail.

**Giá trị:** Giúp enterprise ưu tiên — không phải mọi khách HIGH risk đều có giá trị như nhau. Khách có revenue_at_risk 50M nên được xử lý trước khách 500K.

---

### revenue_protected (North Star Metric)

**Định nghĩa:** Tổng `revenue_at_risk` của các khách HIGH risk đã được enterprise đánh dấu "Đã xử lý" (`is_actioned = true`) trong tháng.

**Công thức đơn giản:** `revenue_protected = Σ revenue_at_risk (is_actioned=true, risk_label='HIGH', trong tháng)`

**Tại sao là North Star?** Đây là con số duy nhất chứng minh Kaori AI tạo ra giá trị thực tế — không phải accuracy của model, không phải số pipeline chạy, mà là doanh thu thực tế được bảo vệ nhờ AI.

**Khi nào tốt?** Khi `revenue_protected` tăng tháng sau so với tháng trước → enterprise đang action nhiều hơn dựa trên AI → proof of value → churn thấp, upsell cao.

**Liên quan đến Billing:** Đây là cơ sở tính phí ROI bonus cho ENT ROI plan (Phase 2): `ROI bonus = 1.5% × revenue_protected (capped 20M VND/tháng)`.

## VI.2 Các Chỉ Số Phụ

| Chỉ số | Ý nghĩa | Phạm vi giá trị |
|--------|---------|----------------|
| `churn_probability` | Xác suất khách rời bỏ theo dự đoán ML | 0.0000 → 1.0000 |
| `quality_score` | Chất lượng dữ liệu của một cột, per pipeline run | 0.0000 → 1.0000 |
| `confidence_score` | Độ tin cậy của một insight từ Insights Engine | 0.0000 → 1.0000 |
| `action_rate` | Tỉ lệ HIGH risk customers đã được đánh dấu "Đã xử lý" | 0.0000 → 1.0000 |
| `llm_tokens_cost` | Chi phí LLM token trong tháng (tính vào hóa đơn) | NUMERIC(12,4) VND |
| `overage_fee` | Phí vượt quota = max(0, customers - quota) × unit_price | NUMERIC(12,2) VND |

## VI.3 Quy Tắc Dữ Liệu Bất Biến

Các quy tắc này được enforce ở tầng database và không thể bỏ qua:

| Quy tắc | Áp dụng cho | Ý nghĩa |
|---------|------------|---------|
| **DISTINCT billing** | Tất cả pipeline runs | Billing = đếm khách unique, không đếm lần chạy |
| **NUMERIC (không FLOAT)** | Mọi số tiền, xác suất, điểm | Tránh làm tròn sai — quan trọng với billing |
| **Immutable logs** | Audit log, decision events, step log | Không sửa/xóa record đã ghi |
| **Explainability bắt buộc** | Mọi prediction AI | Phải có ≥3 lý do tiếng Việt |
| **Privacy default = nội bộ** | Mọi LLM call | External AI chỉ dùng khi user xác nhận opt-in |
| **SHA-256 checksum** | Private key, model weights | Không lưu plaintext |
| **Soft update lookup** | Plan/pricing | Sửa plan tạo version mới, không overwrite |

---

# VII. Giao Diện & Điều Hướng

## VII.1 Cấu Trúc URL Tổng Quan

```
/p1  — Platform Manager (Kaori nội bộ)
  /p1/dashboard              Tổng quan platform
  /p1/workspaces             Quản lý workspace
  /p1/billing                Billing Monitor
  /p1/pilots                 Pilot Conversion Tracking
  /p1/admins                 Quản lý admin nội bộ
  /p1/plans                  Cấu hình subscription plans
  /p1/llm                    LLM Management

/p2  — Enterprise Portal (Khách hàng doanh nghiệp)
  /p2/dashboard              Trang chủ enterprise
  /p2/pipelines              Data Pipeline (Wizard + lịch sử)
  /p2/analysis               Analysis Hub
  /p2/insights               Insights Engine
  /p2/decisions              AI Decision Log
  /p2/knowledge-graph        Data Knowledge Graph
  /p2/blast-radius           Blast Radius Analysis
  /p2/reports                Reports Management
  /p2/charts                 Chart Library
  /p2/risks                  Risk Management
  /p2/strategy               Strategy Builder
  /p2/workflows              Workflow Builder (Ph2)
  /p2/subscription           Subscription & Quota
  /p2/billing/invoices       Hóa đơn

/p3  — Studio (Kaori Staff + Enterprise Analyst)
  /p3/home                   Trang chủ Studio
  /p3/projects               Quản lý project
  /p3/models                 Model Registry
  /p3/reports/composer       Report Composer
  /p3/prompts                Prompt Tuning

/p4  — Personal Portal (Cá nhân)
  /p4/dashboard              Dashboard cá nhân
  /p4/pipelines              Personal Pipeline
  /p4/goals                  Goals & Plans
  /p4/tracking               Performance Tracking
```

## VII.2 Breadcrumb Pattern

Mọi trang đều có breadcrumb theo pattern:

> **[Portal Name]** > **[Module Name]** > **[Screen Name]** > **[Item Name]**

Ví dụ:
- Platform Manager > Workspaces > Công ty ABC
- Enterprise Portal > Data Pipeline > Phân tích #12 > Kết quả
- Enterprise Portal > Quyết định AI > #d-1234 > Chi tiết

## VII.3 Guard Điều Hướng

Mọi deep link đều qua 5 lớp bảo vệ:

1. **Unauthenticated** → redirect về trang login của portal đó
2. **Wrong portal** (P2 user cố truy cập /p1/**) → 403 cross-portal
3. **Wrong tenant** (P2 user cố xem data workspace khác) → 403 cross-tenant
4. **Insufficient role** (VIEWER cố vào trang edit) → 403 role mismatch
5. **Feature locked** (PILOT user cố dùng tính năng Phase 2) → 402 Upgrade Required

## VII.4 Luồng Ví Dụ: Enterprise Analyst lần đầu dùng

1. Nhận email invite từ Manager → Click link → `/p2/auth/activate/:token`
2. Đặt mật khẩu lần đầu → `/p2/auth/first-login`
3. Redirect về dashboard → `/p2/dashboard` → thấy widget "Chưa có dữ liệu — Bắt đầu phân tích"
4. Click CTA → `/p2/pipelines/new/step-1-upload`
5. Kéo thả file CSV → Tự động chuyển Step 2 sau khi upload xong
6. Confirm column mapping → Step 3 → Review cleaning rules → Step 4 → Chọn Churn Prediction → Step 5
7. Xem kết quả: danh sách HIGH risk customers với revenue_at_risk
8. Click "Đã xử lý" trên khách hàng đầu tiên → Dashboard widget cập nhật
9. Export PDF report

---

# VIII. Phân Quyền

## VIII.1 Role Hierarchy

### Platform Manager (P1)

| Role | Scope | Capabilities |
|------|-------|-------------|
| SUPER_ADMIN | Toàn platform | Full access. MFA bắt buộc. Quản lý ADMIN. Platform config. |
| ADMIN | Toàn platform | Quản lý workspace, billing, pilot. Không xóa SUPER_ADMIN. |
| SUPPORT | Toàn platform | Read-only: workspace, billing. Write: support notes. |

### Enterprise Portal (P2)

| Role | Scope | Capabilities |
|------|-------|-------------|
| MANAGER | Toàn workspace | Full access trong workspace của mình. Invite users. Upgrade plan. Override AI decision. |
| ANALYST | Workspace (own scope nếu bị giới hạn) | Tạo pipeline, chạy analysis, xem kết quả, export, mark is_actioned. Không upgrade plan. |
| OPERATOR | Workspace | Xem kết quả, mark is_actioned, override decision. Không tạo pipeline. |
| VIEWER | Workspace | Xem dashboard, kết quả tổng hợp. Không tạo gì. Không export raw data. |

### Studio (P3)

| Role | Scope | Capabilities |
|------|-------|-------------|
| KAORI_STAFF | Toàn Studio | Full access. Gửi report đến mọi enterprise. |
| ENTERPRISE_ANALYST | Enterprise được gán scope | Chỉ thấy enterprise của mình. Gửi report trong scope. |
| LEAD (project role) | Project cụ thể | Edit project info, manage members trong project. |

### Personal Portal (P4)

| Role | Capabilities |
|------|-------------|
| PERSONAL_USER | Full access trong account của mình. Không xem data người khác. GDPR delete. |

## VIII.2 Nguyên Tắc Phân Quyền

- **Fail-secure:** Khi hệ thống phân quyền lỗi hoặc timeout → mặc định DENY, không bao giờ ALLOW.
- **Tenant isolation:** Mọi query đến database đều được inject `enterprise_id` filter tự động. Không có exception.
- **Min 1 Manager:** Mỗi enterprise phải có ít nhất 1 MANAGER active. Hệ thống từ chối deactivate Manager cuối cùng.
- **Privacy opt-in:** External AI chỉ được dùng sau khi user xác nhận modal. Mặc định là LLM nội bộ.
- **Cross-portal block:** P1/P2/P3/P4 là các hệ thống xác thực độc lập. User P2 không thể truy cập P1 dù dùng cùng email.

## VIII.3 Permission Matrix — Tính Năng Billing-Critical

| Action | SUPER_ADMIN (P1) | MANAGER (P2) | ANALYST (P2) | VIEWER (P2) |
|--------|-----------------|-------------|-------------|------------|
| Xem billing tổng platform | ✅ | ❌ | ❌ | ❌ |
| Xem quota usage workspace | ✅ | ✅ | ✅ (view) | ❌ |
| Upgrade plan | ✅ | ✅ | ❌ | ❌ |
| Mark is_actioned | ✅ | ✅ | ✅ | ❌ |
| Override AI decision | ✅ | ✅ | ❌ | ❌ |
| Xem invoice + download PDF | ✅ | ✅ | ✅ | ❌ |
| Thêm payment method | ✅ | ✅ | ❌ | ❌ |
| Export raw data (CSV) | ✅ | ✅ | ✅ | ❌ |
| Thay đổi privacy mode | ✅ | ✅ | ✅ (với confirm) | ❌ |

---

# IX. Lộ Trình Phát Triển

## IX.1 Phase 1 — Retail MVP (T1–T4)

**Mục tiêu:** 5 khách hàng trả tiền. Chứng minh ROI 30 ngày. Conversion Pilot→ENT ≥60%.

**Deliverables chính:**
- Pipeline Wizard 5 bước end-to-end (Upload → Churn Prediction → Results)
- Enterprise Dashboard với North Star widget
- Churn Model (XGBoost, accuracy ≥70%)
- Billing Engine (unique_customers_billed)
- Payment: VietQR + thẻ tín dụng
- Platform Manager: Workspace, Key, Billing Monitor, Pilot Tracking
- Studio: Model Registry, Report Composer cơ bản
- Personal Portal: Goals & Plans, Pipeline cá nhân
- Thị trường mục tiêu: Retail (chuỗi bán lẻ, F&B, thời trang)

**KPIs Phase 1:**

| KPI | Target |
|-----|--------|
| Paying customers | 5 |
| Pilot → ENT conversion | ≥ 60% |
| 30-day ROI visibility | ≥ 80% customers |
| Churn model accuracy | ≥ 70% |
| NPS sau 30 ngày | ≥ 7 |
| MRR | ≥ 10M VND |

## IX.2 Phase 2 — Scale & Expand (T5–T12)

**Mục tiêu:** 25 khách hàng. MRR ≥100M VND. ROI Hybrid pricing. Expand verticals.

**Deliverables mới so với Phase 1:**
- Sales Forecast (4 tuần) + Inventory Optimization + LTV Score
- Pipeline Scheduling (tự động weekly/monthly)
- is_actioned UI + North Star ROI tracking hoàn chỉnh
- ROI Hybrid Billing Engine (1.5% × revenue_protected)
- ABAC (Attribute-Based Access Control) + Custom Roles
- Data Knowledge Graph + Blast Radius Analysis
- Workflow Builder + Alert Rules
- MCP Server (kết nối Claude/Cursor/ChatGPT)
- Feedback Loop: auto-retrain từ is_actioned outcomes (accuracy target ≥80%)
- HR vertical pilot (1 enterprise)
- Payment: Momo + VNPay + ZaloPay

**KPIs Phase 2:**

| KPI | Target |
|-----|--------|
| Paying customers | 25 |
| MRR | ≥ 100M VND |
| Churn accuracy | ≥ 80% (sau feedback loop) |
| Customer retention 3 tháng | ≥ 85% |
| Pilot → ENT conversion | ≥ 70% |

## IX.3 Phase 3 — Full Platform (T13–T24)

**Mục tiêu:** 100 khách hàng. MRR ≥500M VND. Multi-vertical + compliance.

**Deliverables mới:**
- Finance vertical: Credit Scoring, Fraud Detection
- Logistics vertical
- AI Agent Framework (Planner/Analyzer/Critic/Explainer — production)
- Compliance: SOC 2 Type II + ISO 27001 + GDPR full + EU AI Act
- Partner / ISV API Marketplace
- Multi-region (SEA expansion)
- Delegated Permissions (ABAC Phase 3)
- AutoGen Studio alternative UI

> **Lưu ý quan trọng:** SOC 2 Type II cần 6–12 tháng audit process. Phải bắt đầu chuẩn bị từ tháng T7 để đạt chứng nhận tại T13+.

**KPIs Phase 3:**

| KPI | Target |
|-----|--------|
| Paying customers | 100 |
| MRR | ≥ 500M VND |
| Verticals active | ≥ 3 |
| SOC 2 Type II | Certified |
| Partner integrations | ≥ 5 |

---

# X. Tổng Quan Kỹ Thuật Hệ Thống

> Phần này tóm tắt các điểm kỹ thuật quan trọng nhất từ BRD v3.1 (System-Ready). Chi tiết đầy đủ về entry points, user action states, data layer, và role guards xem tại `Kaori_AI_BRD_v3.1_System_Ready.md`.

## X.1 Entry Points Quan Trọng

| Luồng | Entry Point | Điều kiện |
|-------|-------------|-----------|
| Platform Admin login | `/p1/auth/login` | MFA bắt buộc với SUPER_ADMIN |
| Enterprise onboarding | `/p2/onboarding` | Private key KAORI-XXXX-XXXX-XXXX |
| Pipeline mới | `/p2/pipelines/new/step-1-upload` | Role MANAGER hoặc ANALYST |
| Xem quyết định AI | `/p2/decisions` | All roles (view); OPERATOR+ để action |
| Nâng cấp plan | `/p2/subscription/upgrade` | Role MANAGER |
| Studio model deploy | `/p3/models/:id/versions/:ver/promote` | KAORI_STAFF; accuracy +2% gate |
| Personal signup | `/p4/auth/signup` | Self-service, không cần invite |

## X.2 User Action States Chuẩn

Mọi trang đều phải handle 5 trạng thái:

| State | Hiển thị |
|-------|---------|
| **Loading** | Skeleton loader hoặc spinner |
| **Empty** | Illustration + CTA hướng dẫn bước tiếp theo |
| **Loaded** | Nội dung bình thường |
| **Error** | Error message + retry button |
| **Permission Denied** | "Bạn không có quyền xem trang này" + link về trang phù hợp |

## X.3 Luồng Dữ Liệu Tóm Tắt

| Sự kiện | Trigger | Kết quả |
|---------|---------|---------|
| Pipeline Step 5 hoàn thành | Enterprise chạy phân tích | Ghi decision_events + pipeline_customer_outputs |
| Cron ngày (hàng ngày) | Tiến trình nền tự động | Cập nhật unique_customers_billed, revenue_protected, quota warnings |
| is_actioned = true | Enterprise nhấn "Đã xử lý" | Cập nhật decision_events, north_star_metric_daily |
| Cron ngày 1 hàng tháng | Tiến trình nền tự động | Sinh invoice = base + overage + LLM + ROI bonus |
| Webhook payment | Stripe/Momo/VNPay confirm | Invoice.paid = true, xóa block flags |
| Role thay đổi | Manager update user role | Redis permission cache invalidated |

## X.4 Kafka Topics Quan Trọng Nhất

| Topic | Ý nghĩa |
|-------|---------|
| `pipeline.run.completed` | Trigger billing cron cập nhật unique_customers |
| `decision.actioned` | Trigger cập nhật North Star Metric |
| `billing.quota.warning` | Trigger banner 80% trong Enterprise Portal |
| `billing.quota.exceeded` | Trigger modal block 100% |
| `workspace.plan.upgraded` | Trigger xóa block flags, cập nhật quota |

## X.5 Bảo Mật Billing — Tóm Tắt

- **Anti-gaming:** Billing = `COUNT(DISTINCT customer_external_id)`, không bao giờ count rows hay pipeline runs.
- **is_actioned audit:** Mỗi action bắt buộc có lý do ≥10 ký tự. Không cho bulk mark không có evidence.
- **Immutable records:** Decision events, audit logs, step logs không thể sửa/xóa sau khi ghi.
- **Tenant isolation:** Mọi query đều được filter theo `enterprise_id` tự động — không có exception.

---

# Phụ Lục A — Thuật Ngữ (Glossary)

| Thuật ngữ | Định nghĩa |
|-----------|-----------|
| `unique_customers_billed` | Số khách unique của enterprise được phân tích trong 1 tháng — đơn vị billing của Kaori AI |
| `revenue_at_risk` | Doanh thu dự kiến mất nếu khách HIGH risk rời. Đơn vị: VND, NUMERIC(12,2) |
| `is_actioned` | Boolean: enterprise đã thực hiện action với khách HIGH risk. Cơ sở North Star và ROI billing |
| `revenue_protected` | Σ revenue_at_risk của khách HIGH risk có is_actioned=true trong tháng — North Star Metric |
| `churn_probability` | Xác suất rời bỏ dự đoán bởi ML model. NUMERIC(5,4) — từ 0.0000 đến 1.0000 |
| `top_factors` | ≥3 lý do giải thích quyết định AI, bằng tiếng Việt business language |
| `quality_score` | Điểm chất lượng dữ liệu per column. NUMERIC(5,4) |
| Bronze / Silver / Gold | 3 lớp Medallion: Bronze = raw, Silver = cleaned/validated, Gold = business-ready views |
| Knowledge Graph | Graph liên kết toàn bộ data asset: Dataset, Column, Metric, Model, Insight, Report, User |
| Blast Radius | Phân tích impact trước khi thay đổi schema/metric — cảnh báo downstream effect |
| MCP | Model Context Protocol — JSON-RPC 2.0 cho AI tools (Claude/Cursor/ChatGPT) kết nối với Kaori |
| PDP | Policy Decision Point — service đưa ra quyết định ALLOW/DENY mọi request |
| RBAC | Role-Based Access Control — phân quyền theo role cố định |
| ABAC | Attribute-Based Access Control — phân quyền theo attribute động |
| Pilot Plan | Plan thử nghiệm 30 ngày, 1M VND, 500 khách — entry point sales |
| ROI Hybrid | Pricing Phase 2: Base fee + 1.5% × revenue_protected (cap 20M VND/tháng) |
| fan-out delivery | Gửi report song song đến nhiều enterprise từ Studio |
| Guardrails | Layer validate input/output LLM — chặn PII, hallucination, prompt injection |
| Medallion | Kiến trúc 3 lớp lưu trữ dữ liệu: Bronze → Silver → Gold |
| North Star Metric | revenue_protected — KPI duy nhất đo giá trị thực của Kaori AI với enterprise |

---

# Phụ Lục B — Business Rules Tổng Hợp

| Rule | Mô tả | Áp dụng tại |
|------|-------|------------|
| Billing = DISTINCT | unique_customers_billed = COUNT(DISTINCT customer_id). Không đếm rows hay runs. | Billing Engine, PM Monitor |
| Explainability bắt buộc | Mọi prediction phải có top_factors ≥3 bằng tiếng Việt. Black-box không được phép. | Pipeline Step 5, Decision Log |
| Privacy mặc định = nội bộ | External AI chỉ dùng khi user opt-in xác nhận. Không bao giờ auto-gửi data ra ngoài. | Insights Engine, Pipeline Step 4 |
| Immutable logs | Không UPDATE/DELETE audit_logs, decision_events, step_log sau khi ghi. | Toàn platform |
| Min 1 Manager | Mỗi enterprise phải có ≥1 MANAGER active. Không cho deactivate Manager cuối cùng. | User Management |
| is_actioned bắt buộc reason | Mỗi lần đánh dấu "Đã xử lý" phải nhập lý do ≥10 ký tự. | Decision Detail |
| SHA-256 checksum | Private key và model weights lưu bằng hash SHA-256. Không lưu plaintext. | Key Management, Model Registry |
| Soft update plan | Sửa plan tạo version mới, không overwrite. Khách cũ giữ nguyên. | Subscription Plans |
| ROI cap | ROI bonus tối đa 20M VND/tháng/enterprise. Điều kiện: ENT MAX + opt-in + ≥3 tháng data. | ROI Billing Engine |
| Fail-secure | PDP lỗi → DENY. Không bao giờ default ALLOW khi không chắc. | Authorization PDP |

---

*Tài liệu: Kaori AI Platform — BRD v3.2 (Unified Edition)*
*Tạo bởi: Principal Product Owner · 2026-04-21*
*Source of Truth: Feature Tree v2.5 (Feature_Tree_Kaori_AI_with_Routes.xlsx)*
*Đọc thêm kỹ thuật: Kaori_AI_BRD_v3.1_System_Ready.md*
