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

## Graduated pages (cream/gold + uses components/p1)

- `/platform/workspaces` — canonical example. React-query + cursor pagination
  retained from the prior version; search/status/plan filters and
  cream/gold table styling are new. Detail-page link to
  `/platform/workspaces/[id]`.

## Pages still on old visual primitives (re-skin per sprint)

These 20 routes already wire backend; they just need a visual pass —
swap `@/components/ui/{data-table,card,badge,skeleton}` for primitives
from `@/components/p1/foundation`, wrap headers in `<PageHeader>`, and
match the table shape from `/platform/workspaces`:

`/platform` · `/platform/workspaces/new` · `/platform/workspaces/[id]` ·
`/platform/workspaces/[id]/audit` · `/platform/workspaces/[id]/billing` ·
`/platform/workspaces/[id]/edit` · `/platform/workspaces/[id]/keys` ·
`/platform/workspaces/[id]/members` · `/platform/admins` ·
`/platform/admins/invite` · `/platform/admins/[id]` ·
`/platform/admins/[id]/reset-password` · `/platform/billing/overview` ·
`/platform/billing/quota` · `/platform/billing/export` ·
`/platform/billing/enterprises/[id]` · `/platform/security/mfa` ·
`/platform/security/sessions` · `/platform/login` ·
`/platform/login/mfa`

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
