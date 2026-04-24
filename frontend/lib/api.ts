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

  const res = await fetch(`${BASE}${path}`, { ...init, headers });
  const text = await res.text();
  const json = text ? JSON.parse(text) : null;

  if (!res.ok) {
    const err: ApiError = {
      status: res.status,
      error: json?.error ?? 'unknown',
      message: json?.message ?? res.statusText,
      trace_id: json?.trace_id,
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
