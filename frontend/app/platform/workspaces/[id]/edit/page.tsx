'use client';

import { use, useEffect, useState } from 'react';
import { useRouter } from 'next/navigation';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Save, Trash2, AlertTriangle } from 'lucide-react';
import { workspaceApi, type WsStatus } from '@/lib/api/platform';
import { Card, CardContent } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { Button } from '@/components/ui/button';
import { Input, Label } from '@/components/ui/input';
import { Select } from '@/components/ui/select';
import { Modal } from '@/components/ui/modal';

const STATUS_OPTIONS: Array<{ value: WsStatus; label: string }> = [
  { value: 'active',    label: 'Đang hoạt động' },
  { value: 'inactive',  label: 'Đã tắt' },
  { value: 'suspended', label: 'Đã đình chỉ' },
];

export default function WorkspaceEditPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = use(params);
  const router = useRouter();
  const qc = useQueryClient();

  const { data, isLoading, isError } = useQuery({
    queryKey: ['platform-workspace', id],
    queryFn:  () => workspaceApi.get(id),
    retry: false,
  });

  const [name, setName]         = useState('');
  const [planCode, setPlanCode] = useState('');
  const [status, setStatus]     = useState<WsStatus>('active');
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [error, setError] = useState('');

  // Hydrate form when initial data loads.
  useEffect(() => {
    if (data?.data) {
      setName(data.data.name);
      setPlanCode(data.data.plan_code);
      setStatus(data.data.status);
    }
  }, [data]);

  const updateMut = useMutation({
    mutationFn: () =>
      workspaceApi.update(id, { name, plan_code: planCode, status }),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['platform-workspace', id] });
      qc.invalidateQueries({ queryKey: ['platform-workspaces'] });
      router.push(`/platform/workspaces/${id}`);
    },
    onError: (e: any) => setError(e?.message ?? 'Cập nhật thất bại.'),
  });

  const deleteMut = useMutation({
    mutationFn: () => workspaceApi.softDelete(id),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['platform-workspaces'] });
      router.push('/platform/workspaces');
    },
  });

  if (isLoading) {
    return <Skeleton className="h-96" />;
  }
  if (isError || !data) {
    return (
      <Card className="border-danger-100 bg-danger-50/30">
        <CardContent className="pt-6 text-small text-danger-700">
          Không thể tải workspace để chỉnh sửa.
        </CardContent>
      </Card>
    );
  }

  return (
    <div className="space-y-6 max-w-2xl">
      <Card>
        <CardContent className="pt-6 space-y-5">
          <h2 className="text-h3 font-serif text-[#2F2F2F]">Thông tin chung</h2>

          <div className="space-y-1.5">
            <Label htmlFor="ws-name">Tên workspace</Label>
            <Input
              id="ws-name"
              value={name}
              onChange={(e) => setName(e.target.value)}
              minLength={2}
              maxLength={200}
              required
            />
          </div>

          <div className="space-y-1.5">
            <Label htmlFor="ws-plan">Mã gói</Label>
            <Input
              id="ws-plan"
              value={planCode}
              onChange={(e) => setPlanCode(e.target.value.toUpperCase())}
              pattern="^[A-Za-z0-9_-]{2,20}$"
              maxLength={20}
              required
            />
            <p className="text-tiny text-[#B0A698]">
              2–20 ký tự chữ/số, gạch dưới hoặc gạch ngang. Ví dụ: TRIAL, STARTER, BUSINESS, ENTERPRISE.
            </p>
          </div>

          <div className="space-y-1.5">
            <Label htmlFor="ws-status">Trạng thái</Label>
            <Select
              id="ws-status"
              value={status}
              onChange={(e) => setStatus(e.target.value as WsStatus)}
            >
              {STATUS_OPTIONS.map((s) => (
                <option key={s.value} value={s.value}>{s.label}</option>
              ))}
            </Select>
          </div>

          {error && (
            <div className="bg-danger-50 border border-danger-100 rounded-xl px-3 py-2 text-small text-danger-700">
              {error}
            </div>
          )}

          <div className="flex justify-end gap-2 pt-2">
            <Button
              variant="outline"
              onClick={() => router.push(`/platform/workspaces/${id}`)}
              type="button"
            >
              Hủy
            </Button>
            <Button
              loading={updateMut.isPending}
              onClick={() => { setError(''); updateMut.mutate(); }}
            >
              <Save className="w-4 h-4" />
              Lưu thay đổi
            </Button>
          </div>
        </CardContent>
      </Card>

      <Card className="border-danger-100">
        <CardContent className="pt-6 space-y-3">
          <h2 className="text-h3 font-serif text-danger-700 flex items-center gap-2">
            <AlertTriangle className="w-5 h-5" />
            Vùng nguy hiểm
          </h2>
          <p className="text-small text-[#8C8173]">
            Xóa mềm workspace sẽ chuyển trạng thái sang <strong>inactive</strong>.
            Không xóa dữ liệu — có thể khôi phục bằng cách cập nhật lại trạng thái.
          </p>
          <div>
            <Button variant="destructive" onClick={() => setConfirmDelete(true)}>
              <Trash2 className="w-4 h-4" />
              Xóa mềm workspace
            </Button>
          </div>
        </CardContent>
      </Card>

      <Modal
        open={confirmDelete}
        onClose={() => setConfirmDelete(false)}
        title="Xác nhận xóa mềm"
        description={`Workspace "${data.data.name}" sẽ chuyển sang trạng thái Đã tắt. Người dùng sẽ không truy cập được cho đến khi kích hoạt lại.`}
        size="sm"
        footer={
          <>
            <Button variant="outline" onClick={() => setConfirmDelete(false)}>
              Hủy
            </Button>
            <Button
              variant="destructive"
              loading={deleteMut.isPending}
              onClick={() => deleteMut.mutate()}
            >
              Xóa mềm
            </Button>
          </>
        }
      />
    </div>
  );
}
