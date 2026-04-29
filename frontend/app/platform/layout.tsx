"use client";

/**
 * Platform shell — light cream sidebar mirroring template
 * `D:\Kaori Document\frontend template\platform tenant\7Global Sidebar.jsx`
 * + `5.1Kaori Platform Shell v2.jsx`. Replaces the v0 dark-slate layout.
 */

import { useEffect, useState } from "react";
import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import {
  LayoutDashboard, Briefcase, Key, CreditCard, Shield, Settings,
  PanelLeftClose, PanelLeftOpen, MoreVertical, LogOut, User,
} from "lucide-react";
import { cn } from "@/lib/cn";
import { useAuth } from "@/lib/auth-store";
import { KaoriLockup, KaoriLogo } from "@/components/brand/KaoriLogo";
import { ChatPanel } from "@/components/chat/ChatPanel";

// ── NAVIGATION (template-grouped) ──────────────────────────────────────────
const NAV_GROUPS: Array<{ group: string; items: NavItem[] }> = [
  {
    group: "Chính",
    items: [
      { id: "overview",    label: "Tổng quan",    icon: LayoutDashboard, href: "/platform" },
      { id: "workspaces",  label: "Workspaces",   icon: Briefcase,       href: "/platform/workspaces" },
    ],
  },
  {
    group: "Quản lý",
    items: [
      { id: "admins",      label: "Quản trị viên", icon: Shield,         href: "/platform/admins" },
      { id: "billing",     label: "Billing",       icon: CreditCard,     href: "/platform/billing" },
    ],
  },
  {
    group: "Hệ thống",
    items: [
      { id: "mfa",         label: "MFA",           icon: Key,             href: "/platform/security/mfa" },
      { id: "sessions",    label: "Phiên đăng nhập", icon: Settings,      href: "/platform/security/sessions" },
    ],
  },
];

interface NavItem {
  id:     string;
  label:  string;
  icon:   typeof LayoutDashboard;
  href:   string;
  badge?: string;
}

const PLATFORM_ROLES = ["SUPER_ADMIN", "ADMIN", "SUPPORT"] as const;

export default function PlatformLayout({ children }: { children: React.ReactNode }) {
  const path     = usePathname() ?? "";
  const router   = useRouter();
  const { user, clear } = useAuth();
  const [collapsed,    setCollapsed]    = useState(false);
  const [userMenuOpen, setUserMenuOpen] = useState(false);

  // Public path inside the platform tree — render the page on its own,
  // no sidebar, no auth gate. Anything else under /platform requires a
  // platform-role session.
  const isPublicPath = path === "/platform/login";

  const role = user?.role;
  const hasPlatformRole = !!role
    && PLATFORM_ROLES.includes(role as (typeof PLATFORM_ROLES)[number]);

  useEffect(() => {
    if (isPublicPath) return;
    if (!hasPlatformRole) router.replace("/platform/login");
  }, [isPublicPath, hasPlatformRole, router]);

  if (isPublicPath) return <>{children}</>;
  // Avoid flashing the empty sidebar shell before the redirect lands.
  if (!hasPlatformRole) return null;

  function logout() {
    clear();
    router.push("/platform/login");
  }

  const isActive = (href: string) =>
    href === "/platform" ? path === href : path.startsWith(href);

  const initial = (user?.email ?? "?").trim().charAt(0).toUpperCase();

  return (
    <div className="min-h-screen flex bg-canvas">
      <aside
        className={cn(
          "relative flex flex-col h-screen border-r border-[var(--color-subtle)] sidebar-transition z-30 sticky top-0",
          collapsed ? "w-[72px]" : "w-[240px]",
        )}
        style={{ background: "var(--color-sidebar)" }}
      >
        {/* 1. LOGO ─────────────────────────────────────────────────────── */}
        <div
          className={cn(
            "flex items-center h-16 shrink-0 border-b border-[var(--color-subtle)]/60 sidebar-transition",
            collapsed ? "px-0 justify-center" : "px-5",
          )}
        >
          <KaoriLockup tagline="Platform" iconOnly={collapsed} />
        </div>

        {/* 2. NAV GROUPS ───────────────────────────────────────────────── */}
        <nav
          aria-label="Platform navigation"
          className="flex-1 overflow-y-auto overflow-x-hidden px-3 py-4 space-y-6"
        >
          {NAV_GROUPS.map(({ group, items }) => (
            <div key={group} className="flex flex-col">
              {!collapsed ? (
                <div className="px-3 mb-2 text-[10px] font-bold text-[var(--color-ink-muted)] uppercase tracking-[0.1em] opacity-70">
                  {group}
                </div>
              ) : (
                <div className="w-full h-px bg-[var(--color-subtle)]/60 my-2 rounded-full" />
              )}
              <div className="space-y-1">
                {items.map((item) => {
                  const active = isActive(item.href);
                  const Icon   = item.icon;
                  const inner = (
                    <Link
                      href={item.href}
                      title={collapsed ? item.label : undefined}
                      className={cn(
                        "relative flex items-center h-10 rounded-md-custom transition-all duration-200 group w-full",
                        active
                          ? "bg-[var(--color-brand-500)]/10 text-[var(--color-ink)]"
                          : "text-[var(--color-ink-muted)] hover:bg-canvas hover:text-[var(--color-ink)]",
                        collapsed ? "justify-center px-0" : "px-3 gap-3",
                      )}
                    >
                      {active && (
                        <span className="absolute left-0 top-1/2 -translate-y-1/2 w-[3px] h-5 rounded-r-md bg-[var(--color-brand-500)]" />
                      )}
                      <Icon
                        className={cn(
                          "shrink-0",
                          active
                            ? "text-[var(--color-brand-500)] w-5 h-5"
                            : "w-[18px] h-[18px] group-hover:text-[var(--color-ink)]",
                        )}
                        strokeWidth={1.75}
                      />
                      {!collapsed && (
                        <span className="text-sm font-medium truncate flex-1 text-left">
                          {item.label}
                        </span>
                      )}
                    </Link>
                  );
                  return <div key={item.id}>{inner}</div>;
                })}
              </div>
            </div>
          ))}
        </nav>

        {/* 3. BOTTOM (user menu + collapse) ────────────────────────────── */}
        <div className="shrink-0 border-t border-[var(--color-subtle)]/60 p-3 space-y-2">
          <div className="relative">
            <button
              aria-haspopup="menu"
              aria-expanded={userMenuOpen}
              onClick={() => setUserMenuOpen((o) => !o)}
              className={cn(
                "w-full flex items-center h-12 rounded-md-custom transition-colors border border-transparent",
                userMenuOpen
                  ? "bg-canvas border-[var(--color-subtle)]/60"
                  : "hover:bg-canvas",
                collapsed ? "justify-center px-0" : "px-2 gap-3",
              )}
            >
              <div className="w-8 h-8 rounded-md-custom bg-white flex items-center justify-center font-medium text-[var(--color-brand-700)] shadow-soft-sm border border-[var(--color-subtle)] shrink-0">
                {initial}
              </div>
              {!collapsed && (
                <>
                  <div className="flex-1 min-w-0 text-left">
                    <p className="text-sm font-medium text-[var(--color-ink)] truncate">
                      {user?.full_name ?? "Kaori Admin"}
                    </p>
                    <p className="text-[11px] text-[var(--color-ink-muted)] truncate">
                      {user?.email ?? "—"}
                    </p>
                  </div>
                  <MoreVertical className="w-4 h-4 text-[var(--color-ink-muted)] shrink-0" />
                </>
              )}
            </button>

            {userMenuOpen && (
              <div
                role="menu"
                className={cn(
                  "absolute bottom-full mb-2 bg-white rounded-lg-custom shadow-soft-md border border-[var(--color-subtle)] py-1.5 w-[220px] z-50 animate-slide-up-fade",
                  collapsed ? "left-full ml-3 bottom-0 mb-0" : "left-0",
                )}
              >
                <div className="px-3 py-2 border-b border-[var(--color-subtle)]/60 mb-1">
                  <p className="text-sm font-medium text-[var(--color-ink)]">
                    {user?.full_name ?? "Kaori Admin"}
                  </p>
                  <p className="text-xs text-[var(--color-ink-muted)]">
                    {user?.email ?? "—"}
                  </p>
                </div>
                <Link
                  href="/platform/security/mfa"
                  onClick={() => setUserMenuOpen(false)}
                  className="w-full text-left px-3 py-2 text-sm text-[var(--color-ink-muted)] hover:bg-canvas hover:text-[var(--color-ink)] transition-colors flex items-center gap-2"
                >
                  <Shield className="w-4 h-4" /> Bảo mật & MFA
                </Link>
                <Link
                  href="/platform/security/sessions"
                  onClick={() => setUserMenuOpen(false)}
                  className="w-full text-left px-3 py-2 text-sm text-[var(--color-ink-muted)] hover:bg-canvas hover:text-[var(--color-ink)] transition-colors flex items-center gap-2"
                >
                  <User className="w-4 h-4" /> Phiên đăng nhập
                </Link>
                <div className="h-px bg-[var(--color-subtle)]/60 my-1" />
                <button
                  onClick={() => { setUserMenuOpen(false); logout(); }}
                  className="w-full text-left px-3 py-2 text-sm text-[var(--color-danger-700)] hover:bg-[var(--color-danger-50)] transition-colors flex items-center gap-2 font-medium"
                >
                  <LogOut className="w-4 h-4" /> Đăng xuất
                </button>
              </div>
            )}
          </div>

          <button
            aria-label={collapsed ? "Mở rộng sidebar" : "Thu gọn sidebar"}
            onClick={() => setCollapsed((c) => !c)}
            className={cn(
              "w-full flex items-center h-8 rounded-md-custom text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] hover:bg-canvas transition-colors",
              collapsed ? "justify-center" : "px-2 gap-3",
            )}
          >
            {collapsed ? <PanelLeftOpen className="w-4 h-4" /> : <PanelLeftClose className="w-4 h-4" />}
            {!collapsed && <span className="text-xs font-medium">Thu gọn</span>}
          </button>
        </div>
      </aside>

      {/* Main content */}
      <main className="flex-1 min-w-0 overflow-y-auto">
        <div className="p-8">{children}</div>
      </main>
      {/* Sprint 8 — conversational layer for platform admins. Cross-tenant
          tools are role-gated server-side; the panel hides for non-admin roles
          via the role check at the bottom of this component. */}
      {user?.role && ["SUPER_ADMIN", "ADMIN", "SUPPORT"].includes(user.role) && (
        <ChatPanel scope="platform" buttonLabel="Hỏi Kaori Ops" />
      )}
    </div>
  );
}
