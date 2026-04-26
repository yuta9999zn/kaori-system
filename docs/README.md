# Kaori AI — Docs Index

> Navigation map for `docs/`. Read this first.
> Last reorganized: 2026-04-26

---

## Reading priority

### 📌 Daily (during Phase 1 close-out)
- [`PHASE1_CLOSEOUT_PLAN.md`](./PHASE1_CLOSEOUT_PLAN.md) — active execution tracker. Tick DoD checkboxes as you ship. **Update every work session.**
- [`BACKLOG.md`](./BACKLOG.md) — canonical feature catalog (F-001..F-092). Update F-status when an item ships ✅.

### 🔁 Weekly
- [`architecture/ARCHITECTURE_REVIEW.md`](./architecture/ARCHITECTURE_REVIEW.md) — code defects + invariant audit. Re-scan §4 (P0 list) after major changes. **As of 2026-04-26: 4/6 P0s fixed in Phase 3 hardening; remaining 2 tracked in `PHASE1_CLOSEOUT_PLAN.md` Sprint 0.5.**

### 📖 Per-feature (when touching that area)
- [`specs/PIPELINE_V5.md`](./specs/PIPELINE_V5.md) — medallion data flow contract
- [`specs/CLEANING_ARCHITECTURE.md`](./specs/CLEANING_ARCHITECTURE.md) — silver-layer rule catalog
- [`specs/ANALYSIS_ARCHITECTURE.md`](./specs/ANALYSIS_ARCHITECTURE.md) — analytics templates + engine
- [`specs/MULTI_ANALYSIS.md`](./specs/MULTI_ANALYSIS.md) — running multiple templates per pipeline
- [`specs/CHART_REGISTRY.md`](./specs/CHART_REGISTRY.md) — 15 chart kinds + FlexibleChart contract
- [`specs/API_TIERS.md`](./specs/API_TIERS.md) — Phase-1 v1 vs Phase-2 v2 routing conventions
- [`specs/DECISION_QUALITY_LAYER.md`](./specs/DECISION_QUALITY_LAYER.md) — decision audit + explainability invariants (K-6)
- [`specs/MULTILANG_FILE_HANDLING.md`](./specs/MULTILANG_FILE_HANDLING.md) — VI/EN/JA/KO/ZH column synonyms

### 📕 Read-once (refer back rarely)
- [`architecture/SCALE_PLAN.md`](./architecture/SCALE_PLAN.md) — 100K-tenant scale design
- [`architecture/TARGET_ARCHITECTURE_1M.md`](./architecture/TARGET_ARCHITECTURE_1M.md) — 1M-tenant destination topology
- [`tasks/BACKEND_TASKS_PHASE.md`](./tasks/BACKEND_TASKS_PHASE.md) — per-group BE scope (PT/EU/ST/PE/SH/BL) + API Status Board
- [`tasks/FRONTEND_TASKS_PHASE.md`](./tasks/FRONTEND_TASKS_PHASE.md) — per-group FE scope

### ⛔ Don't touch (until next phase)
- [`archive/`](./archive/) — superseded trackers. Phase 2/3 execution files use stale F-IDs that conflict with `BACKLOG.md`. **Rewrite from BACKLOG when Phase 2 actually activates.** Kept for history only.

---

## Folder layout

```
docs/
├── README.md                          ← you are here
├── BACKLOG.md                         ← canonical feature catalog (92 functions)
├── PHASE1_CLOSEOUT_PLAN.md            ← active execution tracker (7 items + 2 P0s)
├── architecture/                      ← system design (read weekly / per major change)
├── specs/                             ← deep-dive contracts (read per-feature)
├── tasks/                             ← per-group BE/FE scope reference
├── archive/                           ← stale trackers (history only)
├── product/                           ← source docs (.docx, .xlsx) — authoritative
└── uat/                               ← UAT scripts per feature
```

---

## Source-of-truth rules

| Question | Answer here |
|---|---|
| Which features are done / pending? | `BACKLOG.md` |
| What am I working on this week? | `PHASE1_CLOSEOUT_PLAN.md` |
| Where are the P0 defects? | `architecture/ARCHITECTURE_REVIEW.md` §4 |
| What's the contract for chart X / cleaning rule Y? | `specs/*.md` |
| What does the customer expect for screen Z? | `product/Feature_Tree_Kaori_AI_v3.1.xlsx` |
| What is the BRD / PRD scope statement? | `product/Kaori_AI_BRD_v3.0.docx` + `Kaori_AI_PRD_v5.0.docx` |
| Did something already get UAT'd? | `uat/F-XXX-*.md` |
| What about the v3.1 reconciliation that moved phases around? | `BACKLOG.md` § "v3.1 Reconciliation" (bottom) |

If a doc here disagrees with itself or with another doc, **`BACKLOG.md` + `PHASE1_CLOSEOUT_PLAN.md` win for status; `product/*.xlsx` wins for spec.** Open a fix-up PR when you find drift — don't carry conflicting truth.

---

## Why we reorganized (2026-04-26)

Before: 19 files in flat `docs/` mixing trackers, architecture, specs, source docs.
3 trackers had conflicting status for the same F-IDs (e.g., F-010 was both ✅ and ❌ depending on which file you read).
Phase 2/3 execution files used a different F-ID numbering than `BACKLOG.md`.

After: 5-folder layout above, single source of truth per question. Stale trackers moved to `archive/` so they stop appearing in normal browsing without losing history.

See `PHASE1_CLOSEOUT_PLAN.md` § "Sprint 0.5" for the 2 remaining P0 defects identified during this cleanup.
