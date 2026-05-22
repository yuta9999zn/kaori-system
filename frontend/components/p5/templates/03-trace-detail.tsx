// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P5-03 — Observability Trace Detail
// Phase 2.8 scaffold 2026-05-23. Per-trace tenant_id timeline (K-19).
// Route: /p5/trace · Permission: claim `view_observability`
// BE: OTel + Jaeger (ADR-0028 OTel 1.28/0.49b2 Phase 1-2)
// ============================================================================

import { Badge } from '@/components/p5/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function TraceDetailPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Trace Detail" subtitle="OTel trace timeline · tenant_id span attribute (K-19) · cross-service search." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
        [TODO P5-03: trace search + Jaeger flame graph embed + span attributes inspector]
      </div>
    </div>
  );
}
