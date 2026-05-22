// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P3-04 — Model Registry
// Phase 2.8 scaffold 2026-05-23. Versions, deploy state per model.
// Route: /p3/models · Permission: STUDIO_ADMIN | STUDIO_ANALYST
// ============================================================================

import { Badge } from '@/components/p3/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function ModelRegistryPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Model Registry" subtitle="Versions + deploy state cho ML models per project." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
        [TODO P3-04: model table — name / version / framework / deploy_state / latest_metrics]
      </div>
    </div>
  );
}
