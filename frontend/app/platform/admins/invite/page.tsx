'use client';

import { useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { ArrowLeft, Mail, ShieldCheck, Headphones, UserCog } from 'lucide-react';
import { platformAdminApi, type PlatformRole } from '@/lib/api/platform';
import { Card, CardContent } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input, Label } from '@/components/ui/input';
import { Select } from '@/components/ui/select';

const ROLE_DESCRIPTIONS: Record<PlatformRole, { icon: any; description: string }> = {
  SUPER_ADMIN: {
    icon: ShieldCheck,
    description: 'Toàn quyền vận hành nền tảng. Bắt buộc bật MFA.',
  },
  ADMIN: {
    icon: UserCog,
    description: 'Quản trị workspace, thành viên, billing. Không thể tạo SUPER_ADMIN.',
  },
  SUPPORT: {
    icon: Headphones,
    description: 'Chỉ đọc — hỗ trợ kỹ thuật và xử lý yêu cầu khách hàng.',
  },
};

export default function InviteAdminPage() {
  const router = useRouter();
  const qc = useQueryClient();

  const [email, setEmail]       = useState('');
  const [fullName, setFullName] = useState('');
  const [role, setRole]         = useState<PlatformRole>('SUPPORT');
  const [error, setError]       = useState('');

  const inviteMut = useMutation({
    mutationFn: () =>
      platformAdminApi.invite({ email, full_name: fullName, role }),
    onSuccess: (res) => {
      qc.invalidateQueries({ queryKey: ['platform-admins'] });
      router.push(`/platform/admins/${res.data.id}`);
    },
    onError: (e: any) => setError(e?.message ?? 'Không thể gửi lời mời.'),
  });

  const RoleIcon = ROLE_DESCRIPTIONS[role].icon;

  return (
    <div className="space-y-6 max-w-2xl">
      <Link
        href="/platform/admins"
        className="inline-flex items-center gap-1.5 text-small text-[#7A7266] hover:text-[#2E2A24]"
      >
        <ArrowLeft className="w-3.5 h-3.5" />
        Tất cả quản trị viên
      </Link>

      <header>
        <h1 className="text-h1 font-serif text-[#2E2A24]">Mời quản trị viên</h1>
        <p className="text-small text-[#7A7266] mt-1">
          Gửi email mời tham gia với quyền quản trị nền tảng.
        </p>
      </header>

      <Card>
        <CardContent className="pt-6 space-y-5">
          <div className="space-y-1.5">
            <Label htmlFor="full-name">Họ tên</Label>
            <Input
              id="full-name"
              value={fullName}
              onChange={(e) => setFullName(e.target.value)}
              placeholder="VD: Nguyễn Văn A"
              required
              autoFocus
            />
          </div>

          <div className="space-y-1.5">
            <Label htmlFor="email">Email</Label>
            <Input
              id="email"
              type="email"
              value={email}
              onChange={(e) => setEmail(e.target.value)}
              placeholder="ten@kaori.io"
              required
            />
          </div>

          <div className="space-y-1.5">
            <Label htmlFor="role">Vai trò</Label>
            <Select
              id="role"
              value={role}
              onChange={(e) => setRole(e.target.value as PlatformRole)}
            >
              <option value="SUPPORT">Hỗ trợ kỹ thuật (SUPPORT)</option>
              <option value="ADMIN">Quản trị viên (ADMIN)</option>
              <option value="SUPER_ADMIN">Super Admin (SUPER_ADMIN — yêu cầu MFA)</option>
            </Select>
          </div>

          <div className="flex items-start gap-2.5 text-small text-[#2E2A24] bg-info-50/50 border border-info-100 rounded-xl px-3 py-2.5">
            <RoleIcon className="w-4 h-4 text-info-600 shrink-0 mt-0.5" />
            <span>{ROLE_DESCRIPTIONS[role].description}</span>
          </div>

          {error && (
            <div className="bg-danger-50 border border-danger-100 rounded-xl px-3 py-2 text-small text-danger-700">
              {error}
            </div>
          )}

          <div className="flex justify-end gap-2 pt-2">
            <Button variant="outline" onClick={() => router.push('/platform/admins')}>
              Hủy
            </Button>
            <Button
              loading={inviteMut.isPending}
              disabled={!email || !fullName}
              onClick={() => { setError(''); inviteMut.mutate(); }}
            >
              <Mail className="w-4 h-4" />
              Gửi lời mời
            </Button>
          </div>
        </CardContent>
      </Card>
    </div>
  );
}
