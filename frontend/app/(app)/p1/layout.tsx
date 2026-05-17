import type { ReactNode } from 'react';
import { AppShell } from '@/components/p1/shell';

export const metadata = {
  title: 'Kaori Platform',
};

/**
 * P1 portal layout — wraps every `/p1/*` page in the shared platform shell
 * (sidebar + header). The grandparent `app/(app)/layout.tsx` already skips
 * the global enterprise AppShell for /p1/* (see commit a5611ca), so this
 * is the sole nav frame for the platform-admin tree.
 *
 * Migration note: pages whose `page.tsx` still imports a
 * `components/p1/templates/XX-*` default export will render the template's
 * own embedded shell INSIDE this shell (= shell-in-shell). That is the
 * known intermediate state — each page graduates from "template preview"
 * to "real page" by rewriting `page.tsx` to render only its content area
 * (see /p1/workspaces/page.tsx as the canonical example).
 */
export default function P1Layout({ children }: { children: ReactNode }) {
  return <AppShell>{children}</AppShell>;
}
