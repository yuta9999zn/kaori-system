'use client';

import { use } from 'react';
import { useQuery } from '@tanstack/react-query';
import { Receipt, Users, AlertTriangle, Calendar } from 'lucide-react';
import { workspaceBillingApi } from '@/lib/api/platform';
import { Card, CardContent } from '@/components/ui/card';
import { KpiCard } from '@/components/ui/kpi-card';
import { Skeleton } from '@/components/ui/skeleton';
import { Badge, type BadgeTone } from '@/components/ui/badge';
import { Progress } from '@/components/ui/progress';
import { fmtVND, fmtInt, fmtDate } from '@/lib/format';

const STATUS_TONE: Record<string, BadgeTone> = {
  normal:   'success',
  warn:     'warning',
  critical: 'warning',
  overage:  'danger',
};
const STATUS_LABEL: Record<string, string> = {
  normal:   'Bình thường',
  warn:     'Cảnh báo (≥80%)',
  critical: 'Nghiêm trọng (≥95%)',
  overage:  'Vượt hạn mức',
};

export default function WorkspaceBillingPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = use(params);

  const { data, isLoading, isError, error } = useQuery({
    queryKey: ['workspace-billing', id],
    queryFn:  () => workspaceBillingApi.get(id),
    retry: false,
  });

  if (isLoading) {
    return (
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        {Array.from({ length: 3 }).map((_, i) => <Skeleton key={i} className="h-28" />)}
      </div>
    );
  }

  if (isError || !data) {
    return (
      <Card className="border-warning-100 bg-warning-50/30">
        <CardContent className="pt-6 text-small text-warning-700">
          Backend cho thanh toán workspace (<code className="font-mono">GET /workspaces/{id}/billing</code>){' '}
          chưa được triển khai. Sẽ sẵn sàng sau bước 2.
          {process.env.NODE_ENV !== 'production' && (
            <p className="mt-1 text-tiny opacity-80">{(error as any)?.message}</p>
          )}
        </CardContent>
      </Card>
    );
  }

  const b = data.data;
  const usagePct = b.quota > 0 ? Math.min(100, (b.unique_customers / b.quota) * 100) : 0;
  const isOver   = b.unique_customers > b.quota;

  return (
    <div className="space-y-6">
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <KpiCard
          label="Khách hàng duy nhất tháng này"
          value={fmtInt(b.unique_customers)}
          hint={`Hạn mức: ${fmtInt(b.quota)} (gói ${b.plan_code})`}
          icon={<Users className="w-5 h-5" />}
          tone={isOver ? 'danger' : usagePct >= 80 ? 'warning' : 'brand'}
        />
        <KpiCard
          label="Tổng cước tháng này"
          value={fmtVND(b.total_amount_vnd)}
          hint={`Cơ bản ${fmtVND(b.base_amount_vnd)} + vượt mức ${fmtVND(b.overage_amount_vnd)}`}
          icon={<Receipt className="w-5 h-5" />}
          tone="neutral"
        />
        <KpiCard
          label="Đơn vị vượt mức"
          value={fmtInt(b.overage_units)}
          hint={b.overage_units > 0 ? 'Đã tính cước vượt' : 'Trong hạn mức'}
          icon={<AlertTriangle className="w-5 h-5" />}
          tone={b.overage_units > 0 ? 'warning' : 'neutral'}
        />
      </div>

      <Card>
        <CardContent className="pt-5 space-y-4">
          <div className="flex items-center justify-between gap-3 flex-wrap">
            <div>
              <h2 className="text-h3 font-serif text-[#2E2A24]">Kỳ thanh toán {b.billing_month}</h2>
              <p className="text-small text-[#7A7266] mt-1">
                Tính theo SỐ LƯỢNG khách hàng duy nhất (K-11). Cảnh báo tự động ở mốc{' '}
                {b.quota_warn_at_pct}% hạn mức.
              </p>
            </div>
            <Badge tone={STATUS_TONE[b.status] ?? 'neutral'}>
              {STATUS_LABEL[b.status] ?? b.status}
            </Badge>
          </div>

          <div className="space-y-2">
            <div className="flex items-center justify-between text-tiny text-[#7A7266]">
              <span className="tabular-nums">
                {fmtInt(b.unique_customers)} / {fmtInt(b.quota)}
              </span>
              <span className="tabular-nums">{usagePct.toFixed(1)}%</span>
            </div>
            <Progress value={usagePct} />
          </div>

          {b.next_invoice_date && (
            <div className="flex items-center gap-2 text-small text-[#7A7266] pt-2 border-t border-subtle">
              <Calendar className="w-4 h-4" />
              Ngày phát hành hóa đơn kế tiếp:{' '}
              <span className="text-[#2E2A24] font-medium">{fmtDate(b.next_invoice_date)}</span>
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
