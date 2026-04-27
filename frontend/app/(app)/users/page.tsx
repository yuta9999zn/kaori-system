"use client";

/**
 * F-015 — Enterprise User & Role Management.
 *
 * Page-based pagination (BE returns ``{data, meta:{total, page, limit}}``).
 * Invite + role change + deactivate / delete actions all hit
 * ``/api/v1/enterprises/users`` (gateway → auth-service → EnterpriseUserController).
 * Only MANAGER can mutate; the BE returns 403 to other roles.
 */

import { useMemo, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { UserPlus, ShieldCheck, Eye, Edit3, Loader2, Trash2, Power } from "lucide-react";
import { api } from "@/lib/api";
import { DataTable, type Column } from "@/components/ui/data-table";
import { Badge, type BadgeTone } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { EmptyState } from "@/components/ui/empty-state";
import { useT } from "@/lib/i18n/provider";
import { fmtDateTime } from "@/lib/format";

type UserRole = "MANAGER" | "OPERATOR" | "ANALYST" | "VIEWER";

interface EnterpriseUser {
  id:           string;
  user_id?:     string;
  email:        string;
  full_name?:   string | null;
  role:         UserRole;
  status:       string;
  is_active:    boolean;
  last_login_at?: string | null;
  created_at:   string;
}

interface UsersPage {
  data: EnterpriseUser[];
  meta: { total: number; page: number; limit: number };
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
const ROLES: UserRole[] = ["MANAGER", "OPERATOR", "ANALYST", "VIEWER"];

const PAGE_SIZE = 20;

export default function UsersPage() {
  const t  = useT();
  const qc = useQueryClient();
  const [page, setPage] = useState(1);
  const [showInvite, setShowInvite] = useState(false);

  const { data, isLoading, isError } = useQuery<UsersPage>({
    queryKey: ["enterprise-users", page],
    queryFn:  () => api(`/api/v1/enterprises/users?page=${page}&limit=${PAGE_SIZE}`),
    staleTime: 60_000,
    placeholderData: (prev) => prev,
  });

  const inviteMutation = useMutation({
    mutationFn: (body: { email: string; full_name: string; role: UserRole }) =>
      api(`/api/v1/enterprises/users`, {
        method: "POST",
        body:   JSON.stringify(body),
      }),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["enterprise-users"] });
      setShowInvite(false);
    },
  });

  const updateMutation = useMutation({
    mutationFn: ({ userId, body }: { userId: string; body: { role?: UserRole; status?: string } }) =>
      api(`/api/v1/enterprises/users/${userId}`, {
        method: "PATCH",
        body:   JSON.stringify(body),
      }),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["enterprise-users"] }),
  });

  const deleteMutation = useMutation({
    mutationFn: (userId: string) =>
      api(`/api/v1/enterprises/users/${userId}`, { method: "DELETE" }),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["enterprise-users"] }),
  });

  const COLUMNS: Column<EnterpriseUser>[] = useMemo(() => [
    {
      key: "full_name",
      header: "Người dùng",
      render: (row) => (
        <div className="min-w-0">
          <p className="text-body-strong text-[#2F2F2F] truncate">{row.full_name ?? "—"}</p>
          <p className="text-tiny text-[#B0A698] truncate">{row.email}</p>
        </div>
      ),
    },
    {
      key: "role",
      header: "Vai trò",
      render: (row) => {
        const Icon = ROLE_ICON[row.role];
        return (
          <div className="flex items-center gap-2">
            <Icon className="w-3.5 h-3.5 text-[#B0A698]" />
            <select
              value={row.role}
              onChange={(e) =>
                updateMutation.mutate({ userId: row.id, body: { role: e.target.value as UserRole } })
              }
              disabled={updateMutation.isPending}
              className="text-tiny px-2 py-0.5 rounded-md border border-subtle bg-surface focus:outline-none focus:ring-2 focus:ring-brand-300"
            >
              {ROLES.map((r) => (
                <option key={r} value={r}>{ROLE_LABEL[r]}</option>
              ))}
            </select>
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
        <span className="text-tiny text-[#B0A698] tabular-nums">{fmtDateTime(row.created_at)}</span>
      ),
    },
    {
      key: "id",
      header: "",
      render: (row) => (
        <div className="flex items-center gap-1.5 justify-end">
          <button
            onClick={() =>
              updateMutation.mutate({
                userId: row.id,
                body:   { status: row.is_active ? "inactive" : "active" },
              })
            }
            disabled={updateMutation.isPending}
            title={row.is_active ? "Vô hiệu hoá" : "Kích hoạt"}
            className="p-1.5 rounded-md hover:bg-surface text-[#8C8173] hover:text-brand-500"
          >
            <Power className="w-4 h-4" />
          </button>
          <button
            onClick={() => {
              if (confirm(`Xoá người dùng "${row.email}"?`)) {
                deleteMutation.mutate(row.id);
              }
            }}
            disabled={deleteMutation.isPending}
            title="Xoá"
            className="p-1.5 rounded-md hover:bg-danger-50 text-[#8C8173] hover:text-danger-600"
          >
            <Trash2 className="w-4 h-4" />
          </button>
        </div>
      ),
    },
  ], [updateMutation, deleteMutation]);

  return (
    <div className="space-y-8">
      <div className="flex items-start justify-between gap-4">
        <div>
          <h1 className="text-h1 font-serif text-[#2F2F2F]">{t("nav.users")}</h1>
          <p className="text-small text-[#8C8173] mt-1">
            Quản lý tài khoản và phân quyền trong workspace.
          </p>
        </div>
        <Button onClick={() => setShowInvite(true)}>
          <UserPlus className="w-4 h-4 mr-1.5" />
          Mời thành viên
        </Button>
      </div>

      {showInvite && (
        <InviteForm
          isPending={inviteMutation.isPending}
          isError={inviteMutation.isError}
          errorMessage={(inviteMutation.error as { message?: string } | null)?.message}
          onCancel={() => setShowInvite(false)}
          onSubmit={(body) => inviteMutation.mutate(body)}
        />
      )}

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
          total={data?.meta?.total ?? 0}
          onPageChange={setPage}
          emptyMessage="Không có người dùng nào."
        />
      )}
    </div>
  );
}

// ── Invite form (lightweight inline; modal upgrade is post-pilot polish) ──

interface InviteFormProps {
  isPending: boolean;
  isError:   boolean;
  errorMessage?: string;
  onCancel:  () => void;
  onSubmit:  (body: { email: string; full_name: string; role: UserRole }) => void;
}

function InviteForm({ isPending, isError, errorMessage, onCancel, onSubmit }: InviteFormProps) {
  const [email, setEmail]       = useState("");
  const [fullName, setFullName] = useState("");
  const [role, setRole]         = useState<UserRole>("ANALYST");

  return (
    <Card>
      <CardContent className="pt-6">
        <form
          onSubmit={(e) => {
            e.preventDefault();
            onSubmit({ email: email.trim(), full_name: fullName.trim(), role });
          }}
          className="space-y-4 max-w-2xl"
        >
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <label className="space-y-1 text-small">
              <span className="text-[#8C8173]">Email</span>
              <input
                type="email"
                required
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                className="w-full px-3 py-2 rounded-xl border border-subtle bg-surface focus:outline-none focus:ring-2 focus:ring-brand-300"
              />
            </label>
            <label className="space-y-1 text-small">
              <span className="text-[#8C8173]">Họ tên</span>
              <input
                type="text"
                value={fullName}
                onChange={(e) => setFullName(e.target.value)}
                className="w-full px-3 py-2 rounded-xl border border-subtle bg-surface focus:outline-none focus:ring-2 focus:ring-brand-300"
              />
            </label>
          </div>
          <label className="block space-y-1 text-small">
            <span className="text-[#8C8173]">Vai trò</span>
            <select
              value={role}
              onChange={(e) => setRole(e.target.value as UserRole)}
              className="w-full px-3 py-2 rounded-xl border border-subtle bg-surface focus:outline-none focus:ring-2 focus:ring-brand-300"
            >
              {ROLES.map((r) => <option key={r} value={r}>{ROLE_LABEL[r]} ({r})</option>)}
            </select>
          </label>
          {isError && (
            <p className="text-small text-danger-600">{errorMessage ?? "Mời thành viên thất bại."}</p>
          )}
          <div className="flex justify-end gap-2">
            <Button type="button" variant="outline" onClick={onCancel} disabled={isPending}>
              Huỷ
            </Button>
            <Button type="submit" loading={isPending}>
              {isPending && <Loader2 className="w-4 h-4 mr-1.5 animate-spin" />}
              Gửi lời mời
            </Button>
          </div>
        </form>
      </CardContent>
    </Card>
  );
}
