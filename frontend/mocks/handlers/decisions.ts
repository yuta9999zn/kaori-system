import { http, HttpResponse, delay } from "msw";

const BASE = process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:8080";

const DECISION_TYPES = [
  "column_map", "cleaning_rule", "template_analysis",
  "language_detect", "purpose_classify", "model_select",
];
const METHODS = ["llm", "fuzzy", "exact", "heuristic", "user_confirmed"];

const MOCK_DECISIONS = Array.from({ length: 60 }, (_, i) => ({
  id:                  `dec-${String(i + 1).padStart(4, "0")}-uuid`,
  decision_id:         `dec-${String(i + 1).padStart(4, "0")}-uuid`,
  decision_type:       DECISION_TYPES[i % DECISION_TYPES.length],
  entity_ref:          ["customer_name", "amount", "date", "phone", "Doanh thu", "Ngày giao dịch"][i % 6],
  subject:             ["customer_name", "amount", "date", "phone", "Doanh thu", "Ngày giao dịch"][i % 6],
  chosen_value:        ["text", "currency", "date", "phone", "currency", "date"][i % 6],
  confidence:          0.55 + ((i * 13) % 45) / 100,
  method:              METHODS[i % METHODS.length],
  alternatives:        [],
  uncertainty_flags:   i % 7 === 0 ? ["LOW_CONFIDENCE"] : [],
  reasoning:           `Mock decision #${i + 1} — heuristic match against language dictionary.`,
  needs_user_confirm:  i % 9 === 0,
  run_id:              `run-${String(((i % 5) + 1)).padStart(4, "0")}-uuid`,
  created_at:          new Date(Date.now() - i * 30 * 60 * 1000).toISOString(),
  // Sprint 7 PR D — North Star manual toggle. Pretend every 5th row is
  // already actioned so the dev-mode page renders both states.
  is_actioned:         i % 5 === 0,
  actioned_at:         i % 5 === 0
                          ? new Date(Date.now() - i * 30 * 60 * 1000 + 60_000).toISOString()
                          : null,
}));

export const decisionsHandlers = [
  // ── List (cursor-paginated, F-029) ─────────────────────────────────────────
  http.get(`${BASE}/api/v1/decisions`, async ({ request }) => {
    const url    = new URL(request.url);
    const limit  = Math.min(Number(url.searchParams.get("limit") ?? 50), 500);
    const cursor = url.searchParams.get("cursor");
    const type   = url.searchParams.get("type");
    const q      = url.searchParams.get("q");

    let filtered = MOCK_DECISIONS;
    if (type) {
      const types = type.split(",").map((s) => s.trim());
      filtered = filtered.filter((d) => types.includes(d.decision_type));
    }
    if (q) {
      const needle = q.toLowerCase();
      filtered = filtered.filter((d) =>
        (d.subject ?? "").toLowerCase().includes(needle) ||
        (d.reasoning ?? "").toLowerCase().includes(needle) ||
        (d.chosen_value ?? "").toLowerCase().includes(needle)
      );
    }

    const startIdx = cursor ? Number(decodeURIComponent(cursor)) : 0;
    const slice    = filtered.slice(startIdx, startIdx + limit);
    const hasMore  = startIdx + limit < filtered.length;

    await delay(180);
    return HttpResponse.json({
      data: slice,
      meta: {
        cursor:      hasMore ? String(startIdx + limit) : null,
        limit,
        count:       slice.length,
        has_more:    hasMore,
        request_id:  crypto.randomUUID(),
        trace_id:    null,
        server_time: new Date().toISOString(),
      },
    });
  }),

  // ── Action toggle (Sprint 7 PR D — North Star manual) ─────────────────────
  http.post(`${BASE}/api/v1/decisions/:id/action`, async ({ params, request }) => {
    const id   = String(params.id);
    const body = (await request.json()) as { is_actioned: boolean; notes?: string };
    const row  = MOCK_DECISIONS.find((d) => d.decision_id === id);
    if (!row) {
      return new HttpResponse(JSON.stringify({
        type: "/docs/errors/decision-not-found",
        title: "Decision not found",
        status: 404,
        detail: id,
      }), { status: 404, headers: { "Content-Type": "application/problem+json" } });
    }
    row.is_actioned = body.is_actioned;
    row.actioned_at = body.is_actioned ? new Date().toISOString() : null;
    await delay(150);
    return HttpResponse.json({
      data: {
        decision_id:  id,
        is_actioned:  row.is_actioned,
        actioned_at:  row.actioned_at,
        notes:        body.notes ?? null,
        updated_at:   new Date().toISOString(),
      },
    });
  }),

  // ── CSV export (UTF-8 BOM, F-029) ──────────────────────────────────────────
  http.get(`${BASE}/api/v1/decisions/export.csv`, async () => {
    const header = "decision_id,created_at,decision_type,subject,chosen_value,"
                 + "confidence,method,needs_user_confirm,uncertainty_flags,"
                 + "reasoning,run_id\n";
    const rows = MOCK_DECISIONS.slice(0, 5).map((d) => [
      d.decision_id, d.created_at, d.decision_type, d.subject, d.chosen_value,
      d.confidence.toFixed(4), d.method, String(d.needs_user_confirm),
      d.uncertainty_flags.join("|"), d.reasoning, d.run_id,
    ].join(",")).join("\n");
    // Prepend the UTF-8 BOM so Vietnamese Excel renders diacritics correctly.
    const body = "﻿" + header + rows + "\n";
    await delay(220);
    return new HttpResponse(body, {
      headers: {
        "Content-Type":        "text/csv; charset=utf-8",
        "Content-Disposition": `attachment; filename="kaori-decisions-mock.csv"`,
      },
    });
  }),
];
