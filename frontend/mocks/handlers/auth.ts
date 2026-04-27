import { http, HttpResponse, delay } from "msw";

const BASE = "http://localhost:8080";

const MOCK_USER = {
  userId: "user_1abc",
  email: "demo@kaori.io",
  fullName: "Nguyễn Minh Khải",
  role: "MANAGER" as const,
  enterpriseId: "ent_demo1",
  enterpriseName: "Công ty TNHH Demo Kaori",
  accessToken: "mock_access_xxxx",
  refreshToken: "mock_refresh_xxxx",
};

export const authHandlers = [
  http.post(`${BASE}/auth/login`, async ({ request }) => {
    const body = (await request.json()) as { email: string; password: string };
    await delay(400);
    if (body.email === "locked@test.com") {
      return HttpResponse.json({ lockoutRemainingSeconds: 840 }, { status: 423 });
    }
    if (body.email === "error@test.com") {
      return HttpResponse.json({ message: "Invalid credentials" }, { status: 401 });
    }
    return HttpResponse.json({ ...MOCK_USER, email: body.email });
  }),

  http.post(`${BASE}/auth/logout`, async () => {
    await delay(150);
    return HttpResponse.json({ message: "ok" });
  }),

  http.post(`${BASE}/auth/forgot-password`, async () => {
    await delay(500);
    return HttpResponse.json({ message: "ok" });
  }),

  http.post(`${BASE}/auth/reset-password`, async ({ request }) => {
    const body = (await request.json()) as { token: string; newPassword: string };
    await delay(400);
    if (body.token === "invalid") {
      return HttpResponse.json({ message: "Token expired" }, { status: 400 });
    }
    return HttpResponse.json({ message: "ok" });
  }),

  http.post(`${BASE}/auth/refresh`, async () => {
    await delay(200);
    return HttpResponse.json({
      accessToken: "mock_access_refreshed",
      refreshToken: "mock_refresh_refreshed",
    });
  }),

  // Sprint 7 PR D — F-013 onboarding activation. Accepts any KAORI-formatted
  // key for dev convenience; rejects "KAORI-INVALID-KEY" so the error path
  // is testable. Returns the same LoginResponse shape /auth/login uses.
  http.post(`${BASE}/auth/workspace/activate`, async ({ request }) => {
    const body = (await request.json()) as {
      workspaceKey: string; adminEmail: string;
      adminPassword: string; adminName?: string;
    };
    await delay(400);
    if (body.workspaceKey?.toUpperCase().includes("INVALID")) {
      return HttpResponse.json(
        { status: 400, error: "INVALID_KEY", message: "Khoá kích hoạt không hợp lệ hoặc đã được sử dụng." },
        { status: 400 },
      );
    }
    return HttpResponse.json({
      userId:         "user_onboard_1",
      email:          body.adminEmail,
      fullName:       body.adminName ?? "Admin",
      role:           "MANAGER",
      enterpriseId:   "11111111-1111-1111-1111-111111111111",
      enterpriseName: "Pilot tenant (mock)",
      accessToken:    "mock_access_onboard",
      refreshToken:   "mock_refresh_onboard",
    });
  }),
];
