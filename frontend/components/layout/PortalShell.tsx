// @ts-nocheck — template wiring; tighten when proper auth/i18n hooks land.
'use client';

// ============================================================================
// PortalShell — generic shell wraps any portal (P3/P4/P5/P6).
// ----------------------------------------------------------------------------
// Phase 2.8 scaffold 2026-05-23. Sidebar nav + header. Reads per-portal
// NAV_TREE từ caller. KHÔNG ép auth gate hay claim check (per-portal layout
// tự handle).
// ============================================================================

import React from 'react';
import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { KaoriLockup, cn } from '@/components/p2/foundation';

interface NavItem {
  label:      string;
  href:       string;
  claimGate?: string;
  roleGate?:  string[];
}
interface NavSection {
  label: string;
  items: NavItem[];
}

interface PortalShellProps {
  navTree:      NavSection[];
  portalLabel:  string;
  portalRoute:  string;          // e.g. '/p3' — used để compute active
  children:     React.ReactNode;
}

export function PortalShell({ navTree, portalLabel, portalRoute, children }: PortalShellProps) {
  const pathname = usePathname();
  return (
    <div className="flex min-h-screen bg-[#FAF7F0]">
      {/* Sidebar */}
      <aside className="w-64 shrink-0 border-r bg-[#F5F1EA] px-3 py-4">
        <div className="px-2 mb-6">
          <KaoriLockup />
          <div className="mt-2 text-xs uppercase tracking-wide text-muted-foreground">{portalLabel}</div>
        </div>
        <nav className="space-y-4">
          {navTree.map(section => (
            <div key={section.label}>
              <div className="px-2 pb-1 text-xs font-medium uppercase text-muted-foreground">{section.label}</div>
              <ul className="space-y-0.5">
                {section.items.map(item => {
                  const active = pathname === item.href || (item.href !== portalRoute && pathname?.startsWith(item.href));
                  return (
                    <li key={item.href}>
                      <Link
                        href={item.href}
                        className={cn(
                          'block rounded px-2 py-1.5 text-sm',
                          active ? 'bg-white font-medium text-[#8B6914] border border-[#D4AF37]/30' : 'hover:bg-white/50'
                        )}
                      >
                        {item.label}
                      </Link>
                    </li>
                  );
                })}
              </ul>
            </div>
          ))}
        </nav>
      </aside>

      {/* Main area */}
      <div className="flex flex-1 flex-col">
        <header className="flex items-center justify-between border-b bg-white px-6 py-3">
          <div className="text-sm text-muted-foreground">{portalLabel}</div>
          {/* TODO: user menu + notifications + search */}
          <div className="text-xs text-muted-foreground">[TODO: user menu]</div>
        </header>
        <main className="flex-1 px-6 py-6">{children}</main>
      </div>
    </div>
  );
}
