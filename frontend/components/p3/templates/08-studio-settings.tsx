// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P3-08 — Studio Settings / Enterprise Scope
// Phase 2.8 scaffold 2026-05-23. Scoping tới assigned enterprises.
// Route: /p3/settings · Permission: STUDIO_ADMIN only
// ============================================================================

import { Badge } from '@/components/p3/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function StudioSettingsPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Studio Settings" subtitle="Enterprise scope assignment cho team analyst." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="rounded-lg border bg-white p-6">
        <div className="text-sm text-muted-foreground">
          [TODO P3-08: scope assignment — analyst × enterprise grid + audit log]
        </div>
      </div>
    </div>
  );
}
