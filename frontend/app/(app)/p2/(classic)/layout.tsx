import type { ReactNode } from 'react';

/**
 * Screens carried over from the retired ver 1 enterprise UI (customers,
 * vendors, partner contracts, general settings). They were written for the
 * old global frame, whose <main> supplied the page gutter; P2 templates
 * bring their own. This group restores that gutter without touching each
 * page. The route group adds no URL segment: pages stay at /p2/customers,
 * /p2/vendors, /p2/contracts/partners and /p2/settings.
 */
export default function ClassicLayout({ children }: { children: ReactNode }) {
  return <div className="p-6 md:p-8 max-w-[1400px] w-full mx-auto">{children}</div>;
}
