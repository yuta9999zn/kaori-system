// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P3-05 — Training Log / Compare Runs
// Phase 2.8 scaffold 2026-05-23. Per-run metrics + diff comparison.
// Route: /p3/training · Permission: STUDIO_ADMIN | STUDIO_ANALYST
// ============================================================================

import { Badge } from '@/components/p3/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function TrainingRunsPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Training runs" subtitle="Per-run metrics + diff giữa runs để chọn model tốt nhất." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="grid grid-cols-2 gap-4">
        <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
          [TODO P3-05: run list w/ filter by model + dataset]
        </div>
        <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
          [TODO P3-05: side-by-side diff selected runs]
        </div>
      </div>
    </div>
  );
}
