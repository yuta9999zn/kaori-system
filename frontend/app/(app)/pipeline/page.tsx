"use client";

import { useState } from "react";
import Link from "next/link";
import { useQuery } from "@tanstack/react-query";
import { Plus, FileText } from "lucide-react";
import { api } from "@/lib/api";
import { DataTable, type Column } from "@/components/ui/data-table";
import { Badge, type BadgeTone } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { EmptyState } from "@/components/ui/empty-state";
import { useT } from "@/lib/i18n/provider";
import { fmtDateTime } from "@/lib/format";

type RunStatus = "pending" | "processing" | "schema_review" | "cleaning_pending" | "cleaning_done" | "queued" | "running" | "done" | "error";

interface PipelineRun {
  id: string;
  original_filename: string;
  status: RunStatus;
  row_count?: number;
  created_at: string;
}

interface PipelineRunsPage {
  data: PipelineRun[];
  total: number;
  page: number;
  limit: number;
}

function statusMeta(s: RunStatus): { tone: BadgeTone; label: string } {
  switch (s) {
    case "done":             return { tone: "success", label: "Hoàn tất" };
    case "error":            return { tone: "danger",  label: "Lỗi" };
    case "running":
    case "processing":       return { tone: "info",    label: "Đang chạy" };
    case "schema_review":    return { tone: "warning", label: "Chờ xem xét schema" };
    case "cleaning_pending": return { tone: "warning", label: "Chờ làm sạch" };
    case "cleaning_done":
    case "queued":           return { tone: "info",    label: "Đang xử lý" };
    default:                 return { tone: "neutral", label: s };
  }
}

export default function PipelineListPage() {
  const t = useT();
  const [page, setPage] = useState(1);
  const PAGE_SIZE = 20;

  const { data, isLoading, isError } = useQuery<PipelineRunsPage>({
    queryKey: ["pipeline-runs", page],
    queryFn:  () => api(`/api/v1/pipeline/runs?page=${page}&limit=${PAGE_SIZE}`),
    staleTime: 30_000,
    placeholderData: (prev) => prev,
  });

  const COLUMNS: Column<PipelineRun>[] = [
    {
      key: "original_filename",
      header: "Tệp dữ liệu",
      render: (row) => (
        <div className="flex items-center gap-2.5 min-w-0">
          <FileText className="w-4 h-4 text-brand-400 shrink-0" strokeWidth={1.5} />
          <span className="text-body-strong text-[#2E2A24] truncate">{row.original_filename}</span>
        </div>
      ),
    },
    {
      key: "row_count",
      header: "Số hàng",
      render: (row) => (
        <span className="text-small text-[#7A7266] tabular-nums">
          {row.row_count != null ? row.row_count.toLocaleString("vi-VN") : "—"}
        </span>
      ),
    },
    {
      key: "status",
      header: "Trạng thái",
      render: (row) => {
        const { tone, label } = statusMeta(row.status);
        return <Badge tone={tone}>{label}</Badge>;
      },
    },
    {
      key: "created_at",
      header: "Thời gian",
      render: (row) => (
        <span className="text-tiny text-[#A89F90] tabular-nums">{fmtDateTime(row.created_at)}</span>
      ),
    },
  ];

  return (
    <div className="space-y-8">
      <div className="flex items-start justify-between gap-4">
        <div>
          <h1 className="text-h1 font-serif text-[#2E2A24]">{t("nav.pipeline")}</h1>
          <p className="text-small text-[#7A7266] mt-1">Lịch sử các lần chạy pipeline dữ liệu.</p>
        </div>
        <Button asChild>
          <Link href="/pipeline/new">
            <Plus className="w-4 h-4 mr-1.5" />
            Pipeline mới
          </Link>
        </Button>
      </div>

      {isLoading && (
        <div className="space-y-3">
          {Array.from({ length: 6 }).map((_, i) => <Skeleton key={i} className="h-12" />)}
        </div>
      )}

      {isError && (
        <Card className="border-danger-200 bg-danger-50/30">
          <CardContent className="pt-6 text-small text-danger-700">{t("error.generic")}</CardContent>
        </Card>
      )}

      {!isLoading && !isError && (data?.data ?? []).length === 0 && (
        <EmptyState
          icon={FileText}
          title="Chưa có pipeline nào"
          description="Tải lên tệp dữ liệu để bắt đầu phân tích."
          action={{ href: "/pipeline/new", label: "Tạo pipeline mới" }}
        />
      )}

      {!isLoading && !isError && (data?.data ?? []).length > 0 && (
        <DataTable<PipelineRun>
          columns={COLUMNS}
          rows={data?.data ?? []}
          page={page}
          pageSize={PAGE_SIZE}
          total={data?.total ?? 0}
          onPageChange={setPage}
          emptyMessage="Chưa có lần chạy nào."
        />
      )}
    </div>
  );
}

