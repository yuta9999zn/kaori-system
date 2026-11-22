/**
 * Enterprise route group. Every page here lives under /p2 and gets its
 * frame from app/(app)/p2/layout.tsx (components/p2/shell). The ver 1
 * global frame (components/layout/AppShell) and its pages were removed on
 * 2026-11-22; old addresses redirect in next.config.ts.
 */
export default function AppLayout({ children }: { children: React.ReactNode }) {
  return <>{children}</>;
}
