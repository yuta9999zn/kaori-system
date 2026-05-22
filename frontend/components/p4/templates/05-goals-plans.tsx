// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P4-05 — Goals & Plans (Personal OKR)
// Phase 2.8 scaffold 2026-05-23. Cá nhân OKR — đơn giản hơn enterprise OKR.
// Route: /p4/goals · Permission: PERSONAL_USER
// BE: re-use okr endpoints với scope='personal' (TBD)
// ============================================================================

import { Badge, Button } from '@/components/p4/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function GoalsPlansPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="OKR cá nhân" subtitle="Mục tiêu + KR theo quý/tháng — đo lường progress qua dữ liệu uploaded." />
      <div className="flex items-center justify-between">
        <Badge variant="outline">Scaffold</Badge>
        <Button>+ Objective mới</Button>
      </div>
      <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
        [TODO P4-05: objective card list — current quarter focus]
      </div>
    </div>
  );
}
