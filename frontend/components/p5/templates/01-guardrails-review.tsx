// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P5-01 — Guardrails Review
// Phase 2.8 scaffold 2026-05-23. LLM output validation review (K-3 / output_schema fails).
// Route: /p5/guardrails · Permission: claim `review_guardrails` (NFRS v1.1 §5.bis)
// BE: GET /api/v1/admin/guardrails-violations
// ============================================================================

import { Badge } from '@/components/p5/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function GuardrailsReviewPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Guardrails Review" subtitle="LLM output validation failures — K-3 violation queue." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
        [TODO P5-01: violation table — model_version · prompt_hash · failure_type · reviewer_action]
      </div>
    </div>
  );
}
