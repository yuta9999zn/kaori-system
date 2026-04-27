'use client';

import { use, useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { workspaceAuditApi, type AuditEvent } from '@/lib/api/platform';
import { DataTable, type Column } from '@/components/ui/data-table';
import { Card, CardContent } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { fmtDateTime } from '@/lib/format';

const PAGE_SIZE = 50;

export default function WorkspaceAuditPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = use(params);

  const [cursors, setCursors] = useState<(string | null)[]>([]);
  const currentCursor = cursors.length === 0 ? null : cursors[cursors.length - 1];
  const pageNumber    = cursors.length + 1;

  const { data, isLoading, isError, error } = useQuery({
    queryKey: ['workspace-audit', id, pageNumber, currentCursor],
    queryFn:  () => workspaceAuditApi.list(id, currentCursor, PAGE_SIZE),
    placeholderData: (prev) => prev,
    retry: false,
  });

  const COLUMNS: Column<AuditEvent>[] = [
    {
      key: 'created_at',
      header: 'Thời gian',
      render: (e) => (
        <span className="text-tiny text-[#8C8173] tabular-nums whitespace-nowrap">
          {fmtDateTime(e.created_at)}
        </span>
      ),
    },
    {
      key: 'event_type',
      header: 'Sự kiện',
      render: (e) => (
        <code className="font-mono text-tiny text-brand-700 bg-brand-50 px-1.5 py-0.5 rounded">
          {e.event_type}
        </code>
      ),
    },
    {
      key: 'actor_email',
      header: 'Tác nhân',
      render: (e) =>
        e.actor_email ? (
          <div className="min-w-0">
            <p className="text-small text-[#2F2F2F] truncate">{e.actor_email}</p>
            {e.actor_role && <p className="text-tiny text-[#B0A698]">{e.actor_role}</p>}
          </div>
        ) : (
          <Badge tone="neutral">Hệ thống</Badge>
        ),
    },
    {
      key: 'resource',
      header: 'Tài nguyên',
      render: (e) => (
        <span className="text-small text-[#8C8173] truncate">{e.resource ?? '—'}</span>
      ),
    },
    {
      key: 'detail',
      header: 'Chi tiết',
      render: (e) => (
        <span className="text-small text-[#2F2F2F]">{e.detail ?? '—'}</span>
      ),
    },
    {
      key: 'ip_address',
      header: 'IP',
      render: (e) => (
        <span className="text-tiny text-[#B0A698] font-mono">{e.ip_address ?? '—'}</span>
      ),
    },
  ];

  const events     = data?.data ?? [];
  const nextCursor = data?.meta.cursor ?? null;
  const canBack    = cursors.length > 0;
  const canNext    = !!nextCursor;

  return (
    <div className="space-y-5">
      <p className="text-small text-[#8C8173]">
        Nhật ký kiểm toán bất biến (K-6). Mỗi quyết định tự động và hành động quản trị
        đều được ghi lại với confidence và alternatives.
      </p>

      {isLoading && (
        <div className="space-y-3">
          {Array.from({ length: 5 }).map((_, i) => <Skeleton key={i} className="h-12" />)}
        </div>
      )}

      {isError && (
        <Card className="border-warning-100 bg-warning-50/30">
          <CardContent className="pt-6 text-small text-warning-700">
            Backend cho audit log (<code className="font-mono">GET /workspaces/{id}/audit</code>){' '}
            chưa được triển khai. Sẽ sẵn sàng sau bước 2.
            {process.env.NODE_ENV !== 'production' && (
              <p className="mt-1 text-tiny opacity-80">{(error as any)?.message}</p>
            )}
          </CardContent>
        </Card>
      )}

      {!isLoading && !isError && (
        <>
          <DataTable<AuditEvent>
            columns={COLUMNS}
            rows={events}
            emptyMessage="Chưa có sự kiện nào được ghi lại."
          />

          {(canBack || canNext) && (
            <div className="flex items-center justify-between px-1 text-small text-[#8C8173]">
              <span>Trang {pageNumber}</span>
              <div className="flex gap-2">
                <Button
                  size="sm"
                  variant="outline"
                  disabled={!canBack}
                  onClick={() => setCursors((s) => s.slice(0, -1))}
                >
                  ←
                </Button>
                <Button
                  size="sm"
                  variant="outline"
                  disabled={!canNext}
                  onClick={() => setCursors((s) => [...s, nextCursor!])}
                >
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
