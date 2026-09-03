---
sidebar_position: 16
title: Authorization (RBAC + ABAC + Hybrid)
description: Entities cho phân quyền 3 lớp — RBAC (role-based), ABAC (attribute-based), Hybrid (kết hợp)
---

# 16 — Authorization: RBAC + ABAC + Hybrid

**Schema:** `authz`
**Owner:** Java backend (Spring Boot — chính); Python có permission middleware sync từ Java
**Phase:** Phase 1 (RBAC core), Phase 2 (ABAC + Hybrid PDP)

Entities cho hệ thống phân quyền 3 tầng của Kaori AI Platform:
- **RBAC** (Role-Based Access Control) — coarse-grained, fast, Phase 1
- **ABAC** (Attribute-Based Access Control) — fine-grained, flexible, Phase 2
- **Hybrid** — RBAC làm gate nhanh, ABAC làm policy chi tiết (best practice enterprise)

Áp dụng: **AP-1** (role_permissions, user_roles junction), **AP-5** (user_abac_attributes 1:1), **AP-7** (policy priority NUMERIC), **AP-8** (resource_types, action_types lookup), **AP-12** GIN cho policy search.

---

## Tại sao cần cả 3?

| Yêu cầu | RBAC | ABAC | Hybrid |
|---------|:----:|:----:|:------:|
| Fast evaluation (< 5ms) | ✅ | ❌ | ✅ (gate step) |
| Dynamic context (time, IP, tenant) | ❌ | ✅ | ✅ |
| Row-level isolation (`enterprise_id` match) | partial | ✅ | ✅ |
| Resource ownership check (owner-only) | ❌ | ✅ | ✅ |
| Simple admin UI (assign role to user) | ✅ | ❌ | ✅ (RBAC layer) |
| Scale to 1000+ permission rules | ❌ | ✅ | ✅ |
| Audit + explain decision | partial | ✅ | ✅ |

**Quyết định:** Kaori AI dùng **Hybrid** — Phase 1 launch với pure RBAC, Phase 2 bổ sung ABAC layer; mọi permission check đi qua PDP (Policy Decision Point) đánh giá cả 2 rồi trả verdict.

---

## Entity list

| # | Entity | Type | Mutability | Phase |
|---|--------|------|-----------|-------|
| 1 | `permissions` | lookup (AP-3+AP-8) | Mutable | 1 |
| 2 | `roles` | aggregate | Mutable | 1 |
| 3 | `role_permissions` | junction (AP-1) | Mutable | 1 |
| 4 | `user_roles` | junction (AP-1) | Mutable | 1 (đã có ở `identity` schema) |
| 5 | `resource_types` | lookup (AP-8) | Mutable | 1 |
| 6 | `abac_policies` | aggregate | Mutable | 2 |
| 7 | `abac_policy_rules` | detail | Mutable | 2 |
| 8 | `user_abac_attributes` | 1:1 (AP-5) | Mutable | 2 |
| 9 | `resource_abac_attributes` | detail | Mutable | 2 |
| 10 | `authorization_decisions` | event log (PARTITIONED) | Append-only | 1 |
| 11 | `delegated_permissions` | event log | Mutable | 2 |

---

## Part A — RBAC Entities (Phase 1)

### 1. permissions

**Schema:** `authz.permissions`
**Purpose:** Atomic permission catalog. Format: `{resource}:{action}` (VD: `pipeline:read`, `billing:write`). Natural PK theo AP-3 fix.
**Antipatterns áp dụng:** **AP-3** natural PK (`code`), **AP-8** (active flag)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| code | VARCHAR(100) | NO | **PK** | — | Natural PK format `resource:action` | VD: `pipeline:read` |
| resource_type | VARCHAR(50) | NO | FK | — | FK → resource_types | AP-8 |
| action | VARCHAR(30) | NO | — | — | READ/WRITE/DELETE/EXECUTE/APPROVE/OVERRIDE | AP-8 |
| name_vi | VARCHAR(200) | NO | — | — | "Đọc pipeline" | — |
| description | TEXT | YES | — | — | — | — |
| scope | VARCHAR(20) | NO | — | 'TENANT' | GLOBAL/TENANT/USER/TEAM | AP-8 |
| active | BOOLEAN | NO | — | true | **AP-8 soft disable** | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |

**Primary Key:** `code` (natural key, ~100-200 rows).

#### Seed data (Phase 1 catalog)

| code | resource_type | action | scope | name_vi |
|------|---------------|--------|-------|---------|
| workspace:read | workspace | READ | GLOBAL | Đọc workspace |
| workspace:write | workspace | WRITE | GLOBAL | Tạo/sửa workspace |
| workspace:delete | workspace | DELETE | GLOBAL | Xóa workspace |
| enterprise:read | enterprise | READ | TENANT | Đọc thông tin doanh nghiệp |
| enterprise:write | enterprise | WRITE | TENANT | Sửa thông tin doanh nghiệp |
| enterprise_user:read | enterprise_user | READ | TENANT | Đọc danh sách thành viên |
| enterprise_user:invite | enterprise_user | INVITE | TENANT | Mời thành viên |
| enterprise_user:deactivate | enterprise_user | DEACTIVATE | TENANT | Vô hiệu hóa thành viên |
| billing:read | billing | READ | TENANT | Đọc billing |
| billing:write | billing | WRITE | TENANT | Đổi gói, upgrade |
| pipeline:read | pipeline | READ | TENANT | Đọc pipeline |
| pipeline:write | pipeline | WRITE | TENANT | Tạo/sửa pipeline |
| pipeline:execute | pipeline | EXECUTE | TENANT | Chạy pipeline |
| analysis:read | analysis | READ | TENANT | Đọc kết quả phân tích |
| analysis:execute | analysis | EXECUTE | TENANT | Chạy analysis |
| decision:read | decision_event | READ | TENANT | Đọc AI decision log |
| decision:override | decision_event | OVERRIDE | TENANT | Override decision |
| workflow:read | workflow | READ | TENANT | — |
| workflow:write | workflow | WRITE | TENANT | — |
| workflow:execute | workflow | EXECUTE | TENANT | — |
| alert:read | alert_rule | READ | TENANT | — |
| alert:write | alert_rule | WRITE | TENANT | — |
| report:read | studio_report | READ | TENANT | — |
| report:write | studio_report | WRITE | TENANT | Soạn report |
| report:send | studio_report | SEND | TENANT | Gửi report |
| insight:read | insight | READ | TENANT | — |
| knowledge_graph:read | graph_node | READ | TENANT | — |
| knowledge_graph:write | graph_node | WRITE | TENANT | — |
| blast_radius:read | blast_radius | READ | TENANT | Xem impact analysis |
| blast_radius:approve | blast_radius | APPROVE | TENANT | Duyệt destructive change |
| mcp:call_tool | mcp_tool | EXECUTE | TENANT | Gọi MCP tool |
| personal_data:read | personal_data | READ | USER | Đọc data cá nhân mình |
| personal_data:write | personal_data | WRITE | USER | Upload data cá nhân |
| platform_admin:manage | platform_admin | MANAGE | GLOBAL | Quản lý admin nội bộ |
| ... | | | | ~50-80 permissions total |

---

### 2. roles

**Schema:** `authz.roles`
**Purpose:** Vai trò grouping permissions. Có 2 loại: SYSTEM (Kaori pre-defined, immutable catalog) và CUSTOM (enterprise tự tạo — Phase 2).
**Antipatterns áp dụng:** **AP-8** (active flag), **AP-3 fix** (code natural key)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| code | VARCHAR(50) | NO | **PK** | — | PLATFORM_SUPER_ADMIN, ENT_MANAGER, ... | Natural PK |
| scope | VARCHAR(20) | NO | — | — | PLATFORM/ENTERPRISE/STUDIO/PERSONAL | AP-8 |
| role_category | VARCHAR(20) | NO | — | 'SYSTEM' | SYSTEM (Kaori) / CUSTOM (enterprise) | — |
| enterprise_id | UUID | YES | FK | — | NULL nếu SYSTEM. NOT NULL nếu CUSTOM | — |
| name_vi | VARCHAR(200) | NO | — | — | "Quản lý Doanh nghiệp" | — |
| description | TEXT | YES | — | — | — | — |
| sort_order | SMALLINT | NO | — | 0 | UI ordering | — |
| active | BOOLEAN | NO | — | true | **AP-8** | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |

**Constraint:**
- CHECK `(role_category = 'SYSTEM' AND enterprise_id IS NULL) OR (role_category = 'CUSTOM' AND enterprise_id IS NOT NULL)`
- CHECK `CUSTOM` role khi Phase 2 launch

#### Seed data SYSTEM roles

| code | scope | name_vi | notes |
|------|-------|---------|-------|
| PLATFORM_SUPER_ADMIN | PLATFORM | Quản trị viên tối cao | Full access, bắt buộc MFA |
| PLATFORM_ADMIN | PLATFORM | Quản trị viên | Workspace + billing |
| PLATFORM_SUPPORT | PLATFORM | Hỗ trợ | Read-only cross-tenant |
| ENT_MANAGER | ENTERPRISE | Quản lý Doanh nghiệp | Full trong enterprise |
| ENT_OPERATOR | ENTERPRISE | Điều hành | Execute + Override |
| ENT_ANALYST | ENTERPRISE | Phân tích viên | Read + Analyze |
| ENT_VIEWER | ENTERPRISE | Người xem | Read-only |
| STUDIO_KAORI_STAFF | STUDIO | Nhân viên Kaori Studio | Cross-enterprise |
| STUDIO_ENT_ANALYST | STUDIO | Phân tích viên Studio | Scoped to 1 ent |
| PERSONAL_USER | PERSONAL | Người dùng cá nhân | Self-only |

---

### 3. role_permissions — Junction (AP-1)

**Schema:** `authz.role_permissions`
**Purpose:** Gán permissions vào roles. Junction với compound PK.
**Antipatterns áp dụng:** **AP-1** compound PK

#### Columns

| Column | Type | Null | Key | Default | Description |
|--------|------|------|-----|---------|-------------|
| role_code | VARCHAR(50) | NO | **PK, FK** | — | FK → roles |
| permission_code | VARCHAR(100) | NO | **PK, FK** | — | FK → permissions |
| granted_at | TIMESTAMPTZ | NO | — | now() | — |
| granted_by | UUID | YES | — | — | NULL for SYSTEM-seeded |

**Primary Key:** `(role_code, permission_code)` — AP-1.

#### Seed — ENT_MANAGER có permissions nào?

```
ENT_MANAGER → enterprise:read, enterprise:write,
              enterprise_user:*, billing:*,
              pipeline:*, analysis:*,
              decision:read, decision:override,
              workflow:*, alert:*,
              report:read, report:write,
              insight:read, knowledge_graph:*,
              blast_radius:read, blast_radius:approve,
              mcp:call_tool
```

#### Seed — ENT_VIEWER (read-only)

```
ENT_VIEWER → enterprise:read, enterprise_user:read,
             billing:read, pipeline:read, analysis:read,
             decision:read, workflow:read, alert:read,
             report:read, insight:read, knowledge_graph:read
```

---

### 4. user_roles — Junction (AP-1) — Đã có ở `identity`

Bảng `identity.enterprise_user_roles` đã cover ở [01_Identity_Auth.md](./01_Identity_Auth.md) §3.

Để consolidate, Kaori tạo thêm **`authz.user_role_assignments`** làm bảng UNIFIED cho cả 4 portal (Platform/Enterprise/Studio/Personal), thay thế `enterprise_user_roles` ở Phase 2:

#### Columns — `authz.user_role_assignments`

| Column | Type | Null | Key | Description |
|--------|------|------|-----|-------------|
| user_id | UUID | NO | **PK** | — |
| user_type | VARCHAR(20) | NO | **PK** | PLATFORM_ADMIN/ENTERPRISE_USER/STUDIO_MEMBER/PERSONAL_USER |
| role_code | VARCHAR(50) | NO | **PK, FK** | FK → roles |
| tenant_id | UUID | YES | — | NULL cho GLOBAL scope; enterprise_id cho TENANT |
| granted_at | TIMESTAMPTZ | NO | — | — |
| granted_by | UUID | YES | — | — |
| expires_at | TIMESTAMPTZ | YES | — | Optional TTL cho temporary role |

**Primary Key:** `(user_id, user_type, role_code)` — compound AP-1.

**Migration note:** Phase 1 giữ `identity.enterprise_user_roles`, Phase 2 migrate data sang `authz.user_role_assignments` + deprecate bảng cũ sau 6 tháng.

---

### 5. resource_types — Lookup (AP-8)

**Schema:** `authz.resource_types`
**Purpose:** Catalog các loại resource có thể protect.

| Column | Type | Description |
|--------|------|-------------|
| code | VARCHAR(50) **PK** | workspace / enterprise / pipeline / analysis / decision_event / ... |
| name_vi | VARCHAR(200) | — |
| description | TEXT | — |
| supports_rbac | BOOLEAN | True = có RBAC rules |
| supports_abac | BOOLEAN | True = có ABAC rules |
| abac_attributes | JSONB | [{attr_name, type, required}] — schema cho ABAC attributes |
| active | BOOLEAN | **AP-8** |

---

## Part B — ABAC Entities (Phase 2)

### 6. abac_policies

**Schema:** `authz.abac_policies`
**Purpose:** Policy definitions dưới dạng declarative rules. Inspired by XACML + OPA (Open Policy Agent).
**Antipatterns áp dụng:** **AP-7** (priority NUMERIC), **AP-8** (effect, combining_algo lookup), **AP-12** GIN cho policy search

#### Columns

| Column | Type | Null | Key | Default | Description |
|--------|------|------|-----|---------|-------------|
| id | UUID | NO | PK | gen_random_uuid() | — |
| enterprise_id | UUID | YES | FK | — | NULL = global policy |
| name | VARCHAR(200) | NO | — | — | "Block access during non-business-hours" |
| description | TEXT | YES | — | — | — |
| resource_type | VARCHAR(50) | NO | FK | — | FK → resource_types |
| action | VARCHAR(30) | NO | — | — | READ/WRITE/EXECUTE/... |
| effect | VARCHAR(10) | NO | — | 'ALLOW' | ALLOW / DENY (AP-8) |
| priority | INTEGER | NO | — | 100 | Higher = evaluate first |
| combining_algo | VARCHAR(20) | NO | — | 'DENY_OVERRIDES' | DENY_OVERRIDES / PERMIT_OVERRIDES / FIRST_APPLICABLE |
| condition_dsl | TEXT | YES | — | — | Human-readable DSL (Rego-style) |
| condition_json | JSONB | NO | — | '{}' | Compiled AST của condition |
| is_active | BOOLEAN | NO | — | true | — |
| created_by | UUID | NO | — | — | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_policies_resource | BTREE | resource_type, action, is_active | PDP evaluation |
| idx_policies_ent | BTREE | enterprise_id, resource_type | Tenant scope |
| idx_policies_priority | BTREE | priority DESC | Evaluation order |
| idx_policies_dsl_trgm | GIN | condition_dsl gin_trgm_ops | **AP-12** search |

#### Example policies

**Policy 1: Tenant isolation (global, DENY override)**
```
name: "Deny cross-tenant access"
resource_type: "*"
action: "*"
effect: DENY
priority: 1000
combining_algo: DENY_OVERRIDES
condition_dsl: |
  user.tenant_id != resource.enterprise_id
```

**Policy 2: Pilot plan expiry**
```
name: "Block pipeline execute after pilot expires"
resource_type: "pipeline"
action: "EXECUTE"
effect: DENY
priority: 500
condition_dsl: |
  subscription.plan_code == "PILOT"
  AND env.current_time > subscription.pilot_expires_at
```

**Policy 3: PII masking (MCP)**
```
name: "Deny external AI with PII unless privacy opt-in"
resource_type: "mcp_tool"
action: "EXECUTE"
effect: DENY
priority: 700
condition_dsl: |
  input.has_pii == true
  AND enterprise.privacy_mode == "INTERNAL_ONLY"
  AND tool.provider IN ["OPENAI", "CLAUDE", "GEMINI"]
```

**Policy 4: Time-based access**
```
name: "Restrict decision override to business hours"
resource_type: "decision_event"
action: "OVERRIDE"
effect: ALLOW
priority: 300
condition_dsl: |
  env.current_hour >= 8 AND env.current_hour < 18
  AND env.day_of_week NOT IN ["SAT", "SUN"]
```

---

### 7. abac_policy_rules

**Schema:** `authz.abac_policy_rules`
**Purpose:** Chi tiết từng rule trong policy (AND/OR groups). 1 policy có thể nhiều rules.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| policy_id | UUID FK | ON DELETE CASCADE |
| rule_group | VARCHAR(10) | AND / OR |
| attribute_source | VARCHAR(20) | SUBJECT/RESOURCE/ACTION/ENVIRONMENT |
| attribute_path | VARCHAR(200) | JSONPath "$.user.department" |
| operator | VARCHAR(20) | EQ/NEQ/IN/NOT_IN/GT/LT/CONTAINS/MATCHES_REGEX |
| value | JSONB | — |
| sort_order | SMALLINT | — |

**Alternative (recommended):** Lưu cả rule tree trong `abac_policies.condition_json` JSONB AST, bỏ bảng này. Simpler, faster. Kaori chọn approach này cho Phase 2 launch, bảng `abac_policy_rules` là optional cho UI visual builder.

---

### 8. user_abac_attributes — 1:1 (AP-5)

**Schema:** `authz.user_abac_attributes`
**Purpose:** Attribute mở rộng của user cho ABAC evaluation (department, clearance_level, region, ...).
**Antipatterns áp dụng:** **AP-5** (PK=FK), JSONB attributes (Pydantic validated)

#### Columns

| Column | Type | Null | Key | Description |
|--------|------|------|-----|-------------|
| user_id | UUID | NO | **PK, FK** | **AP-5** PK=FK |
| user_type | VARCHAR(20) | NO | **PK** | Composite với user_id để unique |
| department | VARCHAR(100) | YES | — | "Marketing", "IT", "Finance" |
| region | VARCHAR(50) | YES | — | "VN-North", "VN-South" |
| clearance_level | SMALLINT | YES | — | 1-5, số càng cao càng được truy cập confidential |
| custom_attributes | JSONB | YES | — | '{}' | Enterprise-defined attrs |
| updated_at | TIMESTAMPTZ | NO | — | — |

**Primary Key:** `(user_id, user_type)` — AP-5 style compound.

---

### 9. resource_abac_attributes

**Schema:** `authz.resource_abac_attributes`
**Purpose:** Attributes attach vào 1 resource specific (VD: dataset này có confidentiality=HIGH, owner=user_X).

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| resource_type | VARCHAR(50) FK | FK → resource_types |
| resource_id | UUID | Polymorphic — xem note |
| enterprise_id | UUID FK | Tenant |
| attribute_key | VARCHAR(100) | "confidentiality", "owner_id", "team" |
| attribute_value | JSONB | Typed value |
| set_by | UUID FK | — |
| set_at | TIMESTAMPTZ | — |

**Unique:** `(resource_type, resource_id, attribute_key)`.

**Note on polymorphic (anti Karwin #6):** Kaori accept trade-off vì số attributes mở rộng rất lớn (~50+ resource types × many attrs). Alternative là 1 table/resource_type × attrs → 50 bảng, không scale. Mitigation: `resource_type` column làm discriminator + validation application layer.

---

## Part C — Shared: Authorization Decisions Log

### 10. authorization_decisions — PARTITIONED

**Schema:** `authz.authorization_decisions`
**Purpose:** Log mọi authorization check (ALLOW/DENY) để audit + explain. Append-only, PARTITIONED monthly.
**Antipatterns áp dụng:** PARTITION BY RANGE monthly, immutable, **AP-12** GIN cho attribute search

#### Columns

| Column | Type | Null | Key | Description |
|--------|------|------|-----|-------------|
| id | UUID | NO | PK | — |
| user_id | UUID | NO | — | Subject |
| user_type | VARCHAR(20) | NO | — | — |
| tenant_id | UUID | YES | — | — |
| resource_type | VARCHAR(50) | NO | — | — |
| resource_id | UUID | YES | — | — |
| action | VARCHAR(30) | NO | — | — |
| decision | VARCHAR(10) | NO | — | ALLOW/DENY |
| decision_mode | VARCHAR(20) | NO | — | RBAC_ONLY / ABAC_ONLY / HYBRID |
| matched_policy_ids | JSONB | YES | — | List policy evaluated |
| matched_role_codes | JSONB | YES | — | RBAC match |
| subject_attributes | JSONB | YES | — | Snapshot (password_hash KHÔNG included) |
| resource_attributes | JSONB | YES | — | — |
| environment_attributes | JSONB | YES | — | time, IP, device |
| reason | TEXT | YES | — | Human-readable explanation |
| latency_ms | INTEGER | YES | — | PDP evaluation time |
| trace_id | CHAR(32) | YES | — | W3C Trace Context |
| occurred_at | TIMESTAMPTZ | NO | — | Partition key |

**PARTITION:** `BY RANGE (occurred_at)` monthly.

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_auth_decisions_user | BTREE | user_id, occurred_at DESC | Per-user audit |
| idx_auth_decisions_resource | BTREE | resource_type, resource_id | History per resource |
| idx_auth_decisions_deny | BTREE | tenant_id, decision, occurred_at DESC | DENY monitoring |
| idx_auth_decisions_attrs | GIN | subject_attributes, resource_attributes | **AP-12** search |

#### Business rules
- REVOKE UPDATE/DELETE from app roles
- Retention 90 days (cron DROP partition)
- KHÔNG log secret attributes (password_hash, card_number, JWT token)
- Sampled logging khi volume cao (Phase 3) — 10% ALLOW + 100% DENY

---

### 11. delegated_permissions (Phase 2)

**Schema:** `authz.delegated_permissions`
**Purpose:** Delegation — user A cho phép user B hành động thay mặt mình tạm thời.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| from_user_id | UUID FK | Người ủy quyền |
| to_user_id | UUID FK | Người được ủy quyền |
| tenant_id | UUID FK | — |
| permission_codes | JSONB | List `permissions.code` |
| reason | TEXT | Required |
| valid_from | TIMESTAMPTZ | — |
| valid_until | TIMESTAMPTZ | Max 30 ngày |
| revoked_at | TIMESTAMPTZ | — |
| created_at | TIMESTAMPTZ | — |

**Constraint:**
- CHECK `valid_until <= valid_from + INTERVAL '30 days'`
- Delegation KHÔNG recursive (B không thể delegate tiếp cho C)

---

## Hybrid PDP — Policy Decision Point Architecture

```
Client Request → API Middleware (PEP — Policy Enforcement Point)
                      │
                      ↓
                 ┌─────────────┐
                 │    PDP      │  Policy Decision Point (Java service)
                 │             │
   Step 1 RBAC ←─┤  1. Check   │ Gate nhanh (Redis cached) ~1ms
                 │     user    │ Nếu user role không có permission → DENY ngay
                 │     roles   │
                 │             │
   Step 2 ABAC ←─┤  2. Eval    │ Chi tiết hơn, PDP query policies (cached)
                 │     policies│ Attribute resolver (user, resource, env)
                 │             │ Combining algorithm: DENY_OVERRIDES
                 │             │
                 │  3. Log     │ → authorization_decisions (async Kafka)
                 │     decision│
                 └─────────────┘
                      │
                      ↓
               ALLOW or DENY
```

**Flow chi tiết:**
1. **PEP** (API middleware) gửi request tới PDP với `{subject, resource, action}`.
2. **PDP RBAC step**: Query `user_role_assignments` + `role_permissions` cached Redis. Nếu user có permission → continue; không có → DENY.
3. **PDP ABAC step**: Fetch policies theo `(resource_type, action)`. Fetch attributes (user từ `user_abac_attributes`, resource từ `resource_abac_attributes`, env real-time). Evaluate condition_json AST.
4. **Combining**: Apply combining_algorithm (default DENY_OVERRIDES — nếu 1 policy DENY thì DENY toàn bộ).
5. **Log**: Async insert `authorization_decisions` qua Kafka `kaori.authz.decision.v1`.
6. **Return** ALLOW/DENY với reason cho PEP.

**Performance targets:**
- RBAC-only evaluation: p99 < 5ms
- Hybrid (RBAC + ABAC ≤ 3 policies): p99 < 20ms
- Hybrid (RBAC + ABAC > 3 policies): p99 < 50ms — alert nếu vượt

**Caching strategy:**
- `role_permissions` cached Redis TTL 15 phút (invalidate khi role update qua Kafka event)
- User active roles cached Redis key `authz:user:{id}:roles` TTL 5 phút
- Compiled policy AST cached in-memory (per app instance) TTL 5 phút

---

## Kafka events

- `kaori.authz.role-updated.v1` — invalidate Redis cache
- `kaori.authz.policy-changed.v1` — invalidate in-memory AST cache
- `kaori.authz.decision.v1` — async audit log write

---

## Cross-file references

- `authz.permissions` mapped tới features trong [Feature_Tree_Kaori_AI.md](../Feature_Tree_Kaori_AI.md) §Authorization section (new)
- `authz.user_role_assignments` superseded `identity.enterprise_user_roles` (Phase 2)
- `authz.resource_types` reference mọi entity trong các file 01-15
- Blast Radius policies (Section 2.22) — dùng ABAC `blast_radius:approve` permission

## Notes về SQL Antipattern book

- **#1 Jaywalking fix → AP-1** — `role_permissions`, `user_role_assignments` junction compound PK. KHÔNG comma-separated list.
- **#3 ID Required fix** — `permissions.code`, `roles.code` dùng natural PK (VARCHAR). Catalog nhỏ + stable.
- **#5 EAV avoidance** — `user_abac_attributes` có typed columns cho common attrs (department, region, clearance) + `custom_attributes JSONB` cho enterprise extensions. KHÔNG pure EAV table.
- **#6 Polymorphic Associations** — `resource_abac_attributes.resource_id` polymorphic qua `resource_type`. Trade-off accepted vì alternative (50+ tables) không scale.
- **#8 Metadata Tribbles fix** — `authorization_decisions` PARTITION BY RANGE monthly.
- **#9 Rounding Errors** — `abac_policies.priority INTEGER`, `confidence` trong audit NUMERIC(5,4) — AP-7.
- **#10 31 Flavors** — `effect`, `combining_algo`, `decision_mode`, `attribute_source`, `operator` tất cả đều dùng lookup table (AP-8).
- **#16 Poor Man's Search fix → AP-12** — GIN trigram trên `condition_dsl` cho admin search policy.
- **#19 Readable Passwords** — KHÔNG log password_hash vào `subject_attributes`. Whitelist attribute nào được log.
- **#22 See No Evil** — PDP failure → fail-secure DENY (mặc định). Log WARN khi PDP timeout.
- **#23 Diplomatic Immunity** — Policy changes versioned qua Flyway + audit log qua `kaori.authz.policy-changed.v1`.

---

## Implementation notes

### Phase 1 rollout (MVP)
- Implement entities 1-5 + 10 (RBAC + decisions log).
- PDP code đơn giản: just check `role_permissions` table với Redis cache.
- Hardcode tenant isolation tại middleware (không cần ABAC policy cho việc này Phase 1).

### Phase 2 rollout (ABAC + Hybrid)
- Add entities 6-9 + 11.
- Introduce Policy Engine: evaluate condition_json AST. Option: embed **Cedar** (AWS Policy Language) hoặc **OPA** (Open Policy Agent) làm engine.
- Migrate `identity.enterprise_user_roles` → `authz.user_role_assignments`.
- UI: Policy Builder (admin tạo ABAC rules qua form, không viết DSL raw) — Phase 2 UI.

### Phase 3 rollout (Advanced)
- Delegated permissions (entity 11).
- Custom roles per enterprise (role_category='CUSTOM').
- Policy simulation (test policy trước khi enable).
- Integration với external IDP (SSO) + attribute mapping.

---

## Validation Rules áp dụng (cross-ref [Validation_Rules_Kaori_AI_v1.0.docx](../Validation_Rules_Kaori_AI_v1.0.docx))

Các rules mới cần thêm vào Validation Rules doc (next update):

- **HARD:** PDP decision `DENY` nếu không tìm thấy policy phù hợp (fail-secure default).
- **HARD:** `tenant isolation policy` (priority 1000) ALWAYS active, không thể deactivate.
- **HARD:** Delegated permissions max 30 days TTL.
- **HARD:** Custom role chỉ được tạo bởi ENT_MANAGER, không duplicate tên trong enterprise.
- **HARD:** `authorization_decisions` retention 90 days, REVOKE UPDATE/DELETE.
- **SOFT:** Warning khi role có > 50 permissions (over-privileged).

---

*Previous:* [15_Shared_Lookups.md](./15_Shared_Lookups.md)
*Related:* [01_Identity_Auth.md](./01_Identity_Auth.md) §3 (enterprise_user_roles — legacy)
