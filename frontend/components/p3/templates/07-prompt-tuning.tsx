// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P3-07 — Prompt Tuning / A/B Test
// Phase 2.8 scaffold 2026-05-23. LLM prompt evolution + variant comparison.
// Route: /p3/prompts · Permission: STUDIO_ADMIN | STUDIO_ANALYST
// BE link: llm-ops upgrade-test (mig 097) — possible re-use cho variant compare.
// ============================================================================

import { Badge } from '@/components/p3/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function PromptTuningPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Prompt Tuning · A/B Test" subtitle="So sánh prompt variants — agreement_rate + cost_delta." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="grid grid-cols-2 gap-4">
        <div className="rounded-lg border bg-white p-6">
          <div className="text-xs uppercase text-muted-foreground">Variant A</div>
          <textarea className="mt-2 h-32 w-full rounded border p-2 text-sm" placeholder="Prompt A..." />
        </div>
        <div className="rounded-lg border bg-white p-6">
          <div className="text-xs uppercase text-muted-foreground">Variant B</div>
          <textarea className="mt-2 h-32 w-full rounded border p-2 text-sm" placeholder="Prompt B..." />
        </div>
      </div>
      <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
        [TODO P3-07: shadow run results + agreement_rate + cost delta]
      </div>
    </div>
  );
}
