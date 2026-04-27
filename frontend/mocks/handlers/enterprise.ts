import { http, HttpResponse, delay } from "msw";

const BASE = "http://localhost:8080";

// Shape mirrors auth-service EnterpriseSettingsController.toJson (F-016).
// FE settings page reads `consent_external_ai` + the LocalePicker reads
// `locale`; the rest are forward-compatible fields the BE now exposes.
const MOCK_SETTINGS = {
  enterprise_id: "11111111-1111-1111-1111-111111111111",
  enterprise_name: "Công ty TNHH Demo Kaori",
  locale: "vi",
  theme: "light",
  consent_external_ai: false,
  notification_email: true,
  branding_logo_url: null,
  branding_accent_color: null,
  created_at: "2026-04-01T00:00:00Z",
  updated_at: "2026-04-27T00:00:00Z",
};

const MOCK_USERS = [
  { id: "user_1", email: "admin@kaori.io",      full_name: "Nguyễn Minh Khải",  role: "MANAGER",  is_active: true,  created_at: "2025-01-10T08:00:00Z" },
  { id: "user_2", email: "analyst1@kaori.io",   full_name: "Trần Thị Lan",       role: "ANALYST",  is_active: true,  created_at: "2025-02-14T09:30:00Z" },
  { id: "user_3", email: "ops@kaori.io",        full_name: "Lê Văn Đức",         role: "OPERATOR", is_active: true,  created_at: "2025-03-01T10:00:00Z" },
  { id: "user_4", email: "viewer@kaori.io",     full_name: "Phạm Thị Hoa",       role: "VIEWER",   is_active: true,  created_at: "2025-03-15T11:00:00Z" },
  { id: "user_5", email: "analyst2@kaori.io",   full_name: "Hoàng Văn Nam",      role: "ANALYST",  is_active: false, created_at: "2025-04-01T08:45:00Z" },
];

export const enterpriseHandlers = [
  http.get(`${BASE}/api/v1/enterprises/me/settings`, async () => {
    await delay(200);
    return HttpResponse.json({ data: MOCK_SETTINGS });
  }),

  http.patch(`${BASE}/api/v1/enterprises/me/settings`, async ({ request }) => {
    const body = await request.json() as Record<string, unknown>;
    await delay(300);
    Object.assign(MOCK_SETTINGS, body, { updated_at: new Date().toISOString() });
    return HttpResponse.json({ data: MOCK_SETTINGS });
  }),

  http.get(`${BASE}/api/v1/enterprises/users`, async ({ request }) => {
    const url = new URL(request.url);
    const page  = Number(url.searchParams.get("page")  ?? 1);
    const limit = Number(url.searchParams.get("limit") ?? 20);
    await delay(250);
    const start = (page - 1) * limit;
    return HttpResponse.json({
      data:  MOCK_USERS.slice(start, start + limit),
      total: MOCK_USERS.length,
      page,
      limit,
    });
  }),
];
