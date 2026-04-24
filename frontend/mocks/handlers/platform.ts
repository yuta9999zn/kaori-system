import { http, HttpResponse, delay } from "msw";

const BASE = "http://localhost:8080";

const MOCK_WORKSPACES = [
  { id: "ent_1", name: "Công ty TNHH Demo Kaori",      plan: "STARTER",    status: "active",   user_count: 5,  run_count: 28, created_at: "2025-01-10T08:00:00Z" },
  { id: "ent_2", name: "Tập đoàn Thương Mại ABC",       plan: "BUSINESS",   status: "active",   user_count: 12, run_count: 94, created_at: "2025-02-01T09:00:00Z" },
  { id: "ent_3", name: "Chuỗi Bán Lẻ XYZ Việt Nam",    plan: "ENTERPRISE", status: "active",   user_count: 31, run_count: 312, created_at: "2025-02-15T10:00:00Z" },
  { id: "ent_4", name: "Startup FinTech MNO",           plan: "STARTER",    status: "trial",    user_count: 2,  run_count: 7,  created_at: "2025-04-20T08:00:00Z" },
  { id: "ent_5", name: "Công ty Logistics PQR",         plan: "BUSINESS",   status: "suspended",user_count: 8,  run_count: 45, created_at: "2025-03-10T11:00:00Z" },
];

const MOCK_PLATFORM_ADMINS = [
  { id: "padm_1", email: "superadmin@kaori.io",  full_name: "Kaori System Admin", role: "SUPER_ADMIN", is_active: true,  created_at: "2025-01-01T00:00:00Z" },
  { id: "padm_2", email: "support@kaori.io",     full_name: "Hỗ trợ kỹ thuật",   role: "SUPPORT",     is_active: true,  created_at: "2025-01-15T08:00:00Z" },
  { id: "padm_3", email: "admin2@kaori.io",      full_name: "Quản trị viên 2",    role: "ADMIN",       is_active: true,  created_at: "2025-02-01T09:00:00Z" },
];

const MOCK_PLATFORM_STATS = {
  total_workspaces:  5,
  active_workspaces: 3,
  total_users:       58,
  total_runs:        486,
  runs_today:        14,
  ollama_online:     true,
  kafka_lag:         0,
  p95_latency_ms:    420,
};

export const platformHandlers = [
  http.get(`${BASE}/api/v1/platform/workspaces`, async ({ request }) => {
    const url = new URL(request.url);
    const page  = Number(url.searchParams.get("page")  ?? 1);
    const limit = Number(url.searchParams.get("limit") ?? 20);
    await delay(250);
    const start = (page - 1) * limit;
    return HttpResponse.json({
      data:  MOCK_WORKSPACES.slice(start, start + limit),
      total: MOCK_WORKSPACES.length,
      page,
      limit,
    });
  }),

  http.post(`${BASE}/api/v1/platform/workspaces`, async ({ request }) => {
    const body = await request.json() as { name: string; plan: string };
    await delay(400);
    const ws = {
      id: `ent_${Date.now()}`,
      name: body.name,
      plan: body.plan,
      status: "trial",
      user_count: 0,
      run_count: 0,
      created_at: new Date().toISOString(),
    };
    MOCK_WORKSPACES.push(ws);
    return HttpResponse.json({ data: ws }, { status: 201 });
  }),

  http.get(`${BASE}/api/v1/platform/stats`, async () => {
    await delay(200);
    return HttpResponse.json({ data: MOCK_PLATFORM_STATS });
  }),

  http.get(`${BASE}/api/v1/platform/admins`, async () => {
    await delay(200);
    return HttpResponse.json({ data: MOCK_PLATFORM_ADMINS });
  }),
];
