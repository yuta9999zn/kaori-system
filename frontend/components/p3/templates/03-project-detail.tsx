// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P3-03 — Project Detail
// Phase 2.8 scaffold 2026-05-23. Datasets, members, models, reports.
// Route: /p3/projects/[id] · Permission: STUDIO_ADMIN | STUDIO_ANALYST scoped
// ============================================================================

import { Badge } from '@/components/p3/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function ProjectDetailPage({ projectId }: { projectId: string }) {
  void projectId;
  return (
    <div className="space-y-6">
      <PageHeader title="Project detail" subtitle="Datasets · members · models · reports." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="grid grid-cols-4 gap-4">
        {['Datasets', 'Members', 'Models', 'Reports'].map(tab => (
          <div key={tab} className="rounded border bg-white p-4">
            <div className="text-xs uppercase text-muted-foreground">{tab}</div>
            <div className="mt-2 text-2xl font-medium">—</div>
          </div>
        ))}
      </div>
      <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
        [TODO P3-03: tab content panels per category]
      </div>
    </div>
  );
}
