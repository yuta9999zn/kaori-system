'use client';

import { use } from 'react';
import Link from 'next/link';
import { useQuery } from '@tanstack/react-query';
import { Briefcase, Tag, Calendar, RefreshCw, Users, Receipt, FileClock, Pencil } from 'lucide-react';
import { workspaceApi } from '@/lib/api/platform';
import { Card, CardContent } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { Button } from '@/components/ui/button';
import { fmtDateTime } from '@/lib/format';

export default function WorkspaceOverviewPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = use(params);

  const { data, isLoading, isError } = useQuery({
    queryKey: ['platform-workspace', id],
    queryFn:  () => workspaceApi.get(id),
    staleTime: 30_000,
    retry: false,
  });

  if (isLoading) {
    return (
      <div className="space-y-6">
        <Skeleton className="h-32" />
        <Skeleton className="h-40" />
      </div>
    );
  }

  if (isError || !data) {
    return (
      <Card className="border-danger-100 bg-danger-50/30">
        <CardContent className="pt-6 text-small text-danger-700">
          Không thể tải workspace. Endpoint <code className="font-mono">GET /api/v1/platform/workspaces/{id}</code>{' '}
          chưa được triển khai (đang chờ backend bước 2).
        </CardContent>
      </Card>
    );
  }

  const ws = data.data;

  const facts = [
    { label: 'Mã gói',     value: ws.plan_code,                                    icon: Tag },
    { label: 'Ngành',      value: ws.industry?.trim() ? ws.industry : '—',          icon: Briefcase },
    { label: 'Tạo lúc',    value: fmtDateTime(ws.created_at),                       icon: Calendar },
    { label: 'Cập nhật',   value: fmtDateTime(ws.updated_at),                       icon: RefreshCw },
  ];

  return (
    <div className="space-y-6">
      <Card>
        <CardContent className="pt-5">
          <div className="grid grid-cols-2 md:grid-cols-4 gap-6">
            {facts.map(({ label, value, icon: Icon }) => (
              <div key={label} className="min-w-0">
                <div className="flex items-center gap-1.5 text-tiny text-[#B0A698] uppercase tracking-wider mb-2">
                  <Icon className="w-3 h-3" strokeWidth={2} />
                  {label}
                </div>
                <div className="text-body-strong text-[#2F2F2F] truncate">{value}</div>
              </div>
            ))}
          </div>
        </CardContent>
      </Card>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        <Card className="lg:col-span-2">
          <CardContent className="pt-5">
            <h2 className="text-h3 font-serif text-[#2F2F2F] mb-3">Hoạt động gần đây</h2>
            <p className="text-small text-[#8C8173]">
              Nhật ký hoạt động sẽ hiển thị tại đây khi backend audit log
              (<code className="font-mono">/workspaces/{id}/audit</code>) sẵn sàng.
            </p>
            <div className="mt-4">
              <Button variant="outline" size="sm" asChild>
                <Link href={`/platform/workspaces/${id}/audit`}>Xem nhật ký kiểm toán</Link>
              </Button>
            </div>
          </CardContent>
        </Card>

        <Card>
          <CardContent className="pt-5">
            <h2 className="text-h3 font-serif text-[#2F2F2F] mb-3">Tác vụ nhanh</h2>
            <div className="flex flex-col gap-2">
              <QuickAction href={`/platform/workspaces/${id}/members`} icon={Users}    label="Quản lý thành viên" />
              <QuickAction href={`/platform/workspaces/${id}/billing`} icon={Receipt}  label="Xem thanh toán" />
              <QuickAction href={`/platform/workspaces/${id}/audit`}   icon={FileClock} label="Nhật ký kiểm toán" />
              <QuickAction href={`/platform/workspaces/${id}/edit`}    icon={Pencil}   label="Chỉnh sửa workspace" />
            </div>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}

function QuickAction({ href, icon: Icon, label }: { href: string; icon: any; label: string }) {
  return (
    <Link
      href={href}
      className="flex items-center gap-2.5 px-3 py-2 rounded-xl border border-subtle text-small text-[#2F2F2F] hover:bg-muted transition-colors"
    >
      <Icon className="w-4 h-4 text-[#8C8173]" strokeWidth={1.75} />
      {label}
    </Link>
  );
}
