'use client';

import { use, useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useMutation, useQuery } from '@tanstack/react-query';
import { ArrowLeft, KeyRound, ShieldAlert, CheckCircle2 } from 'lucide-react';
import { platformAdminApi } from '@/lib/api/platform';
import { Card, CardContent } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { Button } from '@/components/ui/button';

export default function AdminResetPasswordPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = use(params);
  const router = useRouter();

  const { data, isLoading, isError } = useQuery({
    queryKey: ['platform-admin', id],
    queryFn:  () => platformAdminApi.get(id),
    retry: false,
  });

  const [error, setError] = useState('');

  const resetMut = useMutation({
    mutationFn: () => platformAdminApi.resetPassword(id),
    onError: (e: any) => setError(e?.message ?? 'Không thể gửi email đặt lại mật khẩu.'),
  });

  if (isLoading) return <Skeleton className="h-72 max-w-2xl" />;
  if (isError || !data) {
    return (
      <Card className="border-danger-100 bg-danger-50/30 max-w-2xl">
        <CardContent className="pt-6 text-small text-danger-700">
          Không thể tải quản trị viên.
        </CardContent>
      </Card>
    );
  }

  const a = data.data;
  const success = resetMut.isSuccess;
  const sentTo  = resetMut.data?.data.reset_token_sent_to ?? a.email;

  return (
    <div className="space-y-6 max-w-2xl">
      <Link
        href={`/platform/admins/${id}`}
        className="inline-flex items-center gap-1.5 text-small text-[#8C8173] hover:text-[#2F2F2F]"
      >
        <ArrowLeft className="w-3.5 h-3.5" />
        Quay lại chi tiết
      </Link>

      <header>
        <h1 className="text-h1 font-serif text-[#2F2F2F]">Đặt lại mật khẩu</h1>
        <p className="text-small text-[#8C8173] mt-1">
          {a.full_name ?? a.email} · {a.email}
        </p>
      </header>

      {success ? (
        <Card className="border-success-100 bg-success-50/30">
          <CardContent className="pt-6 space-y-3">
            <div className="flex items-center gap-2 text-success-700">
              <CheckCircle2 className="w-5 h-5" />
              <h2 className="text-h3 font-serif">Đã gửi email</h2>
            </div>
            <p className="text-small text-[#2F2F2F]">
              Liên kết đặt lại mật khẩu đã được gửi tới <strong>{sentTo}</strong>.
              Token có hiệu lực trong 60 phút.
            </p>
            <div className="pt-2">
              <Button variant="outline" onClick={() => router.push(`/platform/admins/${id}`)}>
                Quay lại chi tiết
              </Button>
            </div>
          </CardContent>
        </Card>
      ) : (
        <Card>
          <CardContent className="pt-6 space-y-4">
            <div className="flex items-start gap-3 bg-warning-50/40 border border-warning-100 rounded-xl px-3 py-2.5">
              <ShieldAlert className="w-5 h-5 text-warning-600 shrink-0 mt-0.5" />
              <div className="text-small text-[#2F2F2F]">
                <p className="font-medium">Hành động này:</p>
                <ul className="list-disc list-inside text-[#8C8173] text-tiny mt-1 space-y-0.5">
                  <li>Gửi email tới <strong>{a.email}</strong> với liên kết đặt lại mật khẩu.</li>
                  <li>Vô hiệu hóa các phiên đăng nhập hiện tại của tài khoản này.</li>
                  <li>
                    {a.mfa_enabled
                      ? 'Giữ nguyên thiết lập MFA — người dùng vẫn cần TOTP để đăng nhập.'
                      : 'KHÔNG bật MFA — bạn nên yêu cầu người dùng bật MFA sau khi đặt lại.'}
                  </li>
                  <li>Ghi nhận trong nhật ký kiểm toán dưới dạng <code className="font-mono">admin.password_reset_requested</code>.</li>
                </ul>
              </div>
            </div>

            {error && (
              <div className="bg-danger-50 border border-danger-100 rounded-xl px-3 py-2 text-small text-danger-700">
                {error}
              </div>
            )}

            <div className="flex justify-end gap-2 pt-2">
              <Button variant="outline" onClick={() => router.push(`/platform/admins/${id}`)}>
                Hủy
              </Button>
              <Button
                loading={resetMut.isPending}
                onClick={() => { setError(''); resetMut.mutate(); }}
              >
                <KeyRound className="w-4 h-4" />
                Gửi email đặt lại mật khẩu
              </Button>
            </div>
          </CardContent>
        </Card>
      )}
    </div>
  );
}
