'use client';

import { use } from 'react';
import Link from 'next/link';
import { useQuery } from '@tanstack/react-query';
import { ArrowLeft, Building2 } from 'lucide-react';
import { workspaceApi } from '@/lib/api/platform';
import { TabNav } from '@/components/ui/tabs';
import { Badge, type BadgeTone } from '@/components/ui/badge';
import { Skeleton } from '@/components/ui/skeleton';

const STATUS_TONE: Record<string, BadgeTone> = {
  active:    'success',
  inactive:  'neutral',
  suspended: 'danger',
};
const STATUS_LABEL: Record<string, string> = {
  active:    'Đang hoạt động',
  inactive:  'Đã tắt',
  suspended: 'Đã đình chỉ',
};

export default function WorkspaceDetailLayout({
  children,
  params,
}: {
  children: React.ReactNode;
  params: Promise<{ id: string }>;
}) {
  const { id } = use(params);

  const { data, isLoading, isError } = useQuery({
    queryKey: ['platform-workspace', id],
    queryFn:  () => workspaceApi.get(id),
    staleTime: 30_000,
    retry: false,
  });

  const ws = data?.data;

  const tabs = [
    { href: `/platform/workspaces/${id}`,           label: 'Tổng quan' },
    { href: `/platform/workspaces/${id}/members`,   label: 'Thành viên' },
    { href: `/platform/workspaces/${id}/keys`,      label: 'Khoá API' },
    { href: `/platform/workspaces/${id}/billing`,   label: 'Thanh toán' },
    { href: `/platform/workspaces/${id}/audit`,     label: 'Nhật ký kiểm toán' },
    { href: `/platform/workspaces/${id}/edit`,      label: 'Chỉnh sửa' },
  ];

  return (
    <div className="space-y-6">
      <Link
        href="/platform/workspaces"
        className="inline-flex items-center gap-1.5 text-small text-[#8C8173] hover:text-[#2F2F2F]"
      >
        <ArrowLeft className="w-3.5 h-3.5" />
        Tất cả workspaces
      </Link>

      <header className="flex items-start gap-4">
        <div className="w-12 h-12 rounded-xl bg-brand-50 flex items-center justify-center shrink-0">
          <Building2 className="w-6 h-6 text-brand-500" strokeWidth={1.5} />
        </div>
        <div className="flex-1 min-w-0">
          {isLoading ? (
            <div className="space-y-2">
              <Skeleton className="h-7 w-64" />
              <Skeleton className="h-4 w-40" />
            </div>
          ) : isError || !ws ? (
            <div>
              <h1 className="text-h1 font-serif text-[#2F2F2F]">Workspace không tồn tại</h1>
              <p className="text-small text-[#8C8173] mt-1 font-mono">{id}</p>
            </div>
          ) : (
            <>
              <div className="flex items-center gap-3 flex-wrap">
                <h1 className="text-h1 font-serif text-[#2F2F2F]">{ws.name}</h1>
                <Badge tone={STATUS_TONE[ws.status] ?? 'neutral'}>
                  {STATUS_LABEL[ws.status] ?? ws.status}
                </Badge>
              </div>
              <p className="text-small text-[#8C8173] mt-1 font-mono">{ws.workspace_id}</p>
            </>
          )}
        </div>
      </header>

      <TabNav tabs={tabs} />

      <div>{children}</div>
    </div>
  );
}
