'use client';

import { useState } from 'react';
import { useMutation } from '@tanstack/react-query';
import { Download, FileText, AlertCircle, CheckCircle2 } from 'lucide-react';
import { platformBillingApi, type BillingStatus } from '@/lib/api/platform';
import { Card, CardContent } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input, Label } from '@/components/ui/input';
import { Select } from '@/components/ui/select';

const PLAN_OPTIONS = ['', 'TRIAL', 'STARTER', 'BUSINESS', 'ENTERPRISE'];
const STATUS_OPTIONS: ('' | BillingStatus)[] = ['', 'normal', 'warn', 'critical', 'overage'];
const STATUS_LABEL: Record<BillingStatus, string> = {
  normal:   'Bình thường',
  warn:     'Cảnh báo',
  critical: 'Nguy hiểm',
  overage:  'Vượt hạn mức',
};

function currentMonthYM() {
  const d = new Date();
  return `${d.getUTCFullYear()}-${String(d.getUTCMonth() + 1).padStart(2, '0')}`;
}

export default function PlatformBillingExportPage() {
  const [month,  setMonth]  = useState<string>(currentMonthYM());
  const [plan,   setPlan]   = useState<string>('');
  const [status, setStatus] = useState<'' | BillingStatus>('');
  const [lastDownload, setLastDownload] = useState<string | null>(null);

  const exportMut = useMutation({
    mutationFn: () => platformBillingApi.exportCsv({
      month: month || undefined,
      plan:  plan  || undefined,
      status: status || undefined,
    }),
    onSuccess: ({ blob, filename }) => {
      // Trigger browser download. Object URL revoked after the click resolves.
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = filename;
      document.body.appendChild(a);
      a.click();
      a.remove();
      URL.revokeObjectURL(url);
      setLastDownload(filename);
    },
  });

  // Validate YYYY-MM format on submit so we don't bother the server with garbage.
  const monthValid = !month || /^\d{4}-\d{2}$/.test(month);

  return (
    <div className="space-y-5 max-w-2xl">
      <Card>
        <CardContent className="pt-6 space-y-5">
          <div className="flex items-start gap-3">
            <div className="w-10 h-10 rounded-xl bg-brand-50 flex items-center justify-center shrink-0">
              <FileText className="w-5 h-5 text-brand-500" strokeWidth={1.5} />
            </div>
            <div>
              <h2 className="text-body-strong text-[#2E2A24]">Xuất báo cáo CSV</h2>
              <p className="text-small text-[#7A7266]">
                Tải bảng tính chứa tất cả doanh nghiệp, hạn mức, sử dụng và doanh thu trong kỳ chọn.
                File mã hoá UTF-8 với BOM, mở trực tiếp trong Excel mà không lỗi tiếng Việt.
              </p>
            </div>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
            <div className="space-y-1.5">
              <Label htmlFor="export-month">Kỳ thanh toán</Label>
              <Input
                id="export-month"
                placeholder="YYYY-MM"
                pattern="\d{4}-\d{2}"
                value={month}
                onChange={(e) => setMonth(e.target.value)}
              />
              <p className="text-tiny text-[#A89F90]">Để trống = kỳ hiện tại</p>
            </div>

            <div className="space-y-1.5">
              <Label htmlFor="export-plan">Gói (tuỳ chọn)</Label>
              <Select
                id="export-plan"
                value={plan}
                onChange={(e) => setPlan(e.target.value)}
              >
                {PLAN_OPTIONS.map((p) => (
                  <option key={p || 'all'} value={p}>{p || 'Tất cả gói'}</option>
                ))}
              </Select>
            </div>

            <div className="space-y-1.5">
              <Label htmlFor="export-status">Trạng thái (tuỳ chọn)</Label>
              <Select
                id="export-status"
                value={status}
                onChange={(e) => setStatus(e.target.value as '' | BillingStatus)}
              >
                {STATUS_OPTIONS.map((s) => (
                  <option key={s || 'all'} value={s}>
                    {s ? STATUS_LABEL[s] : 'Tất cả trạng thái'}
                  </option>
                ))}
              </Select>
            </div>
          </div>

          {!monthValid && (
            <div className="flex items-start gap-2 text-tiny text-warning-700 bg-warning-50 border border-warning-100 rounded-xl px-3 py-2">
              <AlertCircle className="w-4 h-4 shrink-0 mt-0.5" />
              Định dạng kỳ phải là <code className="font-mono">YYYY-MM</code>, ví dụ <code>2026-04</code>.
            </div>
          )}

          {exportMut.isError && (
            <div className="flex items-start gap-2 text-tiny text-danger-700 bg-danger-50 border border-danger-100 rounded-xl px-3 py-2">
              <AlertCircle className="w-4 h-4 shrink-0 mt-0.5" />
              {(exportMut.error as any)?.message ?? 'Không thể xuất CSV.'}
            </div>
          )}

          {lastDownload && !exportMut.isPending && !exportMut.isError && (
            <div className="flex items-start gap-2 text-tiny text-success-700 bg-success-50 border border-success-100 rounded-xl px-3 py-2">
              <CheckCircle2 className="w-4 h-4 shrink-0 mt-0.5" />
              Đã tải <code className="font-mono">{lastDownload}</code>.
            </div>
          )}

          <div className="pt-2">
            <Button
              loading={exportMut.isPending}
              disabled={!monthValid}
              onClick={() => exportMut.mutate()}
            >
              <Download className="w-4 h-4" />
              Tải xuống CSV
            </Button>
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardContent className="pt-6 space-y-2 text-small text-[#7A7266]">
          <p className="text-body-strong text-[#2E2A24]">Cột trong file</p>
          <code className="block text-tiny font-mono bg-muted/40 rounded-xl px-3 py-2 overflow-x-auto">
            enterprise_id, enterprise_name, plan_code, billing_month, unique_customers,
            quota, usage_pct, overage_units, base_amount_vnd, overage_amount_vnd,
            total_amount_vnd, status
          </code>
          <p className="text-tiny">
            Tối đa 5,000 dòng mỗi lần xuất. Nếu vượt, header <code>X-Truncated</code> sẽ trả về <code>true</code>.
          </p>
        </CardContent>
      </Card>
    </div>
  );
}
