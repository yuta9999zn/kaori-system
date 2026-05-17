/**
 * P1 Platform Manager — sidebar navigation tree.
 *
 * Mirrors `components/p2/navigation.ts` shape but scoped to the platform-admin
 * portal. Source: P1 template `07-global-sidebar.tsx` NAVIGATION_CONFIG —
 * routes normalised from the template's `/platform/*` prefix to the
 * scaffolded `/p1/*` routes under `app/(app)/p1/`.
 *
 * Phase flag mirrors p2: 1 = Phase 1 ✅, 2 = Phase 2 🔵, 3 = Phase 3 🟣.
 * Role flag gates a child to SUPER_ADMIN (MFA-required) per CLAUDE.md §9.
 */

import type { LucideIcon } from 'lucide-react';
import {
  LayoutDashboard,
  Briefcase,
  Key,
  CreditCard,
  Shield,
  Settings,
} from 'lucide-react';

export interface NavChild {
  title: string;
  path:  string;
  phase?: 1 | 2 | 3;
  /** Restrict visibility to platform roles. Omitted = visible to all P1 roles. */
  role?:  'SUPER_ADMIN' | 'ADMIN' | 'SUPPORT' | 'CSM';
}

export interface NavGroup {
  title:    string;
  icon:     LucideIcon;
  children: NavChild[];
}

export const NAV_TREE: NavGroup[] = [
  {
    title: 'Tổng quan',
    icon:  LayoutDashboard,
    children: [
      { title: 'Sức khoẻ nền tảng', path: '/p1/health',           phase: 1 },
      { title: 'Tuỳ chỉnh',           path: '/p1/health/customize', phase: 1 },
    ],
  },
  {
    title: 'Workspaces',
    icon:  Briefcase,
    children: [
      { title: 'Danh sách',  path: '/p1/workspaces',          phase: 1 },
      { title: 'Tổng quan',  path: '/p1/workspaces/overview', phase: 1 },
      { title: 'Thành viên', path: '/p1/workspaces/members',  phase: 1 },
      { title: 'Billing',    path: '/p1/workspaces/billing',  phase: 1 },
      { title: 'Audit log',  path: '/p1/workspaces/audit',    phase: 1 },
      { title: 'Tạo mới',    path: '/p1/workspaces/new',      phase: 1, role: 'SUPER_ADMIN' },
      { title: 'Chỉnh sửa',  path: '/p1/workspaces/edit',     phase: 1, role: 'SUPER_ADMIN' },
    ],
  },
  {
    title: 'API Keys',
    icon:  Key,
    children: [
      { title: 'Danh sách', path: '/p1/keys',         phase: 1 },
      { title: 'Tạo mới',   path: '/p1/keys/new',     phase: 1, role: 'SUPER_ADMIN' },
      { title: 'Chi tiết',  path: '/p1/keys/detail',  phase: 1 },
    ],
  },
  {
    title: 'Admins',
    icon:  Shield,
    children: [
      { title: 'Danh sách',     path: '/p1/admins',                phase: 1, role: 'SUPER_ADMIN' },
      { title: 'Mời admin',     path: '/p1/admins/invite',         phase: 1, role: 'SUPER_ADMIN' },
      { title: 'Chi tiết',      path: '/p1/admins/detail',         phase: 1, role: 'SUPER_ADMIN' },
      { title: 'Đặt lại mật khẩu', path: '/p1/admins/reset-password', phase: 1, role: 'SUPER_ADMIN' },
    ],
  },
  {
    title: 'Billing',
    icon:  CreditCard,
    children: [
      { title: 'Theo dõi doanh thu', path: '/p1/billing/monitor',    phase: 1 },
      { title: 'Theo enterprise',     path: '/p1/billing/enterprise', phase: 1 },
      { title: 'Quản lý quota',       path: '/p1/billing/quota',      phase: 1 },
      { title: 'Xuất báo cáo',        path: '/p1/billing/export',     phase: 1 },
    ],
  },
  {
    title: 'Bảo mật & Phiên',
    icon:  Settings,
    children: [
      { title: 'Phiên của tôi', path: '/p1/account/sessions', phase: 1 },
    ],
  },
];

/** Flatten all child paths — handy for active-route detection in the shell. */
export function allPaths(): string[] {
  return NAV_TREE.flatMap((g) => g.children.map((c) => c.path));
}
