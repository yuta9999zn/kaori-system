"use client";

import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { UserPlus, ShieldCheck, Eye, Edit3 } from "lucide-react";
import { api } from "@/lib/api";
import { DataTable, type Column } from "@/components/ui/data-table";
import { Badge, type BadgeTone } from "@/components/ui/badge";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { EmptyState } from "@/components/ui/empty-state";
import { useT } from "@/lib/i18n/provider";
import { fmtDateTime } from "@/lib/format";

type UserRole = "MANAGER" | "OPERATOR" | "ANALYST" | "VIEWER";

interface EnterpriseUser {
  id: string;
  email: string;
  full_name?: string;
  role: UserRole;
  is_active: boolean;
  created_at: string;
}

interface UsersPage {
  data: EnterpriseUser[];
  total: number;
  page: number;
  limit: number;
}

const ROLE_TONE: Record<UserRole, BadgeTone> = {
  MANAGER:  "brand",
  OPERATOR: "info",
  ANALYST:  "neutral",
  VIEWER:   "neutral",
};
const ROLE_LABEL: Record<UserRole, string> = {
  MANAGER:  "Quản lý",
  OPERATOR: "Vận hành",
  ANALYST:  "Phân tích",
  VIEWER:   "Xem",
};
const ROLE_ICON: Record<UserRole, any> = {
  MANAGER:  ShieldCheck,
  OPERATOR: Edit3,
  ANALYST:  Edit3,
  VIEWER:   Eye,
};

export default function UsersPage() {
  const t = useT();
  const [page, setPage] = useState(1);
  const PAGE_SIZE = 20;

  const { data, isLoading, isError } = useQuery<UsersPage>({
    queryKey: ["enterprise-users", page],
    queryFn:  () => api(`/api/v1/enterprises/users?page=${page}&limit=${PAGE_SIZE}`),
    staleTime: 60_000,
    placeholderData: (prev) => prev,
  });

  const COLUMNS: Column<EnterpriseUser>[] = [
    {
      key: "full_name",
      header: "Người dùng",
      render: (row) => (
        <div className="min-w-0">
          <p className="text-body-strong text-[#2E2A24] truncate">{row.full_name ?? "—"}</p>
          <p className="text-tiny text-[#A89F90] truncate">{row.email}</p>
        </div>
      ),
    },
    {
      key: "role",
      header: "Vai trò",
      render: (row) => {
        const Icon = ROLE_ICON[row.role];
        return (
          <div className="flex items-center gap-1.5">
            <Icon className="w-3.5 h-3.5 text-[#A89F90]" />
            <Badge tone={ROLE_TONE[row.role]}>{ROLE_LABEL[row.role] ?? row.role}</Badge>
          </div>
        );
      },
    },
    {
      key: "is_active",
      header: "Trạng thái",
      render: (row) => (
        <Badge tone={row.is_active ? "success" : "neutral"}>
          {row.is_active ? "Hoạt động" : "Vô hiệu"}
        </Badge>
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
          <h1 className="text-h1 font-serif text-[#2E2A24]">{t("nav.users")}</h1>
          <p className="text-small text-[#7A7266] mt-1">Quản lý tài khoản và phân quyền trong workspace.</p>
        </div>
      </div>

      {isLoading && (
        <div className="space-y-3">
          {Array.from({ length: 6 }).map((_, i) => <Skeleton key={i} className="h-14" />)}
        </div>
      )}

      {isError && (
        <Card className="border-danger-200 bg-danger-50/30">
          <CardContent className="pt-6 text-small text-danger-700">{t("error.generic")}</CardContent>
        </Card>
      )}

      {!isLoading && !isError && (data?.data ?? []).length === 0 && (
        <EmptyState
          icon={UserPlus}
          title="Chưa có người dùng nào"
          description="Mời thành viên vào workspace để bắt đầu cộng tác."
        />
      )}

      {!isLoading && !isError && (data?.data ?? []).length > 0 && (
        <DataTable<EnterpriseUser>
          columns={COLUMNS}
          rows={data?.data ?? []}
          page={page}
          pageSize={PAGE_SIZE}
          total={data?.total ?? 0}
          onPageChange={setPage}
          emptyMessage="Không có người dùng nào."
        />
      )}
    </div>
  );
}
