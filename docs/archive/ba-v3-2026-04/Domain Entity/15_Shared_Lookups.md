---
sidebar_position: 15
title: Shared Lookups
description: subscription_plans, industry_types, role_types, connector_types — AP-8 catalog
tags: ['lookup', 'ap-8', 'reference-data']
---

# 15 — Shared Lookup Tables

**Schema:** `lookup`
**Owner:** Java backend (quản lý seed data), mọi service READ-ONLY
**Phase 1 MVP:** ★ Priority 0

Lookup tables là backbone của AP-8 compliance. Mọi ENUM-style value trong Kaori AI không hardcode trong column CHECK/ENUM mà tra cứu qua lookup table với `active` flag (AP-8 soft disable).

Áp dụng: **AP-3 fix** (natural PK là `code`), **AP-8** (active flag).

---

## Tại sao cần Lookup tables?

Bill Karwin — Antipattern #10 "31 Flavors":
> "When you define a column that accepts only certain values, it's common to define a CHECK constraint with a list of strings... The solution is to define a lookup table, not a constraint."

Lợi ích:
- Thêm giá trị mới không cần ALTER TABLE (migration)
- Soft disable giá trị cũ (active=false) giữ data cũ nguyên vẹn
- Localize tên display (vi-VN) ở cột riêng, giữ code (VARCHAR) ổn định
- Join được với các metadata khác (description, icon, weight, ...)

---

## Entity list

| # | Lookup Table | Rows ước tính | Dùng ở |
|---|--------------|----------------|--------|
| 1 | `subscription_plans` | 5-6 | billing, platform |
| 2 | `industry_types` | 10-15 | platform, marketing |
| 3 | `admin_role_types` | 3 | identity |
| 4 | `enterprise_role_types` | 4 | identity |
| 5 | `studio_member_types` | 2 | identity |
| 6 | `connector_types` | 15-25 | pipeline |
| 7 | `pipeline_step_types` | 8-10 | pipeline |
| 8 | `decision_types` | 10-20 | workflow, audit |
| 9 | `framework_types` | 6-8 | analysis |
| 10 | `notification_channel_types` | 5-6 | workflow |

---

### Chuẩn column cho mọi lookup table

Tất cả lookup tables tuân thủ pattern chung:

| Column | Type | Null | Key | Default | Description |
|--------|------|------|-----|---------|-------------|
| code | VARCHAR(50) | NO | **PK** | — | Natural PK (AP-3 fix) |
| name_vi | VARCHAR(200) | NO | — | — | Tên hiển thị tiếng Việt |
| name_en | VARCHAR(200) | YES | — | — | English optional |
| description | TEXT | YES | — | — | — |
| sort_order | SMALLINT | NO | — | 0 | UI ordering |
| active | BOOLEAN | NO | — | true | **AP-8 soft disable** |
| metadata | JSONB | YES | — | '{}' | Extra fields tùy lookup |
| created_at | TIMESTAMPTZ | NO | — | now() | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — |

**Primary Key:** `code` (VARCHAR natural key). KHÔNG dùng `id UUID` — code chính là identifier business.

---

### 1. subscription_plans

Override từ chuẩn — có thêm field pricing.

| Column | Type | Default | Description |
|--------|------|---------|-------------|
| code | VARCHAR(50) PK | — | PERSONAL_BASIC, PILOT, ENT_BASIC, ENT_MID, ENT_MAX, ENT_ROI |
| name_vi | VARCHAR(200) | — | "Doanh nghiệp Trung cấp" |
| target_portal | VARCHAR(10) | — | P2 / P4 |
| price_vnd_monthly | NUMERIC(12,2) | — | **AP-7** |
| price_usd_monthly | NUMERIC(12,2) | NULL | **AP-7** |
| max_users | INTEGER | NULL | NULL = unlimited |
| max_models | INTEGER | NULL | — |
| max_workflows | INTEGER | NULL | — |
| customers_per_month | INTEGER | NULL | Core billing quota |
| price_per_extra_1000_customers | NUMERIC(12,2) | NULL | **AP-7** |
| sla_uptime_pct | NUMERIC(5,4) | NULL | 99.95% = 0.9995 **AP-7** |
| sla_rpo_minutes | INTEGER | NULL | Recovery Point Objective |
| sla_rto_minutes | INTEGER | NULL | Recovery Time Objective |
| features_included | JSONB | '[]' | [{feature_code, ...}] |
| active | BOOLEAN | true | **AP-8** |
| sort_order | SMALLINT | 0 | — |

#### Seed data Phase 1

| code | name_vi | price_vnd/mo | customers_per_month | price_per_extra_1000 |
|------|---------|--------------|---------------------|----------------------|
| PERSONAL_BASIC | Cá nhân | 120,000 | 500 | NULL |
| PILOT | Dùng thử 30 ngày | 1,000,000 | 500 | NULL |
| ENT_BASIC | Doanh nghiệp Cơ bản | 2,000,000 | 1,000 | 500,000 |
| ENT_MID | Doanh nghiệp Trung cấp | 5,000,000 | 4,000 | 400,000 |
| ENT_MAX | Doanh nghiệp Tối đa | 8,000,000 | 10,000 | 250,000 |
| ENT_ROI | ROI Hybrid (Phase 2) | 8,000,000 + bonus | 10,000 | 250,000 |

---

### 2. industry_types

| code | name_vi | notes |
|------|---------|-------|
| RETAIL | Bán lẻ | Phase 1 focus |
| F_AND_B | Food & Beverage | Phase 2 |
| FINANCE | Tài chính | Phase 3 (EU AI Act) |
| LOGISTICS | Logistics / Vận tải | Phase 3 |
| EDUCATION | Giáo dục | Phase 2 |
| HEALTHCARE | Y tế | Phase 3 (HIPAA-like) |
| MANUFACTURING | Sản xuất | Phase 2 |
| TECH | Công nghệ | Phase 2 |
| REAL_ESTATE | Bất động sản | Phase 2 |
| ECOMMERCE | Thương mại điện tử | Phase 1 (overlap RETAIL) |
| CONSULTING | Tư vấn | Phase 2 |
| OTHER | Khác | Phase 1 |

---

### 3. admin_role_types (identity.platform_admins)

| code | name_vi | description |
|------|---------|-------------|
| SUPER_ADMIN | Quản trị viên tối cao | Full cross-tenant, bắt buộc MFA |
| ADMIN | Quản trị viên | Workspace + billing monitoring |
| SUPPORT | Hỗ trợ | Read-only cross-tenant cho troubleshooting |

---

### 4. enterprise_role_types (identity.enterprise_user_roles)

| code | name_vi | permissions |
|------|---------|-------------|
| MANAGER | Quản lý | Full trong enterprise (invite, config, delete) |
| OPERATOR | Điều hành | Execute, override decisions, configure workflows |
| ANALYST | Phân tích viên | Read + Run analysis, create reports |
| VIEWER | Người xem | Read-only |

---

### 5. studio_member_types

| code | name_vi | scope |
|------|---------|-------|
| KAORI_STAFF | Nhân viên Kaori | Cross-enterprise |
| ENTERPRISE_ANALYST | Phân tích viên Doanh nghiệp | Scoped 1 enterprise |

---

### 6. connector_types

| code | name_vi | category |
|------|---------|----------|
| POSTGRES | PostgreSQL | database |
| MYSQL | MySQL | database |
| MONGODB | MongoDB | database |
| REST_API | REST API | api |
| GRAPHQL | GraphQL API | api |
| WEBHOOK | Webhook | api |
| HUBSPOT | HubSpot CRM | crm |
| SALESFORCE | Salesforce | crm |
| MISA | MISA | erp_vn |
| KIOTVIET | KiotViet | pos_vn |
| SAPO | Sapo | pos_vn |
| GOOGLE_SHEETS | Google Sheets | spreadsheet |
| AIRTABLE | Airtable | spreadsheet |
| SHOPIFY | Shopify | ecommerce |
| WOOCOMMERCE | WooCommerce | ecommerce |
| CUSTOM | Tùy chỉnh | other |

**metadata JSONB:** `{required_credentials: [], config_schema_url, docs_url, category, logo_url}`

---

### 7. pipeline_step_types

| code | name_vi | order_hint |
|------|---------|------------|
| DATA_COLLECTION | Thu thập dữ liệu | 1 |
| SCHEMA_DETECTION | Nhận diện cột | 2 |
| DATA_CLEANING | Làm sạch | 3 |
| FEATURE_ENGINEERING | Kỹ thuật đặc trưng | 4 |
| ANALYSIS | Phân tích | 5 |
| VISUALIZATION | Trực quan hóa | 6 |
| PREDICTION | Dự đoán | 7 |
| EXPORT | Xuất kết quả | 8 |

---

### 8. decision_types

| code | name_vi | severity |
|------|---------|----------|
| CHURN_PREDICTED | Dự đoán khách rời | HIGH |
| CHURN_ACTIONED | Đã xử lý khách rời | INFO |
| ALERT_TRIGGERED | Cảnh báo kích hoạt | MEDIUM |
| WORKFLOW_EXECUTED | Workflow chạy | INFO |
| MODEL_DEPLOYED | Model được deploy | INFO |
| USER_LOGIN | Đăng nhập | INFO |
| USER_LOGIN_FAILED | Đăng nhập thất bại | WARN |
| QUOTA_EXCEEDED | Vượt quota | HIGH |
| SCHEMA_CHANGED | Thay đổi schema | HIGH |
| PIPELINE_FAILED | Pipeline lỗi | HIGH |

---

### 9. framework_types (analysis.framework_results)

| code | name_vi | cell_keys |
|------|---------|-----------|
| SWOT | SWOT | STRENGTH, WEAKNESS, OPPORTUNITY, THREAT |
| 6W | 6W | WHAT, WHERE, WHY, WHO, WHEN, WHOM |
| 2H | 2H | HOW, HOW_MUCH |
| FISHBONE | Sơ đồ xương cá | MAN, MACHINE, METHOD, MATERIAL, MEASUREMENT, ENVIRONMENT |
| MOM | Month-over-Month | PERIOD_CURRENT, PERIOD_PREVIOUS, DELTA, INSIGHTS |
| YOY | Year-over-Year | PERIOD_CURRENT, PERIOD_PREVIOUS, DELTA, INSIGHTS |
| CUSTOM | Tùy chỉnh (Phase 2) | User-defined |

---

### 10. notification_channel_types

| code | name_vi | config_required |
|------|---------|-----------------|
| EMAIL | Email | to_email |
| SLACK | Slack | webhook_url, channel |
| WEBHOOK | Webhook HTTP | url, method, headers |
| SMS | SMS | to_phone_e164 |
| IN_APP | Thông báo trong ứng dụng | — |
| TEAMS | Microsoft Teams | webhook_url |

---

## Seed data management

Lookup tables seed data được version controlled trong Java backend:
```
kaori-backend-java/src/main/resources/db/seed/
├── V1000__seed_subscription_plans.sql
├── V1001__seed_industry_types.sql
├── V1002__seed_admin_roles.sql
├── ...
```

Flyway prefix V1000+ để tách biệt với schema migrations (V1-V999).

**Quy tắc update seed data:**
- Thêm row mới: V1100__add_industry_healthcare.sql
- Deactivate row: V1200__deactivate_old_plan.sql (UPDATE set active=false)
- KHÔNG DELETE row đã có data reference — chỉ soft disable

---

## Notes về SQL Antipattern book

- **#10 31 Flavors** — **Lookup tables là giải pháp chính** mà Karwin recommend cho ENUM-like values. Code column = natural key, không dùng FLOAT/ENUM trong cột CHECK.
- **#3 ID Required** fix — Natural PK `code VARCHAR(50)`. Reference FK trong parent table là VARCHAR, KHÔNG UUID id. Lookup tables ít rows (≤100) và stable, so VARCHAR PK không chậm.
- **#4 Keyless Entry** — Mọi FK tới lookup tables declare ON DELETE RESTRICT (block xóa lookup đang được reference). Khi deactivate, set active=false.
- **#13 Fear of Unknown** — `name_en NULL` OK (chỉ VN Phase 1). Application hiển thị `COALESCE(name_en, name_vi)`.
- **#5 EAV avoidance** — `metadata JSONB` chỉ chứa field tùy lookup, validated by Pydantic per-lookup (connector_types có schema khác subscription_plans).
- **#8 Metadata Tribbles** fix — KHÔNG chia `active_plans` vs `inactive_plans` thành 2 bảng. 1 bảng với `active BOOLEAN` + WHERE active=true.

---

*Previous:* [00_Overview.md](./00_Overview.md)
