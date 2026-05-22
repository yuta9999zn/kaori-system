// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P5-05 — Audit Event Detail
// Phase 2.8 scaffold 2026-05-23. Per-event drilldown (K-6 + K-15 audit).
// Route: /p5/audit · Permission: claim `view_audit_log`
// BE: GET /api/v1/admin/audit-events · GET /api/v1/admin/ai-decision-audit (mig 098)
// ============================================================================

import { Badge } from '@/components/p5/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function AuditEventDetailPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Audit Event Detail" subtitle="K-6 decision audit + K-15 MCP audit — cross-tenant search." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
        [TODO P5-05: timeline view per event_id · payload diff · reviewer notes]
      </div>
    </div>
  );
}
