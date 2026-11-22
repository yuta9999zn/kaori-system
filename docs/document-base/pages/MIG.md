---
code: MIG
title: "Sổ migration cơ sở dữ liệu"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/contracts/MIG.md
hash: sha256:244cb9f1337ffeece1108283938527af5633aa57a5a28d4ec1004a0ee366a09d
---

# Sổ migration cơ sở dữ liệu

Mỗi migration là một tệp SQL đánh số trong `infrastructure/postgres/migrations/`, chạy theo thứ tự và chỉ chạy một lần. Sổ này đọc thẳng từ thư mục đó.

Quy ước: bảng mới dùng khoá chính UUIDv7 và mã công khai ULID (K-21); thay đổi là bổ sung, cột mới cho phép rỗng hoặc có mặc định; bảng có dữ liệu tenant phải có policy RLS (K-1).

Có **148** tệp migration, số lớn nhất **151**. Số bị bỏ trống: 77, 78, 79.

| Mã | Tệp | Mô tả (dòng chú thích đầu của tệp) |
|---|---|---|
| MIG-001 | `001_init.sql` | Migration 001: Core auth + tenant tables |
| MIG-002 | `002_pipeline.sql` | Migration 002: Pipeline Bronze layer |
| MIG-003 | `003_silver_gold.sql` | Migration 003: Silver layer + Analysis tables |
| MIG-004 | `004_observability.sql` | Migration 004: ETL run logging + observability |
| MIG-005 | `005_rls.sql` | Migration 005: Row-Level Security (K-1: multi-tenant isolation) |
| MIG-006 | `006_analysis_tables.sql` | Migration 006: Replace analysis tables with multi-template orchestrator schema |
| MIG-007 | `007_seed.sql` | Migration 007: Seed data + decision_outcomes table |
| MIG-008 | `008_kaori_app_grants.sql` | Migration 008: Prepare kaori_app role for DSN cutover (G4b, step 1). |
| MIG-009 | `009_event_outbox.sql` | Migration 009: Transactional outbox + consumer-side dedupe (G5). |
| MIG-010 | `010_llm_gateway.sql` | Migration 010: LLM Gateway tables (Phase 1 P-1 scaffold). |
| MIG-011 | `011_platform_extensions.sql` | Migration 011: Platform admin management (F-010) + workspace audit log (F-008 expansion) |
| MIG-012 | `012_admin_security.sql` | Migration 012: Platform admin security — TOTP MFA + active session tracking |
| MIG-013 | `013_admin_session_revoke_reason.sql` | Migration 013: Disambiguate admin_sessions revoke causes |
| MIG-014 | `014_admin_audit_log.sql` | Migration 014: Platform admin audit log + actor_id on workspace_audit_log |
| MIG-015 | `015_tenant_settings.sql` | Migration 015: tenant_settings table — F-016 Enterprise Settings (Phase 1 close-out) |
| MIG-016 | `016_billing_alert_flags.sql` | Migration 016: alert flags + last-aggregated marker on enterprise_monthly_billing |
| MIG-017 | `017_subscription_change_requests.sql` | Migration 017: subscription_change_requests |
| MIG-018 | `018_gold_layer.sql` | Migration 018: Gold layer schema (F-032, Phase 1 close-out — Sprint 4-5) |
| MIG-019 | `019_decision_actions.sql` | Migration 019: decision_actions — Sprint 7 PR D (North Star manual toggle) |
| MIG-020 | `020_job_leases.sql` | Migration 020: job_leases — single-execution lease for scheduled jobs. |
| MIG-021 | `021_outbox_trace.sql` | Migration 021: event_outbox.trace_context — Phase 2 #2/#5 distributed tracing. |
| MIG-022 | `022_rls_phase3_tables.sql` | Migration 022: RLS audit gap closure — Phase 2 error-handling B3 PR #7 (#9 multi-tenant leak). |
| MIG-023 | `023_mfa_challenges.sql` | Migration 023: mfa_challenges — Phase 2 error-handling B3 PR #8 (#10 auth security). |
| MIG-024 | `024_rls_pre_cutover_prep.sql` | Migration 024: RLS pre-cutover preparation — drop policies on the two |
| MIG-025 | `025_rls_nobypassrls_cutover.sql` | Migration 025: NOBYPASSRLS cutover — make every dormant RLS policy real. |
| MIG-026 | `026_notification_outbox.sql` | Migration 026: notification_outbox — durable transactional outbox for emails. |
| MIG-027 | `027_reports.sql` | Migration 027: F-038 Reports — auto LLM-generated reports. |
| MIG-028 | `028_alert_rules.sql` | Migration 028: F-037 Alert Rules — first dispatcher of notification_outbox |
| MIG-029 | `029_report_distributions.sql` | Migration 029: F-038 Reports — manual distribution to additional recipients. |
| MIG-030 | `030_frameworks.sql` | Migration 030: F-034 Analysis Frameworks (SWOT / 6W / 2H / Fishbone). |
| MIG-031 | `031_decision_overrides.sql` | Migration 031: F-036 Decision Override — append-only override history. |
| MIG-032 | `032_gold_features_action_audit.sql` | Migration 032: F-060 — gold_features action audit column. |
| MIG-033 | `033_risk_items.sql` | Migration 033: F-039 Risk Management — per-tenant risk register. |
| MIG-034 | `034_risk_items_category.sql` | Migration 034: F-039 follow-up — risk_items.category. |
| MIG-035 | `035_okr.sql` | Migration 035: F-040 Strategy Builder — OKR canvas (Objectives + Key Results). |
| MIG-036 | `036_analysis_multi_tier.sql` | Migration 036: F-033 Multi-tier Analysis (PR A — basic + intermediate). |
| MIG-037 | `037_decision_audit_needs_user_confirm.sql` | Migration 037: reconcile decision_audit_log.needs_user_confirm. |
| MIG-038 | `038_agent_sessions.sql` | Migration 038: F-061 Agent Framework — sessions + transcripts. |
| MIG-039 | `039_must_change_password.sql` | P1-S1 (P2-M20-007) — first-login force-change-password flow. |
| MIG-040 | `040_cross_tenant_attempts.sql` | P1-S2 (P1-MTNT-001) — Cross-tenant access attempt monitoring. |
| MIG-041 | `041_idempotency_records.sql` | P1-S6 (REL-005, K-17 + ADR-0014) — workflow node idempotency framework. |
| MIG-042 | `042_workflow_approvals.sql` | REL-011 approval gate persistence (bot callback path). |
| MIG-043 | `043_nov_monthly_digests.sql` | NOV-CORE-013/015 persistence. |
| MIG-044 | `044_intervention_outcomes.sql` | AI-INT-021 P15-S10 D3. |
| MIG-045 | `045_pageindex_trees.sql` | RAG-PAGEINDEX-001 P15-S11 persistence cache. |
| MIG-046 | `046_org_hierarchy.sql` | P15-S11 Tuần 7 Build Week prep. |
| MIG-047 | `047_dept_fk_on_data_tables.sql` | P15-S11 Tuần 7 ngày 2. |
| MIG-048 | `048_mapping_templates.sql` | P15-S11 Tuần 7 ngày 3. |
| MIG-049 | `049_kpi_definitions_and_benchmarks.sql` | P15-S11 Tuần 7 ngày 4. |
| MIG-050 | `050_bronze_indexes_and_jsonb.sql` | P15-S11 Tuần 7 ngày 5. |
| MIG-051 | `051_silver_per_domain_tables.sql` | P15-S11 Tuần 8 Step 4.3a. |
| MIG-052 | `052_per_dept_gold_views.sql` | P15-S11 Tuần 8 Step 4.3b. |
| MIG-053 | `053_workflow_builder_tables.sql` | P15-S11 Tuần 8 Step 5 (workflow pivot). |
| MIG-054 | `054_workflow_templates_seed.sql` | P15-S11 Tuần 8 Step 5 (workflow pivot). |
| MIG-055 | `055_corporate_hierarchy.sql` | P15-S11 Tuần 8 corporate-tree extension. |
| MIG-056 | `056_vingroup_demo_seed.sql` | P15-S11 Tuần 8 corporate-tree demo data. |
| MIG-057 | `057_workflow_cross_links.sql` | P15-S11 Tuần 8 cross-workflow linkage. |
| MIG-058 | `058_decision_nodes_and_folders.sql` | P15-S11 Tuần 8 Phase 2 extension. |
| MIG-059 | `059_workflows_workspace_scope.sql` | P15-S11 live-test fix 2026-05-15. |
| MIG-060 | `060_enterprise_node_taxonomy.sql` | Path B (anh 2026-05-15 quyết định) — mở rộng workflow_nodes.node_type |
| MIG-061 | `061_department_role_templates.sql` | P15-S11 — Hướng A: RBAC tĩnh per (dept_type × seniority_level). |
| MIG-062 | `062_customers_vendors_contracts.sql` | P15-S11 — Persist customer + vendor + contract data per anh's |
| MIG-063 | `063_customers_vendors_contracts_seed.sql` | Seed demo data for customers + vendors + their contracts under the |
| MIG-064 | `064_workflow_templates_crm_procurement.sql` | P15-S11 — 4 new workflow templates wiring the mig 062 customer + |
| MIG-065 | `065_quality_dimensions.sql` | P15-S11 — replace single null-rate quality_score with 7-dim scorecard |
| MIG-066 | `066_docsage_cache.sql` | P15-S11 D1 (per docs/sprint/P15-S11_DOCSAGE_PLAN.md §3 D1). |
| MIG-067 | `067_memory_l3_pgvector.sql` | P15-S11 Phase 2 wire — Postgres + pgvector backend for the Stage 7 |
| MIG-068 | `068_node_type_catalog.sql` | P2-S15 D1 — node_type_catalog table + 45-row seed per |
| MIG-069 | `069_production_templates_seed.sql` | P2-S15 D2 — 25 production templates seed (5 per vertical × 5 verticals). |
| MIG-070 | `070_distilled_decisions_cache.sql` | P2-S21 D4 — cache table tracking which decision_audit_log rows have |
| MIG-071 | `071_okr_framework.sql` | P2-S21 D5 — P2-M212-001 OKR (Objectives + Key Results) framework. |
| MIG-072 | `072_workflow_collaboration.sql` | P2-S16 Multi-user collab — 3 tables enabling many-users-per-workflow: |
| MIG-073 | `073_session_replay.sql` | P2-S18 OBS-023 — User session replay (opt-in). |
| MIG-074 | `074_mfa_field_encryption.sql` | P2-S25 D1 — MFA TOTP + per-tenant field-level encryption tables. |
| MIG-075 | `075_llm_ops.sql` | P2-S22 D1 — LLM operations tables for MAX-tier features: |
| MIG-076 | `076_workflow_visualization_metadata.sql` | Enterprise Workflow Orchestration redesign — BE-side metadata fields |
| MIG-080 | `080_field_key_history.sql` | P2 retro defer item 6 — background re-encrypt worker prerequisite. |
| MIG-081 | `081_roi_billing.sql` | P2-S23 cross-cutting SH-M59 — ROI-Hybrid billing for ENT MAX opt-in |
| MIG-082 | `082_guardrail_violations.sql` | P2-S23 SH-M56a — guardrail violations storage for llm-gateway. |
| MIG-083 | `083_sso_identities.sql` | P2-AUTH-001 SSO via OAuth (Google + Microsoft). |
| MIG-084 | `084_grants_phase2_tables.sql` | Grants kaori_app role SELECT/INSERT/UPDATE/DELETE on the Phase 2 + |
| MIG-085 | `085_node_catalog_classify_extract.sql` | Phase 2.5 rollout — extend mig 068 node_type_catalog with 2 new AI |
| MIG-086 | `086_node_catalog_summarise_sentiment_dedup.sql` | Phase 2.5 rollout — extend mig 068 node_type_catalog with 3 more |
| MIG-087 | `087_node_catalog_compare_to_template.sql` | Phase 2.5 rollout item 9 (final RAG-backed AI node before Pattern 5 |
| MIG-088 | `088_workflow_runs.sql` | Workflow execution state — closes the "templates are seed-only" gap |
| MIG-089 | `089_workflow_approvals_and_forms.sql` | Two tables supporting commit 2 of the workflow-gap closeout: |
| MIG-090 | `090_adoption_snapshots.sql` | adoption_health_snapshots — per-tenant per-hour rolling history of |
| MIG-091 | `091_workflow_output_tables.sql` | 5 output / sink tables for wave-3 workflow executors: |
| MIG-092 | `092_workflow_chat_and_webhook.sql` | 2 new sink/source tables for wave-4 workflow executors: |
| MIG-093 | `093_workflow_wave5_tables.sql` | Wave-5 closeout: add 3 new sink/source tables + extend the chat outbox |
| MIG-094 | `094_workflow_events.sql` | P0.1 of operational-correctness hardening (per anh's review 2026-05-19): |
| MIG-095 | `095_workflow_idempotency_records.sql` | P0.3 of operational-correctness hardening (per anh's 2026-05-19 review). |
| MIG-096 | `096_ontology_governance.sql` | P2.2 + P2.3 of orchestration hardening: ontology lifecycle FSM + |
| MIG-097 | `097_data_lineage.sql` | P1 of Phase 2.7 (per anh's 2026-05-19 assessment §1B "Add full lineage |
| MIG-098 | `098_ai_governance_audit.sql` | P3 of Phase 2.7 (per anh's review §3C "AI governance layer"). Records |
| MIG-099 | `099_policy_engine_and_quotas.sql` | P3 Policy engine + P2 Tenant quotas, batched (both need governance |
| MIG-100 | `100_quota_fail_open_knob.sql` | F2 of chaos-matrix.md Phase 3 follow-up: per-quota-type fail-open knob. |
| MIG-101 | `101_industry_templates.sql` | Phase 2.8 D1 — Industry Template Foundation |
| MIG-102 | `102_customer_workflow_versioning.sql` | Phase 2.8 D2 — Customer Config |
| MIG-103 | `103_industry_templates_seed.sql` | Phase 2.8 D3 — Industry seed |
| MIG-104 | `104_uuid_v7_and_ulid_functions.sql` | ADR-0029 — ID strategy refresh |
| MIG-105 | `105_admin_bypass_enterprises.sql` | RLS drift fix |
| MIG-106 | `106_knowledge_documents.sql` | Domain knowledge base (CR-0017) |
| MIG-107 | `107_knowledge_seed_retail_sme.sql` | Seed domain knowledge (CR-0017) |
| MIG-108 | `108_platform_ai_config.sql` | Platform AI tuning knobs (CR-0019 / FR-PLT-08) |
| MIG-109 | `109_wire_ai_config_knobs.sql` | flip applied=true for wired knobs (CR-0019) |
| MIG-110 | `110_memory_trust_columns.sql` | (106-109 taken: knowledge_documents, |
| MIG-111 | `111_knowledge_aging_versioning.sql` | ADR-0033 — evolve knowledge_documents (mig 106/107) from a static |
| MIG-112 | `112_node_type_ui_schema.sql` | ADR-0034 (B4) — declarative node schema drives the builder UI. |
| MIG-113 | `113_node_type_version.sql` | ADR-0034 (B3) — node type_version. K-20 ("no silent vendor upgrade") |
| MIG-114 | `114_workflow_typed_ports_triggers.sql` | ADR-0035 — typed connection ports (B5) + trigger nodes (B6), borrowed |
| MIG-115 | `115_workflow_bpmn_xml.sql` | Builder pivot 2026-05-29 (WORKFLOW_BUILDER_REDESIGN.md §11): the FE |
| MIG-116 | `116_workflow_bpmn_node_metadata.sql` | Builder pivot 2026-05-29 (WORKFLOW_BUILDER_REDESIGN.md §11, option 2): |
| MIG-117 | `117_workflow_node_executor_key_alignment.sql` | "Làm rõ — không hardcode mơ hồ" (anh 2026-05-29). Fixes a latent |
| MIG-118 | `118_ai_config_kb_promote_knobs.sql` | memory→KB promotion gate knobs (ADR-0036) |
| MIG-119 | `119_workflow_doc_requirements.sql` | Tier-3 Document Tree, Phase 1 (ADR-0037) |
| MIG-120 | `120_workflow_doc_instance_lifecycle.sql` | Tier-3 Document Tree, Phase 1 (ADR-0037) |
| MIG-121 | `121_approval_chains.sql` | Tier-3 Phase 2 (ADR-0037): multi-level approval chains |
| MIG-122 | `122_approval_chain_wiring_delegations.sql` | Tier-3 Phase 2 (ADR-0037) |
| MIG-123 | `123_user_department_roles.sql` | Tier-3 Phase 2 (ADR-0037): functional RBAC |
| MIG-124 | `124_contracts.sql` | Tier-3 Phase 3 (ADR-0037): business contracts + e-sign |
| MIG-125 | `125_node_catalog_contract.sql` | Tier-3 Phase 3 (ADR-0037): contract node type |
| MIG-126 | `126_abac_dept_restrictive.sql` | Tier-3 (ADR-0037): make ABAC dept-scope ENFORCE |
| MIG-127 | `127_approval_gate_chain_binding.sql` | ADR-0037 follow-up — wire the workflow approval_gate node to the multi-level |
| MIG-128 | `128_node_catalog_loop.sql` | #7 Loop/for-each — register the two control nodes that bound a loop region: |
| MIG-129 | `129_node_type_loop_constraint.sql` | #7 Loop/for-each — widen workflow_nodes.chk_node_type (mig 060) to allow the |
| MIG-130 | `130_workflow_review.sql` | Qwen Workflow Advisor (ADR-0040) |
| MIG-131 | `131_document_analysis.sql` | Document analyzer (ADR-0040 follow-up / Option 1) |
| MIG-132 | `132_document_repository.sql` | Enterprise Document Repository / DMS (ADR-0039) |
| MIG-133 | `133_bronze_file_embeddings.sql` | stored embeddings for the RAG corpus |
| MIG-134 | `134_ai_use_risk_register.sql` | EU AI Act Layer 2 (ADR-0041, K-22) |
| MIG-135 | `135_workflow_approval_gate_kind.sql` | EU AI Act Layer 3 (ADR-0041, K-23) |
| MIG-136 | `136_ai_incident.sql` | EU AI Act Layer 3 (ADR-0041, K-26) |
| MIG-137 | `137_ai_model_card.sql` | EU AI Act Layer 2 (ADR-0041, K-25) |
| MIG-138 | `138_document_doc_date.sql` | Kho tài liệu: business date + period kind |
| MIG-139 | `139_document_type_templates.sql` | ADR-0042: Confluence-style document |
| MIG-140 | `140_authored_documents.sql` | ADR-0042 Phase 2: tài liệu SOẠN trong Kaori |
| MIG-141 | `141_document_notes.sql` | Ghi chú/bình luận trên tài liệu (ADR-0042 P2) |
| MIG-142 | `142_llm_routing_narrative_tasks.sql` | route pipeline narrative tasks |
| MIG-143 | `143_workflow_timeline_deadlines.sql` | thước timeline + deadline (11/07) |
| MIG-144 | `144_requirement_doc_template_link.sql` | slot tài liệu ở bước workflow |
| MIG-145 | `145_dossier.sql` | "Bộ hồ sơ" (dossier) + báo cáo mâu thuẫn chéo |
| MIG-146 | `146_maturity_assessments.sql` | GĐ1b bản đồ sức khoẻ doanh nghiệp |
| MIG-147 | `147_maturity_overall_and_benchmark.sql` | màn Sức khoẻ DN theo thiết kế |
| MIG-148 | `148_tenant_ai_preferences.sql` | L3 của spec |
| MIG-149 | `149_llm_model_registry_and_base_url.sql` | L5 của spec + mục 3.1 |
| MIG-150 | `150_pipeline_cleaning_state.sql` | W5 (spec 2026-09-03), lỗi CHẶN #2 |
| MIG-151 | `151_cleaning_rule_lineage.sql` | W2 (spec 2026-09-03): dấu vết làm sạch |