"use client";

import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { AlertTriangle, CheckCircle2, Brain } from "lucide-react";
import { api } from "@/lib/api";
import { DataTable, type Column } from "@/components/ui/data-table";
import { Badge, type BadgeTone } from "@/components/ui/badge";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { useT } from "@/lib/i18n/provider";
import { fmtDateTime } from "@/lib/format";

// ── Types ──────────────────────────────────────────────────────────────────────

type DecisionMethod = "exact" | "fuzzy" | "llm" | "heuristic" | "user_confirmed";
type DecisionType   =
  | "language_detect" | "column_mapping" | "purpose_classify"
  | "rule_trigger"    | "preflight_go_nogo" | "model_select"
  | "framework_select";

interface DecisionAudit {
  id: string;
  decision_type: DecisionType;
  entity_ref?: string;
  confidence: number;
  method: DecisionMethod;
  needs_user_confirm: boolean;
  uncertainty_flags?: string[];
  created_at: string;
}

interface DecisionPage {
  data: DecisionAudit[];
  total: number;
  page: number;
  limit: number;
}

// ── Helpers ────────────────────────────────────────────────────────────────────

const METHOD_TONE: Record<DecisionMethod, BadgeTone> = {
  exact:          "success",
  user_confirmed: "success",
  fuzzy:          "info",
  heuristic:      "neutral",
  llm:            "warning",
};
const METHOD_LABEL: Record<DecisionMethod, string> = {
  exact:          "Chính xác",
  user_confirmed: "Đã xác nhận",
  fuzzy:          "Gần đúng",
  heuristic:      "Heuristic",
  llm:            "LLM fallback",
};

const TYPE_LABEL: Record<DecisionType, string> = {
  language_detect:    "Nhận diện ngôn ngữ",
  column_mapping:     "Ánh xạ cột",
  purpose_classify:   "Phân loại mục đích",
  rule_trigger:       "Kích hoạt rule",
  preflight_go_nogo:  "Preflight check",
  model_select:       "Chọn mô hình",
  framework_select:   "Chọn framework",
};

function confidenceTone(c: number): BadgeTone {
  if (c >= 0.85) return "success";
  if (c >= 0.65) return "warning";
  return "danger";
}

// ── Page ───────────────────────────────────────────────────────────────────────

export default function DecisionsPage() {
  const t    = useT();
  const [page, setPage] = useState(1);
  const PAGE_SIZE = 20;

  const { data, isLoading, isError } = useQuery<DecisionPage>({
    queryKey: ["decisions", page],
    queryFn:  () => api(`/api/v1/decisions?page=${page}&limit=${PAGE_SIZE}`),
    staleTime: 30_000,
    placeholderData: (prev) => prev,
  });

  const COLUMNS: Column<DecisionAudit>[] = [
    {
      key: "decision_type",
      header: "Loại quyết định",
      render: (row) => (
        <span className="text-body-strong text-[#2E2A24]">
          {TYPE_LABEL[row.decision_type] ?? row.decision_type}
        </span>
      ),
    },
    {
      key: "entity_ref",
      header: "Đối tượng",
      render: (row) => (
        <span className="text-small text-[#7A7266] max-w-[180px] truncate block" title={row.entity_ref}>
          {row.entity_ref ?? "—"}
        </span>
      ),
    },
    {
      key: "confidence",
      header: "Độ tin cậy",
      render: (row) => (
        <Badge tone={confidenceTone(row.confidence)}>
          {(row.confidence * 100).toFixed(0)}%
        </Badge>
      ),
    },
    {
      key: "method",
      header: "Phương pháp",
      render: (row) => (
        <Badge tone={METHOD_TONE[row.method] ?? "neutral"}>
          {METHOD_LABEL[row.method] ?? row.method}
        </Badge>
      ),
    },
    {
      key: "needs_user_confirm",
      header: "Trạng thái",
      render: (row) =>
        row.needs_user_confirm ? (
          <div className="flex items-center gap-1.5 text-warning-600">
            <AlertTriangle className="w-4 h-4" />
            <span className="text-small">Cần xem lại</span>
          </div>
        ) : (
          <div className="flex items-center gap-1.5 text-success-600">
            <CheckCircle2 className="w-4 h-4" />
            <span className="text-small">Tự động</span>
          </div>
        ),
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
      {/* Header */}
      <div className="flex items-start justify-between gap-4">
        <div>
          <h1 className="text-h1 font-serif text-[#2E2A24]">Nhật ký quyết định AI</h1>
          <p className="text-small text-[#7A7266] mt-1">
            Mọi quyết định tự động đều được ghi lại — K-6 invariant.
          </p>
        </div>
        {data && (
          <div className="flex items-center gap-2 text-small text-[#7A7266] bg-surface border border-subtle rounded-xl px-3 py-1.5">
            <Brain className="w-4 h-4 text-brand-500" />
            {data.total.toLocaleString("vi-VN")} quyết định
          </div>
        )}
      </div>

      {isLoading && (
        <div className="space-y-3">
          {Array.from({ length: 8 }).map((_, i) => <Skeleton key={i} className="h-12" />)}
        </div>
      )}

      {isError && (
        <Card className="border-danger-200 bg-danger-50/30">
          <CardContent className="pt-6 text-small text-danger-700">{t("error.generic")}</CardContent>
        </Card>
      )}

      {!isLoading && !isError && (
        <DataTable<DecisionAudit>
          columns={COLUMNS}
          rows={data?.data ?? []}
          page={page}
          pageSize={PAGE_SIZE}
          total={data?.total ?? 0}
          onPageChange={setPage}
          emptyMessage="Chưa có quyết định nào được ghi lại."
        />
      )}
    </div>
  );
}
