'use client';
import { useState } from 'react';
import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { useQuery } from '@tanstack/react-query';
import { cn } from '@/lib/cn';
import { api } from '@/lib/api';
import { useT } from '@/lib/i18n/provider';
import {
  LayoutDashboard, Database, PlayCircle, List, LineChart, Settings, FileText,
  Sparkles, Users, ChevronDown, ChevronRight, BarChart2, GitBranch,
  TrendingUp, Layers, PieChart, ScatterChart, Activity, Brain, Banknote,
} from 'lucide-react';

interface NavItem {
  href?: string;
  label: string;
  icon: any;
  activeWhen?: (path: string) => boolean;
  children?: NavItem[];
}

const TEMPLATE_ICON: Record<string, any> = {
  summary_stats:  BarChart2,
  time_series:    TrendingUp,
  distribution:   Layers,
  correlation:    ScatterChart,
  clustering:     PieChart,
  cohort:         Users,
  churn:          Activity,
  anomaly:        Brain,
  regression:     GitBranch,
  bank_classify:  Banknote,
};
const TEMPLATE_KEY: Record<string, string> = {
  summary_stats:  'analytics.summary_stats.title',
  time_series:    'analytics.time_series.title',
  distribution:   'analytics.distribution.title',
  correlation:    'analytics.correlation.title',
  clustering:     'analytics.clustering.title',
  cohort:         'analytics.cohort.title',
  churn:          'analytics.churn.title',
  anomaly:        'analytics.anomaly.title',
  regression:     'analytics.regression.title',
  bank_classify:  'analytics.bank_classify.title',
};

function isActive(item: NavItem, path: string): boolean {
  return item.activeWhen ? item.activeWhen(path) : !!item.href && path.startsWith(item.href);
}

export default function Sidebar() {
  const t = useT();
  const path = usePathname() ?? '';

  const { data: runsData } = useQuery<{ data: Array<{ template_id: string }> }>({
    queryKey: ['sidebar-analysis-runs'],
    queryFn: () => api('/api/v1/analytics/runs?limit=50'),
    staleTime: 60_000,
  });
  const ranTemplates: string[] = Array.from(
    new Set((runsData?.data ?? []).map((r) => r.template_id)),
  );

  const analyticsChildren: NavItem[] = [
    { href: '/analytics', label: t('nav.analytics.all'), icon: List, activeWhen: (p) => p === '/analytics' },
    ...ranTemplates.map((tid) => ({
      href: `/analytics/${tid}`,
      label: TEMPLATE_KEY[tid] ? t(TEMPLATE_KEY[tid]) : tid,
      icon: TEMPLATE_ICON[tid] ?? LineChart,
      activeWhen: (p: string) => p === `/analytics/${tid}`,
    })),
  ];

  const NAV: NavItem[] = [
    { href: '/dashboard', label: t('nav.dashboard'), icon: LayoutDashboard },
    {
      label: t('nav.pipeline'), icon: Database,
      activeWhen: (p) => p.startsWith('/pipeline'),
      children: [
        { href: '/pipeline/new', label: t('nav.pipeline.new'), icon: PlayCircle,
          activeWhen: (p) => p.startsWith('/pipeline/new') },
        { href: '/pipeline', label: t('nav.pipeline.list'), icon: List,
          activeWhen: (p) => p === '/pipeline' || (p.startsWith('/pipeline/') && !p.startsWith('/pipeline/new')) },
      ],
    },
    {
      label: t('nav.analytics'), icon: LineChart,
      activeWhen: (p) => p.startsWith('/analytics'),
      children: analyticsChildren,
    },
    { href: '/insights',  label: t('nav.insights'),  icon: Sparkles },
    { href: '/decisions', label: t('nav.decisions'), icon: FileText },
    { href: '/users',     label: t('nav.users'),     icon: Users },
    { href: '/settings',  label: t('nav.settings'),  icon: Settings },
  ];

  return (
    <aside className="w-56 border-r border-subtle bg-surface shrink-0 hidden md:flex flex-col">
      <div className="px-5 py-5 border-b border-subtle">
        <Link href="/dashboard" className="inline-flex items-center">
          <span className="text-h3 font-serif text-brand-700">Kaori</span>
        </Link>
      </div>
      <nav className="p-3 space-y-1 flex-1 overflow-y-auto">
        {NAV.map((item) =>
          item.children
            ? <NavGroup key={item.label} item={item} path={path} />
            : <NavLeaf  key={item.href ?? item.label} item={item} path={path} />
        )}
      </nav>
    </aside>
  );
}

function NavGroup({ item, path }: { item: NavItem; path: string }) {
  const parentActive = isActive(item, path);
  const [manualOpen, setManualOpen] = useState<boolean | null>(null);
  const open = manualOpen ?? parentActive;
  const Icon = item.icon;

  return (
    <div>
      <button
        type="button"
        onClick={() => setManualOpen(!open)}
        className={cn(
          'w-full flex items-center gap-3 rounded-xl px-3 py-2 text-body transition-colors',
          parentActive ? 'text-brand-700 font-medium' : 'text-[#2E2A24] hover:bg-muted',
        )}
      >
        <Icon className="w-[18px] h-[18px] shrink-0" strokeWidth={1.75} />
        <span className="flex-1 text-left">{item.label}</span>
        {open
          ? <ChevronDown className="w-4 h-4 text-[#A89F90]" />
          : <ChevronRight className="w-4 h-4 text-[#A89F90]" />}
      </button>
      {open && item.children && (
        <div className="mt-1 ml-3 pl-3 border-l border-subtle space-y-0.5">
          {item.children.map((child) => {
            const active = isActive(child, path);
            const ChildIcon = child.icon;
            return (
              <Link
                key={child.href ?? child.label}
                href={child.href ?? '#'}
                className={cn(
                  'flex items-center gap-2.5 rounded-lg px-2.5 py-1.5 text-small transition-colors',
                  active
                    ? 'bg-brand-50 text-brand-700 font-medium'
                    : 'text-[#7A7266] hover:bg-muted hover:text-[#2E2A24]',
                )}
              >
                <ChildIcon className="w-4 h-4 shrink-0" strokeWidth={1.75} />
                <span className="truncate">{child.label}</span>
              </Link>
            );
          })}
        </div>
      )}
    </div>
  );
}

function NavLeaf({ item, path }: { item: NavItem; path: string }) {
  const active = isActive(item, path);
  const Icon = item.icon;
  return (
    <Link
      href={item.href ?? '#'}
      className={cn(
        'flex items-center gap-3 rounded-xl px-3 py-2 text-body transition-colors',
        active ? 'bg-brand-50 text-brand-700 font-medium' : 'text-[#2E2A24] hover:bg-muted',
      )}
    >
      <Icon className="w-[18px] h-[18px] shrink-0" strokeWidth={1.75} />
      <span>{item.label}</span>
    </Link>
  );
}
