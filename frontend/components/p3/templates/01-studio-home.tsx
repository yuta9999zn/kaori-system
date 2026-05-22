// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P3-01 — Studio Home
// Phase 2.8 scaffold 2026-05-23. Per UI_SCREENS_INVENTORY.md §P3.
// Route: /p3 · Permission: STUDIO_ADMIN | STUDIO_ANALYST (STU-01)
// BE: TBD — project list + recent activity aggregator
// ============================================================================

import { Badge } from '@/components/p3/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function StudioHomePage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Studio" subtitle="Project list + recent activity per assigned enterprise." />
      <div className="rounded-lg border bg-white p-6">
        <div className="flex items-center gap-2">
          <Badge variant="outline">Scaffold</Badge>
          <span className="text-sm text-muted-foreground">Anh designs this page in D:\Kaori Document\frontend template\studio\.</span>
        </div>
        <div className="mt-4 grid grid-cols-2 gap-4">
          <div className="rounded border border-dashed p-6 text-sm text-muted-foreground">[TODO P3-01: Recent projects card]</div>
          <div className="rounded border border-dashed p-6 text-sm text-muted-foreground">[TODO P3-01: Activity feed]</div>
        </div>
      </div>
    </div>
  );
}
