// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P5-06 — Knowledge Graph / Lineage / Blast Radius
// Phase 2.8 scaffold 2026-05-23. Neo4j 7-Primitives view + impact analysis.
// Route: /p5/lineage · Permission: VIEWER+ (read), MANAGER+ (impact analysis run)
// BE: GET /api/v1/lineage/entity/{id} · POST /api/v1/lineage/blast-radius
// ============================================================================

import { Badge } from '@/components/p5/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function LineageGraphPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Knowledge Graph · Lineage" subtitle="Neo4j 7-Primitives (table / column / metric / KPI / dashboard / report / decision)." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="rounded-lg border bg-white p-12 text-center text-sm text-muted-foreground">
        [TODO P5-06: cytoscape.js or react-flow graph render · blast radius highlight on entity select]
      </div>
    </div>
  );
}
