/**
 * P1 Platform Manager — typed API client.
 *
 * Mirrors the auth-service controllers and the contracts the frontend depends
 * on. Endpoints marked PENDING are referenced by Batch 1 UI but the backend
 * route does not exist yet (will 404 in production until step-2 backend work
 * lands). Field shapes here ARE the contract that the backend must match.
 *
 *   ✅ implemented in WorkspaceController / PlatformController:
 *      - listWorkspaces, createWorkspace, updateWorkspace, deleteWorkspace
 *      - listKeys, generateKey, revokeKey
 *
 *   ⏳ PENDING (frontend stubs out, backend builds in step 2):
 *      - getWorkspace                              → GET    /api/v1/platform/workspaces/{id}
 *      - listWorkspaceMembers / inviteMember /
 *        updateMemberRole / removeMember           → /workspaces/{id}/members[/{userId}]
 *      - getWorkspaceBilling                       → GET    /workspaces/{id}/billing
 *      - listWorkspaceAudit                        → GET    /workspaces/{id}/audit
 *      - listAdmins / getAdmin / inviteAdmin /
 *        updateAdmin / resetAdminPassword          → /api/v1/platform/admins[/{id}[/reset-password]]
 */
import { api } from '@/lib/api';

// ────────────────────────────────────────────────────────────────────────────
// Shared envelopes
// ────────────────────────────────────────────────────────────────────────────
export interface Envelope<T>  { data: T }
export interface CursorPage<T> {
  data: T[];
  meta: { cursor: string | null; total: number };
}

// ────────────────────────────────────────────────────────────────────────────
// Workspaces — F-008
// ────────────────────────────────────────────────────────────────────────────
export type WsStatus = 'active' | 'inactive' | 'suspended';

export interface Workspace {
  workspace_id: string;
  name:         string;
  plan_code:    string;
  industry:     string;
  status:       WsStatus;
  created_at:   string;
  updated_at:   string;
}

export interface CreateWorkspaceBody {
  name:      string;
  plan_code: string;
  industry?: string;
}
export interface UpdateWorkspaceBody {
  name?:      string;
  plan_code?: string;
  status?:    WsStatus;
}

export const workspaceApi = {
  list: (cursor?: string | null, limit = 50) => {
    const qs = new URLSearchParams();
    qs.set('limit', String(limit));
    if (cursor) qs.set('cursor', cursor);
    return api<CursorPage<Workspace>>(`/api/v1/platform/workspaces?${qs}`);
  },
  /** ⏳ PENDING backend: GET /api/v1/platform/workspaces/{id} */
  get: (id: string) =>
    api<Envelope<Workspace>>(`/api/v1/platform/workspaces/${id}`),

  create: (body: CreateWorkspaceBody) =>
    api<Envelope<Workspace>>(`/api/v1/platform/workspaces`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),

  update: (id: string, body: UpdateWorkspaceBody) =>
    api<Envelope<Workspace>>(`/api/v1/platform/workspaces/${id}`, {
      method: 'PATCH',
      body: JSON.stringify(body),
    }),

  softDelete: (id: string) =>
    api<Envelope<{ workspace_id: string; status: WsStatus }>>(
      `/api/v1/platform/workspaces/${id}`,
      { method: 'DELETE' },
    ),
};

// ────────────────────────────────────────────────────────────────────────────
// Workspace members — PENDING backend
// ────────────────────────────────────────────────────────────────────────────
export type MemberRole   = 'MANAGER' | 'OPERATOR' | 'ANALYST' | 'VIEWER';
export type MemberStatus = 'active' | 'pending' | 'inactive';

export interface WorkspaceMember {
  user_id:      string;
  email:        string;
  full_name:    string | null;
  role:         MemberRole;
  status:       MemberStatus;
  last_login_at: string | null;
  created_at:   string;
}

export interface InviteMemberBody {
  email: string;
  role:  MemberRole;
}

export const workspaceMemberApi = {
  /** ⏳ PENDING: GET /api/v1/platform/workspaces/{id}/members */
  list: (workspaceId: string) =>
    api<Envelope<WorkspaceMember[]>>(
      `/api/v1/platform/workspaces/${workspaceId}/members`,
    ),

  /** ⏳ PENDING: POST /api/v1/platform/workspaces/{id}/members */
  invite: (workspaceId: string, body: InviteMemberBody) =>
    api<Envelope<WorkspaceMember>>(
      `/api/v1/platform/workspaces/${workspaceId}/members`,
      { method: 'POST', body: JSON.stringify(body) },
    ),

  /** ⏳ PENDING: PATCH /api/v1/platform/workspaces/{id}/members/{userId} */
  updateRole: (workspaceId: string, userId: string, role: MemberRole) =>
    api<Envelope<WorkspaceMember>>(
      `/api/v1/platform/workspaces/${workspaceId}/members/${userId}`,
      { method: 'PATCH', body: JSON.stringify({ role }) },
    ),

  /** ⏳ PENDING: DELETE /api/v1/platform/workspaces/{id}/members/{userId} */
  remove: (workspaceId: string, userId: string) =>
    api<Envelope<{ user_id: string }>>(
      `/api/v1/platform/workspaces/${workspaceId}/members/${userId}`,
      { method: 'DELETE' },
    ),
};

// ────────────────────────────────────────────────────────────────────────────
// Workspace billing summary — PENDING backend
// (Phase-1 source of truth: enterprise_monthly_billing table)
// ────────────────────────────────────────────────────────────────────────────
export interface WorkspaceBillingSummary {
  workspace_id:        string;
  plan_code:           string;
  billing_month:       string;             // 'YYYY-MM'
  unique_customers:    number;             // billable unit, K-11
  quota:               number;
  overage_units:       number;
  base_amount_vnd:     number;
  overage_amount_vnd:  number;
  total_amount_vnd:    number;
  quota_warn_at_pct:   number;             // 80 / 95
  status:              'normal' | 'warn' | 'critical' | 'overage';
  next_invoice_date:   string | null;
}

export const workspaceBillingApi = {
  /** ⏳ PENDING: GET /api/v1/platform/workspaces/{id}/billing */
  get: (workspaceId: string) =>
    api<Envelope<WorkspaceBillingSummary>>(
      `/api/v1/platform/workspaces/${workspaceId}/billing`,
    ),
};

// ────────────────────────────────────────────────────────────────────────────
// Workspace audit log — PENDING backend
// (Phase-1 source: decision_audit_log + auth events; cursor-paginated)
// ────────────────────────────────────────────────────────────────────────────
export interface AuditEvent {
  event_id:    string;
  event_type:  string;             // e.g. 'workspace.updated', 'member.invited'
  actor_email: string | null;      // null for system events
  actor_role:  string | null;
  resource:    string | null;      // free-form short label
  detail:      string | null;
  ip_address:  string | null;
  created_at:  string;
}

export const workspaceAuditApi = {
  /** ⏳ PENDING: GET /api/v1/platform/workspaces/{id}/audit?cursor=&limit= */
  list: (workspaceId: string, cursor?: string | null, limit = 50) => {
    const qs = new URLSearchParams();
    qs.set('limit', String(limit));
    if (cursor) qs.set('cursor', cursor);
    return api<CursorPage<AuditEvent>>(
      `/api/v1/platform/workspaces/${workspaceId}/audit?${qs}`,
    );
  },
};

// ────────────────────────────────────────────────────────────────────────────
// Platform admins — PENDING backend (no PlatformAdminController exists yet)
// ────────────────────────────────────────────────────────────────────────────
export type PlatformRole = 'SUPER_ADMIN' | 'ADMIN' | 'SUPPORT';

export interface PlatformAdmin {
  id:            string;
  email:         string;
  full_name:     string | null;
  role:          PlatformRole;
  is_active:     boolean;
  mfa_enabled:   boolean;
  last_login_at: string | null;
  created_at:    string;
}

export interface InviteAdminBody {
  email:     string;
  full_name: string;
  role:      PlatformRole;
}
export interface UpdateAdminBody {
  role?:      PlatformRole;
  is_active?: boolean;
  full_name?: string;
}

export const platformAdminApi = {
  /** ✅ Frontend already calls this — backend not yet implemented */
  list: () =>
    api<Envelope<PlatformAdmin[]>>(`/api/v1/platform/admins`),

  /** ⏳ PENDING: GET /api/v1/platform/admins/{id} */
  get: (id: string) =>
    api<Envelope<PlatformAdmin>>(`/api/v1/platform/admins/${id}`),

  /** ⏳ PENDING: POST /api/v1/platform/admins */
  invite: (body: InviteAdminBody) =>
    api<Envelope<PlatformAdmin>>(`/api/v1/platform/admins`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),

  /** ⏳ PENDING: PATCH /api/v1/platform/admins/{id} */
  update: (id: string, body: UpdateAdminBody) =>
    api<Envelope<PlatformAdmin>>(`/api/v1/platform/admins/${id}`, {
      method: 'PATCH',
      body: JSON.stringify(body),
    }),

  /** ⏳ PENDING: POST /api/v1/platform/admins/{id}/reset-password */
  resetPassword: (id: string) =>
    api<Envelope<{ id: string; reset_token_sent_to: string }>>(
      `/api/v1/platform/admins/${id}/reset-password`,
      { method: 'POST' },
    ),
};
