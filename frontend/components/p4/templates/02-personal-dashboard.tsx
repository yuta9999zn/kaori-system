// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P4-02 — Personal Dashboard
// Phase 2.8 scaffold 2026-05-23. Self overview — data uploaded, OKR progress, tracking.
// Route: /p4 · Permission: PERSONAL_USER (self only)
// ============================================================================

import { Badge } from '@/components/p4/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function PersonalDashboardPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Dashboard" subtitle="Tổng quan dữ liệu, OKR, và AI gợi ý hàng ngày." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="grid grid-cols-3 gap-4">
        {['Dữ liệu uploaded', 'OKR active', 'Insights tuần này'].map(k => (
          <div key={k} className="rounded border bg-white p-4">
            <div className="text-xs uppercase text-muted-foreground">{k}</div>
            <div className="mt-2 text-2xl font-medium">—</div>
          </div>
        ))}
      </div>
      <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
        [TODO P4-02: today AI suggestions feed]
      </div>
    </div>
  );
}
