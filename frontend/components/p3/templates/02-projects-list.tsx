// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P3-02 — Projects List
// Phase 2.8 scaffold 2026-05-23. Filter + create.
// Route: /p3/projects · Permission: STUDIO_ADMIN | STUDIO_ANALYST
// ============================================================================

import { Badge, Button } from '@/components/p3/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function ProjectsListPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Projects" subtitle="Tất cả projects analytics + ML thuộc enterprises được assign." />
      <div className="flex items-center justify-between">
        <div className="flex gap-2">
          <Badge variant="outline">Scaffold</Badge>
          <select className="rounded border bg-white px-3 py-1 text-sm"><option>Tất cả enterprise</option></select>
          <select className="rounded border bg-white px-3 py-1 text-sm"><option>Tất cả trạng thái</option></select>
        </div>
        <Button>+ Project mới</Button>
      </div>
      <div className="rounded-lg border bg-white p-6">
        <div className="text-sm text-muted-foreground">[TODO P3-02: Project table với filter / sort / pagination]</div>
      </div>
    </div>
  );
}
