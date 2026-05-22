// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P4-06 — Tracking + AI Suggestions
// Phase 2.8 scaffold 2026-05-23. Daily / weekly check-in + AI gợi ý hành động.
// Route: /p4/tracking · Permission: PERSONAL_USER
// ============================================================================

import { Badge } from '@/components/p4/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function TrackingSuggestionsPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Tracking · AI gợi ý" subtitle="Check-in hàng ngày · AI phân tích pattern · gợi ý cải thiện." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="grid grid-cols-2 gap-4">
        <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
          [TODO P4-06: daily check-in form + streak counter]
        </div>
        <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
          [TODO P4-06: AI suggestions feed — based on tracking + uploaded data]
        </div>
      </div>
    </div>
  );
}
