---
sidebar_position: 0
title: Overview — Domain Entity Catalog
description: Master index cho 16 entity files, ~92 entities, áp dụng 25 SQL Antipatterns của Bill Karwin
slug: /domain-entity
tags: [domain, entity, sql-antipatterns, ddd, schema]
---

# Kaori AI — Domain Entity Catalog

> Version: 1.1 · Ngày: 2026-04-19 · Trạng thái: Draft
>
> Catalog entities cho Kaori AI Platform, áp dụng **25 SQL Antipatterns của Bill Karwin** (Pragmatic Bookshelf 2010) + **Kise AP Numbering** (AP-1 đến AP-17).

---

## 🎯 Nguyên tắc thiết kế entity

Dựa trên cuốn **"SQL Antipatterns: Avoiding the Pitfalls of Database Programming"** (Bill Karwin, 2010), mọi entity Kaori AI tuân thủ:

| # | Antipattern | Giải pháp áp dụng | Kise AP |
|---|-------------|-------------------|---------|
| 1 | Jaywalking (comma-separated) | Junction table với compound PK | **AP-1** |
| 2 | Naive Trees | Closure Table cho hierarchy (goal→plan→strategy) | — |
| 3 | ID Required | Natural key cho lookup + 1:1 detail; UUID v7 cho aggregate | **AP-5** |
| 4 | Keyless Entry | FK + ON DELETE/UPDATE rules luôn declare | — |
| 5 | EAV | JSONB với Pydantic/Zod validation thay vì EAV generic | — |
| 6 | Polymorphic Associations | Concrete table per type (không dual-purpose FK) | — |
| 7 | Multi-Column Attributes | Row-per-value với type column (VD: contact_methods) | — |
| 8 | Metadata Tribbles (table per month) | PARTITION BY RANGE monthly — 1 logical table | — |
| 9 | Rounding Errors (FLOAT) | NUMERIC(p,s) precision rõ ràng | **AP-7** |
| 10 | 31 Flavors (ENUM hardcode) | Lookup table + active flag | **AP-8** |
| 11 | Phantom Files | Object storage + checksum lưu DB | **AP-6** |
| 12 | Index Shotgun | Index theo query pattern thật | — |
| 13 | Fear of Unknown (NULL) | Explicit NULL handling, COALESCE, 3-valued logic | — |
| 14 | Ambiguous Groups | Aggregate function cho mọi non-grouped column | — |
| 15 | Random Selection | TABLESAMPLE hoặc offset random range | — |
| 16 | Poor Man's Search | GIN trigram (pg_trgm) hoặc Elasticsearch | **AP-12** |
| 17 | Spaghetti Query | Chia nhiều query + CTE | — |
| 18 | Implicit Columns | Liệt kê column rõ ràng, không SELECT * | — |
| 19 | Readable Passwords | bcrypt cost=12 | **AP-6** |
| 20 | SQL Injection | Prepared statement bắt buộc | — |
| 21 | Pseudokey Neat-Freak | Chấp nhận gap trong ID sequence | — |
| 22 | See No Evil | Check return code + log error | — |
| 23 | Diplomatic Immunity | Flyway/Alembic migration versioned | — |
| 24 | Magic Beans | Tách domain logic khỏi ORM model | — |
| 25 | Dogmas | Denormalize có ý thức ở Gold layer | — |

Ngoài ra Kaori AI bổ sung:
- **AP-17 PgBouncer** — connection pooling ở infrastructure layer
- **Partition-by-month** — áp dụng cho mọi append-only event/log table
- **Immutable append-only** — decision_events, audit_logs, step_log: KHÔNG có UPDATE/DELETE

---

## 🗂 Organization: Bounded Context → Schema → Entities

Entities được tổ chức theo bounded context (DDD), mỗi context sở hữu 1 Postgres schema riêng. Repository chỉ truy cập schema của domain mình (trừ cross-schema READ đã định nghĩa trong CLAUDE.md).

| File | Bounded Context | Schema | Owner | # Entities |
|------|-----------------|--------|-------|-----------:|
| [01_Identity_Auth.md](./01_Identity_Auth.md) | Identity & Auth | `identity` | Java | ~8 |
| [02_Platform_Workspace.md](./02_Platform_Workspace.md) | Platform Manager | `platform` | Java | ~4 |
| [03_Billing_Subscription.md](./03_Billing_Subscription.md) | Billing | `billing` | Java | ~6 |
| [04_Workflow_Alert.md](./04_Workflow_Alert.md) | Workflow | `workflow` | Java | ~6 |
| [05_Audit_Log.md](./05_Audit_Log.md) | Audit | `audit` | Java | ~2 |
| [06_Data_Pipeline.md](./06_Data_Pipeline.md) | Data Pipeline | `pipeline` | Python | ~8 |
| [07_Medallion_Layers.md](./07_Medallion_Layers.md) | Bronze/Silver/Gold | `data_bronze` `data_silver` `data_gold` | Python | ~6 |
| [08_Analysis_Prediction.md](./08_Analysis_Prediction.md) | Analysis | `analysis` | Python | ~8 |
| [09_Knowledge_Graph.md](./09_Knowledge_Graph.md) | Knowledge Graph | `knowledge` | Python | ~4 |
| [10_Insights.md](./10_Insights.md) | Insights Engine | `insights` | Python | ~5 |
| [11_Studio_ML.md](./11_Studio_ML.md) | Studio / ML Registry | `studio` | Python | ~8 |
| [12_Personal_Portal.md](./12_Personal_Portal.md) | Personal Portal | `personal` | Python | ~10 |
| [13_Payment_Invoice.md](./13_Payment_Invoice.md) | Payment | `billing` | Java | ~4 |
| [14_Organization_Branding.md](./14_Organization_Branding.md) | Organization | `platform` | Java | ~2 |
| [15_Shared_Lookups.md](./15_Shared_Lookups.md) | Shared reference | `lookup` | Java | ~10 |
| [16_Authorization.md](./16_Authorization.md) | **Authorization (RBAC/ABAC/Hybrid)** | `authz` | Java | ~11 |
| [17_LLM_Infrastructure.md](./17_LLM_Infrastructure.md) ⭐ | **LLM Infrastructure (Qwen/vLLM/Agents/Guardrails)** | `llm` | Python | ~12 |

**Total estimate:** ~112 entities cho toàn bộ Phase 1 + 2 + 3.

**Phase 1 MVP ưu tiên (các file đánh dấu ★):**
- ★ 01_Identity_Auth
- ★ 02_Platform_Workspace
- ★ 03_Billing_Subscription
- ★ 06_Data_Pipeline
- ★ 07_Medallion_Layers (Bronze + Silver basic)
- ★ 08_Analysis_Prediction (Churn + Segmentation output)
- ★ 15_Shared_Lookups

Các file khác implement dần theo phase.

---

## 📐 Format chuẩn cho mỗi entity

Mỗi entity trong các file có cấu trúc:

```markdown
### <entity_name>

**Schema:** `<schema>.<table>`
**Purpose:** Mô tả nghiệp vụ ngắn
**Antipatterns áp dụng:** AP-X, AP-Y
**Partition:** (nếu có) — RANGE monthly by column
**Mutability:** Immutable append-only / Mutable
**Tenant-scoped:** Yes (enterprise_id) / No

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | ... | UUID v7 |
| enterprise_id | UUID | NO | FK | — | ... | ON DELETE CASCADE |
| ... | ... | ... | ... | ... | ... | ... |

#### Indexes

| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| ... | BTREE/GIN | ... | ... |

#### Relationships

- → <other_entity> (1:N / N:1 / N:M qua junction X)

#### Kafka events produced/consumed

- Produce: `kaori.xxx.yyy.v1` khi ...
- Consume: `kaori.aaa.bbb.v1` để ...

#### Sample data (nếu minh họa phức tạp)

```json
{...}
```
```

---

## 🔍 Cross-reference

- **Feature Tree** → mỗi entity được trigger bởi features nào
- **Validation Rules** → ràng buộc nghiệp vụ + SQL antipattern enforcement
- **Message Definition** → Kafka events + REST API contracts
- **FDD v1.0** → functional specs với acceptance criteria

---

## 📚 Nguồn tham khảo

- **Bill Karwin. "SQL Antipatterns: Avoiding the Pitfalls of Database Programming".** Pragmatic Bookshelf, 2010. ISBN 978-1-934356-55-5. *(file tham chiếu người dùng đính kèm: 2670985-SQL-Antipatterns)*
- **Kaori AI Domain Entity v5.0** — kế thừa từ Kise AI docs (schema Retail + Data Pipeline Module)
- **Eric Evans. "Domain-Driven Design".** Addison-Wesley, 2003 — bounded context + aggregate root
- **Martin Fowler. "Patterns of Enterprise Application Architecture".** Addison-Wesley, 2002 — repository, unit of work

---

*Tạo bởi Business Analyst Team · 2026-04-19 · v1.0*
