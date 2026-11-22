'use client';

// ============================================================================
// /settings/ai — Cài đặt AI (L6 của spec 2026-09-03)
// ----------------------------------------------------------------------------
// Màn duy nhất trả lời ba câu khách hay hỏi nhất về AI:
//   1. Tôi đang dùng AI nào?          → khối Động cơ
//   2. Dữ liệu của tôi đi đâu?        → dải cảnh báo + khối Thử một câu
//   3. Tôi trả bao nhiêu tiền?        → khối Ngân sách
//
// Nguyên tắc: màn hình KHÔNG tự suy ra trạng thái từ lựa chọn của khách.
// BE trả `effective_local` + lý do, và khối "Thử một câu" gọi thật rồi đọc
// `model_used` của chính lần gọi đó. Chọn Claude mà thiếu consent hoặc
// thiếu khoá thì màn hình nói thẳng là vẫn đang chạy Qwen — đây chính là
// loại bug "API xanh mà tính năng không chạy" mà nếp làm việc của dự án
// yêu cầu phải lộ ra chứ không che.
// ============================================================================

import React, { useState } from 'react';
import Link from 'next/link';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  Bot, Cloud, ShieldCheck, KeyRound, Gauge, FlaskConical,
  AlertTriangle, Check, Loader2, Trash2, ExternalLink,
} from 'lucide-react';

import { api } from '@/lib/api';
import { cn } from '@/components/p2/foundation';
import { PageHeader } from '@/components/p2/shell';
import { useT } from '@/lib/i18n/provider';

// ─── Shapes (khớp routers/ai_preferences.py) ────────────────────────

type Engine = 'local' | 'anthropic' | 'openai';

interface KeyStatus {
  provider_key: string;
  display_name: string;
  has_key: boolean;
  label?: string | null;
  last4?: string | null;
  base_url?: string | null;
  base_url_override?: string | null;
}

interface ModelOption {
  model_id: string;
  provider: string;
  display_name: string;
  cost_per_1k_prompt?: string | null;
}

interface Preference {
  engine: Engine;
  model_analysis?: string | null;
  model_chat?: string | null;
  model_documents?: string | null;
  allow_chat_external: boolean;
  monthly_budget_cents?: number | null;
  consent_external_ai: boolean;
  effective_local: boolean;
  effective_local_reason?: string | null;
}

interface Spend {
  period_month: string;
  total_cost_usd: string;
  by_provider: Record<string, string>;
  monthly_budget_cents?: number | null;
}

interface PreferenceState {
  preference: Preference;
  keys: KeyStatus[];
  models: ModelOption[];
  spend: Spend;
}

interface Probe {
  model_used: string;
  method: string;
  latency_ms: number;
  disclosure?: Record<string, unknown> | null;
  completion_preview: string;
}

const ENGINE_PROVIDER: Record<Exclude<Engine, 'local'>, string> = {
  anthropic: 'anthropic',
  openai: 'openai',
};

// ─── Bits ────────────────────────────────────────────────────────────

function Section({
  icon: Icon, title, children,
}: {
  icon: React.ComponentType<{ className?: string }>;
  title: string;
  children: React.ReactNode;
}) {
  return (
    <section className="space-y-4">
      <h2 className="flex items-center gap-2 font-serif text-xl text-[var(--text-primary)]">
        <Icon className="w-5 h-5 text-[var(--primary-gold-dark)]" />
        {title}
      </h2>
      {children}
    </section>
  );
}

function Panel({ children, className }: { children: React.ReactNode; className?: string }) {
  return (
    <div className={cn(
      'rounded-lg border border-[var(--border-color)] bg-[var(--bg-card)] p-5',
      className,
    )}>
      {children}
    </div>
  );
}

function EngineCard({
  selected, disabled, onSelect, icon: Icon, name, note, tone,
}: {
  selected: boolean;
  disabled: boolean;
  onSelect: () => void;
  icon: React.ComponentType<{ className?: string }>;
  name: string;
  note: string;
  tone: 'local' | 'external';
}) {
  return (
    <button
      type="button"
      role="radio"
      aria-checked={selected}
      disabled={disabled}
      onClick={onSelect}
      className={cn(
        'text-left rounded-lg border p-4 transition w-full',
        selected
          ? 'border-[var(--primary-gold-dark)] bg-[var(--bg-card)] ring-1 ring-[var(--primary-gold-dark)]'
          : 'border-[var(--border-color)] bg-[var(--bg-card)] hover:border-[var(--primary-gold-dark)]',
        disabled && 'opacity-50 cursor-not-allowed',
      )}
    >
      <div className="flex items-center gap-2">
        <Icon className={cn(
          'w-4 h-4',
          tone === 'local' ? 'text-emerald-600' : 'text-[var(--primary-gold-dark)]',
        )} />
        <span className="font-medium text-[var(--text-primary)]">{name}</span>
        {selected && <Check className="w-4 h-4 ml-auto text-[var(--primary-gold-dark)]" />}
      </div>
      <p className="mt-2 text-sm text-[var(--text-secondary)]">{note}</p>
    </button>
  );
}

function KeyRow({
  status, disabled, onSave, onDelete, saving,
}: {
  status: KeyStatus;
  disabled: boolean;
  saving: boolean;
  onSave: (v: { api_key: string; label?: string; base_url_override?: string }) => void;
  onDelete: () => void;
}) {
  const t = useT();
  const [apiKey, setApiKey] = useState('');
  const [label, setLabel] = useState(status.label ?? '');
  const [baseUrl, setBaseUrl] = useState(status.base_url_override ?? '');

  return (
    <Panel>
      <div className="flex items-center justify-between gap-3 flex-wrap">
        <div className="flex items-center gap-2">
          <KeyRound className="w-4 h-4 text-[var(--text-secondary)]" />
          <span className="font-medium text-[var(--text-primary)]">{status.display_name}</span>
        </div>
        {status.has_key ? (
          <span className="text-sm text-emerald-700 flex items-center gap-1">
            <Check className="w-4 h-4" />
            {t('settingsAi.keys.saved')} ••••{status.last4 ?? '????'}
            {status.label ? ` · ${status.label}` : ''}
          </span>
        ) : (
          <span className="text-sm text-[var(--text-secondary)]">{t('settingsAi.keys.none')}</span>
        )}
      </div>

      <div className="mt-4 grid gap-3 sm:grid-cols-2">
        <input
          type="password"
          autoComplete="off"
          value={apiKey}
          disabled={disabled}
          onChange={(e) => setApiKey(e.target.value)}
          placeholder={t('settingsAi.keys.placeholder')}
          className="rounded-md border border-[var(--border-color)] bg-[var(--bg-page)] px-3 py-2 text-sm"
        />
        <input
          type="text"
          value={label}
          disabled={disabled}
          onChange={(e) => setLabel(e.target.value)}
          placeholder={t('settingsAi.keys.label')}
          className="rounded-md border border-[var(--border-color)] bg-[var(--bg-page)] px-3 py-2 text-sm"
        />
      </div>

      <div className="mt-3">
        <input
          type="text"
          value={baseUrl}
          disabled={disabled}
          onChange={(e) => setBaseUrl(e.target.value)}
          placeholder={t('settingsAi.keys.baseUrl')}
          className="w-full rounded-md border border-[var(--border-color)] bg-[var(--bg-page)] px-3 py-2 text-sm"
        />
        <p className="mt-1 text-xs text-[var(--text-secondary)]">
          {t('settingsAi.keys.baseUrlHint')}
        </p>
      </div>

      <div className="mt-4 flex items-center gap-3">
        <button
          type="button"
          disabled={disabled || saving || apiKey.trim().length < 8}
          onClick={() => onSave({
            api_key: apiKey.trim(),
            label: label.trim() || undefined,
            base_url_override: baseUrl.trim() || undefined,
          })}
          className="rounded-md bg-[var(--primary-gold-dark)] px-4 py-2 text-sm text-white disabled:opacity-40"
        >
          {saving
            ? <Loader2 className="w-4 h-4 animate-spin" />
            : status.has_key ? t('settingsAi.keys.replace') : t('settingsAi.keys.save')}
        </button>
        {status.has_key && (
          <button
            type="button"
            disabled={disabled || saving}
            onClick={onDelete}
            className="flex items-center gap-1 text-sm text-red-700 disabled:opacity-40"
          >
            <Trash2 className="w-4 h-4" />
            {t('settingsAi.keys.delete')}
          </button>
        )}
      </div>
    </Panel>
  );
}

function ModelSelect({
  label, value, options, disabled, onChange,
}: {
  label: string;
  value: string | null | undefined;
  options: ModelOption[];
  disabled: boolean;
  onChange: (v: string | null) => void;
}) {
  const t = useT();
  return (
    <label className="block">
      <span className="text-sm text-[var(--text-secondary)]">{label}</span>
      <select
        value={value ?? ''}
        disabled={disabled}
        onChange={(e) => onChange(e.target.value || null)}
        className="mt-1 w-full rounded-md border border-[var(--border-color)] bg-[var(--bg-page)] px-3 py-2 text-sm"
      >
        <option value="">{t('settingsAi.models.auto')}</option>
        {options.map((m) => (
          <option key={m.model_id} value={m.model_id}>{m.display_name}</option>
        ))}
      </select>
    </label>
  );
}

// ─── Screen ──────────────────────────────────────────────────────────

export default function SettingsAiPage() {
  const t = useT();
  const qc = useQueryClient();

  const { data, isLoading, isError } = useQuery<PreferenceState>({
    queryKey: ['ai-preferences'],
    queryFn: () => api<PreferenceState>('/api/v1/ai-preferences'),
    staleTime: 30_000,
  });

  // Bản nháp cục bộ: null = "chưa đụng vào", dùng giá trị từ server.
  const [draft, setDraft] = useState<Partial<Preference> | null>(null);
  const [probe, setProbe] = useState<Probe | null>(null);
  const [probeError, setProbeError] = useState(false);
  const [forbidden, setForbidden] = useState(false);

  const server = data?.preference;
  const current: Preference | undefined = server
    ? { ...server, ...(draft ?? {}) }
    : undefined;

  const invalidate = () => qc.invalidateQueries({ queryKey: ['ai-preferences'] });

  const savePref = useMutation({
    mutationFn: () => api('/api/v1/ai-preferences', {
      method: 'PUT',
      body: JSON.stringify({
        engine: current?.engine ?? 'local',
        // Động cơ local không nhận model vendor — BE từ chối 422, nên FE
        // dọn sạch trước khi gửi thay vì để khách gặp lỗi khó hiểu.
        model_analysis: current?.engine === 'local' ? null : current?.model_analysis ?? null,
        model_chat: current?.engine === 'local' ? null : current?.model_chat ?? null,
        model_documents: current?.engine === 'local' ? null : current?.model_documents ?? null,
        allow_chat_external: current?.allow_chat_external ?? false,
        monthly_budget_cents: current?.monthly_budget_cents ?? null,
      }),
    }),
    onSuccess: () => { setDraft(null); invalidate(); },
    onError: (e: any) => { if (e?.status === 403) setForbidden(true); },
  });

  const saveKey = useMutation({
    mutationFn: (v: { provider: string; body: Record<string, unknown> }) =>
      api(`/api/v1/ai-preferences/keys/${v.provider}`, {
        method: 'POST',
        body: JSON.stringify(v.body),
      }),
    onSuccess: invalidate,
    onError: (e: any) => { if (e?.status === 403) setForbidden(true); },
  });

  const deleteKey = useMutation({
    mutationFn: (provider: string) =>
      api(`/api/v1/ai-preferences/keys/${provider}`, { method: 'DELETE' }),
    onSuccess: invalidate,
    onError: (e: any) => { if (e?.status === 403) setForbidden(true); },
  });

  const runProbe = useMutation({
    mutationFn: () => api<Probe>('/api/v1/ai-preferences/test', { method: 'POST' }),
    onMutate: () => { setProbe(null); setProbeError(false); },
    onSuccess: (p) => setProbe(p),
    onError: () => setProbeError(true),
  });

  const setEngine = (engine: Engine) =>
    setDraft((d) => ({ ...(d ?? {}), engine }));

  // Hoist ra const: bên trong arrow của .filter TypeScript mất narrowing
  // của `current.engine`, nên so sánh trực tiếp provider đã tra sẵn.
  const engineProvider = current && current.engine !== 'local'
    ? ENGINE_PROVIDER[current.engine]
    : null;
  const modelsForEngine = engineProvider
    ? (data?.models ?? []).filter((m) => m.provider === engineProvider)
    : [];

  const dirty = draft !== null && Object.keys(draft).length > 0;

  return (
    <div className="pb-16">
      <PageHeader title={t('settingsAi.title')} description={t('settingsAi.subtitle')} />

      <div className="px-6 lg:px-8 py-6 space-y-8 max-w-4xl">
        {isLoading && (
          <div className="h-40 animate-pulse rounded-lg bg-[var(--bg-card)]" />
        )}
        {isError && (
          <Panel className="border-red-300">
            <p className="text-sm text-red-700">{t('settingsAi.loadError')}</p>
          </Panel>
        )}
        {forbidden && (
          <Panel className="border-amber-300 bg-amber-50">
            <p className="text-sm text-amber-900">{t('settingsAi.managerOnly')}</p>
          </Panel>
        )}

        {current && data && (
          <>
            {/* Sự thật đứng trên cấu hình: nếu thực tế vẫn chạy local thì
                nói ngay ở đầu màn, kèm lý do BE trả về. */}
            {current.effective_local && current.engine !== 'local' && (
              <Panel className="border-amber-300 bg-amber-50">
                <div className="flex items-start gap-2">
                  <AlertTriangle className="w-4 h-4 mt-0.5 text-amber-700 shrink-0" />
                  <div className="text-sm text-amber-900">
                    <p className="font-medium">{t('settingsAi.effectiveLocal.badge')}</p>
                    <p className="mt-1">{current.effective_local_reason}</p>
                    {!current.consent_external_ai && (
                      <Link href="/p2/settings"
                            className="mt-2 inline-flex items-center gap-1 underline">
                        {t('settingsAi.consent.link')}
                        <ExternalLink className="w-3 h-3" />
                      </Link>
                    )}
                  </div>
                </div>
              </Panel>
            )}

            {/* 1 — Động cơ */}
            <Section icon={Bot} title={t('settingsAi.engine.heading')}>
              <div role="radiogroup" className="grid gap-3 sm:grid-cols-3">
                <EngineCard
                  selected={current.engine === 'local'}
                  disabled={savePref.isPending}
                  onSelect={() => setEngine('local')}
                  icon={ShieldCheck}
                  tone="local"
                  name={t('settingsAi.engine.local.name')}
                  note={t('settingsAi.engine.local.note')}
                />
                <EngineCard
                  selected={current.engine === 'anthropic'}
                  disabled={savePref.isPending}
                  onSelect={() => setEngine('anthropic')}
                  icon={Cloud}
                  tone="external"
                  name={t('settingsAi.engine.anthropic.name')}
                  note={t('settingsAi.engine.external.note')}
                />
                <EngineCard
                  selected={current.engine === 'openai'}
                  disabled={savePref.isPending}
                  onSelect={() => setEngine('openai')}
                  icon={Cloud}
                  tone="external"
                  name={t('settingsAi.engine.openai.name')}
                  note={t('settingsAi.engine.external.note')}
                />
              </div>
              {current.engine !== 'local' && !current.consent_external_ai && (
                <p className="text-sm text-amber-800">{t('settingsAi.consent.required')}</p>
              )}
            </Section>

            {/* 2 — Khoá API */}
            <Section icon={KeyRound} title={t('settingsAi.keys.heading')}>
              <p className="text-sm text-[var(--text-secondary)]">{t('settingsAi.keys.note')}</p>
              <div className="space-y-3">
                {data.keys.map((k) => (
                  <KeyRow
                    key={k.provider_key}
                    status={k}
                    disabled={saveKey.isPending || deleteKey.isPending}
                    saving={saveKey.isPending || deleteKey.isPending}
                    onSave={(body) => saveKey.mutate({ provider: k.provider_key, body })}
                    onDelete={() => deleteKey.mutate(k.provider_key)}
                  />
                ))}
              </div>
            </Section>

            {/* 3 — Model theo việc */}
            <Section icon={Bot} title={t('settingsAi.models.heading')}>
              {current.engine === 'local' ? (
                <Panel>
                  <p className="text-sm text-[var(--text-secondary)]">
                    {t('settingsAi.models.localNote')}
                  </p>
                </Panel>
              ) : (
                <Panel className="space-y-4">
                  <div className="grid gap-4 sm:grid-cols-3">
                    <ModelSelect
                      label={t('settingsAi.models.analysis')}
                      value={current.model_analysis}
                      options={modelsForEngine}
                      disabled={savePref.isPending}
                      onChange={(v) => setDraft((d) => ({ ...(d ?? {}), model_analysis: v }))}
                    />
                    <ModelSelect
                      label={t('settingsAi.models.chat')}
                      value={current.model_chat}
                      options={modelsForEngine}
                      disabled={savePref.isPending}
                      onChange={(v) => setDraft((d) => ({ ...(d ?? {}), model_chat: v }))}
                    />
                    <ModelSelect
                      label={t('settingsAi.models.documents')}
                      value={current.model_documents}
                      options={modelsForEngine}
                      disabled={savePref.isPending}
                      onChange={(v) => setDraft((d) => ({ ...(d ?? {}), model_documents: v }))}
                    />
                  </div>
                  <label className="flex items-start gap-2 text-sm">
                    <input
                      type="checkbox"
                      checked={current.allow_chat_external}
                      disabled={savePref.isPending}
                      onChange={(e) =>
                        setDraft((d) => ({ ...(d ?? {}), allow_chat_external: e.target.checked }))}
                      className="mt-1"
                    />
                    <span>
                      <span className="text-[var(--text-primary)]">
                        {t('settingsAi.chatExternal.label')}
                      </span>
                      <span className="block text-[var(--text-secondary)]">
                        {t('settingsAi.chatExternal.note')}
                      </span>
                    </span>
                  </label>
                </Panel>
              )}
            </Section>

            {/* 4 — Ngân sách */}
            <Section icon={Gauge} title={t('settingsAi.budget.heading')}>
              <Panel className="space-y-3">
                <label className="block max-w-xs">
                  <span className="text-sm text-[var(--text-secondary)]">
                    {t('settingsAi.budget.label')}
                  </span>
                  <input
                    type="number"
                    min={0}
                    value={current.monthly_budget_cents ?? ''}
                    disabled={savePref.isPending}
                    onChange={(e) => setDraft((d) => ({
                      ...(d ?? {}),
                      monthly_budget_cents: e.target.value === '' ? null : Number(e.target.value),
                    }))}
                    className="mt-1 w-full rounded-md border border-[var(--border-color)] bg-[var(--bg-page)] px-3 py-2 text-sm"
                  />
                </label>
                <p className="text-xs text-[var(--text-secondary)]">
                  {t('settingsAi.budget.note')}
                </p>
                <p className="text-sm text-[var(--text-primary)]">
                  {t('settingsAi.budget.spent')} ({data.spend.period_month}):{' '}
                  <span className="font-medium">${data.spend.total_cost_usd}</span>
                </p>
              </Panel>
            </Section>

            {/* 5 — Thử một câu */}
            <Section icon={FlaskConical} title={t('settingsAi.probe.heading')}>
              <Panel className="space-y-3">
                <p className="text-sm text-[var(--text-secondary)]">
                  {t('settingsAi.probe.note')}
                </p>
                <button
                  type="button"
                  disabled={runProbe.isPending}
                  onClick={() => runProbe.mutate()}
                  className="rounded-md border border-[var(--border-color)] px-4 py-2 text-sm disabled:opacity-40"
                >
                  {runProbe.isPending ? t('settingsAi.probe.running') : t('settingsAi.probe.run')}
                </button>
                {probeError && (
                  <p className="text-sm text-red-700">{t('settingsAi.probe.failed')}</p>
                )}
                {probe && (
                  <dl className="grid gap-2 sm:grid-cols-3 text-sm">
                    <div>
                      <dt className="text-[var(--text-secondary)]">
                        {t('settingsAi.probe.modelUsed')}
                      </dt>
                      <dd className="font-medium text-[var(--text-primary)]">{probe.model_used}</dd>
                    </div>
                    <div>
                      <dt className="text-[var(--text-secondary)]">
                        {t('settingsAi.probe.where')}
                      </dt>
                      <dd className="font-medium text-[var(--text-primary)]">
                        {probe.method === 'internal'
                          ? t('settingsAi.probe.whereLocal')
                          : t('settingsAi.probe.whereExternal')}
                      </dd>
                    </div>
                    <div>
                      <dt className="text-[var(--text-secondary)]">
                        {t('settingsAi.probe.latency')}
                      </dt>
                      <dd className="font-medium text-[var(--text-primary)]">
                        {probe.latency_ms} ms
                      </dd>
                    </div>
                  </dl>
                )}
              </Panel>
            </Section>

            {/* Lưu */}
            <div className="flex items-center gap-3">
              <button
                type="button"
                disabled={!dirty || savePref.isPending}
                onClick={() => savePref.mutate()}
                className="rounded-md bg-[var(--primary-gold-dark)] px-5 py-2 text-sm text-white disabled:opacity-40"
              >
                {savePref.isPending ? t('settingsAi.saving') : t('settingsAi.save')}
              </button>
              {savePref.isSuccess && !dirty && (
                <span className="text-sm text-emerald-700 flex items-center gap-1">
                  <Check className="w-4 h-4" />{t('settingsAi.saved')}
                </span>
              )}
              {savePref.isError && !forbidden && (
                <span className="text-sm text-red-700">{t('settingsAi.saveError')}</span>
              )}
            </div>
          </>
        )}
      </div>
    </div>
  );
}
