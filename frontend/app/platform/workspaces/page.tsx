"use client";

import { useState } from "react";
import Link from "next/link";
import { useQuery } from "@tanstack/react-query";
import { Building2, Plus } from "lucide-react";
import { api } from "@/lib/api";
import { DataTable, type Column } from "@/components/ui/data-table";
import { Badge, type BadgeTone } from "@/components/ui/badge";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { Button } from "@/components/ui/button";
import { fmtDateTime } from "@/lib/format";

// --- Backend contract (auth-service WorkspaceController, F-008) ---
//   GET /api/v1/platform/workspaces?cursor=&limit=
//   → { data: Workspace[], meta: { cursor, total } }
// Plan codes are FK'd to subscription_plans (TRIAL/STARTER/BUSINESS/ENTERPRISE),
// but the column is VARCHAR(20) so we accept any string and only style the
// known ones — unknowns fall back to the neutral badge.

type WsStatus = "active" | "inactive" | "suspended";

interface Workspace {
  workspace_id: string;
  name:         string;
  plan_code:    string;
  industry:     string;
  status:       WsStatus;
  created_at:   string;
  updated_at:   string;
}

interface WorkspacesResponse {
  data: Workspace[];
  meta: { cursor: string | null; total: number };
}

const PAGE_SIZE = 20;

const STATUS_TONE: Record<WsStatus, BadgeTone> = {
  active:    "success",
  inactive:  "neutral",
  suspended: "danger",
};
const STATUS_LABEL: Record<WsStatus, string> = {
  active:    "Đang hoạt động",
  inactive:  "Đã tắt",
  suspended: "Đã đình chỉ",
};

const KNOWN_PLAN_TONE: Record<string, BadgeTone> = {
  TRIAL:      "neutral",
  STARTER:    "info",
  BUSINESS:   "brand",
  ENTERPRISE: "success",
};

export default function PlatformWorkspacesPage() {
  // Cursor history. Index N holds the cursor used to fetch page N+1.
  // Empty stack ⇒ on page 1 (no cursor).
  const [cursors,   setCursors]   = useState<(string | null)[]>([]);
  const currentCursor = cursors.length === 0 ? null : cursors[cursors.length - 1];
  const pageNumber    = cursors.length + 1;

  const { data, isLoading, isError } = useQuery<WorkspacesResponse>({
    // pageNumber is included in the key so going Back/Next refetches even
    // when the cursor string repeats (it shouldn't, but keys must be stable).
    queryKey: ["platform-workspaces", pageNumber, currentCursor],
    queryFn:  () => {
      const qs = new URLSearchParams();
      qs.set("limit", String(PAGE_SIZE));
      if (currentCursor) qs.set("cursor", currentCursor);
      return api<WorkspacesResponse>(`/api/v1/platform/workspaces?${qs}`);
    },
    staleTime: 30_000,
    placeholderData: (prev) => prev,
  });

  const COLUMNS: Column<Workspace>[] = [
    {
      key: "name",
      header: "Workspace",
      render: (row) => (
        <div className="flex items-center gap-2.5 min-w-0">
          <div className="w-8 h-8 rounded-lg bg-brand-50 flex items-center justify-center shrink-0">
            <Building2 className="w-4 h-4 text-brand-500" strokeWidth={1.5} />
          </div>
          <div className="min-w-0">
            <p className="text-body-strong text-[#2E2A24] truncate">{row.name}</p>
            <p className="text-tiny text-[#A89F90] font-mono">{row.workspace_id}</p>
          </div>
        </div>
      ),
    },
    {
      key: "plan_code",
      header: "Gói",
      render: (row) => (
        <Badge tone={KNOWN_PLAN_TONE[row.plan_code] ?? "neutral"}>{row.plan_code}</Badge>
      ),
    },
    {
      key: "status",
      header: "Trạng thái",
      render: (row) => (
        <Badge tone={STATUS_TONE[row.status] ?? "neutral"}>
          {STATUS_LABEL[row.status] ?? row.status}
        </Badge>
      ),
    },
    {
      key: "industry",
      header: "Ngành",
      render: (row) => (
        <span className="text-small text-[#7A7266]">
          {row.industry?.trim() ? row.industry : "—"}
        </span>
      ),
    },
    {
      key: "created_at",
      header: "Ngày tạo",
      render: (row) => (
        <span className="text-tiny text-[#A89F90] tabular-nums">{fmtDateTime(row.created_at)}</span>
      ),
    },
  ];

  const total      = data?.meta.total ?? 0;
  const nextCursor = data?.meta.cursor ?? null;
  const canGoBack  = cursors.length > 0;
  const canGoNext  = !!nextCursor;

  function goNext() {
    if (!nextCursor) return;
    setCursors((s) => [...s, nextCursor]);
  }
  function goBack() {
    setCursors((s) => s.slice(0, -1));
  }

  return (
    <div className="space-y-8">
      <div className="flex items-start justify-between gap-4">
        <div>
          <h1 className="text-h1 font-serif text-[#2E2A24]">Workspaces</h1>
          <p className="text-small text-[#7A7266] mt-1">
            Tất cả enterprise workspaces trên nền tảng.
            {data && <> — <strong>{total}</strong> workspace</>}
          </p>
        </div>
        <Button asChild>
          <Link href="/platform/workspaces/new">
            <Plus className="w-4 h-4" />
            Tạo workspace
          </Link>
        </Button>
      </div>

      {isLoading && (
        <div className="space-y-3">
          {Array.from({ length: 5 }).map((_, i) => <Skeleton key={i} className="h-14" />)}
        </div>
      )}

      {isError && (
        <Card className="border-danger-200 bg-danger-50/30">
          <CardContent className="pt-6 text-small text-danger-700">
            Không thể tải danh sách workspace.
          </CardContent>
        </Card>
      )}

      {!isLoading && !isError && (
        <>
          <DataTable<Workspace>
            columns={COLUMNS}
            rows={data?.data ?? []}
            rowHref={(w) => `/platform/workspaces/${w.workspace_id}`}
            emptyMessage="Chưa có workspace nào."
          />

          {(canGoBack || canGoNext) && (
            <div className="flex items-center justify-between px-1 text-small text-[#7A7266]">
              <span>Trang {pageNumber}</span>
              <div className="flex gap-2">
                <Button size="sm" variant="outline" disabled={!canGoBack} onClick={goBack}>
                  ←
                </Button>
                <Button size="sm" variant="outline" disabled={!canGoNext} onClick={goNext}>
                  →
                </Button>
              </div>
            </div>
          )}
        </>
      )}
    </div>
  );
}
