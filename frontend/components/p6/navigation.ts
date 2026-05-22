// P6 Billing Portal sidebar nav.
// Source: UI_SCREENS_INVENTORY.md §P6 (4 screens).
// Role-gated: MANAGER+ for payment methods + subscription lifecycle.

export interface NavItem {
  label:    string;
  href:     string;
  roleGate?: string[];
}

export interface NavSection {
  label: string;
  items: NavItem[];
}

export const NAV_TREE: NavSection[] = [
  {
    label: 'Thanh toán',
    items: [
      { label: 'Phương thức thanh toán', href: '/p6/payment-methods', roleGate: ['MANAGER'] },
      { label: 'Hoá đơn',                href: '/p6/invoices' },
    ],
  },
  {
    label: 'Subscription',
    items: [
      { label: 'Vòng đời subscription',  href: '/p6/subscription',    roleGate: ['MANAGER'] },
      { label: 'Báo cáo ROI Hybrid',     href: '/p6/roi-report' },
    ],
  },
];
