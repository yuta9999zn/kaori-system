// ADR-0042 — Confluence-style DMS types (mig 139).

export type FieldKind =
  | 'text' | 'long_text' | 'number' | 'money' | 'date'
  | 'user' | 'department' | 'select' | 'status';

export interface FieldDef {
  key: string;
  label_vi: string;
  kind: FieldKind;
  required?: boolean;
  options?: string[];
  default?: string;
}

export interface SectionDef {
  heading_vi: string;
  icon?: string;
  hint_vi?: string;
  body_kind?: 'prose' | 'table' | 'checklist';
}

export interface TemplateDef {
  template_id: string;
  external_ref: string;
  is_global: boolean;
  type_key: string;
  name_vi: string;
  icon: string | null;
  description: string | null;
  metadata_schema: FieldDef[];
  section_outline: SectionDef[];
  default_labels: string[];
  requires_approval: boolean;
  is_active: boolean;
  updated_at: string | null;
}

export interface FolderPageData {
  folder_id: string;
  name_vi: string;
  path: string;
  body_md: string | null;
  default_template_id: string | null;
  sample_file_id: string | null;
  default_labels: string[];
  page_version: number;
  updated_at: string | null;
  effective_template: TemplateDef | null;
  effective_labels: string[];
  template_inherited_from: string | null;
}

export interface PageVersion {
  version_no: number;
  body_md: string | null;
  template_snapshot: { template_id?: string; name_vi?: string } | null;
  sample_file_id: string | null;
  edited_by: string | null;
  edited_at: string | null;
  change_note: string | null;
}

export interface DocRow {
  doc_id: string;
  name_vi: string;
  doc_type: string | null;
  status: string;
  version: number;
  storage_tier: string;
  uploaded_at: string | null;
  doc_date: string | null;
  period_kind: string | null;
  file_id?: string | null;
  template_id?: string | null;
  labels?: string[];
  completeness?: number | null;
  metadata?: Record<string, unknown>;
}

export interface IndexRow extends DocRow {
  external_ref: string;
  folder_id: string;
  path: string;
  metadata: Record<string, unknown>;
  labels: string[];
}

export interface InsightData {
  insight_id: string;
  scope_kind: 'group' | 'folder';
  status: 'pending' | 'running' | 'complete' | 'failed';
  doc_count: number | null;
  model: string | null;
  stats: Record<string, any>;
  summary: string | null;
  findings: { title: string; detail: string }[];
  error: string | null;
  created_at: string | null;
  completed_at: string | null;
}

export interface EnterpriseUser {
  id: string;
  name: string;
  email: string;
}

// Status lozenge tone — generic heuristic, KHÔNG hardcode per-template:
// first option = chưa bắt đầu (gray) · last = hoàn tất (green) · giữa = đang chạy (amber).
export function statusTone(value: string, options: string[] = []): 'gray' | 'amber' | 'green' {
  const i = options.indexOf(value);
  if (i < 0 || options.length < 2) return 'gray';
  if (i === options.length - 1) return 'green';
  return i === 0 ? 'gray' : 'amber';
}

export const TONE_CLS: Record<'gray' | 'amber' | 'green', string> = {
  gray: 'bg-slate-100 text-slate-600 border-slate-200',
  amber: 'bg-amber-50 text-amber-700 border-amber-200',
  green: 'bg-emerald-50 text-emerald-700 border-emerald-200',
};

export function statusLabel(v: string): string {
  return v.replace(/_/g, ' ');
}
