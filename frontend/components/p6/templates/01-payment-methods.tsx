// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P6-01 — Payment Methods
// Phase 2.8 scaffold 2026-05-23. Card / bank / wallet management.
// Route: /p6/payment-methods · Permission: MANAGER+
// BE: GET /api/v1/billing/payment-methods · POST .../  · DELETE .../{id}
// ============================================================================

import { Badge, Button } from '@/components/p6/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function PaymentMethodsPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Phương thức thanh toán" subtitle="Card · chuyển khoản · ví điện tử." />
      <div className="flex items-center justify-between">
        <Badge variant="outline">Scaffold</Badge>
        <Button>+ Thêm phương thức</Button>
      </div>
      <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
        [TODO P6-01: payment method list · set default · delete · masked card display]
      </div>
    </div>
  );
}
