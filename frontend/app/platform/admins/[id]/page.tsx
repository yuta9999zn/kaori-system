'use client';

import { use, useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  ArrowLeft, ShieldCheck, Headphones, UserCog, KeyRound, Power, Save,
} from 'lucide-react';
import {
  platformAdminApi,
  type PlatformRole,
  type UpdateAdminBody,
} from '@/lib/api/platform';
import { Card, CardContent } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { Button } from '@/components/ui/button';
import { Badge, type BadgeTone } from '@/components/ui/badge';
import { Input, Label } from '@/components/ui/input';
import { Select } from '@/components/ui/select';
import { Modal } from '@/components/ui/modal';
import { fmtDateTime } from '@/lib/format';

const ROLE_META: Record<PlatformRole, { tone: BadgeTone; label: string; icon: any }> = {
  SUPER_ADMIN: { tone: 'danger', label: 'Super Admin',     icon: ShieldCheck },
  ADMIN:       { tone: 'brand',  label: 'Quản trị viên',   icon: UserCog },
  SUPPORT:     { tone: 'info',   label: 'Hỗ trợ kỹ thuật', icon: Headphones },
};

export default function AdminDetailPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = use(params);
  const router = useRouter();
  const qc = useQueryClient();

  const { data, isLoading, isError } = useQuery({
    queryKey: ['platform-admin', id],
    queryFn:  () => platformAdminApi.get(id),
    retry: false,
  });

  const [editOpen, setEditOpen]       = useState(false);
  const [confirmToggle, setConfirmToggle] = useState(false);

  const [editFullName, setEditFullName] = useState('');
  const [editRole, setEditRole]         = useState<PlatformRole>('SUPPORT');
  const [editError, setEditError]       = useState('');

  const updateMut = useMutation({
    mutationFn: (body: UpdateAdminBody) => platformAdminApi.update(id, body),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['platform-admin', id] });
      qc.invalidateQueries({ queryKey: ['platform-admins'] });
      setEditOpen(false);
      setConfirmToggle(false);
    },
    onError: (e: any) => setEditError(e?.message ?? 'Cập nhật thất bại.'),
  });

  if (isLoading) {
    return <Skeleton className="h-72" />;
  }
  if (isError || !data) {
    return (
      <Card className="border-warning-100 bg-warning-50/30">
        <CardContent className="pt-6 text-small text-warning-700">
          Không thể tải quản trị viên.
          Endpoint <code className="font-mono">GET /api/v1/platform/admins/{id}</code>{' '}
          chưa được triển khai (đang chờ backend bước 2).
        </CardContent>
      </Card>
    );
  }

  const a = data.data;
  const meta = ROLE_META[a.role];
  const Icon = meta.icon;

  function openEdit() {
    setEditFullName(a.full_name ?? '');
    setEditRole(a.role);
    setEditError('');
    setEditOpen(true);
  }

  return (
    <div className="space-y-6">
      <Link
        href="/platform/admins"
        className="inline-flex items-center gap-1.5 text-small text-[#7A7266] hover:text-[#2E2A24]"
      >
        <ArrowLeft className="w-3.5 h-3.5" />
        Tất cả quản trị viên
      </Link>

      <header className="flex items-start gap-4">
        <div className={`p-3 rounded-xl shrink-0 ${
          a.role === 'SUPER_ADMIN' ? 'bg-danger-50 text-danger-600' :
          a.role === 'ADMIN'       ? 'bg-brand-50  text-brand-600'  :
                                     'bg-info-50   text-info-600'
        }`}>
          <Icon className="w-7 h-7" strokeWidth={1.5} />
        </div>
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2 flex-wrap">
            <h1 className="text-h1 font-serif text-[#2E2A24]">
              {a.full_name ?? a.email}
            </h1>
            <Badge tone={meta.tone}>{meta.label}</Badge>
            {!a.is_active && <Badge tone="neutral">Vô hiệu</Badge>}
            {a.mfa_enabled && <Badge tone="success">MFA</Badge>}
          </div>
          <p className="text-small text-[#7A7266] mt-1">{a.email}</p>
        </div>
      </header>

      <Card>
        <CardContent className="pt-6">
          <div className="grid grid-cols-2 md:grid-cols-3 gap-6">
            <Fact label="Đăng nhập gần nhất" value={fmtDateTime(a.last_login_at)} />
            <Fact label="Ngày tạo"            value={fmtDateTime(a.created_at)} />
            <Fact label="MFA"                 value={a.mfa_enabled ? 'Đã bật' : 'Chưa bật'} />
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardContent className="pt-6 space-y-3">
          <h2 className="text-h3 font-serif text-[#2E2A24]">Hành động</h2>
          <div className="flex flex-wrap gap-2">
            <Button variant="outline" onClick={openEdit}>
              <UserCog className="w-4 h-4" />
              Đổi vai trò / tên
            </Button>
            <Button variant="outline" asChild>
              <Link href={`/platform/admins/${id}/reset-password`}>
                <KeyRound className="w-4 h-4" />
                Đặt lại mật khẩu
              </Link>
            </Button>
            <Button
              variant={a.is_active ? 'destructive' : 'default'}
              onClick={() => setConfirmToggle(true)}
            >
              <Power className="w-4 h-4" />
              {a.is_active ? 'Vô hiệu hóa' : 'Kích hoạt lại'}
            </Button>
          </div>
        </CardContent>
      </Card>

      <Modal
        open={editOpen}
        onClose={() => setEditOpen(false)}
        title="Cập nhật quản trị viên"
        footer={
          <>
            <Button variant="outline" onClick={() => setEditOpen(false)}>Hủy</Button>
            <Button
              loading={updateMut.isPending}
              onClick={() => updateMut.mutate({ full_name: editFullName, role: editRole })}
            >
              <Save className="w-4 h-4" />
              Lưu
            </Button>
          </>
        }
      >
        <div className="space-y-4">
          <div className="space-y-1.5">
            <Label htmlFor="edit-full-name">Họ tên</Label>
            <Input
              id="edit-full-name"
              value={editFullName}
              onChange={(e) => setEditFullName(e.target.value)}
            />
          </div>
          <div className="space-y-1.5">
            <Label htmlFor="edit-role">Vai trò</Label>
            <Select
              id="edit-role"
              value={editRole}
              onChange={(e) => setEditRole(e.target.value as PlatformRole)}
            >
              <option value="SUPPORT">Hỗ trợ kỹ thuật</option>
              <option value="ADMIN">Quản trị viên</option>
              <option value="SUPER_ADMIN">Super Admin</option>
            </Select>
          </div>
          {editError && (
            <div className="bg-danger-50 border border-danger-100 rounded-xl px-3 py-2 text-small text-danger-700">
              {editError}
            </div>
          )}
        </div>
      </Modal>

      <Modal
        open={confirmToggle}
        onClose={() => setConfirmToggle(false)}
        title={a.is_active ? 'Xác nhận vô hiệu hóa' : 'Xác nhận kích hoạt lại'}
        description={
          a.is_active
            ? `${a.full_name ?? a.email} sẽ không thể đăng nhập cho đến khi được kích hoạt lại.`
            : `${a.full_name ?? a.email} sẽ được phép đăng nhập trở lại.`
        }
        size="sm"
        footer={
          <>
            <Button variant="outline" onClick={() => setConfirmToggle(false)}>Hủy</Button>
            <Button
              variant={a.is_active ? 'destructive' : 'default'}
              loading={updateMut.isPending}
              onClick={() => updateMut.mutate({ is_active: !a.is_active })}
            >
              {a.is_active ? 'Vô hiệu hóa' : 'Kích hoạt lại'}
            </Button>
          </>
        }
      />
    </div>
  );
}

function Fact({ label, value }: { label: string; value: React.ReactNode }) {
  return (
    <div>
      <p className="text-tiny text-[#A89F90] uppercase tracking-wider mb-1">{label}</p>
      <p className="text-body-strong text-[#2E2A24] tabular-nums">{value}</p>
    </div>
  );
}
