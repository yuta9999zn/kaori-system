'use client';

import { useState } from 'react';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  Monitor,
  Smartphone,
  Trash2,
  Globe,
  AlertTriangle,
  ShieldAlert,
  CheckCircle2,
} from 'lucide-react';
import {
  platformSecurityApi,
  type AdminSession,
} from '@/lib/api/platform';
import { Card, CardContent } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Modal } from '@/components/ui/modal';
import { fmtDateTime } from '@/lib/format';

function deviceIcon(label: string | null) {
  const l = (label ?? '').toLowerCase();
  if (l.includes('iphone') || l.includes('android') || l.includes('ios')) {
    return <Smartphone className="w-4 h-4" />;
  }
  return <Monitor className="w-4 h-4" />;
}

export default function PlatformSessionsPage() {
  const qc = useQueryClient();
  const { data, isLoading, isError, error } = useQuery({
    queryKey: ['platform-sessions'],
    queryFn:  () => platformSecurityApi.listSessions(),
    retry: false,
  });

  const [revokeTarget, setRevokeTarget] = useState<AdminSession | null>(null);
  const [postRevokeMessage, setPostRevokeMessage] = useState<string | null>(null);
  const [revokeAllOpen, setRevokeAllOpen] = useState(false);
  const [revokeAllSuccess, setRevokeAllSuccess] = useState<string | null>(null);
  const [revokeAllError, setRevokeAllError] = useState<string | null>(null);

  const revokeMut = useMutation({
    mutationFn: (sessionId: string) => platformSecurityApi.revokeSession(sessionId),
    onSuccess: (res) => {
      qc.invalidateQueries({ queryKey: ['platform-sessions'] });
      setRevokeTarget(null);
      if (res.meta.signed_out) {
        setPostRevokeMessage(
          'Bạn vừa thu hồi phiên hiện tại. Có thể cần đăng nhập lại sau khi token hết hạn.',
        );
      } else {
        setPostRevokeMessage(null);
      }
    },
  });

  const revokeAllMut = useMutation({
    mutationFn: () => platformSecurityApi.revokeOtherSessions(),
    onSuccess: (res) => {
      qc.invalidateQueries({ queryKey: ['platform-sessions'] });
      setRevokeAllOpen(false);
      setRevokeAllError(null);
      setRevokeAllSuccess(
        res.data.revoked_count > 0
          ? `Đã thu hồi ${res.data.revoked_count} phiên khác. Phiên hiện tại của bạn vẫn hoạt động.`
          : 'Không có phiên nào khác để thu hồi.',
      );
    },
    onError: (e: any) => {
      setRevokeAllError(e?.detail ?? e?.message ?? 'Không thể thu hồi các phiên khác.');
    },
  });

  const sessions = data?.data ?? [];
  const otherCount = sessions.filter((s) => !s.is_current).length;

  return (
    <div className="space-y-5">
      <div className="flex items-center justify-between gap-3 flex-wrap">
        <p className="text-small text-[#8C8173]">
          {sessions.length > 0 ? (
            <>
              <strong>{sessions.length}</strong> phiên đang hoạt động
            </>
          ) : (
            'Mọi thiết bị bạn đang đăng nhập sẽ xuất hiện ở đây.'
          )}
        </p>
        {otherCount > 0 && (
          <Button
            variant="outline"
            size="sm"
            onClick={() => { setRevokeAllError(null); setRevokeAllOpen(true); }}
          >
            <ShieldAlert className="w-3.5 h-3.5" />
            Thu hồi tất cả phiên khác ({otherCount})
          </Button>
        )}
      </div>

      {revokeAllSuccess && (
        <div className="flex items-start gap-2 text-tiny text-success-700 bg-success-50 border border-success-100 rounded-xl px-3 py-2">
          <CheckCircle2 className="w-4 h-4 shrink-0 mt-0.5" />
          <span>{revokeAllSuccess}</span>
        </div>
      )}

      {postRevokeMessage && (
        <div className="flex items-start gap-2 text-tiny text-warning-700 bg-warning-50/60 border border-warning-100 rounded-xl px-3 py-2">
          <AlertTriangle className="w-4 h-4 shrink-0 mt-0.5" />
          <span>{postRevokeMessage}</span>
        </div>
      )}

      {isLoading && (
        <div className="space-y-3">
          {Array.from({ length: 2 }).map((_, i) => <Skeleton key={i} className="h-20" />)}
        </div>
      )}

      {isError && (
        <Card className="border-warning-100 bg-warning-50/30">
          <CardContent className="pt-6 text-small text-warning-700">
            Không thể tải danh sách phiên đăng nhập.
            {process.env.NODE_ENV !== 'production' && (
              <p className="mt-1 text-tiny opacity-80">{(error as any)?.message}</p>
            )}
          </CardContent>
        </Card>
      )}

      {!isLoading && !isError && sessions.length === 0 && (
        <Card>
          <CardContent className="pt-6 text-small text-[#8C8173]">
            Chưa có phiên hoạt động nào được ghi nhận.
          </CardContent>
        </Card>
      )}

      <div className="space-y-3">
        {sessions.map((s) => (
          <Card key={s.session_id} className={s.is_current ? 'border-brand-200 bg-brand-50/30' : ''}>
            <CardContent className="pt-5 flex items-start gap-4">
              <div className="w-10 h-10 rounded-xl bg-muted/60 text-[#8C8173] flex items-center justify-center shrink-0">
                {deviceIcon(s.device_label)}
              </div>
              <div className="flex-1 min-w-0">
                <div className="flex items-center gap-2 flex-wrap">
                  <p className="text-body-strong text-[#2F2F2F]">
                    {s.device_label || 'Thiết bị không xác định'}
                  </p>
                  {s.is_current && <Badge tone="brand">Phiên hiện tại</Badge>}
                </div>
                <div className="text-tiny text-[#8C8173] mt-1 space-y-0.5">
                  <div className="flex items-center gap-1.5">
                    <Globe className="w-3 h-3" />
                    <span className="font-mono">{s.ip_address ?? '—'}</span>
                  </div>
                  <p className="font-mono opacity-70 truncate">{s.user_agent ?? '—'}</p>
                  <p>
                    Hoạt động lần cuối <strong>{fmtDateTime(s.last_active_at)}</strong>
                    <span className="opacity-60"> · Bắt đầu {fmtDateTime(s.created_at)}</span>
                  </p>
                </div>
              </div>
              <Button
                variant="ghost"
                size="sm"
                onClick={() => setRevokeTarget(s)}
                className="text-danger-600 hover:bg-danger-50"
              >
                <Trash2 className="w-3.5 h-3.5" />
                Thu hồi
              </Button>
            </CardContent>
          </Card>
        ))}
      </div>

      <Modal
        open={revokeAllOpen}
        onClose={() => setRevokeAllOpen(false)}
        title="Thu hồi tất cả phiên khác?"
        description={
          `Sẽ đăng xuất ${otherCount} thiết bị khác đang dùng tài khoản này. `
          + 'Phiên hiện tại của bạn sẽ vẫn hoạt động bình thường.'
        }
        size="sm"
        footer={
          <>
            <Button variant="outline" onClick={() => setRevokeAllOpen(false)}>
              Hủy
            </Button>
            <Button
              variant="destructive"
              loading={revokeAllMut.isPending}
              onClick={() => revokeAllMut.mutate()}
            >
              <ShieldAlert className="w-4 h-4" />
              Thu hồi tất cả ({otherCount})
            </Button>
          </>
        }
      >
        {revokeAllError && (
          <div className="flex items-start gap-2 text-tiny text-danger-700 bg-danger-50 border border-danger-100 rounded-xl px-3 py-2">
            <AlertTriangle className="w-4 h-4 shrink-0 mt-0.5" />
            <span>{revokeAllError}</span>
          </div>
        )}
      </Modal>

      <Modal
        open={!!revokeTarget}
        onClose={() => setRevokeTarget(null)}
        title={revokeTarget?.is_current ? 'Đăng xuất khỏi thiết bị này?' : 'Thu hồi phiên'}
        description={
          revokeTarget?.is_current
            ? 'Đây là phiên bạn đang dùng. Sau khi thu hồi, token sẽ hết hạn và bạn cần đăng nhập lại.'
            : revokeTarget
              ? `Thu hồi phiên trên ${revokeTarget.device_label || 'thiết bị này'}? Người dùng sẽ bị đăng xuất ngay.`
              : ''
        }
        size="sm"
        footer={
          <>
            <Button variant="outline" onClick={() => setRevokeTarget(null)}>Hủy</Button>
            <Button
              variant="destructive"
              loading={revokeMut.isPending}
              onClick={() => revokeTarget && revokeMut.mutate(revokeTarget.session_id)}
            >
              <Trash2 className="w-4 h-4" />
              Thu hồi phiên
            </Button>
          </>
        }
      />
    </div>
  );
}
