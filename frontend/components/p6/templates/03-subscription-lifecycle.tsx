// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P6-03 — Subscription Lifecycle
// Phase 2.8 scaffold 2026-05-23. Renew, upgrade, downgrade, cancel.
// Route: /p6/subscription · Permission: MANAGER+
// BE: GET /api/v1/billing/subscription · POST .../upgrade · POST .../cancel
// Pricing per CLAUDE.md §10: PILOT 1M₫ · ENT BASIC 2M₫ · ENT MID 5M₫ · ENT MAX 8M₫ · ENT ROI 8M+1.5%
// ============================================================================

import { Badge, Button } from '@/components/p6/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function SubscriptionLifecyclePage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Vòng đời subscription" subtitle="Plan hiện tại · upgrade · downgrade · cancel — anchor pricing 5 plans." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="grid grid-cols-3 gap-4">
        <div className="rounded border bg-white p-4">
          <div className="text-xs uppercase text-muted-foreground">Plan hiện tại</div>
          <div className="mt-2 text-2xl font-medium">—</div>
        </div>
        <div className="rounded border bg-white p-4">
          <div className="text-xs uppercase text-muted-foreground">Hết hạn</div>
          <div className="mt-2 text-2xl font-medium">—</div>
        </div>
        <div className="rounded border bg-white p-4">
          <div className="text-xs uppercase text-muted-foreground">Tự gia hạn</div>
          <div className="mt-2 text-2xl font-medium">—</div>
        </div>
      </div>
      <div className="flex gap-2">
        <Button>Upgrade</Button>
        <Button variant="ghost">Downgrade</Button>
        <Button variant="destructive">Cancel</Button>
      </div>
      <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
        [TODO P6-03: 5-plan comparison + ROI calc + downgrade workflow w/ data retention warning]
      </div>
    </div>
  );
}
