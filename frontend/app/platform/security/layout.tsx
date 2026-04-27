'use client';

import { ShieldCheck } from 'lucide-react';
import { TabNav } from '@/components/ui/tabs';

export default function PlatformSecurityLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  const tabs = [
    { href: '/platform/security/mfa',      label: 'Xác thực 2 lớp' },
    { href: '/platform/security/sessions', label: 'Phiên đăng nhập' },
  ];

  return (
    <div className="space-y-6">
      <header className="flex items-start gap-4">
        <div className="w-12 h-12 rounded-xl bg-brand-50 flex items-center justify-center shrink-0">
          <ShieldCheck className="w-6 h-6 text-brand-500" strokeWidth={1.5} />
        </div>
        <div>
          <h1 className="text-h1 font-serif text-[#2F2F2F]">Bảo mật tài khoản</h1>
          <p className="text-small text-[#8C8173] mt-1">
            Quản lý xác thực 2 lớp (TOTP) và các phiên đăng nhập đang hoạt động.
          </p>
        </div>
      </header>

      <TabNav tabs={tabs} />

      <div>{children}</div>
    </div>
  );
}
