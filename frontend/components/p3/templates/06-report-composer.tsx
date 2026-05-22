// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P3-06 — Report Composer & Delivery
// Phase 2.8 scaffold 2026-05-23. Compose for P2 consumption.
// Route: /p3/reports · Permission: STUDIO_ADMIN | STUDIO_ANALYST
// ============================================================================

import { Badge, Button } from '@/components/p3/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function ReportComposerPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Report Composer" subtitle="Compose reports → deliver tới P2 enterprise." />
      <div className="flex items-center justify-between">
        <Badge variant="outline">Scaffold</Badge>
        <Button>+ New report</Button>
      </div>
      <div className="grid grid-cols-3 gap-4">
        <div className="col-span-2 rounded-lg border bg-white p-6 text-sm text-muted-foreground">
          [TODO P3-06: canvas — drag widgets / charts / tables]
        </div>
        <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
          [TODO P3-06: delivery channels — email / Slack / portal]
        </div>
      </div>
    </div>
  );
}
