'use client';

import { use } from 'react';
import Link from 'next/link';
import { useQuery } from '@tanstack/react-query';
import { ArrowLeft, Building2, ExternalLink, AlertTriangle } from 'lucide-react';
import { platformBillingApi, type BillingStatus } from '@/lib/api/platform';
import { Card, CardContent } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { Badge, type BadgeTone } from '@/components/ui/badge';
import { fmtInt, fmtPct, fmtVND, fmtDate } from '@/lib/format';

const STATUS_TONE: Record<BillingStatus, BadgeTone> = {
  normal: 'success', warn: 'warning', critical: 'danger', overage: 'danger',
};
const STATUS_LABEL: Record<BillingStatus, string> = {
  normal: 'Bình thường', warn: 'Cảnh báo', critical: 'Nguy hiểm', overage: 'Vượt hạn mức',
};

export default function EnterpriseBillingDetailPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = use(params);

  const { data, isLoading, isError, error } = useQuery({
    queryKey: ['platform-billing-enterprise', id],
    queryFn:  () => platformBillingApi.getEnterprise(id),
    retry: false,
  });

  if (isLoading) {
    return (
      <div className="space-y-4">
        <Skeleton className="h-8 w-64" />
        <Skeleton className="h-32" />
      </div>
    );
  }

  if (isError || !data) {
    return (
      <div className="space-y-4">
        <Link
          href="/platform/billing/quota"
          className="inline-flex items-center gap-1.5 text-small text-[#8C8173] hover:text-[#2F2F2F]"
        >
          <ArrowLeft className="w-3.5 h-3.5" />
          Quay lại danh sách
        </Link>
        <Card className="border-danger-100 bg-danger-50/30">
          <CardContent className="pt-6 text-small text-danger-700 flex items-start gap-2">
            <AlertTriangle className="w-4 h-4 mt-0.5 shrink-0" />
            <div>
              <p>Không tìm thấy doanh nghiệp.</p>
              <p className="text-tiny font-mono opacity-80 mt-1">{id}</p>
              {process.env.NODE_ENV !== 'production' && (
                <p className="mt-1 text-tiny opacity-80">{(error as any)?.message}</p>
              )}
            </div>
          </CardContent>
        </Card>
      </div>
    );
  }

  const s = data.data;
  const usagePct = s.quota > 0 ? (s.unique_customers * 100) / s.quota : 0;

  return (
    <div className="space-y-6">
      <Link
        href="/platform/billing/quota"
        className="inline-flex items-center gap-1.5 text-small text-[#8C8173] hover:text-[#2F2F2F]"
      >
        <ArrowLeft className="w-3.5 h-3.5" />
        Quay lại danh sách hạn mức
      </Link>

      <header className="flex items-start gap-4">
        <div className="w-12 h-12 rounded-xl bg-brand-50 flex items-center justify-center shrink-0">
          <Building2 className="w-6 h-6 text-brand-500" strokeWidth={1.5} />
        </div>
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-3 flex-wrap">
            <h2 className="text-h2 font-serif text-[#2F2F2F]">{s.enterprise_name}</h2>
            <Badge tone={STATUS_TONE[s.status]}>{STATUS_LABEL[s.status]}</Badge>
          </div>
          <p className="text-small text-[#8C8173] mt-1 font-mono">{s.enterprise_id}</p>
          <Link
            href={`/platform/workspaces/${s.workspace_id}`}
            className="mt-2 inline-flex items-center gap-1 text-small text-brand-700 hover:text-brand-900"
          >
            Xem workspace gốc <ExternalLink className="w-3.5 h-3.5" />
          </Link>
        </div>
      </header>

      <Card>
        <CardContent className="pt-6 space-y-5">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-tiny text-[#B0A698]">Sử dụng</p>
              <p className="text-h1 font-serif text-[#2F2F2F] tabular-nums">
                {fmtInt(s.unique_customers)} <span className="text-h3 text-[#8C8173]">/ {fmtInt(s.quota)}</span>
              </p>
              <p className="text-small text-[#8C8173]">
                {fmtPct(usagePct / 100)} hạn mức tháng — Ngưỡng cảnh báo {s.quota_warn_at_pct}%
              </p>
            </div>
            <Badge tone="brand">{s.plan_code}</Badge>
          </div>

          <div className="h-2 rounded-full bg-muted overflow-hidden">
            <div
              className={
                s.status === 'overage'  ? 'bg-danger-700 h-full' :
                s.status === 'critical' ? 'bg-danger-500 h-full' :
                s.status === 'warn'     ? 'bg-warning-500 h-full' :
                                          'bg-success-500 h-full'
              }
              style={{ width: `${Math.min(100, usagePct)}%` }}
            />
          </div>

          {s.overage_units > 0 && (
            <div className="flex items-start gap-2 text-tiny text-danger-700 bg-danger-50/60 border border-danger-100 rounded-xl px-3 py-2">
              <AlertTriangle className="w-4 h-4 shrink-0 mt-0.5" />
              <span>
                Đã vượt hạn mức <strong>{fmtInt(s.overage_units)}</strong> đơn vị. Phụ phí sẽ áp dụng từ F-059 (hiện tạm tính 0).
              </span>
            </div>
          )}
        </CardContent>
      </Card>

      <Card>
        <CardContent className="pt-6 space-y-3">
          <h3 className="text-body-strong text-[#2F2F2F]">Doanh thu kỳ {s.billing_month}</h3>
          <dl className="grid grid-cols-1 md:grid-cols-3 gap-4 text-small">
            <div>
              <dt className="text-tiny text-[#B0A698]">Phí cơ sở</dt>
              <dd className="text-h3 font-serif text-[#2F2F2F] tabular-nums">{fmtVND(s.base_amount_vnd)}</dd>
            </div>
            <div>
              <dt className="text-tiny text-[#B0A698]">Phí vượt hạn mức</dt>
              <dd className="text-h3 font-serif text-[#2F2F2F] tabular-nums">{fmtVND(s.overage_amount_vnd)}</dd>
            </div>
            <div>
              <dt className="text-tiny text-[#B0A698]">Tổng kỳ này</dt>
              <dd className="text-h3 font-serif text-brand-700 tabular-nums">{fmtVND(s.total_amount_vnd)}</dd>
            </div>
            <div>
              <dt className="text-tiny text-[#B0A698]">Kỳ thanh toán tiếp theo</dt>
              <dd className="text-body-strong text-[#2F2F2F]">{fmtDate(s.next_invoice_date)}</dd>
            </div>
          </dl>
        </CardContent>
      </Card>
    </div>
  );
}
