// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P5-02 — MCP Server Console
// Phase 2.8 scaffold 2026-05-23. MCP authz + tool catalog (K-15).
// Route: /p5/mcp · Permission: claim `view_mcp` (STU-01 default-grant)
// BE: GET /api/v1/mcp/tools · GET /api/v1/mcp/audit
// ============================================================================

import { Badge } from '@/components/p5/foundation';
import { PageHeader } from '@/components/p2/shell';

export default function MCPConsolePage() {
  return (
    <div className="space-y-6">
      <PageHeader title="MCP Server Console" subtitle="Tool catalog + authz per tenant + audit log every call (K-15)." />
      <Badge variant="outline">Scaffold</Badge>
      <div className="grid grid-cols-2 gap-4">
        <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
          [TODO P5-02: tool catalog]
        </div>
        <div className="rounded-lg border bg-white p-6 text-sm text-muted-foreground">
          [TODO P5-02: audit log feed]
        </div>
      </div>
    </div>
  );
}
