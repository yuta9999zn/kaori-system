// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P6-04 — ROI Hybrid Billing Report
// Phase 2.8 scaffold 2026-05-23. Revenue-saved tracking cho ENT ROI plan
// (8M base + 1.5% revenue_saved, cap 20M per CLAUDE.md §10).
// Route: /p6/roi-report · Permission: VIEWER+ xem; MANAGER+ generate / approve
// BE: GET /api/v1/billing/roi-report?from=&to= · POST .../close-month
// ============================================================================

import { Badge } from '@/components/p6/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function ROIHybridReportPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Báo cáo ROI Hybrid" subtitle="ENT ROI plan — 8M base + 1.5% revenue_saved (cap 20M/tháng)." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="grid grid-cols-2 gap-4">
        <div className="rounded border bg-white p-6 text-sm text-muted-foreground">
          [TODO P6-04: revenue_saved formula breakdown — North Star Metric source]
        </div>
        <div className="rounded border bg-white p-6 text-sm text-muted-foreground">
          [TODO P6-04: per-decision attribution audit (K-6) link]
        </div>
      </div>
      <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
        [TODO P6-04: month-by-month time series · billing close button gated MANAGER+]
      </div>
    </div>
  );
}
