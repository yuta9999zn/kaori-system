import { http, HttpResponse, delay } from "msw";

// MSW handler for F-NEW3 Data Explorer hub overview — mirrors the
// shape of GET /api/v1/data/explorer (data-pipeline router
// data_explorer.py). Lets /p2/data render end-to-end in dev mode
// without needing the data-pipeline service or Postgres in the loop.

const BASE = process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:8080";

const days = (d: number) => new Date(Date.now() - d * 86_400_000).toISOString();

const SNAPSHOT = {
  bronze: {
    file_count:        42,
    row_count_total:   158_204,
    size_gb:           2.7,
    last_ingested_at:  days(0.04),     // ~1h ago
    failed_24h:        1,
  },
  silver: {
    dataset_count:     12,
    row_count_total:   154_900,        // some bronze rows dropped during clean
    quality_avg_pct:   92.4,
    last_processed_at: days(0.5),      // 12h ago
  },
  gold: {
    feature_count:     320,
    row_count_total:   320,            // 1-to-1 customer
    last_aggregated_at: days(1),       // 24h ago
    stale_count:       3,
  },
  recent: [
    {
      id:     "11111111-1111-1111-1111-111111111111",
      layer:  "gold",
      name:   "sales-q1-2026.csv",
      action: "Đã tổng hợp",
      at:     days(1),
      status: "ok",
    },
    {
      id:     "22222222-2222-2222-2222-222222222222",
      layer:  "silver",
      name:   "customers-export.xlsx",
      action: "Đã làm sạch",
      at:     days(0.5),
      status: "ok",
    },
    {
      id:     "33333333-3333-3333-3333-333333333333",
      layer:  "bronze",
      name:   "inventory-march.csv",
      action: "Đã ingest",
      at:     days(0.1),
      status: "ok",
    },
    {
      id:     "44444444-4444-4444-4444-444444444444",
      layer:  "bronze",
      name:   "broken-encoding.csv",
      action: "Thất bại",
      at:     days(0.04),
      status: "fail",
    },
    {
      id:     "55555555-5555-5555-5555-555555555555",
      layer:  "silver",
      name:   "orders-april.parquet",
      action: "Đang xác nhận schema",
      at:     days(0.02),
      status: "running",
    },
  ],
};

export const dataExplorerHandlers = [
  http.get(`${BASE}/api/v1/data/explorer`, async () => {
    await delay(80);
    return HttpResponse.json(SNAPSHOT);
  }),
];
