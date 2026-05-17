# Platform Portal — Cream/Gold Re-skin Migration

> Generated: 2026-05-18 (Plan B: re-skin `/platform/*` in place)
> Production route tree: `/platform/*` under `frontend/app/platform/`
> Re-skinned: 1 page (workspaces) · Remaining: ~20 pages

## What this is

`/platform/*` is Kaori's production platform-admin portal. It already ships
21 routes wired to `auth-service` Java controllers via cursor-paginated
react-query. This sprint is **purely a visual layer migration** — swap the
v0 sidebar (`--color-*` token vocab) for the cream/gold/Playfair design
system the rest of the portals use (`--primary-gold` / `--bg-sidebar`
vocab from the platform-tenant templates).

A parallel `/p1/*` route tree was briefly scaffolded earlier in this
session — that was a duplicate of `/platform/*` em did not realise existed.
It was deleted in the same commit that landed Plan B.

## Shared infrastructure (kept from /p1 scaffolding)

| File | Purpose |
|---|---|
| `components/p1/foundation.tsx` | Re-export of `components/p2/foundation.tsx`. Both portals share the cream/gold/Playfair token set. |
| `components/p1/navigation.ts` | `NAV_TREE` for the platform-admin sidebar — all paths normalised to `/platform/*`. Role-gated children (SUPER_ADMIN). |
| `components/p1/shell.tsx` | Strict TS `<AppShell>` + `<PageHeader>`. Uses Next.js `<Link>` + `usePathname()` + `useAuth`. Logout redirects to `/platform/login`. |
| `components/p1/templates/` | 31 design-reference templates (auto-converted JSX→TSX). Carry `@ts-nocheck`. Not consumed at runtime — they are anh's design source. |

> The folder is named `p1/` (not `platform/`) for legacy reasons — it
> started as a parallel "Portal 1" scaffold. Rename is a future cleanup;
> URL/runtime impact is zero.

## Platform layout

`frontend/app/platform/layout.tsx` (was 266 lines of inline sidebar →
now 50 lines):
- Auth gate preserved: redirect to `/platform/login` if user role ∉
  {SUPER_ADMIN, ADMIN, SUPPORT}.
- `/platform/login` renders without shell (public).
- Every other `/platform/*` path renders inside `<AppShell>` from
  `components/p1/shell`.
- Sub-layouts under `/platform/billing`, `/platform/security`, and
  `/platform/workspaces/[id]` keep rendering their own section headers
  and tab bars inside the AppShell's `<main>`.

## Graduated pages — all 21 done as of 2026-05-18

Every `/platform/*` route now uses the cream/gold `--primary-gold` /
`--bg-sidebar` / `--text-primary` token vocab via `components/p1/foundation`
+ `components/p1/shell`. Data fetching, mutations, react-query keys,
route logic preserved across the migration; only the visual layer
changed.

| Route group | Pages | Commit |
|---|---|---|
| Dashboard          | `/platform`                                                            | `065324a` |
| Workspaces detail  | `new` · `[id]` · `[id]/{audit,billing,edit,keys,members}` (+ `[id]/layout`) | `0c4c1c4` |
| Admins             | list · `invite` · `[id]` · `[id]/reset-password`                       | `9eebe01` |
| Billing            | `overview` · `quota` · `export` · `enterprises/[id]` (+ `layout`)      | `c0b272d` |
| Security           | `mfa` · `sessions` (+ `layout`)                                         | `c72a5de` |
| Login + MFA        | `login` · `login/mfa`                                                   | `89371fd` |

(plus `/platform/workspaces` list itself in earlier commit `2b0d164`.)

Anywhere the old code used `ui/data-table` / `ui/card` / `ui/skeleton`
/ `ui/badge` / `ui/modal` it now uses:
- inline `<table>` with cream/gold rows + hover
- `<section>` with `rounded-md-custom border bg-[var(--bg-card)] shadow-soft-sm`
- `animate-pulse` div tiles
- `Badge` (variant: operational / warning / error / current / info / default)
- one-off `<Modal>` component declared at the bottom of pages that need it

Plan code constants updated PILOT/ENT_BASIC/ENT_MID/ENT_MAX/ENT_ROI
across all touch points (matches CLAUDE.md §10 pricing matrix; replaces
the older TRIAL/STARTER/BUSINESS/ENTERPRISE strings).

## Login

Use the existing `/platform/login` page. Seed credentials live in two
scripts:

```
# Idempotent platform admin seed (run once)
kaori-seed-admin.bat
  superadmin@kaori.local / Kaori@Admin1 (SUPER_ADMIN, MFA off)

# Full pilot bootstrap (platform admin + Olist enterprise + manager)
python scripts/seed-pilot-olist.py
  Platform:   admin@kaori.platform / Admin@2026 (SUPER_ADMIN)
  Enterprise: cs@olist.local       / Pilot@2026 (MANAGER)
```

After login the JWT lands in `localStorage.kaori.access_token`. Navigate
to `/platform/workspaces` to see the cream/gold re-skin against real BE.

## Validation

`npx tsc --noEmit` exits 0 after every commit in this thread.
