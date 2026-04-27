'use client';

import { useQuery } from '@tanstack/react-query';
import {
  Building2,
  Wallet,
  AlertTriangle,
  TrendingUp,
  Users,
  Gauge,
  Clock,
  CheckCircle2,
  XCircle,
} from 'lucide-react';
import { platformBillingApi, type BillingStatus } from '@/lib/api/platform';
import { Card, CardContent } from '@/components/ui/card';
import { KpiCard } from '@/components/ui/kpi-card';
import { Skeleton } from '@/components/ui/skeleton';
import { fmtInt, fmtVND, fmtVNDShort, fmtDate, fmtDateTime } from '@/lib/format';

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
              <h2 className="text-body-strong text-[#2F2F2F]">Phân bố theo trạng thái</h2>
              <p className="text-tiny text-[#8C8173]">
                Ngưỡng cảnh báo: 80% · Ngưỡng nguy hiểm: 95% · Vượt hạn mức ngay khi có overage.
              </p>
            </div>
            <Gauge className="w-5 h-5 text-[#8C8173]" />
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
                    <span className="text-[#2F2F2F]">{STATUS_LABEL[s]}</span>
                    <span className="ml-auto tabular-nums text-[#8C8173]">{fmtInt(o.by_status[s])}</span>
                  </div>
                ))}
              </div>
            </>
          ) : (
            <p className="text-small text-[#8C8173]">Chưa có doanh nghiệp đang hoạt động.</p>
          )}
        </CardContent>
      </Card>

      {/* Sprint 7 PR C — F-031 cron health surfacing.
          stale_enterprise_count > 0 means at least one enterprise's billing
          row hasn't been touched in >25h → cron likely missed a tick. */}
      <CronHealthCard
        lastAggregatedAt={o.last_aggregated_at}
        staleCount={o.stale_enterprise_count}
        totalCount={o.enterprise_count}
      />

      <Card>
        <CardContent className="pt-6 space-y-3">
          <h2 className="text-body-strong text-[#2F2F2F]">Chi tiết doanh thu</h2>
          <dl className="grid grid-cols-1 md:grid-cols-3 gap-4 text-small">
            <div>
              <dt className="text-tiny text-[#B0A698]">Doanh thu cơ sở</dt>
              <dd className="text-h2 font-serif text-[#2F2F2F] tabular-nums">{fmtVND(o.total_base_amount_vnd)}</dd>
            </div>
            <div>
              <dt className="text-tiny text-[#B0A698]">Doanh thu vượt hạn mức</dt>
              <dd className="text-h2 font-serif text-[#2F2F2F] tabular-nums">{fmtVND(o.total_overage_amount_vnd)}</dd>
              <dd className="text-tiny text-[#B0A698] mt-1">
                Phụ phí theo đơn giá sẽ áp dụng từ F-059 (hiện tạm tính 0).
              </dd>
            </div>
            <div>
              <dt className="text-tiny text-[#B0A698]">Tổng doanh thu</dt>
              <dd className="text-h2 font-serif text-brand-700 tabular-nums">{fmtVND(o.total_revenue_vnd)}</dd>
            </div>
            <div>
              <dt className="text-tiny text-[#B0A698]">Đơn vị vượt hạn mức</dt>
              <dd className="text-body-strong text-[#2F2F2F] tabular-nums">
                {fmtInt(o.total_overage_units)}
              </dd>
            </div>
            <div>
              <dt className="text-tiny text-[#B0A698]">Kỳ thanh toán tiếp theo</dt>
              <dd className="text-body-strong text-[#2F2F2F]">{fmtDate(o.next_invoice_date)}</dd>
            </div>
            <div>
              <dt className="text-tiny text-[#B0A698]">Xu hướng</dt>
              <dd className="text-body-strong text-[#2F2F2F] flex items-center gap-1.5">
                <TrendingUp className="w-4 h-4 text-success-600" /> Cập nhật theo ngày
              </dd>
            </div>
          </dl>
        </CardContent>
      </Card>
    </div>
  );
}

function CronHealthCard({
  lastAggregatedAt, staleCount, totalCount,
}: {
  lastAggregatedAt: string | null;
  staleCount: number;
  totalCount: number;
}) {
  // Health classification:
  //   ok       — at least one row aggregated within the last 25h, 0 stale
  //   warn     — some stale rows but cron has run today
  //   critical — no row aggregated yet, or every row is stale (cron down)
  const recent = lastAggregatedAt
    ? Date.now() - new Date(lastAggregatedAt).getTime() < 25 * 3600 * 1000
    : false;
  const tier: 'ok' | 'warn' | 'critical' =
    !lastAggregatedAt || (totalCount > 0 && staleCount === totalCount) ? 'critical' :
    staleCount > 0 || !recent                                          ? 'warn'     :
    'ok';

  const label = tier === 'ok'
    ? 'Bình thường'
    : tier === 'warn'
      ? 'Cảnh báo — có doanh nghiệp chưa cập nhật'
      : 'Sự cố — cron có thể đang dừng';

  const Icon = tier === 'ok' ? CheckCircle2 : tier === 'critical' ? XCircle : AlertTriangle;
  const tone = tier === 'ok'   ? 'text-success-700 bg-success-50 border-success-100'
             : tier === 'warn' ? 'text-warning-700 bg-warning-50 border-warning-100'
             :                   'text-danger-700  bg-danger-50  border-danger-100';

  return (
    <Card>
      <CardContent className="pt-6 space-y-4">
        <div className="flex items-center justify-between">
          <div>
            <h2 className="text-body-strong text-[#2F2F2F]">Sức khoẻ tác vụ tổng hợp (F-031)</h2>
            <p className="text-tiny text-[#8C8173]">
              Cron chạy hằng ngày 02:00 ICT — cập nhật <code>last_aggregated_at</code> trên mỗi doanh nghiệp.
            </p>
          </div>
          <Clock className="w-5 h-5 text-[#8C8173]" />
        </div>

        <div className={`rounded-md-custom border px-4 py-3 flex items-start gap-3 ${tone}`}>
          <Icon className="w-5 h-5 mt-0.5 shrink-0" />
          <div className="flex-1 text-small">
            <p className="font-medium">{label}</p>
            <p className="opacity-80 mt-0.5">
              {lastAggregatedAt
                ? `Lần chạy gần nhất: ${fmtDateTime(lastAggregatedAt)}`
                : 'Chưa có lần chạy nào trong tháng này.'}
              {' · '}
              Doanh nghiệp chưa cập nhật trong 25h: <strong>{fmtInt(staleCount)}</strong>/{fmtInt(totalCount)}.
            </p>
          </div>
        </div>
      </CardContent>
    </Card>
  );
}
