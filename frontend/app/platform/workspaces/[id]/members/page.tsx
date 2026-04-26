'use client';

import { use, useState } from 'react';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { UserPlus, Trash2, Mail, ShieldCheck } from 'lucide-react';
import {
  workspaceMemberApi,
  type MemberRole,
  type WorkspaceMember,
} from '@/lib/api/platform';
import { DataTable, type Column } from '@/components/ui/data-table';
import { Card, CardContent } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { Button } from '@/components/ui/button';
import { Badge, type BadgeTone } from '@/components/ui/badge';
import { Input, Label } from '@/components/ui/input';
import { Select } from '@/components/ui/select';
import { Modal } from '@/components/ui/modal';
import { fmtDateTime } from '@/lib/format';

const ROLE_TONE: Record<MemberRole, BadgeTone> = {
  MANAGER:  'brand',
  OPERATOR: 'info',
  ANALYST:  'success',
  VIEWER:   'neutral',
};
const ROLE_LABEL: Record<MemberRole, string> = {
  MANAGER:  'Quản lý',
  OPERATOR: 'Vận hành',
  ANALYST:  'Phân tích',
  VIEWER:   'Xem',
};
const STATUS_TONE: Record<string, BadgeTone> = {
  active:   'success',
  pending:  'warning',
  inactive: 'neutral',
};
const STATUS_LABEL: Record<string, string> = {
  active:   'Đang hoạt động',
  pending:  'Chờ xác nhận',
  inactive: 'Đã tắt',
};

export default function WorkspaceMembersPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = use(params);
  const qc = useQueryClient();

  const { data, isLoading, isError, error } = useQuery({
    queryKey: ['workspace-members', id],
    queryFn:  () => workspaceMemberApi.list(id),
    retry: false,
  });

  const [inviteOpen, setInviteOpen] = useState(false);
  const [removeTarget, setRemoveTarget] = useState<WorkspaceMember | null>(null);
  const [inviteEmail, setInviteEmail] = useState('');
  const [inviteRole, setInviteRole]   = useState<MemberRole>('VIEWER');
  const [inviteError, setInviteError] = useState('');

  const inviteMut = useMutation({
    mutationFn: () =>
      workspaceMemberApi.invite(id, { email: inviteEmail, role: inviteRole }),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['workspace-members', id] });
      setInviteOpen(false);
      setInviteEmail('');
      setInviteRole('VIEWER');
      setInviteError('');
    },
    onError: (e: any) =>
      setInviteError(e?.message ?? 'Không thể gửi lời mời.'),
  });

  const removeMut = useMutation({
    mutationFn: (userId: string) => workspaceMemberApi.remove(id, userId),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['workspace-members', id] });
      setRemoveTarget(null);
    },
  });

  const COLUMNS: Column<WorkspaceMember>[] = [
    {
      key: 'email',
      header: 'Thành viên',
      render: (m) => (
        <div className="flex items-center gap-2.5 min-w-0">
          <div className="w-8 h-8 rounded-full bg-brand-50 text-brand-700 flex items-center justify-center text-small font-medium shrink-0">
            {(m.full_name ?? m.email).charAt(0).toUpperCase()}
          </div>
          <div className="min-w-0">
            <p className="text-body-strong text-[#2E2A24] truncate">{m.full_name ?? m.email}</p>
            <p className="text-tiny text-[#A89F90] truncate">{m.email}</p>
          </div>
        </div>
      ),
    },
    {
      key: 'role',
      header: 'Vai trò',
      render: (m) => <Badge tone={ROLE_TONE[m.role] ?? 'neutral'}>{ROLE_LABEL[m.role] ?? m.role}</Badge>,
    },
    {
      key: 'status',
      header: 'Trạng thái',
      render: (m) => (
        <Badge tone={STATUS_TONE[m.status] ?? 'neutral'}>
          {STATUS_LABEL[m.status] ?? m.status}
        </Badge>
      ),
    },
    {
      key: 'last_login_at',
      header: 'Đăng nhập gần nhất',
      render: (m) => (
        <span className="text-small text-[#7A7266] tabular-nums">{fmtDateTime(m.last_login_at)}</span>
      ),
    },
    {
      key: 'created_at',
      header: 'Tham gia',
      render: (m) => (
        <span className="text-tiny text-[#A89F90] tabular-nums">{fmtDateTime(m.created_at)}</span>
      ),
    },
    {
      key: 'user_id',
      header: '',
      className: 'text-right',
      render: (m) => (
        <Button
          size="sm"
          variant="ghost"
          onClick={() => setRemoveTarget(m)}
          className="text-danger-600 hover:bg-danger-50"
        >
          <Trash2 className="w-3.5 h-3.5" />
        </Button>
      ),
    },
  ];

  const members = data?.data ?? [];

  return (
    <div className="space-y-5">
      <div className="flex items-center justify-between gap-3">
        <p className="text-small text-[#7A7266]">
          {members.length > 0
            ? <>Tổng cộng <strong>{members.length}</strong> thành viên</>
            : 'Quản lý người dùng và quyền truy cập trong workspace.'}
        </p>
        <Button onClick={() => setInviteOpen(true)}>
          <UserPlus className="w-4 h-4" />
          Mời thành viên
        </Button>
      </div>

      {isLoading && (
        <div className="space-y-3">
          {Array.from({ length: 4 }).map((_, i) => <Skeleton key={i} className="h-14" />)}
        </div>
      )}

      {isError && (
        <Card className="border-warning-100 bg-warning-50/30">
          <CardContent className="pt-6 text-small text-warning-700">
            Backend cho danh sách thành viên (<code className="font-mono">GET /workspaces/{id}/members</code>){' '}
            chưa được triển khai. Sẽ sẵn sàng sau bước 2.
            {process.env.NODE_ENV !== 'production' && (
              <p className="mt-1 text-tiny opacity-80">{(error as any)?.message}</p>
            )}
          </CardContent>
        </Card>
      )}

      {!isLoading && !isError && (
        <DataTable<WorkspaceMember>
          columns={COLUMNS}
          rows={members}
          emptyMessage="Chưa có thành viên nào trong workspace này."
        />
      )}

      <Modal
        open={inviteOpen}
        onClose={() => setInviteOpen(false)}
        title="Mời thành viên"
        description="Gửi email mời người dùng tham gia workspace này."
        footer={
          <>
            <Button variant="outline" onClick={() => setInviteOpen(false)}>
              Hủy
            </Button>
            <Button
              loading={inviteMut.isPending}
              disabled={!inviteEmail}
              onClick={() => { setInviteError(''); inviteMut.mutate(); }}
            >
              <Mail className="w-4 h-4" />
              Gửi lời mời
            </Button>
          </>
        }
      >
        <div className="space-y-4">
          <div className="space-y-1.5">
            <Label htmlFor="invite-email">Email</Label>
            <Input
              id="invite-email"
              type="email"
              placeholder="ten@congty.com"
              value={inviteEmail}
              onChange={(e) => setInviteEmail(e.target.value)}
            />
          </div>

          <div className="space-y-1.5">
            <Label htmlFor="invite-role">Vai trò</Label>
            <Select
              id="invite-role"
              value={inviteRole}
              onChange={(e) => setInviteRole(e.target.value as MemberRole)}
            >
              <option value="MANAGER">{ROLE_LABEL.MANAGER}</option>
              <option value="OPERATOR">{ROLE_LABEL.OPERATOR}</option>
              <option value="ANALYST">{ROLE_LABEL.ANALYST}</option>
              <option value="VIEWER">{ROLE_LABEL.VIEWER}</option>
            </Select>
          </div>

          <div className="flex items-start gap-2 text-tiny text-[#7A7266] bg-info-50/50 border border-info-100 rounded-xl px-3 py-2">
            <ShieldCheck className="w-4 h-4 text-info-600 shrink-0 mt-0.5" />
            <span>Mỗi workspace cần ít nhất một người vai trò Quản lý (MANAGER) để vận hành.</span>
          </div>

          {inviteError && (
            <div className="bg-danger-50 border border-danger-100 rounded-xl px-3 py-2">
              <p className="text-danger-700 text-small">{inviteError}</p>
            </div>
          )}
        </div>
      </Modal>

      <Modal
        open={!!removeTarget}
        onClose={() => setRemoveTarget(null)}
        title="Xóa thành viên"
        description={removeTarget ? `Xóa ${removeTarget.full_name ?? removeTarget.email}? Người dùng sẽ mất quyền truy cập ngay lập tức.` : ''}
        size="sm"
        footer={
          <>
            <Button variant="outline" onClick={() => setRemoveTarget(null)}>
              Hủy
            </Button>
            <Button
              variant="destructive"
              loading={removeMut.isPending}
              onClick={() => removeTarget && removeMut.mutate(removeTarget.user_id)}
            >
              <Trash2 className="w-4 h-4" />
              Xóa thành viên
            </Button>
          </>
        }
      />
    </div>
  );
}
