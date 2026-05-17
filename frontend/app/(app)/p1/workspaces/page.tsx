'use client';

/**
 * /p1/workspaces — list enterprise workspaces (F-008).
 *
 * Canonical example of the "graduated" P1 page pattern:
 *   - Renders ONLY the page content (the shell comes from
 *     `app/(app)/p1/layout.tsx`, which wraps every /p1/* page in <AppShell>)
 *   - Strict TS, no `@ts-nocheck`, no internal `activeRoute` state
 *   - Reads from `workspaceApi.list()` (real backend at
 *     `GET /api/v1/platform/workspaces`); maps RFC 7807 to ErrorBanner
 *   - Client-side filter (search/status/plan); server cursor when scope grows
 *
 * The other 20 /p1/* pages still render their template-as-default-export
 * shim — replace each one with a file shaped like this when you wire its
 * backend. See `frontend/MIGRATION_REPORT_P1.md` for the catalog.
 */

import { useEffect, useMemo, useState } from 'react';
import Link from 'next/link';
import { Plus, Search, RefreshCw, Eye, Edit2, Ban } from 'lucide-react';

import {
  Button, Badge, Input, ErrorBanner,
  type ProblemDetails,
} from '@/components/p1/foundation';
import { PageHeader } from '@/components/p1/shell';
import { useAuth } from '@/lib/auth-store';
import { workspaceApi, type Workspace, type WsStatus } from '@/lib/api/platform';

type StatusFilter = 'all' | WsStatus;
type PlanFilter   = 'all' | string;

function statusBadgeVariant(s: WsStatus): 'operational' | 'warning' | 'degraded' {
  if (s === 'active')    return 'operational';
  if (s === 'suspended') return 'warning';
  return 'degraded';
}

function statusLabel(s: WsStatus): string {
  if (s === 'active')    return 'Đang hoạt động';
  if (s === 'suspended') return 'Tạm ngưng';
  return 'Ngừng hoạt động';
}

function planLabel(code: string): string {
  switch (code.toUpperCase()) {
    case 'PILOT':       return 'Pilot';
    case 'ENT_BASIC':   return 'Basic';
    case 'ENT_MID':     return 'Mid';
    case 'ENT_MAX':     return 'Max';
    case 'ENT_ROI':     return 'ROI Share';
    default:            return code;
  }
}

function formatDateVi(iso: string): string {
  try {
    return new Intl.DateTimeFormat('vi-VN', {
      day: '2-digit', month: '2-digit', year: 'numeric',
    }).format(new Date(iso));
  } catch {
    return iso;
  }
}

export default function WorkspacesListPage() {
  const canCreate = useAuth((s) => s.canSee(['SUPER_ADMIN']));

  const [data,    setData]    = useState<Workspace[]>([]);
  const [loading, setLoading] = useState(true);
  const [error,   setError]   = useState<ProblemDetails | null>(null);
  const [search,  setSearch]  = useState('');
  const [status,  setStatus]  = useState<StatusFilter>('all');
  const [plan,    setPlan]    = useState<PlanFilter>('all');

  async function load() {
    setLoading(true);
    setError(null);
    try {
      const page = await workspaceApi.list(null, 100);
      setData(page.data);
    } catch (err) {
      setError(err as ProblemDetails);
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => { void load(); }, []);

  const planOptions = useMemo<string[]>(
    () => Array.from(new Set(data.map((w) => w.plan_code))).sort(),
    [data],
  );

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return data.filter((w) => {
      const matchesSearch =
        !q ||
        w.name.toLowerCase().includes(q) ||
        w.workspace_id.toLowerCase().includes(q);
      const matchesStatus = status === 'all' || w.status === status;
      const matchesPlan   = plan === 'all'   || w.plan_code === plan;
      return matchesSearch && matchesStatus && matchesPlan;
    });
  }, [data, search, status, plan]);

  return (
    <>
      <PageHeader
        title="Workspaces"
        description="Quản lý workspace của các enterprise đang dùng nền tảng."
        actions={
          <>
            <Button
              variant="secondary"
              size="sm"
              onClick={() => void load()}
              disabled={loading}
            >
              <RefreshCw className={`w-4 h-4 mr-1.5 ${loading ? 'animate-spin' : ''}`} />
              Làm mới
            </Button>
            {canCreate && (
              <Link href="/p1/workspaces/new">
                <Button variant="primary" size="sm">
                  <Plus className="w-4 h-4 mr-1.5" />
                  Tạo workspace mới
                </Button>
              </Link>
            )}
          </>
        }
      />

      <div className="px-6 lg:px-8 py-6 space-y-4">
        {error && <ErrorBanner problem={error} />}

        <div className="flex flex-col sm:flex-row gap-3">
          <div className="relative flex-1 max-w-md">
            <Search className="w-4 h-4 text-[var(--text-secondary)] absolute left-3 top-1/2 -translate-y-1/2" />
            <Input
              type="search"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Tìm theo tên hoặc workspace ID"
              className="pl-9"
              aria-label="Tìm workspace"
            />
          </div>
          <select
            value={status}
            onChange={(e) => setStatus(e.target.value as StatusFilter)}
            aria-label="Lọc theo trạng thái"
            className="h-10 rounded-md-custom border border-[var(--border-color)] bg-[var(--bg-card)] px-3 text-sm text-[var(--text-primary)] focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30"
          >
            <option value="all">Mọi trạng thái</option>
            <option value="active">Đang hoạt động</option>
            <option value="suspended">Tạm ngưng</option>
            <option value="inactive">Ngừng hoạt động</option>
          </select>
          <select
            value={plan}
            onChange={(e) => setPlan(e.target.value)}
            aria-label="Lọc theo gói cước"
            className="h-10 rounded-md-custom border border-[var(--border-color)] bg-[var(--bg-card)] px-3 text-sm text-[var(--text-primary)] focus:outline-none focus:ring-2 focus:ring-[var(--primary-gold)]/30"
          >
            <option value="all">Mọi gói cước</option>
            {planOptions.map((code) => (
              <option key={code} value={code}>{planLabel(code)}</option>
            ))}
          </select>
        </div>

        <div className="rounded-md-custom border border-[var(--border-color)] bg-[var(--bg-card)] overflow-hidden shadow-soft-sm">
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead className="bg-[var(--bg-app)]/60 text-[var(--text-secondary)]">
                <tr>
                  <th className="text-left font-medium px-4 py-2.5">Workspace</th>
                  <th className="text-left font-medium px-4 py-2.5">Ngành</th>
                  <th className="text-left font-medium px-4 py-2.5">Gói cước</th>
                  <th className="text-left font-medium px-4 py-2.5">Trạng thái</th>
                  <th className="text-left font-medium px-4 py-2.5">Tạo lúc</th>
                  <th className="text-right font-medium px-4 py-2.5 w-24">Hành động</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--border-color)]/60">
                {loading && (
                  <tr>
                    <td colSpan={6} className="px-4 py-10 text-center text-[var(--text-secondary)]">
                      Đang tải workspace…
                    </td>
                  </tr>
                )}

                {!loading && filtered.length === 0 && !error && (
                  <tr>
                    <td colSpan={6} className="px-4 py-10 text-center text-[var(--text-secondary)]">
                      {data.length === 0
                        ? 'Chưa có workspace nào.'
                        : 'Không có workspace nào khớp bộ lọc hiện tại.'}
                    </td>
                  </tr>
                )}

                {!loading && filtered.map((ws) => (
                  <tr key={ws.workspace_id} className="hover:bg-[var(--bg-app)]/40 transition-colors">
                    <td className="px-4 py-3">
                      <div className="font-medium text-[var(--text-primary)]">{ws.name}</div>
                      <div className="text-xs text-[var(--text-secondary)] font-mono">{ws.workspace_id}</div>
                    </td>
                    <td className="px-4 py-3 text-[var(--text-secondary)]">{ws.industry || '—'}</td>
                    <td className="px-4 py-3">
                      <Badge variant="current">{planLabel(ws.plan_code)}</Badge>
                    </td>
                    <td className="px-4 py-3">
                      <Badge variant={statusBadgeVariant(ws.status)}>{statusLabel(ws.status)}</Badge>
                    </td>
                    <td className="px-4 py-3 text-[var(--text-secondary)]">{formatDateVi(ws.created_at)}</td>
                    <td className="px-4 py-3">
                      <div className="flex items-center justify-end gap-1">
                        <Link
                          href={`/p1/workspaces/overview?id=${encodeURIComponent(ws.workspace_id)}`}
                          className="p-1.5 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-app)] rounded-md-custom transition-colors"
                          aria-label="Xem chi tiết"
                        >
                          <Eye className="w-4 h-4" />
                        </Link>
                        {canCreate && (
                          <Link
                            href={`/p1/workspaces/edit?id=${encodeURIComponent(ws.workspace_id)}`}
                            className="p-1.5 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-app)] rounded-md-custom transition-colors"
                            aria-label="Chỉnh sửa"
                          >
                            <Edit2 className="w-4 h-4" />
                          </Link>
                        )}
                        {canCreate && ws.status === 'active' && (
                          <button
                            type="button"
                            className="p-1.5 text-[var(--text-secondary)] hover:text-[var(--state-warning)] hover:bg-[var(--bg-app)] rounded-md-custom transition-colors"
                            aria-label="Tạm ngưng"
                            title="Tạm ngưng workspace"
                          >
                            <Ban className="w-4 h-4" />
                          </button>
                        )}
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          {!loading && data.length > 0 && (
            <div className="px-4 py-2 border-t border-[var(--border-color)]/60 text-xs text-[var(--text-secondary)] bg-[var(--bg-app)]/40">
              Hiển thị <strong className="text-[var(--text-primary)]">{filtered.length}</strong> / <strong className="text-[var(--text-primary)]">{data.length}</strong> workspace
            </div>
          )}
        </div>
      </div>
    </>
  );
}
