'use client';
/**
 * Dashboard domain hooks — the first per-domain query hooks built on
 * `useApiQuery` (S0b FE foundation). Each maps 1:1 to an ai-orchestrator
 * endpoint behind the gateway (:8080). Types mirror the routers exactly
 * (no `any`). Independent queries so a slow one (insights → LLM) never
 * blocks the cheap SQL tiles — same contract as the reference page.
 *
 * Backend (via gateway):
 *   GET /api/v1/dashboard/state       — 5-state machine
 *   GET /api/v1/dashboard/north-star  — ROI headline (North Star metric)
 *   GET /api/v1/billing/summary       — K-11 quota usage
 *   GET /api/v1/insights/feed         — AI insight cards (LLM, may be slow)
 */
import { useApiQuery } from './use-api-query';

export type DashboardStateName =
  | 'no_data'
  | 'first_upload'
  | 'pending_review'
  | 'analysis_ready'
  | 'results_ready';

export interface DashboardState {
  state: DashboardStateName;
  run_id: string | null;
  pipeline_status?: string;
  analysis_run_id?: string | null;
  templates_run?: string[];
  kpis?: Array<{ template: string; title: string; data: Record<string, unknown> }>;
}

export interface NorthStar {
  total_at_risk_vnd: number;
  resolved_vnd: number;
  resolution_rate_pct: number;
  actioned_count: number;
  at_risk_count: number;
}

export interface BillingSummary {
  month: string | null;
  unique_customers: number;
  monthly_quota: number | null;
  plan_code: string;
  usage_pct: number;
}

export interface InsightsFeed {
  insights: Array<{
    id: string;
    title: string;
    body: string;
    category: string;
    /** CR-0018 — điểm khớp giữa số trong câu và số đo được (0 = không khớp gì). */
    grounding_score?: number;
    /** Các số trong câu KHÔNG tìm thấy trong dữ liệu đo được. */
    flagged_claims?: string[];
    /** Câu cảnh báo do BE soạn sẵn khi có số chưa kiểm chứng. */
    disclaimer?: string | null;
  }>;
  note?: string;
  /** BE đang sinh insight ở chạy nền — client nên hỏi lại sau vài giây. */
  generating?: boolean;
  /** Kết quả lấy từ cache (không tốn lần gọi mô hình nào). */
  cached?: boolean;
}

export const useDashboardState = () =>
  useApiQuery<DashboardState>(['dashboard', 'state'], '/api/v1/dashboard/state');

export const useNorthStar = () =>
  useApiQuery<NorthStar>(['dashboard', 'north-star'], '/api/v1/dashboard/north-star');

export const useBillingSummary = () =>
  useApiQuery<BillingSummary>(['dashboard', 'billing'], '/api/v1/billing/summary');

/**
 * Insight của trang chủ. BE không gọi LLM trong request path nữa: lần đầu nó
 * trả `generating=true` rồi sinh ở chạy nền, nên client phải HỎI LẠI cho tới
 * khi có kết quả — nếu không người dùng phải tự bấm F5, và như thế thì việc
 * chuyển sang chạy nền chẳng giải quyết được gì cho họ.
 *
 * Hỏi lại mỗi 6 giây và DỪNG ngay khi có insight (hoặc khi BE bảo chưa có
 * phân tích nào) — không để một tab mở quên đó gõ cửa mãi.
 */
export const useInsightsFeed = (limit = 5) =>
  useApiQuery<InsightsFeed>(
    ['dashboard', 'insights', limit],
    `/api/v1/insights/feed?limit=${limit}`,
    {
      refetchInterval: (query) =>
        query.state.data?.generating ? 6000 : false,
    },
  );
