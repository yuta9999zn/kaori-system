"use client";

import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { Building2, Users, PlayCircle } from "lucide-react";
import { api } from "@/lib/api";
import { DataTable, type Column } from "@/components/ui/data-table";
import { Badge, type BadgeTone } from "@/components/ui/badge";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { fmtDateTime } from "@/lib/format";

type WsStatus = "active" | "trial" | "suspended" | "pending";
type WsPlan   = "STARTER" | "BUSINESS" | "ENTERPRISE";

interface Workspace {
  id: string;
  name: string;
  plan: WsPlan;
  status: WsStatus;
  user_count: number;
  run_count: number;
  created_at: string;
}

interface WorkspacesPage {
  data: Workspace[];
  total: number;
  page: number;
  limit: number;
}

const STATUS_TONE: Record<WsStatus, BadgeTone> = {
  active:    "success",
  trial:     "info",
  suspended: "danger",
  pending:   "neutral",
};
const STATUS_LABEL: Record<WsStatus, string> = {
  active:    "Đang hoạt động",
  trial:     "Dùng thử",
  suspended: "Đã đình chỉ",
  pending:   "Chờ kích hoạt",
};
const PLAN_TONE: Record<WsPlan, BadgeTone> = {
  STARTER:    "neutral",
  BUSINESS:   "brand",
  ENTERPRISE: "success",
};

export default function PlatformWorkspacesPage() {
  const [page, setPage] = useState(1);
  const PAGE_SIZE = 20;

  const { data, isLoading, isError } = useQuery<WorkspacesPage>({
    queryKey: ["platform-workspaces", page],
    queryFn:  () => api(`/api/v1/platform/workspaces?page=${page}&limit=${PAGE_SIZE}`),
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
            <p className="text-tiny text-[#A89F90] font-mono">{row.id}</p>
          </div>
        </div>
      ),
    },
    {
      key: "plan",
      header: "Gói",
      render: (row) => <Badge tone={PLAN_TONE[row.plan]}>{row.plan}</Badge>,
    },
    {
      key: "status",
      header: "Trạng thái",
      render: (row) => <Badge tone={STATUS_TONE[row.status]}>{STATUS_LABEL[row.status]}</Badge>,
    },
    {
      key: "user_count",
      header: "Người dùng",
      render: (row) => (
        <div className="flex items-center gap-1.5 text-small text-[#7A7266]">
          <Users className="w-3.5 h-3.5" />
          {row.user_count}
        </div>
      ),
    },
    {
      key: "run_count",
      header: "Pipeline runs",
      render: (row) => (
        <div className="flex items-center gap-1.5 text-small text-[#7A7266]">
          <PlayCircle className="w-3.5 h-3.5" />
          {row.run_count.toLocaleString("vi-VN")}
        </div>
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

  return (
    <div className="space-y-8">
      <div className="flex items-start justify-between gap-4">
        <div>
          <h1 className="text-h1 font-serif text-[#2E2A24]">Workspaces</h1>
          <p className="text-small text-[#7A7266] mt-1">
            Tất cả enterprise workspaces trên nền tảng.
            {data && <> — <strong>{data.total}</strong> workspace</>}
          </p>
        </div>
      </div>

      {isLoading && (
        <div className="space-y-3">
          {Array.from({ length: 5 }).map((_, i) => <Skeleton key={i} className="h-14" />)}
        </div>
      )}

      {isError && (
        <Card className="border-danger-200 bg-danger-50/30">
          <CardContent className="pt-6 text-small text-danger-700">Không thể tải danh sách workspace.</CardContent>
        </Card>
      )}

      {!isLoading && !isError && (
        <DataTable<Workspace>
          columns={COLUMNS}
          rows={data?.data ?? []}
          page={page}
          pageSize={PAGE_SIZE}
          total={data?.total ?? 0}
          onPageChange={setPage}
          emptyMessage="Chưa có workspace nào."
        />
      )}
    </div>
  );
}
