'use client';

// ============================================================================
// /p2/about — Về Kaori
// ----------------------------------------------------------------------------
// Trang "mục đích phần mềm": Kaori để làm gì, dành cho ai, những lõi đang
// chạy, nguyên tắc trung thực của AI, năng lực nào đã chạy thật / đang hoàn
// thiện / chưa có, ba bước bắt đầu và lộ trình. Nội dung tĩnh có chủ đích —
// đây là lời cam kết với khách, không phải số liệu; mọi số liệu sống nằm ở
// các màn được liên kết từ đây. Cập nhật trang này cùng PR mỗi khi đóng một
// giai đoạn (nếp PHASE_JOURNAL).
// ============================================================================

import React from 'react';
import {
  Compass, Database, HeartPulse, FolderKanban, BookOpen, FileText,
  ShieldCheck, Users, FlaskConical, Rocket, CircleCheck, Clock, CircleDashed,
  ArrowRight, Building2, Sparkles,
} from 'lucide-react';

import { cn } from '@/components/p2/foundation';
import { PageHeader } from '@/components/p2/shell';
import { useT } from '@/lib/i18n/provider';

type IconType = React.ComponentType<{ className?: string; style?: React.CSSProperties }>;

function Section({
  icon: Icon, title, children, className,
}: { icon: IconType; title: string; children: React.ReactNode; className?: string }) {
  return (
    <section className={cn('space-y-4', className)}>
      <h2 className="flex items-center gap-2 font-serif text-xl text-[var(--text-primary)]">
        <Icon className="w-5 h-5 text-[var(--primary-gold-dark)]" />
        {title}
      </h2>
      {children}
    </section>
  );
}

function Card({ children, className }: { children: React.ReactNode; className?: string }) {
  return (
    <div className={cn(
      'rounded-lg border border-[var(--border-color)] bg-[var(--bg-card)] p-5',
      className,
    )}>
      {children}
    </div>
  );
}

const AUDIENCES: Array<{ icon: IconType; key: string }> = [
  { icon: Building2,    key: 'sme' },
  { icon: FlaskConical, key: 'analyst' },
  { icon: Rocket,       key: 'founder' },
];

const CORES: Array<{ icon: IconType; key: string; href: string }> = [
  { icon: Database,     key: 'pipeline', href: '/p2/pipelines/new' },
  { icon: HeartPulse,   key: 'health',   href: '/p2/maturity' },
  { icon: FolderKanban, key: 'dossier',  href: '/p2/dossiers' },
  { icon: BookOpen,     key: 'kb',       href: '/p2/insights/knowledge-base' },
  { icon: FileText,     key: 'report',   href: '/p2/reports' },
];

const PRINCIPLES = ['1', '2', '3', '4', '5', '6'];

const STATUS_COLUMNS: Array<{
  key: 'live' | 'wip' | 'missing'; icon: IconType; tone: string; items: string[];
}> = [
  { key: 'live',    icon: CircleCheck,  tone: 'var(--state-success)',  items: ['1', '2', '3', '4', '5', '6', '7', '8', '9', '10', '11'] },
  { key: 'wip',     icon: Clock,        tone: 'var(--state-warning)',  items: ['1', '2', '3', '4'] },
  { key: 'missing', icon: CircleDashed, tone: 'var(--text-secondary)', items: ['1', '2', '3', '4', '5'] },
];

const STEPS: Array<{ key: string; href: string }> = [
  { key: '1', href: '/p2/pipelines/new' },
  { key: '2', href: '/p2/maturity' },
  { key: '3', href: '/p2/insights/knowledge-base' },
];

const ROADMAP = ['1', '2', '3', '4', '5', '6'];

export default function AboutPage() {
  const t = useT();

  return (
    <div className="min-h-screen bg-[var(--bg-app)]">
      <PageHeader
        title={t('aboutPage.title')}
        description={t('aboutPage.subtitle')}
      />

      <div className="px-6 lg:px-8 py-8 max-w-5xl space-y-10">
        {/* Mục đích */}
        <Card className="border-[var(--primary-gold)]/40 bg-gradient-to-br from-[var(--bg-card)] to-[var(--bg-app)]">
          <div className="flex items-start gap-4">
            <div className="shrink-0 w-11 h-11 rounded-full bg-[var(--primary-gold)]/15 flex items-center justify-center">
              <Compass className="w-5 h-5 text-[var(--primary-gold-dark)]" />
            </div>
            <div className="space-y-3">
              <h2 className="font-serif text-2xl text-[var(--text-primary)]">{t('aboutPage.purpose.heading')}</h2>
              <p className="text-[15px] leading-relaxed text-[var(--text-primary)]">{t('aboutPage.purpose.body')}</p>
              <p className="text-sm text-[var(--text-secondary)] italic">{t('aboutPage.purpose.tagline')}</p>
            </div>
          </div>
        </Card>

        {/* Dành cho ai */}
        <Section icon={Users} title={t('aboutPage.audience.heading')}>
          <div className="grid gap-4 md:grid-cols-3">
            {AUDIENCES.map(({ icon: Icon, key }) => (
              <Card key={key}>
                <Icon className="w-5 h-5 text-[var(--primary-gold-dark)] mb-3" />
                <h3 className="font-semibold text-[var(--text-primary)] mb-1">{t(`aboutPage.audience.${key}.title`)}</h3>
                <p className="text-sm text-[var(--text-secondary)] leading-relaxed">{t(`aboutPage.audience.${key}.body`)}</p>
              </Card>
            ))}
          </div>
        </Section>

        {/* Những gì đang chạy thật */}
        <Section icon={Sparkles} title={t('aboutPage.cores.heading')}>
          <div className="grid gap-4 md:grid-cols-2">
            {CORES.map(({ icon: Icon, key, href }) => (
              <Card key={key} className="flex flex-col">
                <div className="flex items-center gap-2 mb-2">
                  <Icon className="w-4 h-4 text-[var(--primary-gold-dark)]" />
                  <h3 className="font-semibold text-[var(--text-primary)]">{t(`aboutPage.cores.${key}.title`)}</h3>
                </div>
                <p className="text-sm text-[var(--text-secondary)] leading-relaxed flex-1">{t(`aboutPage.cores.${key}.body`)}</p>
                <a
                  href={href}
                  className="mt-3 inline-flex items-center gap-1 text-sm font-medium text-[var(--primary-gold-dark)] hover:underline"
                >
                  {t(`aboutPage.cores.${key}.cta`)} <ArrowRight className="w-3.5 h-3.5" />
                </a>
              </Card>
            ))}
          </div>
        </Section>

        {/* Nguyên tắc */}
        <Section icon={ShieldCheck} title={t('aboutPage.principles.heading')}>
          <Card>
            <ul className="space-y-3">
              {PRINCIPLES.map((k) => (
                <li key={k} className="flex items-start gap-3 text-sm">
                  <ShieldCheck className="w-4 h-4 mt-0.5 shrink-0 text-[var(--state-success)]" />
                  <span className="text-[var(--text-primary)] leading-relaxed">{t(`aboutPage.principles.${k}`)}</span>
                </li>
              ))}
            </ul>
          </Card>
        </Section>

        {/* Trạng thái năng lực */}
        <Section icon={CircleCheck} title={t('aboutPage.status.heading')}>
          <p className="text-sm text-[var(--text-secondary)] -mt-2">{t('aboutPage.status.note')}</p>
          <div className="grid gap-4 md:grid-cols-3">
            {STATUS_COLUMNS.map(({ key, icon: Icon, tone, items }) => (
              <Card key={key}>
                <div className="flex items-center gap-2 mb-3">
                  <Icon className="w-4 h-4" style={{ color: tone }} />
                  <h3 className="font-semibold text-[var(--text-primary)]">{t(`aboutPage.status.${key}.title`)}</h3>
                </div>
                <ul className="space-y-2">
                  {items.map((i) => (
                    <li key={i} className="flex items-start gap-2 text-sm text-[var(--text-secondary)]">
                      <span className="mt-[7px] w-1.5 h-1.5 rounded-full shrink-0" style={{ background: tone }} />
                      <span>{t(`aboutPage.status.${key}.${i}`)}</span>
                    </li>
                  ))}
                </ul>
              </Card>
            ))}
          </div>
        </Section>

        {/* Bắt đầu */}
        <Section icon={Rocket} title={t('aboutPage.start.heading')}>
          <div className="grid gap-4 md:grid-cols-3">
            {STEPS.map(({ key, href }, idx) => (
              <a key={key} href={href} className="group">
                <Card className="h-full transition-colors group-hover:border-[var(--primary-gold)]">
                  <div className="w-8 h-8 rounded-full bg-[var(--primary-gold)]/15 text-[var(--primary-gold-dark)] font-semibold flex items-center justify-center mb-3">
                    {idx + 1}
                  </div>
                  <h3 className="font-semibold text-[var(--text-primary)] mb-1">{t(`aboutPage.start.${key}.title`)}</h3>
                  <p className="text-sm text-[var(--text-secondary)] leading-relaxed">{t(`aboutPage.start.${key}.body`)}</p>
                </Card>
              </a>
            ))}
          </div>
        </Section>

        {/* Lộ trình */}
        <Section icon={Compass} title={t('aboutPage.roadmap.heading')}>
          <Card>
            <p className="text-sm text-[var(--text-secondary)] mb-3">{t('aboutPage.roadmap.body')}</p>
            <ol className="space-y-2 list-decimal list-inside">
              {ROADMAP.map((k) => (
                <li key={k} className="text-sm text-[var(--text-primary)] leading-relaxed">{t(`aboutPage.roadmap.${k}`)}</li>
              ))}
            </ol>
          </Card>
          <p className="text-xs text-[var(--text-secondary)]">{t('aboutPage.footer.note')}</p>
        </Section>
      </div>
    </div>
  );
}
