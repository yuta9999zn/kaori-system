// /p6/* layout — Billing portal shell.
// Role: MANAGER+ cho payment methods + subscription lifecycle; VIEWER+ cho
// invoice + ROI report.
// TODO P6-LAYOUT: AuthGuard + role-based gate.
import { PortalShell } from '@/components/layout/PortalShell';
import { NAV_TREE } from '@/components/p6/navigation';

export default function P6Layout({ children }: { children: React.ReactNode }) {
  return (
    <PortalShell navTree={NAV_TREE} portalLabel="Billing" portalRoute="/p6">
      {children}
    </PortalShell>
  );
}
