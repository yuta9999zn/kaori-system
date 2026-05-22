// /p3/* layout — Studio portal shell.
// Permission: STUDIO_ADMIN | STUDIO_ANALYST (STU-01 alias per NFRS v1.1).
// TODO P3-LAYOUT: AuthGuard redirect to /p2/login if user role ∉ {STUDIO_*}.
import { PortalShell } from '@/components/layout/PortalShell';
import { NAV_TREE } from '@/components/p3/navigation';

export default function P3Layout({ children }: { children: React.ReactNode }) {
  return (
    <PortalShell navTree={NAV_TREE} portalLabel="Studio" portalRoute="/p3">
      {children}
    </PortalShell>
  );
}
