import axios from "axios";

const API_URL = process.env.NEXT_PUBLIC_API_URL || "http://localhost:8080";

export const api = axios.create({
  baseURL: API_URL,
  headers: { "Content-Type": "application/json" },
});

// Attach JWT + Idempotency-Key to every request
api.interceptors.request.use((config) => {
  const token = localStorage.getItem("kaori.access_token");
  if (token) config.headers.Authorization = `Bearer ${token}`;

  // K-13 — gateway IdempotencyFilter rejects POST/PUT/PATCH/DELETE under
  // /api/v1/** without an Idempotency-Key header (400 RFC 7807). Generate a
  // fresh UUID per request so every mutation is dedup-keyed; callers that
  // explicitly want to retry the same logical mutation can override the
  // header before the request reaches this interceptor.
  const method = (config.method ?? "get").toLowerCase();
  const url    = config.url ?? "";
  const isMutation = ["post", "put", "patch", "delete"].includes(method);
  const isApiV1    = url.includes("/api/v1/");
  if (isMutation && isApiV1 && !config.headers["Idempotency-Key"]) {
    config.headers["Idempotency-Key"] = crypto.randomUUID();
  }
  return config;
});

// Auto-refresh on 401. Platform admin tokens (token_kind=platform) refresh via
// /auth/platform/refresh and bounce back to /platform/login on failure; enterprise
// tokens use /auth/refresh and bounce to /login. The kind is stamped at sign-in.
api.interceptors.response.use(
  (res) => res,
  async (err) => {
    if (err.response?.status === 401) {
      const refresh  = localStorage.getItem("kaori.refresh_token");
      const kind     = localStorage.getItem("kaori.token_kind");           // 'platform' | 'enterprise' | null
      const isAdmin  = kind === "platform";
      const loginUrl = isAdmin ? "/platform/login" : "/login";
      if (refresh) {
        try {
          if (isAdmin) {
            const { data } = await axios.post(`${API_URL}/auth/platform/refresh`,
              { refresh_token: refresh });
            const a = data.data ?? data;
            localStorage.setItem("kaori.access_token",  a.access_token  ?? a.accessToken);
            localStorage.setItem("kaori.refresh_token", a.refresh_token ?? a.refreshToken);
            err.config.headers.Authorization = `Bearer ${a.access_token ?? a.accessToken}`;
          } else {
            const { data } = await axios.post(`${API_URL}/auth/refresh`,
              { refreshToken: refresh });
            localStorage.setItem("kaori.access_token",  data.accessToken);
            localStorage.setItem("kaori.refresh_token", data.refreshToken);
            err.config.headers.Authorization = `Bearer ${data.accessToken}`;
          }
          return axios(err.config);
        } catch {
          localStorage.clear();
          window.location.href = loginUrl;
        }
      } else {
        window.location.href = loginUrl;
      }
    }
    return Promise.reject(err);
  }
);

// Auth
export const authApi = {
  login: (email: string, password: string) =>
    api.post("/auth/login", { email, password }),
  logout: () => api.post("/auth/logout"),
  forgotPassword: (email: string) => api.post("/auth/forgot-password", { email }),
  resetPassword: (token: string, newPassword: string) =>
    api.post("/auth/reset-password", { token, newPassword }),
  /** Phase 3 Batch 3.1.a — separate platform admin login. Backend returns
   *  RFC 7807 problem+json on 401/423 (lockout_remaining_seconds in snake
   *  case) and a {data:{access_token, refresh_token, session_id, admin_id,
   *  role, mfa_enabled, expires_in_sec}} envelope on success. */
  platformLogin: (email: string, password: string) =>
    api.post("/auth/platform/login", { email, password }),
  /** Sprint 7 PR D — F-013 onboarding 2-step page POSTs here. The
   *  endpoint validates the workspace activation key, creates the
   *  initial MANAGER user, and returns a tokens pair (caller can
   *  go straight to /dashboard without a separate /login round-trip). */
  activateWorkspace: (workspaceKey: string, adminEmail: string,
                      adminPassword: string, adminName?: string) =>
    api.post("/auth/workspace/activate", {
      workspaceKey, adminEmail, adminPassword, adminName,
    }),
};

// Analytics (ai-orchestrator, routed through gateway)
export const analyticsApi = {
  listTemplates: (detectedTypes: string, detectedPurpose: string | null, rowCount: number) =>
    api.get("/api/v1/analytics/templates", {
      params: {
        detected_types: detectedTypes,
        detected_purpose: detectedPurpose ?? undefined,
        row_count: rowCount,
      },
    }),
  createRun: (runId: string, templates: string[], config: Record<string, unknown>) =>
    api.post("/api/v1/analytics/runs", { run_id: runId, templates, config }),
  getRun: (analysisRunId: string) =>
    api.get(`/api/v1/analytics/runs/${analysisRunId}`),
  listRuns: (limit = 20) =>
    api.get("/api/v1/analytics/runs", { params: { limit } }),
};

// Pipeline
export const pipelineApi = {
  upload: (file: File) => {
    const form = new FormData();
    form.append("file", file);
    return api.post("/api/v1/upload", form, {
      headers: { "Content-Type": "multipart/form-data" },
    });
  },
  getStatus: (runId: string) => api.get(`/api/v1/upload/${runId}/status`),
  getSchema: (runId: string) => api.post("/api/v1/schema", { run_id: runId }),
  confirmSchema: (runId: string, overrides: unknown[]) =>
    api.post("/api/v1/schema/confirm", { run_id: runId, overrides }),
  getCleaningSuggestions: (runId: string) =>
    api.post("/api/v1/clean/suggestions", { run_id: runId }),
  applyCleaningRules: (runId: string, ruleIds: string[]) =>
    api.post("/api/v1/clean/apply", { run_id: runId, rule_ids: ruleIds }),
  analyze: (runId: string, templates: string[], config: unknown, consent: boolean) =>
    api.post("/api/v1/analyze", {
      run_id: runId,
      templates,
      config,
      consent_external_ai: consent,
    }),
  getResults: (runId: string) => api.get(`/api/v1/results/${runId}`),
};

// Dashboard (ai-orchestrator)
export const dashboardApi = {
  getState: () => api.get("/api/v1/dashboard/state"),
  getInsights: (limit = 5) => api.get("/api/v1/insights/feed", { params: { limit } }),
  getBillingSummary: () => api.get("/api/v1/billing/summary"),
};
