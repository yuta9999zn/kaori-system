import axios from "axios";

const API_URL = process.env.NEXT_PUBLIC_API_URL || "http://localhost:8080";

export const api = axios.create({
  baseURL: API_URL,
  headers: { "Content-Type": "application/json" },
});

// Attach JWT to every request
api.interceptors.request.use((config) => {
  const token = localStorage.getItem("kaori.access_token");
  if (token) config.headers.Authorization = `Bearer ${token}`;
  return config;
});

// Auto-refresh on 401
api.interceptors.response.use(
  (res) => res,
  async (err) => {
    if (err.response?.status === 401) {
      const refresh = localStorage.getItem("kaori.refresh_token");
      if (refresh) {
        try {
          const { data } = await axios.post(`${API_URL}/auth/refresh`, { refreshToken: refresh });
          localStorage.setItem("kaori.access_token", data.accessToken);
          localStorage.setItem("kaori.refresh_token", data.refreshToken);
          err.config.headers.Authorization = `Bearer ${data.accessToken}`;
          return axios(err.config);
        } catch {
          localStorage.clear();
          window.location.href = "/login";
        }
      } else {
        window.location.href = "/login";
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
