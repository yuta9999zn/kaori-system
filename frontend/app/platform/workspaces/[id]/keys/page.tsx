'use client';

import { use, useState } from 'react';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  KeyRound,
  Plus,
  Trash2,
  Copy,
  Check,
  AlertTriangle,
  ShieldCheck,
} from 'lucide-react';
import {
  workspaceKeyApi,
  type WorkspaceKey,
  type KeyStatus,
} from '@/lib/api/platform';
import { DataTable, type Column } from '@/components/ui/data-table';
import { Card, CardContent } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { Button } from '@/components/ui/button';
import { Badge, type BadgeTone } from '@/components/ui/badge';
import { Input, Label } from '@/components/ui/input';
import { Modal } from '@/components/ui/modal';
import { fmtDateTime } from '@/lib/format';

const STATUS_TONE: Record<KeyStatus, BadgeTone> = {
  active:  'success',
  revoked: 'neutral',
};
const STATUS_LABEL: Record<KeyStatus, string> = {
  active:  'Đang hoạt động',
  revoked: 'Đã thu hồi',
};

function maskKey(keyId: string) {
  // Display-only — backend never returns raw key on list. We hint at the
  // first/last 4 chars of the UUID just so admins can disambiguate rows.
  if (keyId.length <= 8) return keyId;
  return `${keyId.slice(0, 4)}…${keyId.slice(-4)}`;
}

export default function WorkspaceKeysPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = use(params);
  const qc = useQueryClient();

  const { data, isLoading, isError, error } = useQuery({
    queryKey: ['workspace-keys', id],
    queryFn:  () => workspaceKeyApi.list(id),
    retry: false,
  });

  // ----- Create -----
  const [createOpen, setCreateOpen]     = useState(false);
  const [createLabel, setCreateLabel]   = useState('');
  const [createError, setCreateError]   = useState('');
  const [revealedKey, setRevealedKey]   = useState<string | null>(null);
  const [copied, setCopied]             = useState(false);

  const createMut = useMutation({
    mutationFn: () =>
      workspaceKeyApi.create(id, { label: createLabel.trim() || undefined }),
    onSuccess: (res) => {
      qc.invalidateQueries({ queryKey: ['workspace-keys', id] });
      setRevealedKey(res.data.raw_key);
      setCreateLabel('');
      setCreateError('');
    },
    onError: (e: any) =>
      setCreateError(e?.message ?? 'Không thể tạo khoá.'),
  });

  // ----- Revoke -----
  const [revokeTarget, setRevokeTarget] = useState<WorkspaceKey | null>(null);
  const revokeMut = useMutation({
    mutationFn: (keyId: string) => workspaceKeyApi.revoke(id, keyId),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['workspace-keys', id] });
      setRevokeTarget(null);
    },
  });

  const handleCopy = async () => {
    if (!revealedKey) return;
    try {
      await navigator.clipboard.writeText(revealedKey);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch {
      // Some browsers block clipboard API outside a user gesture; the
      // <input readOnly> below still lets the user copy manually.
    }
  };

  const closeCreateFlow = () => {
    setCreateOpen(false);
    setRevealedKey(null);
    setCopied(false);
    setCreateLabel('');
    setCreateError('');
  };

  const COLUMNS: Column<WorkspaceKey>[] = [
    {
      key: 'label',
      header: 'Khoá',
      render: (k) => (
        <div className="flex items-center gap-2.5 min-w-0">
          <div className="w-8 h-8 rounded-full bg-brand-50 text-brand-700 flex items-center justify-center shrink-0">
            <KeyRound className="w-4 h-4" strokeWidth={1.5} />
          </div>
          <div className="min-w-0">
            <p className="text-body-strong text-[#2E2A24] truncate">
              {k.label || 'Không có nhãn'}
            </p>
            <p className="text-tiny text-[#A89F90] font-mono truncate">
              {maskKey(k.key_id)}
            </p>
          </div>
        </div>
      ),
    },
    {
      key: 'status',
      header: 'Trạng thái',
      render: (k) => (
        <Badge tone={STATUS_TONE[k.status] ?? 'neutral'}>
          {STATUS_LABEL[k.status] ?? k.status}
        </Badge>
      ),
    },
    {
      key: 'created_at',
      header: 'Tạo lúc',
      render: (k) => (
        <span className="text-small text-[#7A7266] tabular-nums">
          {fmtDateTime(k.created_at)}
        </span>
      ),
    },
    {
      key: 'revoked_at',
      header: 'Thu hồi lúc',
      render: (k) => (
        <span className="text-tiny text-[#A89F90] tabular-nums">
          {k.revoked_at ? fmtDateTime(k.revoked_at) : '—'}
        </span>
      ),
    },
    {
      key: 'key_id',
      header: '',
      className: 'text-right',
      render: (k) =>
        k.status === 'active' ? (
          <Button
            size="sm"
            variant="ghost"
            onClick={() => setRevokeTarget(k)}
            className="text-danger-600 hover:bg-danger-50"
          >
            <Trash2 className="w-3.5 h-3.5" />
          </Button>
        ) : (
          <span className="text-tiny text-[#A89F90]">—</span>
        ),
    },
  ];

  const keys = data?.data ?? [];
  const activeCount = keys.filter((k) => k.status === 'active').length;

  return (
    <div className="space-y-5">
      <div className="flex items-center justify-between gap-3">
        <p className="text-small text-[#7A7266]">
          {keys.length > 0 ? (
            <>
              <strong>{activeCount}</strong> khoá đang hoạt động trên tổng số{' '}
              <strong>{keys.length}</strong>
            </>
          ) : (
            'Khoá API dùng để kích hoạt workspace và xác thực tích hợp.'
          )}
        </p>
        <Button onClick={() => setCreateOpen(true)}>
          <Plus className="w-4 h-4" />
          Tạo khoá mới
        </Button>
      </div>

      {isLoading && (
        <div className="space-y-3">
          {Array.from({ length: 3 }).map((_, i) => <Skeleton key={i} className="h-14" />)}
        </div>
      )}

      {isError && (
        <Card className="border-warning-100 bg-warning-50/30">
          <CardContent className="pt-6 text-small text-warning-700">
            Không thể tải danh sách khoá API. Vui lòng thử lại sau.
            {process.env.NODE_ENV !== 'production' && (
              <p className="mt-1 text-tiny opacity-80">{(error as any)?.message}</p>
            )}
          </CardContent>
        </Card>
      )}

      {!isLoading && !isError && (
        <DataTable<WorkspaceKey>
          columns={COLUMNS}
          rows={keys}
          emptyMessage="Chưa có khoá API nào trong workspace này."
        />
      )}

      {/* ── Create / reveal modal ─────────────────────────────────────────── */}
      <Modal
        open={createOpen}
        onClose={closeCreateFlow}
        title={revealedKey ? 'Khoá đã được tạo' : 'Tạo khoá API mới'}
        description={
          revealedKey
            ? 'Sao chép khoá ngay — sau khi đóng cửa sổ, khoá sẽ không thể hiển thị lại.'
            : 'Khoá sẽ chỉ hiển thị một lần duy nhất sau khi tạo.'
        }
        footer={
          revealedKey ? (
            <Button onClick={closeCreateFlow}>
              <Check className="w-4 h-4" />
              Tôi đã sao chép
            </Button>
          ) : (
            <>
              <Button variant="outline" onClick={closeCreateFlow}>
                Hủy
              </Button>
              <Button
                loading={createMut.isPending}
                onClick={() => { setCreateError(''); createMut.mutate(); }}
              >
                <Plus className="w-4 h-4" />
                Tạo khoá
              </Button>
            </>
          )
        }
      >
        {revealedKey ? (
          <div className="space-y-4">
            <div className="flex items-start gap-2 text-tiny text-warning-700 bg-warning-50/60 border border-warning-100 rounded-xl px-3 py-2">
              <AlertTriangle className="w-4 h-4 shrink-0 mt-0.5" />
              <span>
                Đây là lần duy nhất khoá hiển thị đầy đủ. Hãy lưu vào kho mật khẩu hoặc biến môi trường ngay bây giờ.
              </span>
            </div>
            <div className="space-y-1.5">
              <Label htmlFor="reveal-key">Khoá API</Label>
              <div className="flex gap-2">
                <Input
                  id="reveal-key"
                  readOnly
                  value={revealedKey}
                  className="font-mono text-small"
                  onFocus={(e) => e.currentTarget.select()}
                />
                <Button variant="outline" onClick={handleCopy}>
                  {copied ? (
                    <>
                      <Check className="w-4 h-4" />
                      Đã sao
                    </>
                  ) : (
                    <>
                      <Copy className="w-4 h-4" />
                      Sao chép
                    </>
                  )}
                </Button>
              </div>
            </div>
          </div>
        ) : (
          <div className="space-y-4">
            <div className="space-y-1.5">
              <Label htmlFor="key-label">Nhãn (không bắt buộc)</Label>
              <Input
                id="key-label"
                placeholder="ví dụ: ci-runner, stg-deploy"
                maxLength={100}
                value={createLabel}
                onChange={(e) => setCreateLabel(e.target.value)}
              />
              <p className="text-tiny text-[#A89F90]">
                Tối đa 100 ký tự. Chỉ phục vụ mục đích nhận diện.
              </p>
            </div>

            <div className="flex items-start gap-2 text-tiny text-[#7A7266] bg-info-50/50 border border-info-100 rounded-xl px-3 py-2">
              <ShieldCheck className="w-4 h-4 text-info-600 shrink-0 mt-0.5" />
              <span>
                Khoá được sinh ngẫu nhiên 160-bit (định dạng <code className="font-mono">KAORI-XXXXXXXX-…</code>) và chỉ lưu hash SHA-256 trên máy chủ.
              </span>
            </div>

            {createError && (
              <div className="bg-danger-50 border border-danger-100 rounded-xl px-3 py-2">
                <p className="text-danger-700 text-small">{createError}</p>
              </div>
            )}
          </div>
        )}
      </Modal>

      {/* ── Revoke confirm modal ──────────────────────────────────────────── */}
      <Modal
        open={!!revokeTarget}
        onClose={() => setRevokeTarget(null)}
        title="Thu hồi khoá API"
        description={
          revokeTarget
            ? `Thu hồi "${revokeTarget.label || 'khoá không nhãn'}"? Mọi tích hợp đang dùng khoá này sẽ ngừng hoạt động ngay lập tức.`
            : ''
        }
        size="sm"
        footer={
          <>
            <Button variant="outline" onClick={() => setRevokeTarget(null)}>
              Hủy
            </Button>
            <Button
              variant="destructive"
              loading={revokeMut.isPending}
              onClick={() => revokeTarget && revokeMut.mutate(revokeTarget.key_id)}
            >
              <Trash2 className="w-4 h-4" />
              Thu hồi
            </Button>
          </>
        }
      />
    </div>
  );
}
