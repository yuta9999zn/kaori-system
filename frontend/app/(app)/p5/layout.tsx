// /p5/* layout — Shared Infrastructure portal shell.
// Permission: per-item permission claim (NFRS v1.1 §5.bis). Hidden khỏi
// customer top nav per Phase 2.8 IA spec.
// TODO P5-LAYOUT: gate route render on claim presence; anti-pattern "Permission denied" menu.
import { PortalShell } from '@/components/layout/PortalShell';
import { NAV_TREE } from '@/components/p5/navigation';

export default function P5Layout({ children }: { children: React.ReactNode }) {
  return (
    <PortalShell navTree={NAV_TREE} portalLabel="Shared Infra" portalRoute="/p5">
      {children}
    </PortalShell>
  );
}
