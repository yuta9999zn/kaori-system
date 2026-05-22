// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P5-04 — DLQ Review / Retry
// Phase 2.8 scaffold 2026-05-23. Per-topic DLQ inspection + manual replay.
// Route: /p5/dlq · Permission: claim `manage_dlq`
// BE: GET /api/v1/admin/dlq (5-source unified — Kafka + Redis stream + workflow_run failed + idempotency expired + compensation)
// ============================================================================

import { Badge, Button } from '@/components/p5/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function DLQReviewPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="DLQ Review · Retry" subtitle="5-source unified DLQ console — Kafka + Redis + workflow_run + idempotency + compensation." />
      <div className="flex items-center justify-between">
        <Badge variant="outline">Scaffold</Badge>
        <Button>Retry selected</Button>
      </div>
      <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
        [TODO P5-04: source filter · per-message inspector · retry button gated on claim manage_dlq]
      </div>
    </div>
  );
}
