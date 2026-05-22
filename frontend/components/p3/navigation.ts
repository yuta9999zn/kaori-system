// P3 Studio sidebar nav.
// Source: UI_SCREENS_INVENTORY.md §P3 (8 screens). Per ADR-0010 modular monolith:
// Studio portal runs inside ai-orchestrator Phase 1-2; extract Phase 3.

export interface NavItem {
  label:    string;
  href:     string;
  roleGate?: string[];   // STUDIO_ADMIN / STUDIO_ANALYST (STU-01 alias)
}

export interface NavSection {
  label: string;
  items: NavItem[];
}

export const NAV_TREE: NavSection[] = [
  {
    label: 'Studio',
    items: [
      { label: 'Trang chủ',                href: '/p3' },
      { label: 'Projects',                 href: '/p3/projects' },
      { label: 'Models',                   href: '/p3/models' },
    ],
  },
  {
    label: 'Workflows',
    items: [
      { label: 'Training runs',            href: '/p3/training' },
      { label: 'Report composer',          href: '/p3/reports' },
      { label: 'Prompt tuning / A/B',      href: '/p3/prompts' },
    ],
  },
  {
    label: 'Cài đặt',
    items: [
      { label: 'Studio settings',          href: '/p3/settings', roleGate: ['STUDIO_ADMIN'] },
    ],
  },
];
