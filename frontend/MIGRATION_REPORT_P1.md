# P1 Platform Tenant — App Router Migration Report

Generated: 2026-05-18 (FE template work resume session)
Migrated: 0 · Routes scaffolded: 21

## Templates copied

| Source (D:\Kaori Document) | Target (`components/p1/templates/`) | Route |
|---|---|---|
| `1KaoriLogin.tsx` | `01-kaori-login.tsx` | _(component / auth — no page)_ |
| `2Kaori MFA Verification.tsx` | `02-mfa-verification.tsx` | _(component / auth — no page)_ |
| `3Kaori Forgot Password.tsx` | `03-forgot-password.tsx` | _(component / auth — no page)_ |
| `4Kaori Reset Password.tsx` | `04-reset-password.tsx` | _(component / auth — no page)_ |
| `5Kaori Platform Shell.tsx` | `05-platform-shell.tsx` | _(component / auth — no page)_ |
| `5.1Kaori Platform Shell v2.tsx` | `05a-platform-shell-v2.tsx` | _(component / auth — no page)_ |
| `6Kaori Session Management.tsx` | `06-session-management.tsx` | `/p1/account/sessions` |
| `7Global Sidebar.tsx` | `07-global-sidebar.tsx` | _(component / auth — no page)_ |
| `8Header user menu env badge.tsx` | `08-header-user-menu.tsx` | _(component / auth — no page)_ |
| `9Layout wrapper.tsx` | `09-layout-wrapper.tsx` | _(component / auth — no page)_ |
| `10Component foundation.tsx` | `10-component-foundation.tsx` | _(component / auth — no page)_ |
| `11Workspaces List.tsx` | `11-workspaces-list.tsx` | `/p1/workspaces` |
| `12Workspace Id Overview.tsx` | `12-workspace-overview.tsx` | `/p1/workspaces/overview` |
| `13Workspace Id member.tsx` | `13-workspace-members.tsx` | `/p1/workspaces/members` |
| `14Workspace Id Billing.tsx` | `14-workspace-billing.tsx` | `/p1/workspaces/billing` |
| `15Workspace Id Audit.tsx` | `15-workspace-audit.tsx` | `/p1/workspaces/audit` |
| `16Workspace New.tsx` | `16-workspace-new.tsx` | `/p1/workspaces/new` |
| `17Workspace Id Edit.tsx` | `17-workspace-edit.tsx` | `/p1/workspaces/edit` |
| `18List Plastform Key.tsx` | `18-platform-keys-list.tsx` | `/p1/keys` |
| `19Key Id New .tsx` | `19-platform-key-new.tsx` | `/p1/keys/new` |
| `20Key Id Detail.tsx` | `20-platform-key-detail.tsx` | `/p1/keys/detail` |
| `21Plastform Admin Manager list.tsx` | `21-platform-admins-list.tsx` | `/p1/admins` |
| `22Plastform Admin Invate.tsx` | `22-platform-admin-invite.tsx` | `/p1/admins/invite` |
| `23PlastForm Admin Detail.tsx` | `23-platform-admin-detail.tsx` | `/p1/admins/detail` |
| `24Plastform Admin resetPassword.tsx` | `24-platform-admin-reset-password.tsx` | `/p1/admins/reset-password` |
| `25Billing Monitor Overview.tsx` | `25-billing-monitor.tsx` | `/p1/billing/monitor` |
| `26Billing Enterprise User Id.tsx` | `26-billing-enterprise-detail.tsx` | `/p1/billing/enterprise` |
| `27Billing Quata manager.tsx` | `27-billing-quota-manager.tsx` | `/p1/billing/quota` |
| `28Billing Export.tsx` | `28-billing-export.tsx` | `/p1/billing/export` |
| `29Plastform Health Dashboard.tsx` | `29-platform-health.tsx` | `/p1/health` |
| `30Plastform Heath customize.tsx` | `30-platform-health-customize.tsx` | `/p1/health/customize` |

## Auth/shell skipped from page scaffolding

Auth flows (login/MFA/forgot/reset) already exist in `app/(auth)/` (P2 had same auth — no need to duplicate). Shell components (templates 05/05a/07/08/09/10) are reusable building blocks consumed by page templates, not routes themselves.

## Cosmetic rewrite — DEFER follow-up

Per `user enterprise/REVIEW_REPORT.md` convention:
- All 31 source files are auto-converted from JSX (`convert_jsx_to_tsx.py`) — carry `@ts-nocheck` + lazy `any` types.
- They are NOT shipped UI — see "Shell consolidation" below for the production pattern. Templates serve as design reference only.

## Shell consolidation — landed 2026-05-18

| File | Purpose |
|---|---|
| `components/p1/foundation.tsx` | Re-export of `components/p2/foundation.tsx` (single design-system source — same cream/gold/Playfair tokens). |
| `components/p1/navigation.ts` | P1 sidebar `NAV_TREE` (Workspaces / API Keys / Admins / Billing / Bảo mật) with role-gated children (SUPER_ADMIN). |
| `components/p1/shell.tsx` | Strict TS `<AppShell>` (Sidebar + Header) using Next.js `<Link>` + `usePathname()`. Reads user from `useAuth`. No `@ts-nocheck`. |
| `app/(app)/p1/layout.tsx` | Wraps every `/p1/*` route in `<AppShell>` automatically. |

The grandparent `app/(app)/layout.tsx` already skips the global enterprise shell for `/p1/*` (commit `a5611ca`), so the P1 shell is the sole nav frame for the platform-admin tree.

## Page graduation pattern — copy `/p1/workspaces` for each remaining page

`app/(app)/p1/workspaces/page.tsx` is the **canonical example** of a "graduated" P1 page:
- Strict TS, no `@ts-nocheck`
- Imports primitives from `components/p1/foundation`
- Uses `PageHeader` from `components/p1/shell` (the surrounding shell comes from layout, so don't re-render it)
- Calls real backend via `workspaceApi.list()` from `lib/api/platform`
- RFC 7807 errors surface through `<ErrorBanner problem={...} />`
- Role-gated controls via `useAuth((s) => s.canSee([...]))`
- Vietnamese UX copy

When wiring a new P1 page:
1. Identify the typed API client in `lib/api/platform.ts` (most P1 endpoints already stubbed).
2. Rewrite `app/(app)/p1/<route>/page.tsx` following the workspaces shape — drop the `<Template />` shim.
3. `npx tsc --noEmit` must exit 0.

## Pages still on template shim (20)

These keep the auto-converted template default-export as a design preview. Each one becomes a real strict-TS page when its backend wiring lands:

`/p1/account/sessions` · `/p1/admins` · `/p1/admins/detail` · `/p1/admins/invite` · `/p1/admins/reset-password` · `/p1/billing/enterprise` · `/p1/billing/export` · `/p1/billing/monitor` · `/p1/billing/quota` · `/p1/health` · `/p1/health/customize` · `/p1/keys` · `/p1/keys/detail` · `/p1/keys/new` · `/p1/workspaces/audit` · `/p1/workspaces/billing` · `/p1/workspaces/edit` · `/p1/workspaces/members` · `/p1/workspaces/new` · `/p1/workspaces/overview`

Visiting these shows the template's own embedded shell stacked inside the P1 shell (= temporary shell-in-shell, called out in `layout.tsx` JSDoc). Resolves the moment each page graduates.

## Route map summary

- Workspaces (7 routes): list / overview / members / billing / audit / new / edit
- Platform Keys (3 routes): list / new / detail
- Platform Admins (4 routes): list / invite / detail / reset-password
- Billing (4 routes): monitor / enterprise / quota / export
- Platform Health (2 routes): dashboard / customize
- Account (1 route): sessions

Total: **21 P1 admin routes** scaffolded under `app/(app)/p1/`.