'use client';

import { useState } from 'react';
import Link from 'next/link';
import { useQuery } from '@tanstack/react-query';
import { ChevronRight, Filter, X } from 'lucide-react';
import {
  platformBillingApi,
  type BillingStatus,
  type QuotaRow,
} from '@/lib/api/platform';
import { DataTable, type Column } from '@/components/ui/data-table';
import { Card, CardContent } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { Button } from '@/components/ui/button';
import { Badge, type BadgeTone } from '@/components/ui/badge';
import { Select } from '@/components/ui/select';
import { fmtInt, fmtPct, fmtVND } from '@/lib/format';

const STATUS_TONE: Record<BillingStatus, BadgeTone> = {
  normal:   'success',
  warn:     'warning',
  critical: 'danger',
  overage:  'danger',
};
const STATUS_LABEL: Record<BillingStatus, string> = {
  normal:   'Bình thường',
  warn:     'Cảnh báo',
  critical: 'Nguy hiểm',
  overage:  'Vượt hạn mức',
};

const PLAN_OPTIONS = ['', 'TRIAL', 'STARTER', 'BUSINESS', 'ENTERPRISE'];
const STATUS_OPTIONS: ('' | BillingStatus)[] = ['', 'normal', 'warn', 'critical', 'overage'];

export default function PlatformBillingQuotaPage() {
  const [plan,   setPlan]   = useState<string>('');
  const [status, setStatus] = useState<'' | BillingStatus>('');
  const [cursor, setCursor] = useState<string | null>(null);

  const { data, isLoading, isError, error } = useQuery({
    queryKey: ['platform-billing-quota', plan, status, cursor],
    queryFn:  () => platformBillingApi.listQuota(
      { plan: plan || undefined, status: status || undefined },
      cursor,
      50,
    ),
    retry: false,
  });

  const rows  = data?.data ?? [];
  const total = data?.meta.total ?? 0;
  const next  = data?.meta.cursor ?? null;
  const hasFilter = !!(plan || status);

  const COLUMNS: Column<QuotaRow>[] = [
    {
      key: 'enterprise_name',
      header: 'Doanh nghiệp',
      render: (r) => (
        <div className="min-w-0">
          <p className="text-body-strong text-[#2E2A24] truncate">{r.enterprise_name}</p>
          <p className="text-tiny text-[#A89F90] font-mono truncate">{r.enterprise_id}</p>
        </div>
      ),
    },
    {
      key: 'plan_code',
      header: 'Gói',
      render: (r) => <Badge tone="brand">{r.plan_code}</Badge>,
    },
    {
      key: 'unique_customers',
      header: 'Sử dụng',
      render: (r) => (
        <div>
          <p className="text-small text-[#2E2A24] tabular-nums">
            {fmtInt(r.unique_customers)} / {fmtInt(r.quota)}
          </p>
          <div className="mt-1 h-1.5 w-32 rounded-full bg-muted overflow-hidden">
            <div
              className={
                r.status === 'overage'  ? 'bg-danger-700 h-full' :
                r.status === 'critical' ? 'bg-danger-500 h-full' :
                r.status === 'warn'     ? 'bg-warning-500 h-full' :
                                          'bg-success-500 h-full'
              }
              style={{ width: `${Math.min(100, r.usage_pct)}%` }}
            />
          </div>
        </div>
      ),
    },
    {
      key: 'usage_pct',
      header: '%',
      render: (r) => (
        <span className="text-small text-[#7A7266] tabular-nums">{fmtPct(r.usage_pct / 100)}</span>
      ),
    },
    {
      key: 'overage_units',
      header: 'Vượt',
      render: (r) =>
        r.overage_units > 0 ? (
          <span className="text-small text-danger-700 tabular-nums">+{fmtInt(r.overage_units)}</span>
        ) : (
          <span className="text-tiny text-[#A89F90]">—</span>
        ),
    },
    {
      key: 'status',
      header: 'Trạng thái',
      render: (r) => <Badge tone={STATUS_TONE[r.status]}>{STATUS_LABEL[r.status]}</Badge>,
    },
    {
      key: 'total_amount_vnd',
      header: 'Doanh thu',
      render: (r) => (
        <span className="text-small text-[#2E2A24] tabular-nums">{fmtVND(r.total_amount_vnd)}</span>
      ),
    },
    {
      key: 'enterprise_id',
      header: '',
      className: 'text-right',
      render: (r) => (
        <Link
          href={`/platform/billing/enterprises/${r.enterprise_id}`}
          className="inline-flex items-center text-brand-700 hover:text-brand-900 text-small"
        >
          Chi tiết <ChevronRight className="w-3.5 h-3.5" />
        </Link>
      ),
    },
  ];

  return (
    <div className="space-y-5">
      {/* Filters */}
      <div className="flex flex-wrap items-end gap-3">
        <div className="flex items-center gap-1.5 text-small text-[#7A7266]">
          <Filter className="w-4 h-4" />
          Lọc theo:
        </div>
        <div className="space-y-1.5">
          <label className="text-tiny text-[#A89F90] block">Gói</label>
          <Select
            value={plan}
            onChange={(e) => { setCursor(null); setPlan(e.target.value); }}
            className="w-40"
          >
            {PLAN_OPTIONS.map((p) => (
              <option key={p || 'all'} value={p}>{p || 'Tất cả gói'}</option>
            ))}
          </Select>
        </div>
        <div className="space-y-1.5">
          <label className="text-tiny text-[#A89F90] block">Trạng thái</label>
          <Select
            value={status}
            onChange={(e) => { setCursor(null); setStatus(e.target.value as '' | BillingStatus); }}
            className="w-44"
          >
            {STATUS_OPTIONS.map((s) => (
              <option key={s || 'all'} value={s}>
                {s ? STATUS_LABEL[s] : 'Tất cả trạng thái'}
              </option>
            ))}
          </Select>
        </div>
        {hasFilter && (
          <Button
            variant="ghost"
            size="sm"
            onClick={() => { setCursor(null); setPlan(''); setStatus(''); }}
          >
            <X className="w-3.5 h-3.5" />
            Xoá bộ lọc
          </Button>
        )}
        <p className="text-small text-[#7A7266] ml-auto">
          {total > 0 ? <><strong>{fmtInt(total)}</strong> doanh nghiệp</> : null}
        </p>
      </div>

      {isLoading && (
        <div className="space-y-3">
          {Array.from({ length: 5 }).map((_, i) => <Skeleton key={i} className="h-14" />)}
        </div>
      )}

      {isError && (
        <Card className="border-warning-100 bg-warning-50/30">
          <CardContent className="pt-6 text-small text-warning-700">
            Không thể tải danh sách hạn mức.
            {process.env.NODE_ENV !== 'production' && (
              <p className="mt-1 text-tiny opacity-80">{(error as any)?.message}</p>
            )}
          </CardContent>
        </Card>
      )}

      {!isLoading && !isError && (
        <>
          <DataTable<QuotaRow>
            columns={COLUMNS}
            rows={rows}
            emptyMessage={hasFilter
              ? 'Không có doanh nghiệp khớp bộ lọc.'
              : 'Chưa có doanh nghiệp nào trong kỳ thanh toán hiện tại.'}
          />
          {next && (
            <div className="flex justify-center">
              <Button variant="outline" onClick={() => setCursor(next)}>
                Tải thêm
              </Button>
            </div>
          )}
        </>
      )}
    </div>
  );
}
