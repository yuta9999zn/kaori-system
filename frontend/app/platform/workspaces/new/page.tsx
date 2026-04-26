'use client';

import { useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { ArrowLeft, ArrowRight, Check, Building2, Tag, ClipboardCheck } from 'lucide-react';
import { workspaceApi, type CreateWorkspaceBody } from '@/lib/api/platform';
import { Card, CardContent } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input, Label } from '@/components/ui/input';
import { Select } from '@/components/ui/select';
import { Badge } from '@/components/ui/badge';
import { cn } from '@/lib/cn';

const STEPS = [
  { id: 1, title: 'Thông tin chung',  icon: Building2 },
  { id: 2, title: 'Gói & ngành',       icon: Tag },
  { id: 3, title: 'Xác nhận',          icon: ClipboardCheck },
] as const;

const PLAN_OPTIONS = [
  { value: 'TRIAL',      label: 'PILOT — 1.000.000 ₫/tháng · 500 KH duy nhất' },
  { value: 'STARTER',    label: 'ENT BASIC — 2.000.000 ₫/tháng · 1.000 KH' },
  { value: 'BUSINESS',   label: 'ENT MID — 5.000.000 ₫/tháng · 4.000 KH' },
  { value: 'ENTERPRISE', label: 'ENT MAX — 8.000.000 ₫/tháng · 10.000 KH' },
];

export default function NewWorkspacePage() {
  const router = useRouter();
  const qc = useQueryClient();

  const [step, setStep]         = useState(1);
  const [name, setName]         = useState('');
  const [planCode, setPlanCode] = useState('TRIAL');
  const [industry, setIndustry] = useState('');
  const [error, setError]       = useState('');

  const createMut = useMutation({
    mutationFn: () => {
      const body: CreateWorkspaceBody = { name, plan_code: planCode };
      if (industry.trim()) body.industry = industry.trim();
      return workspaceApi.create(body);
    },
    onSuccess: (res) => {
      qc.invalidateQueries({ queryKey: ['platform-workspaces'] });
      router.push(`/platform/workspaces/${res.data.workspace_id}`);
    },
    onError: (e: any) => setError(e?.message ?? 'Tạo workspace thất bại.'),
  });

  function next() {
    setError('');
    if (step === 1 && name.trim().length < 2) {
      setError('Tên workspace cần ≥ 2 ký tự.');
      return;
    }
    if (step < 3) setStep(step + 1);
  }
  function prev() {
    setError('');
    if (step > 1) setStep(step - 1);
  }

  return (
    <div className="space-y-6 max-w-3xl">
      <Link
        href="/platform/workspaces"
        className="inline-flex items-center gap-1.5 text-small text-[#7A7266] hover:text-[#2E2A24]"
      >
        <ArrowLeft className="w-3.5 h-3.5" />
        Tất cả workspaces
      </Link>

      <header>
        <h1 className="text-h1 font-serif text-[#2E2A24]">Tạo workspace mới</h1>
        <p className="text-small text-[#7A7266] mt-1">
          Cấp phát môi trường tenant mới cho khách hàng doanh nghiệp.
        </p>
      </header>

      {/* Stepper */}
      <ol className="flex items-center gap-2">
        {STEPS.map((s, i) => {
          const done   = step > s.id;
          const active = step === s.id;
          const Icon   = done ? Check : s.icon;
          return (
            <li key={s.id} className="flex items-center gap-2 flex-1">
              <div
                className={cn(
                  'flex items-center gap-2 px-3 py-1.5 rounded-full text-small border',
                  active && 'bg-brand-50 border-brand-200 text-brand-700 font-medium',
                  done   && 'bg-success-50 border-success-100 text-success-700',
                  !active && !done && 'bg-muted border-subtle text-[#7A7266]',
                )}
              >
                <Icon className="w-3.5 h-3.5" strokeWidth={2} />
                <span>{s.id}. {s.title}</span>
              </div>
              {i < STEPS.length - 1 && (
                <div className={cn('flex-1 h-px', done ? 'bg-success-200' : 'bg-subtle')} />
              )}
            </li>
          );
        })}
      </ol>

      <Card>
        <CardContent className="pt-6 space-y-5">
          {step === 1 && (
            <>
              <h2 className="text-h3 font-serif text-[#2E2A24]">Thông tin chung</h2>
              <div className="space-y-1.5">
                <Label htmlFor="name">Tên workspace</Label>
                <Input
                  id="name"
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  placeholder="VD: Acme Production"
                  minLength={2}
                  maxLength={200}
                  autoFocus
                />
                <p className="text-tiny text-[#A89F90]">2–200 ký tự. Sẽ hiển thị cho thành viên trong workspace.</p>
              </div>
            </>
          )}

          {step === 2 && (
            <>
              <h2 className="text-h3 font-serif text-[#2E2A24]">Gói & ngành</h2>
              <div className="space-y-1.5">
                <Label htmlFor="plan">Mã gói</Label>
                <Select id="plan" value={planCode} onChange={(e) => setPlanCode(e.target.value)}>
                  {PLAN_OPTIONS.map((p) => (
                    <option key={p.value} value={p.value}>{p.label}</option>
                  ))}
                </Select>
                <p className="text-tiny text-[#A89F90]">
                  Tính cước theo COUNT(DISTINCT customer_external_id) mỗi tháng — K-11.
                </p>
              </div>

              <div className="space-y-1.5">
                <Label htmlFor="industry">Ngành (tùy chọn)</Label>
                <Input
                  id="industry"
                  value={industry}
                  onChange={(e) => setIndustry(e.target.value)}
                  placeholder="VD: Bán lẻ, Tài chính, Sản xuất"
                  maxLength={100}
                />
              </div>
            </>
          )}

          {step === 3 && (
            <>
              <h2 className="text-h3 font-serif text-[#2E2A24]">Xác nhận</h2>
              <div className="space-y-3 rounded-xl border border-subtle bg-muted/30 p-4">
                <ConfirmRow label="Tên"   value={name} />
                <ConfirmRow label="Gói"   value={<Badge tone="brand">{planCode}</Badge>} />
                <ConfirmRow label="Ngành" value={industry || '—'} />
              </div>
              <p className="text-tiny text-[#7A7266]">
                Bạn có thể mời thành viên và cấp khóa API ngay sau khi tạo xong.
              </p>
            </>
          )}

          {error && (
            <div className="bg-danger-50 border border-danger-100 rounded-xl px-3 py-2 text-small text-danger-700">
              {error}
            </div>
          )}

          <div className="flex justify-between pt-2">
            <Button variant="outline" onClick={prev} disabled={step === 1}>
              <ArrowLeft className="w-4 h-4" />
              Quay lại
            </Button>
            {step < 3 ? (
              <Button onClick={next}>
                Tiếp tục
                <ArrowRight className="w-4 h-4" />
              </Button>
            ) : (
              <Button
                loading={createMut.isPending}
                onClick={() => { setError(''); createMut.mutate(); }}
              >
                <Check className="w-4 h-4" />
                Tạo workspace
              </Button>
            )}
          </div>
        </CardContent>
      </Card>
    </div>
  );
}

function ConfirmRow({ label, value }: { label: string; value: React.ReactNode }) {
  return (
    <div className="flex items-center justify-between gap-3">
      <span className="text-small text-[#7A7266]">{label}</span>
      <span className="text-body-strong text-[#2E2A24]">{value}</span>
    </div>
  );
}
