// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P4-04 — Data Library
// Phase 2.8 scaffold 2026-05-23. Personal data catalog.
// Route: /p4/library · Permission: PERSONAL_USER
// ============================================================================

import { Badge } from '@/components/p4/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function DataLibraryPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Thư viện dữ liệu" subtitle="Tất cả dữ liệu cá nhân — phân loại theo chủ đề + tag." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
        [TODO P4-04: data card grid / table view toggle · search · filter by tag]
      </div>
    </div>
  );
}
