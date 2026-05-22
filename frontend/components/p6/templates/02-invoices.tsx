// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P6-02 — Invoice List / Detail
// Phase 2.8 scaffold 2026-05-23. History + per-invoice line items.
// Route: /p6/invoices · Permission: VIEWER+
// BE: GET /api/v1/billing/invoices · GET /api/v1/billing/invoices/{id}
// K-rules: K-11 billing unit (COUNT DISTINCT customer_external_id) per line item
// ============================================================================

import { Badge } from '@/components/p6/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function InvoicesPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Hoá đơn" subtitle="Lịch sử hoá đơn theo tháng · per-invoice line items (K-11 billing)." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
        [TODO P6-02: invoice table · date range filter · download PDF · per-invoice drill detail modal]
      </div>
    </div>
  );
}
