'use client';

/**
 * Platform admin portal layout.
 *
 * Cream/gold AppShell from `components/p1/shell` (template tokens —
 * `--primary-gold`, `--bg-sidebar`, `--text-primary`) replaces the prior
 * inline 266-line sidebar. Visual layer is now shared with anything else
 * that mounts the same `<AppShell>` (currently only this tree).
 *
 * Preserved from the prior layout:
 *   - /platform/login renders without a shell (public)
 *   - Every other /platform/* path requires a platform-tier role
 *     (SUPER_ADMIN / ADMIN / SUPPORT); the rest of the auth-store roles
 *     get redirected to /platform/login
 *
 * Sub-layouts under /platform/billing, /platform/security, and
 * /platform/workspaces/[id] keep rendering their own section headers +
 * tab bars inside the AppShell `<main>`.
 */

import { useEffect } from 'react';
import { usePathname, useRouter } from 'next/navigation';
import { useAuth, type Role } from '@/lib/auth-store';
import { AppShell } from '@/components/p1/shell';

const PLATFORM_ROLES: readonly Role[] = ['SUPER_ADMIN', 'ADMIN', 'SUPPORT'];

export default function PlatformLayout({ children }: { children: React.ReactNode }) {
  const path   = usePathname() ?? '';
  const router = useRouter();
  const role   = useAuth((s) => s.user?.role);

  const isPublicPath    = path === '/platform/login';
  const hasPlatformRole = !!role && PLATFORM_ROLES.includes(role);

  useEffect(() => {
    if (isPublicPath) return;
    if (!hasPlatformRole) router.replace('/platform/login');
  }, [isPublicPath, hasPlatformRole, router]);

  if (isPublicPath) return <>{children}</>;
  if (!hasPlatformRole) return null;

  return <AppShell>{children}</AppShell>;
}
