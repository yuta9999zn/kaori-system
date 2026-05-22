// P5 Shared Infrastructure sidebar nav.
// Source: UI_SCREENS_INVENTORY.md §P5 (6 screens). Gated bằng permission claims
// per NFRS v1.1 §5.bis — most items None default, cấp riêng.

export interface NavItem {
  label:      string;
  href:       string;
  claimGate?: string;  // permission claim required
}

export interface NavSection {
  label: string;
  items: NavItem[];
}

export const NAV_TREE: NavSection[] = [
  {
    label: 'Quan sát',
    items: [
      { label: 'Trace detail',         href: '/p5/trace',        claimGate: 'view_observability' },
      { label: 'DLQ review / retry',   href: '/p5/dlq',          claimGate: 'manage_dlq' },
      { label: 'Audit event detail',   href: '/p5/audit',        claimGate: 'view_audit_log' },
    ],
  },
  {
    label: 'LLM governance',
    items: [
      { label: 'Guardrails review',    href: '/p5/guardrails',   claimGate: 'review_guardrails' },
      { label: 'MCP server console',   href: '/p5/mcp',          claimGate: 'view_mcp' },
    ],
  },
  {
    label: 'Lineage',
    items: [
      { label: 'Knowledge graph',      href: '/p5/lineage' },
    ],
  },
];
