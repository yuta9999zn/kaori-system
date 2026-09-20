---
sidebar_position: 9
title: Knowledge Graph & Blast Radius
description: graph_nodes, graph_edges junction, blast_radius_reports, pgvector embeddings
tags: ['knowledge-graph', 'lineage', 'blast-radius', 'grapuco']
---

# 09 — Knowledge Graph & Blast Radius

**Schema:** `knowledge`
**Owner:** Python backend (FastAPI)
**Phase:** Phase 2 (core), Phase 3 (advanced features)

Entities cho **Data Knowledge Graph** (Section 2.21 Feature Tree) + **Blast Radius / Impact Analysis** (2.22). Lấy cảm hứng từ Grapuco — AI query graph thay vì scan raw data.

Áp dụng: **AP-1** (graph_edges compound PK), **AP-6** (content_hash cho nodes), **AP-8** (node_type, edge_type lookup).

---

## Entity list

| # | Entity | Type | Mutability | Tenant-scoped |
|---|--------|------|-----------|---------------|
| 1 | `graph_nodes` | aggregate | Mutable | Yes |
| 2 | `graph_edges` | junction (AP-1) | Mutable | Yes |
| 3 | `graph_snapshots` | aggregate | Append-only | Yes |
| 4 | `blast_radius_reports` | event log | Append-only | Yes |
| 5 | `node_embeddings` | 1:1 (AP-5) | Mutable | Yes |

---

### 1. graph_nodes

**Schema:** `knowledge.graph_nodes`
**Purpose:** Mỗi node trong Knowledge Graph đại diện 1 data artifact (dataset, column, pipeline, metric, report, ...).
**Antipatterns áp dụng:** **AP-8** (node_type lookup), **AP-6** (content_hash)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | UUID v7 — time-ordered | — |
| enterprise_id | UUID | NO | FK | — | Tenant | — |
| node_type | VARCHAR(30) | NO | FK | — | DATASET/COLUMN/PIPELINE/METRIC/REPORT/DASHBOARD/MODEL/INSIGHT/DOCUMENT/USER/TEAM | **AP-8** |
| name | VARCHAR(500) | NO | — | — | Tên hiển thị | — |
| external_ref_id | VARCHAR(500) | YES | — | — | Link tới actual entity (dataset_id, pipeline_id, ...) | — |
| external_ref_schema | VARCHAR(50) | YES | — | — | "pipeline" / "analysis" / "insights" / ... | — |
| layer | VARCHAR(20) | YES | — | — | BRONZE/SILVER/GOLD (cho DATASET nodes) | — |
| properties | JSONB | NO | — | '{}' | Type-specific metadata | — |
| content_hash | CHAR(64) | YES | — | — | SHA-256 của content để detect changes | **AP-6** |
| is_active | BOOLEAN | NO | — | true | Soft delete | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_nodes_ent_type | BTREE | enterprise_id, node_type, is_active | Filter by type |
| idx_nodes_ext_ref | BTREE | enterprise_id, external_ref_schema, external_ref_id | Lookup from actual entity |
| idx_nodes_name_trgm | GIN | name gin_trgm_ops | **AP-12** semantic search |
| idx_nodes_properties | GIN | properties jsonb_path_ops | Query JSONB metadata |

#### Business rules (Validation Rules §4 Knowledge)
- `external_ref_id` point tới entity thực trong schema khác (pipeline_configs, churn_predictions, studio_reports, ...)
- `content_hash` change → auto-trigger lineage re-computation (Kafka event)
- Soft delete (is_active=false) giữ historical graph intact

---

### 2. graph_edges — Junction (AP-1)

**Schema:** `knowledge.graph_edges`
**Purpose:** Mối quan hệ giữa 2 nodes. Compound PK theo AP-1.
**Antipatterns áp dụng:** **AP-1** compound PK, **AP-8** edge_type lookup

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| from_node_id | UUID | NO | **PK, FK** | — | FK → graph_nodes | — |
| to_node_id | UUID | NO | **PK, FK** | — | FK → graph_nodes | — |
| edge_type | VARCHAR(30) | NO | **PK, FK** | — | SOURCED_FROM/DERIVED_FROM/USES_COLUMN/COMPUTED_BY/DISPLAYED_IN/TRAINED_ON/PREDICTS_TO/CITES/OWNED_BY/CONSUMED_BY | **AP-8** |
| enterprise_id | UUID | NO | FK | — | Redundant nhưng cần cho tenant isolation | — |
| weight | NUMERIC(5,4) | YES | — | — | Relationship strength [0,1] | **AP-7** |
| properties | JSONB | NO | — | '{}' | Edge metadata | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |

**Primary Key:** `(from_node_id, to_node_id, edge_type)` — AP-1 compound

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_edges_from | BTREE | from_node_id, edge_type | Outgoing traversal |
| idx_edges_to | BTREE | to_node_id, edge_type | Incoming traversal (upstream) |
| idx_edges_ent | BTREE | enterprise_id | Tenant scope |

#### Business rules
- Cyclic edges allowed (graph not DAG): VD lineage có thể có feedback loop
- Self-loop (from = to) prohibited: CHECK `from_node_id != to_node_id`
- Edges đi kèm CASCADE: xóa node → cascade delete edges (ON DELETE CASCADE)

#### Edge type semantics

| edge_type | direction | example |
|-----------|-----------|---------|
| SOURCED_FROM | silver_table → bronze_file | "customers_clean" sourced from "customers_raw.csv" |
| DERIVED_FROM | gold_view → silver_table | "fact_sales" derived from "orders_clean" |
| TRANSFORMED_BY | silver_table → pipeline | "customers_clean" transformed by "pipeline_001" |
| USES_COLUMN | metric → column | "Total Revenue" uses column "orders.total" |
| COMPUTED_BY | metric → formula_node | — |
| DISPLAYED_IN | metric → widget → dashboard | (2 edges) |
| TRAINED_ON | model → dataset | "churn_model_v3" trained on "customers_clean" |
| PREDICTS_TO | model → output_column | "churn_model_v3" predicts "churn_probability" |
| CITES | insight → data_row_ref / document | "Revenue dropped 15%" cites rows [12, 45] |
| OWNED_BY | dataset → user | — |
| CONSUMED_BY | dashboard → user | — |

---

### 3. graph_snapshots

**Schema:** `knowledge.graph_snapshots`
**Purpose:** Version hóa toàn bộ graph per enterprise (snapshot hàng ngày). Để time-travel query + audit change.
**Antipatterns áp dụng:** Append-only, **AP-6** snapshot_hash

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | — |
| enterprise_id | UUID | NO | FK | — | — | — |
| snapshot_date | DATE | NO | — | CURRENT_DATE | — | — |
| nodes_count | INTEGER | NO | — | 0 | — | — |
| edges_count | INTEGER | NO | — | 0 | — | — |
| snapshot_hash | CHAR(64) | NO | — | — | SHA-256 toàn bộ graph state | **AP-6** |
| graph_dump_s3_url | VARCHAR(500) | YES | — | — | Full dump JSON/GraphML | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| uq_snapshot_ent_date | UNIQUE | enterprise_id, snapshot_date | 1 snapshot/day/ent |
| idx_snapshot_hash | BTREE | snapshot_hash | Dedup identical graphs |

---

### 4. blast_radius_reports

**Schema:** `knowledge.blast_radius_reports`
**Purpose:** Output của Blast Radius / Impact Analysis (Section 2.22). Append-only audit.
**Antipatterns áp dụng:** Append-only, **AP-8** (change_type, severity lookup)

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| id | UUID | NO | PK | gen_random_uuid() | — | — |
| enterprise_id | UUID | NO | FK | — | — | — |
| requested_by | UUID | NO | FK | — | FK → identity.enterprise_users | — |
| target_node_id | UUID | NO | FK | — | Node sắp bị change | — |
| change_type | VARCHAR(30) | NO | — | — | RENAME/DELETE/TYPE_CHANGE/FORMULA_CHANGE/DEACTIVATE | AP-8 |
| severity | VARCHAR(20) | NO | — | — | CRITICAL/HIGH/MEDIUM/LOW | AP-8 |
| affected_nodes | JSONB | NO | — | '[]' | [{node_id, node_type, name, distance, severity}] | — |
| affected_nodes_count | INTEGER | NO | — | 0 | — | — |
| affected_users_count | INTEGER | NO | — | 0 | — | — |
| action_status | VARCHAR(20) | NO | — | 'PENDING' | PENDING/APPROVED/REJECTED/APPLIED | — |
| approved_by | UUID | YES | FK | — | Data Steward role | — |
| approved_at | TIMESTAMPTZ | YES | — | — | — | — |
| applied_at | TIMESTAMPTZ | YES | — | — | Khi change thực sự applied | — |
| rollback_info | JSONB | YES | — | '{}' | Migration script backward | — |
| created_at | TIMESTAMPTZ | NO | — | now() | — | — |

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_blast_ent_status | BTREE | enterprise_id, action_status | Pending approval queue |
| idx_blast_target | BTREE | target_node_id | History per node |
| idx_blast_severity | BTREE | enterprise_id, severity, created_at DESC | CRITICAL review |

#### Business rules
- severity = CRITICAL → require approved_by trước khi applied
- affected_nodes JSONB array sorted by distance ASC (nearest first)
- rollback_info chứa migration script backward để restore nếu cần

---

### 5. node_embeddings — 1:1 (AP-5)

**Schema:** `knowledge.node_embeddings`
**Purpose:** Vector embedding của node (cho semantic search, GraphRAG). 1:1 với node.
**Antipatterns áp dụng:** **AP-5** (PK=FK), vector dim hardcoded ở table

#### Columns

| Column | Type | Null | Key | Default | Description | Constraint |
|--------|------|------|-----|---------|-------------|------------|
| node_id | UUID | NO | **PK, FK** | — | FK → graph_nodes | **AP-5** PK=FK |
| enterprise_id | UUID | NO | FK | — | Tenant | — |
| embedding | vector(1536) | NO | — | — | OpenAI text-embedding-3-small dimension | pgvector extension |
| embedding_model | VARCHAR(100) | NO | — | — | Which model generated | — |
| input_text | TEXT | NO | — | — | Text embedded (name + description + properties) | — |
| content_hash | CHAR(64) | NO | — | — | Hash of input_text — re-embed when changed | **AP-6** |
| updated_at | TIMESTAMPTZ | NO | — | now() | — | — |

**Requires:** `CREATE EXTENSION IF NOT EXISTS vector;` (pgvector)

#### Indexes
| Index Name | Type | Columns | Purpose |
|------------|------|---------|---------|
| idx_embeddings_ivfflat | IVFFLAT | embedding vector_cosine_ops | Fast similarity search |
| idx_embeddings_hash | BTREE | content_hash | Detect change → re-embed |

---

## Cross-file references

- `graph_nodes.external_ref_id` + `external_ref_schema` point tới:
  - `pipeline.pipeline_configs`
  - `pipeline.pipeline_runs`
  - `analysis.churn_predictions`
  - `studio.ml_models`
  - `insights.insights`
  - `insights.knowledge_base_docs`
  - etc.
- `blast_radius_reports` consumed by Frontend (EP-F22) before destructive operations

## Kafka events

- Produce: `kaori.knowledge.graph-updated.v1` khi node/edge thay đổi
- Consume: `kaori.pipeline.run-completed.v1` (trigger graph update)
- Consume: `kaori.analysis.completed.v1` (add insight nodes)

## Notes về SQL Antipattern book

- **#2 Naive Trees fix** — Dùng explicit edges (graph_edges table) thay vì parent_id adjacency list. Graph tổng quát hơn tree, hỗ trợ multi-parent.
- **#6 Polymorphic Associations avoidance** — `graph_nodes.external_ref_id` + `external_ref_schema` là pattern "pseudo-polymorphic" nhưng có trade-off rõ: schema-name làm discriminator, không có FK constraint. Alternative là 1 junction table per ref type → 10 bảng, scope nhỏ chưa worth.
- **#9 Rounding Errors** — `graph_edges.weight` dùng NUMERIC(5,4) không FLOAT.
- **#16 Poor Man's Search Engine** fix — Node search dùng GIN trigram (AP-12) + pgvector semantic search, không LIKE '%term%'.
- **#5 EAV** — `graph_nodes.properties` JSONB có schema theo `node_type` (Pydantic per-type validation). Không phải generic EAV.
- **#11 Phantom Files** — `graph_dump_s3_url` point tới full dump (có thể > 10MB), metadata trong table. Snapshot_hash (AP-6) đảm bảo integrity.

---

*Next:* 10_Insights.md (Phase 2 — entities cho Insights Engine)
