---
sidebar_position: 10
title: Insights Engine
description: insights (What/Why/What-to-do), knowledge_base_docs with RAG
tags: ['insights', 'rag', 'llm']
---

# 10 — Insights Engine

**Schema:** `insights`
**Owner:** Python backend
**Phase:** Phase 2

Entities cho Insights Engine (Section 2.10) — "Chuyện gì · Tại sao · Nên làm gì" với RAG (Retrieval-Augmented Generation) qua knowledge base documents.

Áp dụng: **AP-7** (confidence NUMERIC), **AP-6** (document checksum), **AP-5** (insight_metrics 1:1), pgvector for embeddings.

---

## Entity list

| # | Entity | Type | Mutability |
|---|--------|------|-----------|
| 1 | `insights` | aggregate | Append-only + user_rating Mutable |
| 2 | `insight_citations` | detail | Append-only |
| 3 | `knowledge_base_docs` | aggregate | Mutable |
| 4 | `knowledge_base_chunks` | detail | Mutable |
| 5 | `insight_user_feedback` | event log | Append-only |

---

### 1. insights

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | — |
| analysis_run_id | UUID FK | Source analysis (optional) |
| framework_result_id | UUID FK | Nếu sinh từ framework (SWOT, 6W...) |
| insight_type | VARCHAR(30) | WHAT_HAPPENED / WHY / RECOMMENDED_ACTION (AP-8) |
| title | VARCHAR(500) | Short summary |
| content_vi | TEXT | Main content tiếng Việt |
| confidence | NUMERIC(5,4) | [0,1] **AP-7** |
| priority | VARCHAR(20) | CRITICAL/HIGH/MEDIUM/LOW |
| tier_used | VARCHAR(20) | BASIC/INTERMEDIATE/ADVANCED |
| llm_provider | VARCHAR(30) | INTERNAL/OPENAI/CLAUDE/GEMINI |
| llm_tokens_used | INTEGER | Cost tracking |
| user_rating | SMALLINT | 1-5 (null nếu chưa rate) — MUTABLE |
| user_acted | BOOLEAN | User đã act on insight? |
| acted_at | TIMESTAMPTZ | — |
| generated_at | TIMESTAMPTZ | Immutable |

**Indexes:** `(enterprise_id, generated_at DESC)`, `(enterprise_id, priority)`, `(analysis_run_id)`

**Validation:** CHECK `jsonb_array_length(citations) ≥ 1` OR `insight_type = 'WHAT_HAPPENED'` (đôi khi context-only không cần citation).

### 2. insight_citations

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| insight_id | UUID FK | ON DELETE CASCADE |
| citation_type | VARCHAR(20) | DATA_ROW / DOCUMENT / METRIC / CHART |
| source_ref | JSONB | {schema, table, row_id} hoặc {doc_id, chunk_id} |
| snippet | TEXT | Excerpt được dẫn chứng |
| relevance_score | NUMERIC(5,4) | **AP-7** |
| created_at | TIMESTAMPTZ | — |

### 3. knowledge_base_docs

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | — |
| title | VARCHAR(500) | — |
| file_type | VARCHAR(20) | PDF/DOCX/MD/TXT/HTML |
| storage_url | VARCHAR(500) | Object storage |
| checksum_sha256 | CHAR(64) | **AP-6** |
| file_size_bytes | BIGINT | — |
| uploaded_by | UUID FK | — |
| access_role_codes | JSONB | ['MANAGER', 'ANALYST'] — row-level access |
| indexed_at | TIMESTAMPTZ | Vector index complete time |
| chunks_count | INTEGER | — |
| version | INTEGER | User có thể upload lại → version tăng |
| is_active | BOOLEAN | Soft delete |
| created_at, updated_at | TIMESTAMPTZ | — |

### 4. knowledge_base_chunks

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| doc_id | UUID FK | ON DELETE CASCADE |
| enterprise_id | UUID FK | Tenant (redundant for isolation) |
| chunk_index | INTEGER | Position trong doc |
| content | TEXT | Chunk text (~500-1000 tokens) |
| embedding | vector(1536) | pgvector |
| embedding_model | VARCHAR(100) | — |
| content_hash | CHAR(64) | **AP-6** |
| page_number | SMALLINT | Nếu PDF |
| metadata | JSONB | section, headings, etc. |

**Indexes:** `idx_chunks_doc` BTREE `(doc_id, chunk_index)`, `idx_chunks_embedding` IVFFLAT `(embedding vector_cosine_ops)`

**Unique:** `(doc_id, chunk_index)`

### 5. insight_user_feedback

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| insight_id | UUID FK | — |
| user_id | UUID FK | Who gave feedback |
| rating | SMALLINT | 1-5 |
| feedback_text | TEXT | Optional comment |
| flag_incorrect | BOOLEAN | Mark insight as wrong |
| submitted_at | TIMESTAMPTZ | — |

---

## Kafka events
- Produce: `kaori.insights.generated.v1`
- Consume: `kaori.analysis.completed.v1`, `kaori.analysis.churn-predicted.v1`

## Notes

- **#5 EAV avoidance** — `metadata` JSONB có schema theo doc_type, không generic.
- **#11 Phantom Files** — Docs binary ở object storage + checksum (AP-6); chunks text trong DB.
- **#16 Poor Man's Search fix** — Vector similarity search thay LIKE. Plus GIN trigram fallback.
- **#13 Fear of Unknown** — `user_rating NULL = chưa rate`, rõ semantic. `user_acted = false + acted_at = NULL` consistent.
