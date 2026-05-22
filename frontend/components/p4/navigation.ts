// P4 Personal Portal sidebar nav.
// Source: UI_SCREENS_INVENTORY.md §P4 (6 screens). Role: PERSONAL_USER (self only).

export interface NavItem {
  label: string;
  href:  string;
}

export interface NavSection {
  label: string;
  items: NavItem[];
}

export const NAV_TREE: NavSection[] = [
  {
    label: 'Tôi',
    items: [
      { label: 'Dashboard',            href: '/p4' },
      { label: 'Upload dữ liệu',       href: '/p4/upload' },
      { label: 'Thư viện dữ liệu',     href: '/p4/library' },
    ],
  },
  {
    label: 'Kế hoạch',
    items: [
      { label: 'OKR cá nhân',          href: '/p4/goals' },
      { label: 'Tracking + AI gợi ý',  href: '/p4/tracking' },
    ],
  },
];
