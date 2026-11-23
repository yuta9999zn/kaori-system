---
code: ADR
title: "Quyết định kiến trúc (ADR)"
doc_type: architecture
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/architecture/ADR.md
hash: sha256:fea63413452f792ab5956936953cbd98898e400b9666b6e6806b040783ffac6d
---

# Quyết định kiến trúc (ADR)

Mỗi ADR ghi một quyết định kiến trúc: bối cảnh, lựa chọn, lý do và hệ quả. ADR không sửa nghĩa sau khi đã chấp nhận; quyết định mới thay quyết định cũ bằng một ADR mới và đánh dấu ADR cũ là đã thay thế.

Các ADR dưới đây được chuyển nguyên văn từ `docs/adr/`. Nhiều ADR mô tả lựa chọn công nghệ của hệ thống Java và Python hiện tại; ADR nào còn hiệu lực với bản Rust được liệt kê ở [REBUILD-RUST](REBUILD-RUST.md) mục 6.

| Mã | Tài liệu | Phiên bản | Trạng thái |
|---|---|---|---|
| [ADR-0001](ADR-0001.md) | Single-repo monolith for Phase 1 | 0.1.0 | Đang duyệt |
| [ADR-0002](ADR-0002.md) | Medallion (Bronze / Silver / Gold) data architecture | 0.1.0 | Đang duyệt |
| [ADR-0003](ADR-0003.md) | Postgres RLS for tenant isolation | 0.1.0 | Đang duyệt |
| [ADR-0004](ADR-0004.md) | Centralised LLM gateway service | 0.1.0 | Đang duyệt |
| [ADR-0005](ADR-0005.md) | Append-only audit trail in `decision_audit_log` | 0.1.0 | Đang duyệt |
| [ADR-0006](ADR-0006.md) | Defer standalone MCP server to Phase 2 | 0.1.0 | Đang duyệt |
| [ADR-0007](ADR-0007.md) | Curated chat tool registry, no generic SQL executor | 0.1.0 | Đang duyệt |
| [ADR-0008](ADR-0008.md) | Stateless chat in Phase 1.5 | 0.1.0 | Đang duyệt |
| [ADR-0009](ADR-0009.md) | Localhost-runner pilot deployment, not Kubernetes | 0.1.0 | Đang duyệt |
| [ADR-0010](ADR-0010.md) | Modular monolith Phase 1, selective microservices Phase 2+ | 0.2.0 | Đang duyệt |
| [ADR-0011](ADR-0011.md) | Temporal.io for workflow orchestration | 0.1.0 | Đang duyệt |
| [ADR-0012](ADR-0012.md) | Postgres + ClickHouse polyglot persistence | 0.1.0 | Đang duyệt |
| [ADR-0013](ADR-0013.md) | Multi-tenancy via RLS + tenant_id everywhere (v4 formalize) | 0.1.0 | Đang duyệt |
| [ADR-0014](ADR-0014.md) | At-least-once delivery + idempotency, not exactly-once | 0.1.0 | Đang duyệt |
| [ADR-0015](ADR-0015.md) | Qwen-first LLM with pluggable vendor adapters | 0.1.0 | Đang duyệt |
| [ADR-0016](ADR-0016.md) | Vietnam region hosting (FPT Cloud / Viettel IDC) | 0.2.0 | Đang duyệt |
| [ADR-0017](ADR-0017.md) | Redis Streams as event backbone Phase 1, Kafka Phase 2+ | 0.2.0 | Đang duyệt |
| [ADR-0018](ADR-0018.md) | Pluggable bot adapter (Telegram default Phase 1) | 0.1.0 | Đang duyệt |
| [ADR-0019](ADR-0019.md) | Vectorless tree retrieval (PageIndex) + structured SQL reasoning (DocSage) for RAG | 0.1.0 | Đang duyệt |
| [ADR-0020](ADR-0020.md) | Accept CDFL v10/v11 as the descriptive math framework for NNL-NTHT, port measurement primitives only | 0.1.0 | Đang duyệt |
| [ADR-0021](ADR-0021.md) | Trace-augmented reasoning via T-Cube distillation | 0.1.0 | Đang duyệt |
| [ADR-0022](ADR-0022.md) | Org-tree first, workflow second, data third onboarding order | 0.1.0 | Đang duyệt |
| [ADR-0023](ADR-0023.md) | Heuristic tool-necessity gate to close the knowing-doing gap | 0.1.0 | Đang duyệt |
| [ADR-0024](ADR-0024.md) | Mem0-inspired ports into Stage 7 Memory (don't replace, extend) | 0.1.0 | Đang duyệt |
| [ADR-0025](ADR-0025.md) | Borrow MinerU patterns, do NOT vendor the library | 0.1.0 | Đang duyệt |
| [ADR-0026](ADR-0026.md) | Industry Template 3-Tier Bootstrap | 0.1.0 | Đang duyệt |
| [ADR-0027](ADR-0027.md) | Spring Boot 4.x + Java 25 Phase 3 Holster | 0.1.0 | Đang duyệt |
| [ADR-0028](ADR-0028.md) | OpenTelemetry Forward Sync Phase 3 (1.28 / 0.49b2 holster) | 0.1.0 | Đang duyệt |
| [ADR-0029](ADR-0029.md) | UUIDv7 internal + ULID external, hybrid rollout | 0.1.0 | Đang duyệt |
| [ADR-0030](ADR-0030.md) | Memory trust layer (decay + verify + reinforce) | 0.1.0 | Đang duyệt |
| [ADR-0032](ADR-0032.md) | Memory Palace: consolidation + associative recall | 0.1.0 | Đang duyệt |
| [ADR-0033](ADR-0033.md) | Foundational knowledge: aging, version history, CDFL ∣OR∣ coupling | 0.1.0 | Đang duyệt |
| [ADR-0034](ADR-0034.md) | Workflow data model: item envelope + declarative node schema | 0.1.0 | Đang duyệt |
| [ADR-0035](ADR-0035.md) | Workflow typed connection ports + trigger nodes | 0.1.0 | Đang duyệt |
| [ADR-0036](ADR-0036.md) | Memory: tier/type axes cleanup, classic-4-type view, memory→KB promotion | 0.1.0 | Đang duyệt |
| [ADR-0037](ADR-0037.md) | Tier-3: Document Tree, Contracts, Approval Chains + RBAC (additive) | 0.1.0 | Đang duyệt |
| [ADR-0038](ADR-0038.md) | Memory-safety stance: stack is already memory-safe; no Java→Rust rewrite | 0.2.0 | Đang duyệt |
| [ADR-0039](ADR-0039.md) | Enterprise Document Repository (DMS) — 10-year hierarchical store (additive) | 0.1.0 | Đang duyệt |
| [ADR-0040](ADR-0040.md) | Qwen Workflow Advisor (đánh giá workflow: 'bước nào ok / cần cải tiến') | 0.1.0 | Đang duyệt |
| [ADR-0041](ADR-0041.md) | EU AI Act control framework (trust-first, conformity-ready) | 0.1.0 | Đang duyệt |
| [ADR-0042](ADR-0042.md) | Confluence-style document structure: doc-type templates + typed metadata + labels + auto-index | 0.1.0 | Đang duyệt |
| [ADR-0043](ADR-0043.md) | Hạ tầng AWS: vùng chính Tokyo, vùng dự phòng Osaka | 0.1.0 | Đang duyệt |
| [ADR-0044](ADR-0044.md) | Xây lại backend bằng Rust, một chương trình chia crate | 0.1.0 | Đang duyệt |