# Architecture Decision Records

This folder tracks the **non-obvious architectural decisions** we've made on Kaori — the ones that future-you (or a new hire) would otherwise spend a week reverse-engineering by reading commit messages and Slack scrollback.

## What goes here

A decision belongs in an ADR if it has at least one of:

- **Two or more reasonable options were on the table** and we picked one (e.g., "RLS vs filtered views").
- **The choice constrains future code** — it says "no" to a category of solutions, not just "yes" to this one.
- **Reverting later would cost more than a sprint** (schema, contract, infra cluster, partner integration).
- **The reasoning lives in someone's head** rather than in code or BACKLOG.md.

## What does NOT go here

- One-off bug fixes. The commit message is the record.
- Library version bumps. `git log` + `package.json` are the record.
- Refactors that don't change semantics. The diff is the record.
- Anything already documented in `CLAUDE.md` § Invariants — those are stronger than ADRs (they're rules), and an ADR for K-1..K-16 would just duplicate.

## Index

| #    | Title                                              | Status   | Date       |
|------|----------------------------------------------------|----------|------------|
| 0001 | [Single-repo monolith for Phase 1](0001-single-repo-monolith.md) | accepted | 2026-04-29 |
| 0002 | [Medallion (Bronze / Silver / Gold) architecture](0002-medallion-architecture.md) | accepted | 2026-04-29 |
| 0003 | [Postgres RLS for tenant isolation](0003-postgres-rls-tenant-isolation.md) | accepted | 2026-04-29 |
| 0004 | [Centralised LLM gateway service](0004-llm-gateway-service.md) | accepted | 2026-04-29 |
| 0005 | [Append-only audit trail in `decision_audit_log`](0005-decision-audit-log.md) | accepted | 2026-04-29 |
| 0006 | [Defer standalone MCP server to Phase 2](0006-defer-mcp-server.md) | accepted | 2026-04-29 |
| 0007 | [Curated chat tool registry — no generic SQL executor](0007-curated-chat-tool-registry.md) | accepted | 2026-04-29 |
| 0008 | [Stateless chat in Phase 1.5](0008-stateless-chat-phase-1-5.md) | accepted | 2026-04-29 |
| 0009 | [Localhost-runner pilot deployment, not Kubernetes](0009-localhost-runner-pilot.md) | accepted | 2026-04-29 |
| 0010–0029 | _exist as files; index backfill pending_ | — | — |
| 0030 | [Memory trust layer (decay + verify + reinforce)](0030-memory-trust-layer.md) | accepted | 2026-05-27 |
| 0031 | _dropped — foundational-KB design folded into 0033_ | — | — |
| 0032 | [Memory palace: consolidation + associative recall](0032-memory-palace-consolidation-associative-recall.md) | accepted | 2026-05-27 |
| 0033 | [Foundational knowledge: aging, history, CDFL \|OR\| coupling](0033-foundational-knowledge-aging-history-cdfl-or-coupling.md) | accepted | 2026-05-28 |
| 0034 | [Workflow item envelope + declarative node schema](0034-workflow-item-envelope-declarative-node-schema.md) | accepted | 2026-05-28 |
| 0035 | [Workflow typed connection ports + trigger nodes](0035-workflow-typed-ports-and-trigger-nodes.md) | accepted | 2026-05-28 |
| 0036 | [Memory axes cleanup + classic view + KB promotion](0036-memory-axes-cleanup-classic-view-kb-promotion.md) | accepted | 2026-05-28 |
| 0037 | [Tier-3: documents, contracts, approval chains + RBAC](0037-tier3-documents-contracts-approvals-rbac.md) | accepted | 2026-05-30 |
| 0038 | [Memory-safety stance: stack already memory-safe; no Java→Rust rewrite](0038-memory-safety-stance-no-rust-rewrite.md) | accepted | 2026-06-01 |

## How to add a new ADR

```bash
N=$(printf "%04d" $(( $(ls docs/adr/0*.md 2>/dev/null | wc -l) + 1 )))
cp docs/adr/_template.md docs/adr/${N}-short-slug.md
# Edit the file. Append a row to the index above.
git add docs/adr/${N}-*.md docs/adr/README.md
git commit -m "docs(adr): ${N} short summary"
```

ADRs are **append-only by convention**. To revise a decision, mark the old one `Status: superseded by ADR-XXXX` and write a new one. Don't rewrite — future readers want to see what we believed and when.
