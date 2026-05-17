'use client';

import { usePathname } from 'next/navigation';
import AppShell from "@/components/layout/AppShell";

/**
 * Three shells live in this codebase:
 *   - components/layout/AppShell  — global frame (used by /dashboard,
 *     /pipeline, and other pre-portal pages).
 *   - components/p2/shell.tsx     — P2 enterprise frame (cream + gold,
 *     workspace-scoped). EVERY P2 template renders this internally.
 *   - components/p1/templates/05* and 07/08/09 — P1 platform-admin shell
 *     baked into each P1 template (auto-converted from
 *     `D:\Kaori Document\frontend template\platform tenant tsx\`).
 *
 * The original layout always wrapped children in the global AppShell, so
 * portal pages ended up with BOTH shells stacked ("workspace trong
 * workspace"). Pilot UAT 2026-05-05 surfaced it as the headline visual
 * bug for /p2/*; the same trap exists for /p1/* now that templates ship.
 *
 * Fix: skip the global AppShell for /p1/* AND /p2/*. The portal
 * template's own shell becomes the sole nav frame for that sub-tree.
 * Non-portal pages (/dashboard, /pipeline, etc.) keep the global shell.
 */
export default function AppLayout({ children }: { children: React.ReactNode }) {
  const pathname = usePathname();
  const isPortal = pathname?.startsWith('/p1') || pathname?.startsWith('/p2');
  if (isPortal) return <>{children}</>;
  return <AppShell>{children}</AppShell>;
}
