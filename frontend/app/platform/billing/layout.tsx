'use client';

import { Wallet } from 'lucide-react';
import { TabNav } from '@/components/ui/tabs';

export default function PlatformBillingLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  const tabs = [
    { href: '/platform/billing/overview',     label: 'Tổng quan' },
    { href: '/platform/billing/quota',        label: 'Hạn mức' },
    { href: '/platform/billing/export',       label: 'Xuất CSV' },
  ];

  return (
    <div className="space-y-6">
      <header className="flex items-start gap-4">
        <div className="w-12 h-12 rounded-xl bg-brand-50 flex items-center justify-center shrink-0">
          <Wallet className="w-6 h-6 text-brand-500" strokeWidth={1.5} />
        </div>
        <div>
          <h1 className="text-h1 font-serif text-[#2F2F2F]">Thanh toán & Hạn mức</h1>
          <p className="text-small text-[#8C8173] mt-1">
            Tổng hợp doanh thu, hạn mức và trạng thái sử dụng theo doanh nghiệp.
          </p>
        </div>
      </header>

      <TabNav tabs={tabs} />

      <div>{children}</div>
    </div>
  );
}
