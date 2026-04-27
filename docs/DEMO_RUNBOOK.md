# Kaori AI — Pilot UAT Runbook

> Version: 1.1 · Phase 1 close-out · 2026-04-27 (post-UI redesign)
> Audience: pilot tenant operator + Customer Success driver

This is the 1-pager script the pilot UAT walkthrough follows. Each step references the F-ID it exercises so a failure can be triaged against `BACKLOG.md`. Everything below works against the merged `main` branch (Sprint 0 → Sprint 6 + `chore/platform-ui-redesign`).

## UI design notes (v1.1)

The Platform (P1) + auth pages match anh's reference templates in `D:\Kaori Document\frontend template\platform tenant\`:

- **Light cream canvas** (`#FAF7F2`) + sidebar (`#F5F1EA`) — NOT dark.
- **Muted gold accent** `#D4B88A`, hover `#BFA88C`. Buttons use **dark text on gold** (boutique intent).
- **Fonts:** Inter (body) + Playfair Display italic (headings).
- **Login / forgot / reset** share a split-screen brand panel + form with decorative blur orbs and dot pattern.
- **Platform sidebar** is collapsible (240px ↔ 72px), grouped (Chính / Quản lý / Hệ thống), with KaoriLogo lockup, user-menu dropdown, and an active accent bar.
- **Cards / badges / buttons** restyled to soft-shadow + 12px radius per template.

P2 (Enterprise users) UI is unchanged for now — anh's templates for those pages are pending. When they land, run a similar `chore/enterprise-ui-redesign` pass.

---

## ⚠️ Phase 1 limitations to call out before the demo

Read these to the room **before** starting so expectations match what's actually shipped:

1. **North Star metric — numerator only.** The dashboard surfaces `SUM(revenue_at_risk)` per tenant (F-032 Gold aggregator) but the full North Star
   `SUM(revenue_at_risk WHERE churn_risk_label='HIGH' AND is_actioned=true)`
   requires the **`is_actioned` workflow** that ships in Phase 2 (**F-060**). For pilot UAT, Customer Success tracks which at-risk customers were actioned **offline** (spreadsheet) and we'll add the in-product surface in Phase 2.
2. **Pricing source of truth.** Plan quotas + prices shown in the Subscription page come from `CLAUDE.md §10` (PILOT 1M ₫ / ENT BASIC 2M / ENT MID 5M / ENT MAX 8M / ENT ROI 8M+1.5%). These were confirmed canonical 2026-04-27 by product. BRD v3.1 absorbs them on the next revision.
3. **Email dispatch deferred.** The 80% / 95% billing alerts (F-031) and user-invite emails (F-015) write the right state to the database but do **not** send email yet. Phase 2 wires `notification-service` (F-037).
4. **Pilot tenant onboarding step:** during the schema-confirm step (below), map your customer-ID column to the canonical name `customer_external_id`. Without this mapping, the F-032 aggregator will skip the tenant (logged as `gold.aggregate.skip.no_customer_id`). See `docs/specs/MEDALLION_CONTRACT.md` for the canonical Silver schema Gold consumes.

---

## Login

| Portal | URL | Test credentials (MSW dev mode) |
|---|---|---|
| **P1 Platform** (Kaori staff) | `/platform` | A platform-admin row created in `platform_admins` via PR #69+; MFA required for SUPER_ADMIN per F-007 |
| **P2 Enterprise** (tenant) | `/login` | `test@demo.com` / `password123` |

After login, redirect lands on `/dashboard` (P2) or `/platform` (P1).

**What to verify:** JWT in `localStorage.kaori.access_token`; gateway forwards `X-Enterprise-ID` + `X-User-Role` to the right service per `RouteConfig.java`.

---

## Pipeline — 5-step wizard (F-017 → F-021 + F-NEW2 SSE)

1. Click **"Pipeline mới"** → `/pipeline/new`.
2. **Step 1 — Upload (F-017).** Drag a CSV from `D:\Kaori Document\datasets\<industry>\` (5 industries pre-downloaded). Verify SHA-256 dedup: re-upload the same file → status reports the existing run, no duplicate row in `pipeline_runs`.
3. **Step 2 — Schema review (F-018).** Map source columns to canonical names. **Critical**: map your customer-ID column to `customer_external_id` (per the limitations callout). Confidence badges + uncertainty flags should render.
4. **Step 3 — Cleaning (F-019).** Select rules (trim whitespace, standardise dates, drop empty rows). Apply → silver_rows populated.
5. **Step 4 — Analysis config (F-020).** Pick at least one template. **Toggle the consent_external_ai checkbox OFF** to confirm K-4 (Qwen-only). Toggle ON to verify external opt-in.
6. **Step 5 — Results (F-021).** Block-based dashboard renders chart + stats + AI narrative.

**Live status (F-NEW2 SSE):** the wizard's status panel updates in real time via `GET /api/v1/pipelines/:id/events` (text/event-stream). To verify the polling fallback, open DevTools → Network → block the events request → status should keep advancing via the 5s polling on `/upload/:run_id/status`.

**Pipeline list (F-022):** `/pipeline` shows all runs with cursor-paginated history, "Tải thêm" button at the bottom for next page.

---

## AI Decision Log (F-029)

1. Navigate to `/decisions`.
2. Verify rows for the run you just completed: `column_map` (Step 2), `cleaning_rule` (Step 3), `template_analysis` (Step 5).
3. Type in the search box — debounced 300 ms, then re-queries.
4. Click **"Xuất CSV"** → opens streaming download in a new tab. Open the CSV in Excel and verify Vietnamese diacritics render correctly (the BOM is the test).

---

## Subscription & Quota (F-030 + F-031 alerts)

1. Navigate to `/subscription`.
2. **Tab Quota** — usage / quota / progress bar / EOM forecast (linear projection). Days remaining counter.
3. **Tab Plan** — current plan code + display name + monthly price (₫).
4. **Tab Upgrade** — pick a higher plan + click "Gửi yêu cầu nâng cấp" → row lands in `subscription_change_requests` (status=PENDING). Click again → 409 (only 1 pending allowed).
5. **F-031 alert banner** — to test, run the manual cron trigger:
   ```
   POST /api/v1/platform/billing/aggregate-now    (SUPER_ADMIN)
   ```
   then refresh `/subscription`. If usage ≥ 80% → amber banner. ≥ 95% → red banner.

---

## Settings — consent gate (F-016)

1. Navigate to `/settings`.
2. Toggle **"AI ngoài (Claude / GPT-4o)"** OFF (default) → click "Lưu thay đổi".
3. Run an analysis with `task=insight` requesting external — `engine/llm_router.py` raises `ConsentDeniedError` (K-4 enforced). Visible in service logs as `llm_router.consent_lookup_failed` or `ConsentDeniedError`.
4. Toggle ON, save → re-run analysis → external call now permitted (gateway forwards `consent_external=true` to `llm-gateway`).

---

## User & Role Management (F-015)

1. Navigate to `/users`.
2. Click **"Mời thành viên"** → form opens inline.
3. Email + full name + role → submit. New user appears in the table with `is_active=true`.
4. Per-row: change role via dropdown → instant PATCH. Toggle status (Power icon) → activate/deactivate. Trash icon → confirm → soft delete (status='deleted').
5. **Min-MANAGER guard:** demote / deactivate / delete the **only** active MANAGER → 409 banner ("Cannot leave enterprise with zero active MANAGERs").

---

## Cross-cutting checks (smoke after each release)

- **Health:** `GET /health` on every service returns 200.
- **Auth filter:** call any `/api/v1/enterprises/me/*` without a JWT → 401 RFC 7807. With expired JWT → 401. With wrong role for a MANAGER-only endpoint → 403.
- **Tenant isolation:** Tenant A's JWT trying to read Tenant B's `pipeline_runs` row → 404 (filter by `enterprise_id` from header, K-12).
- **Audit immutability:** `UPDATE decision_audit_log SET ...` → 0 rows affected (rule blocks). `DELETE` → same.
- **CI:** GitHub Actions on `main` is green (Java + Python + frontend + arch-guards + gitleaks).

---

## Known issues (sign-off acknowledges these)

| F-ID | Issue | Workaround |
|---|---|---|
| F-013 | Onboarding wizard FE not implemented | Provision pilot tenants manually via `POST /api/v1/platform/workspaces` + activate key from `/platform/workspaces/:id/keys` |
| F-027 | No `/api/v1/charts/render` server endpoint | By design — chart rendering is client-side via `frontend/components/charts/chart-registry.tsx` (15 chart kinds + FlexibleChart picker) |
| North Star numerator only | `is_actioned` workflow not in product | Customer Success tracks actioned customers offline until Phase 2 F-060 |

---

## Useful URLs (dev environment)

| What | URL |
|---|---|
| Frontend | http://localhost:3000 |
| API Gateway | http://localhost:8080 |
| Swagger | http://localhost:8082 |
| Kafka UI | http://localhost:8085 |
| Grafana | http://localhost:3001 |
| Ollama | http://localhost:11434 |

Run `scripts/audit-ghost-features.py` after every Phase 1 sign-off pass to confirm 0 unallowlisted Ghost rows.
