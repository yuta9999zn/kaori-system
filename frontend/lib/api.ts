/**
 * Typed fetch wrapper. Reads JWT from localStorage, auto-attaches
 * Authorization header, parses JSON, throws on non-2xx.
 *
 * Components from Kise AI that use api() can be imported as-is.
 * Kaori-specific API domains (authApi, pipelineApi, etc.) remain in
 * lib/api/client.ts (axios-based with auto-refresh).
 */

export interface ApiError {
  status: number;
  error: string;
  message: string;
  /** RFC 7807 type URI when the server returns application/problem+json. */
  type?: string;
  /** RFC 7807 detail. Falls back to legacy { message } if absent. */
  detail?: string;
  /** Phase 2 #1 — canonical machine-readable code (DOMAIN.NAME). The FE
   *  maps this to an i18n bundle entry; falls back to `message` for
   *  display when the code isn't recognised. Always emitted by the
   *  gateway + auth-service + the four Python services. */
  code?: string;
  /** 3.1.b — present on 423 responses from /security/mfa/verify. */
  lockout_remaining_seconds?: number;
  trace_id?: string;
}

const BASE = process.env.NEXT_PUBLIC_API_URL ?? 'http://localhost:8080';

export async function api<T>(
  path: string,
  init: RequestInit = {},
): Promise<T> {
  const headers = new Headers(init.headers);
  headers.set('Accept', 'application/json');
  if (!(init.body instanceof FormData)) {
    headers.set('Content-Type', 'application/json');
  }
  const token =
    typeof window !== 'undefined' ? localStorage.getItem('kaori.access_token') : null;
  if (token) headers.set('Authorization', `Bearer ${token}`);

  // K-13 — gateway IdempotencyFilter rejects POST/PUT/PATCH/DELETE under
  // /api/v1/** without an Idempotency-Key header (400 RFC 7807). Generate a
  // fresh UUID per call so every mutation is dedup-keyed; callers that want
  // to retry the same logical mutation can pass init.headers['Idempotency-Key']
  // explicitly and we won't overwrite it.
  const method = (init.method ?? 'GET').toUpperCase();
  if (
    ['POST', 'PUT', 'PATCH', 'DELETE'].includes(method) &&
    path.startsWith('/api/v1/') &&
    !headers.has('Idempotency-Key')
  ) {
    headers.set('Idempotency-Key', crypto.randomUUID());
  }

  const res = await fetch(`${BASE}${path}`, { ...init, headers });
  const text = await res.text();
  const json = text ? JSON.parse(text) : null;

  if (!res.ok) {
    // RFC 7807 envelopes from auth-service / gateway use { type, title,
    // status, detail }; legacy responses use { error, message }. Pull
    // human-readable text from whichever shape applies. The `message`
    // field is what existing components render — preserve it as the
    // single hand-off so call sites don't all need to learn the new shape.
    const humanMsg = json?.detail
                  ?? json?.title
                  ?? json?.message
                  ?? res.statusText;
    const err: ApiError = {
      status:    res.status,
      error:     json?.error ?? json?.title ?? 'unknown',
      message:   humanMsg,
      type:      json?.type,
      detail:    json?.detail,
      code:      json?.code,
      lockout_remaining_seconds: json?.lockout_remaining_seconds,
      trace_id:  json?.trace_id,
    };
    throw err;
  }
  return json as T;
}

export const getAccessToken = () =>
  typeof window !== 'undefined' ? localStorage.getItem('kaori.access_token') : null;

export function setAccessToken(token: string | null) {
  if (typeof window === 'undefined') return;
  if (token) localStorage.setItem('kaori.access_token', token);
  else localStorage.removeItem('kaori.access_token');
}
