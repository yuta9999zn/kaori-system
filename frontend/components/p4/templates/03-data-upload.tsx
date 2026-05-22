// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P4-03 — Data Upload
// Phase 2.8 scaffold 2026-05-23. Personal data ingest — simpler than P2-11.
// Route: /p4/upload · Permission: PERSONAL_USER
// ============================================================================

import { Badge, Button } from '@/components/p4/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function DataUploadPage() {
  return (
    <div className="space-y-6">
      <PageHeader title="Upload dữ liệu" subtitle="CSV / Excel / JSON / image — lên đến 50 MB / file gói PILOT." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="rounded-lg border-2 border-dashed bg-white p-12 text-center">
        <div className="text-sm text-muted-foreground">[TODO P4-03: drop zone — react-dropzone]</div>
        <Button className="mt-4">Chọn file</Button>
      </div>
    </div>
  );
}
