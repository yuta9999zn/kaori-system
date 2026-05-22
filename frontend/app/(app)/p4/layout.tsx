// /p4/* layout — Personal portal shell.
// Permission: PERSONAL_USER (self only).
// TODO P4-LAYOUT: AuthGuard redirect to /p4/login if not authenticated.
import { PortalShell } from '@/components/layout/PortalShell';
import { NAV_TREE } from '@/components/p4/navigation';

export default function P4Layout({ children }: { children: React.ReactNode }) {
  return (
    <PortalShell navTree={NAV_TREE} portalLabel="Personal" portalRoute="/p4">
      {children}
    </PortalShell>
  );
}
