'use client';

import { useQuery } from '@tanstack/react-query';
import {
  Building2,
  Wallet,
  AlertTriangle,
  TrendingUp,
  Users,
  Gauge,
} from 'lucide-react';
import { platformBillingApi, type BillingStatus } from '@/lib/api/platform';
import { Card, CardContent } from '@/components/ui/card';
import { KpiCard } from '@/components/ui/kpi-card';
import { Skeleton } from '@/components/ui/skeleton';
import { fmtInt, fmtVND, fmtVNDShort, fmtDate } from '@/lib/format';

const STATUS_COLOR: Record<BillingStatus, string> = {
  normal:   'bg-success-500',
  warn:     'bg-warning-500',
  critical: 'bg-danger-500',
  overage:  'bg-danger-700',
};
const STATUS_LABEL: Record<BillingStatus, string> = {
  normal:   'Bình thường',
  warn:     'Cảnh báo (≥80%)',
  critical: 'Nguy hiểm (≥95%)',
  overage:  'Vượt hạn mức',
};

export default function PlatformBillingOverviewPage() {
  const { data, isLoading, isError, error } = useQuery({
    queryKey: ['platform-billing-overview'],
    queryFn:  () => platformBillingApi.overview(),
    staleTime: 60_000,
    retry: false,
  });

  if (isLoading) {
    return (
      <div className="grid grid-cols-2 xl:grid-cols-4 gap-4">
        {Array.from({ length: 4 }).map((_, i) => <Skeleton key={i} className="h-24" />)}
      </div>
    );
  }

  if (isError || !data) {
    return (
      <Card className="border-warning-100 bg-warning-50/30">
        <CardContent className="pt-6 text-small text-warning-700">
          Không thể tải tổng quan thanh toán.
          {process.env.NODE_ENV !== 'production' && (
            <p className="mt-1 text-tiny opacity-80">{(error as any)?.message}</p>
          )}
        </CardContent>
      </Card>
    );
  }

  const o = data.data;
  const overUsageEnterprises = o.by_status.warn + o.by_status.critical + o.by_status.overage;
  const utilisationPct =
    o.total_quota > 0 ? Math.round((o.total_unique_customers * 100) / o.total_quota) : 0;

  return (
    <div className="space-y-6">
      <div className="grid grid-cols-2 xl:grid-cols-4 gap-4">
        <KpiCard
          label="Doanh thu tháng này"
          value={fmtVNDShort(o.total_revenue_vnd)}
          hint={fmtVND(o.total_revenue_vnd)}
          icon={<Wallet className="w-5 h-5" />}
          tone="brand"
        />
        <KpiCard
          label="Doanh nghiệp đang hoạt động"
          value={fmtInt(o.enterprise_count)}
          hint={`Kỳ thanh toán ${o.billing_month}`}
          icon={<Building2 className="w-5 h-5" />}
          tone="neutral"
        />
        <KpiCard
          label="Khách hàng độc nhất (đơn vị tính phí)"
          value={fmtInt(o.total_unique_customers)}
          hint={`${utilisationPct}% trên tổng hạn mức ${fmtInt(o.total_quota)}`}
          icon={<Users className="w-5 h-5" />}
          tone="info"
        />
        <KpiCard
          label="Cần chú ý"
          value={fmtInt(overUsageEnterprises)}
          hint="Doanh nghiệp ≥80% hạn mức hoặc đã vượt"
          icon={<AlertTriangle className="w-5 h-5" />}
          tone={overUsageEnterprises > 0 ? 'warning' : 'success'}
        />
      </div>

      <Card>
        <CardContent className="pt-6 space-y-5">
          <div className="flex items-center justify-between">
            <div>
              <h2 className="text-body-strong text-[#2E2A24]">Phân bố theo trạng thái</h2>
              <p className="text-tiny text-[#7A7266]">
                Ngưỡng cảnh báo: 80% · Ngưỡng nguy hiểm: 95% · Vượt hạn mức ngay khi có overage.
              </p>
            </div>
            <Gauge className="w-5 h-5 text-[#7A7266]" />
          </div>

          {o.enterprise_count > 0 ? (
            <>
              <div className="h-3 rounded-full bg-muted overflow-hidden flex">
                {(['normal', 'warn', 'critical', 'overage'] as BillingStatus[]).map((s) => {
                  const v = o.by_status[s];
                  const w = (v / o.enterprise_count) * 100;
                  return v > 0 ? (
                    <div
                      key={s}
                      className={STATUS_COLOR[s]}
                      style={{ width: `${w}%` }}
                      title={`${STATUS_LABEL[s]}: ${v}`}
                    />
                  ) : null;
                })}
              </div>
              <div className="grid grid-cols-2 md:grid-cols-4 gap-3 text-small">
                {(['normal', 'warn', 'critical', 'overage'] as BillingStatus[]).map((s) => (
                  <div key={s} className="flex items-center gap-2">
                    <span className={`w-2.5 h-2.5 rounded-full ${STATUS_COLOR[s]}`} />
                    <span className="text-[#2E2A24]">{STATUS_LABEL[s]}</span>
                    <span className="ml-auto tabular-nums text-[#7A7266]">{fmtInt(o.by_status[s])}</span>
                  </div>
                ))}
              </div>
            </>
          ) : (
            <p className="text-small text-[#7A7266]">Chưa có doanh nghiệp đang hoạt động.</p>
          )}
        </CardContent>
      </Card>

      <Card>
        <CardContent className="pt-6 space-y-3">
          <h2 className="text-body-strong text-[#2E2A24]">Chi tiết doanh thu</h2>
          <dl className="grid grid-cols-1 md:grid-cols-3 gap-4 text-small">
            <div>
              <dt className="text-tiny text-[#A89F90]">Doanh thu cơ sở</dt>
              <dd className="text-h2 font-serif text-[#2E2A24] tabular-nums">{fmtVND(o.total_base_amount_vnd)}</dd>
            </div>
            <div>
              <dt className="text-tiny text-[#A89F90]">Doanh thu vượt hạn mức</dt>
              <dd className="text-h2 font-serif text-[#2E2A24] tabular-nums">{fmtVND(o.total_overage_amount_vnd)}</dd>
              <dd className="text-tiny text-[#A89F90] mt-1">
                Phụ phí theo đơn giá sẽ áp dụng từ F-059 (hiện tạm tính 0).
              </dd>
            </div>
            <div>
              <dt className="text-tiny text-[#A89F90]">Tổng doanh thu</dt>
              <dd className="text-h2 font-serif text-brand-700 tabular-nums">{fmtVND(o.total_revenue_vnd)}</dd>
            </div>
            <div>
              <dt className="text-tiny text-[#A89F90]">Đơn vị vượt hạn mức</dt>
              <dd className="text-body-strong text-[#2E2A24] tabular-nums">
                {fmtInt(o.total_overage_units)}
              </dd>
            </div>
            <div>
              <dt className="text-tiny text-[#A89F90]">Kỳ thanh toán tiếp theo</dt>
              <dd className="text-body-strong text-[#2E2A24]">{fmtDate(o.next_invoice_date)}</dd>
            </div>
            <div>
              <dt className="text-tiny text-[#A89F90]">Xu hướng</dt>
              <dd className="text-body-strong text-[#2E2A24] flex items-center gap-1.5">
                <TrendingUp className="w-4 h-4 text-success-600" /> Cập nhật theo ngày
              </dd>
            </div>
          </dl>
        </CardContent>
      </Card>
    </div>
  );
}
