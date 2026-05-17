"use client";

/**
 * MFA verification — 6-digit OTP step after platform login.
 * Mirrors template `2Kaori MFA Verification.jsx` on the right panel; reuses
 * shared AuthBrandPanel on the left to stay consistent with /login /forgot /reset.
 *
 * Flow:
 *   1. /login (platform admin) → 200 with `mfa_required:true` + `mfa_challenge_token`
 *      → sessionStorage.setItem('kaori.mfa_challenge', token) → router.push('/mfa-verification')
 *   2. This page reads the challenge from sessionStorage (or ?challenge= query fallback),
 *      POSTs to /auth/platform/mfa/verify with the 6-digit code, and on success
 *      stores the access/refresh tokens + redirects to /dashboard.
 *
 * RFC 7807 error codes (K-14) surfaced by /platform/mfa/verify:
 *   AUTH.MFA_INVALID_CODE        → "Mã không đúng. Thử lại."
 *   AUTH.MFA_CHALLENGE_EXPIRED   → "Phiên xác thực hết hạn. Quay lại đăng nhập."
 *   AUTH.MFA_CHALLENGE_INVALID   → "Phiên xác thực không hợp lệ. Quay lại đăng nhập."
 */

import { useEffect, useRef, useState } from "react";
import { useRouter, useSearchParams } from "next/navigation";
import Link from "next/link";
import { ArrowLeft, ShieldCheck } from "lucide-react";
import { authApi } from "@/lib/api/client";
import { useAuth } from "@/lib/auth-store";
import { Button } from "@/components/ui/button";
import { AuthBrandPanel, MobileLogo } from "../_components/BrandPanel";

const CHALLENGE_TTL_SECONDS = 300;
const STORAGE_KEY = "kaori.mfa_challenge";

export default function MfaVerificationPage() {
  const router         = useRouter();
  const searchParams   = useSearchParams();
  const { setAuth }    = useAuth();
  const inputRefs      = useRef<(HTMLInputElement | null)[]>([]);
  const [code,    setCode]      = useState<string[]>(Array(6).fill(""));
  const [error,   setError]     = useState("");
  const [loading, setLoading]   = useState(false);
  const [challenge, setChallenge] = useState<string | null>(null);
  const [countdown, setCountdown] = useState(CHALLENGE_TTL_SECONDS);

  // Hydrate challenge token: sessionStorage > query fallback.
  useEffect(() => {
    const fromStorage = typeof window !== "undefined"
      ? window.sessionStorage.getItem(STORAGE_KEY)
      : null;
    const fromQuery = searchParams.get("challenge");
    const tok = fromStorage ?? fromQuery;
    if (!tok) {
      router.replace("/login");
      return;
    }
    setChallenge(tok);
    inputRefs.current[0]?.focus();
  }, [router, searchParams]);

  // Countdown — challenge expires server-side at 5 minutes by default.
  useEffect(() => {
    if (countdown <= 0) return;
    const t = setTimeout(() => setCountdown((s) => s - 1), 1000);
    return () => clearTimeout(t);
  }, [countdown]);

  function handleChange(value: string, index: number) {
    const digit = value.replace(/\D/g, "").slice(-1);
    const next = [...code];
    next[index] = digit;
    setCode(next);
    if (error) setError("");
    if (digit && index < 5) inputRefs.current[index + 1]?.focus();
  }

  function handleKeyDown(e: React.KeyboardEvent<HTMLInputElement>, index: number) {
    if (e.key === "Backspace" && !code[index] && index > 0) {
      inputRefs.current[index - 1]?.focus();
    } else if (e.key === "ArrowLeft" && index > 0) {
      inputRefs.current[index - 1]?.focus();
    } else if (e.key === "ArrowRight" && index < 5) {
      inputRefs.current[index + 1]?.focus();
    }
  }

  function handlePaste(e: React.ClipboardEvent<HTMLInputElement>) {
    e.preventDefault();
    const pasted = e.clipboardData.getData("text").replace(/\D/g, "").slice(0, 6);
    if (!pasted) return;
    const next = Array(6).fill("");
    for (let i = 0; i < pasted.length; i++) next[i] = pasted[i];
    setCode(next);
    inputRefs.current[Math.min(pasted.length, 5)]?.focus();
    if (error) setError("");
  }

  async function handleVerify(e: React.FormEvent) {
    e.preventDefault();
    if (!challenge) return;
    const joined = code.join("");
    if (joined.length !== 6) {
      setError("Nhập đủ 6 chữ số.");
      return;
    }
    setError("");
    setLoading(true);
    try {
      const { data } = await authApi.platformVerifyMfa(challenge, joined);
      const session = data?.data ?? data;
      setAuth(
        {
          id:    session.admin_id ?? session.adminId,
          email: session.email ?? "",
          role:  session.role,
        },
        session.access_token ?? session.accessToken,
        session.refresh_token ?? session.refreshToken,
      );
      if (session.refresh_token ?? session.refreshToken) {
        localStorage.setItem("kaori.refresh_token", session.refresh_token ?? session.refreshToken);
      }
      sessionStorage.removeItem(STORAGE_KEY);
      router.push("/dashboard");
    } catch (err: unknown) {
      const res    = (err as any)?.response;
      const code   = res?.data?.code ?? res?.data?.type;
      if (code === "AUTH.MFA_INVALID_CODE") {
        setError("Mã không đúng. Thử lại.");
        setCode(Array(6).fill(""));
        inputRefs.current[0]?.focus();
      } else if (code === "AUTH.MFA_CHALLENGE_EXPIRED" || code === "AUTH.MFA_CHALLENGE_INVALID") {
        setError("Phiên xác thực hết hạn. Quay lại đăng nhập.");
        sessionStorage.removeItem(STORAGE_KEY);
      } else {
        setError("Xác thực thất bại. Thử lại hoặc liên hệ quản trị.");
      }
    } finally {
      setLoading(false);
    }
  }

  const filled  = code.every((d) => d !== "");
  const expired = countdown <= 0;

  return (
    <div className="min-h-screen w-full flex bg-canvas overflow-hidden selection:bg-[var(--color-brand-500)]/30">
      <AuthBrandPanel />

      <div className="relative flex w-full lg:w-1/2 flex-col items-center justify-center p-6 sm:p-12">
        <MobileLogo />

        <div
          className={`w-full max-w-[420px] rounded-2xl bg-white p-8 shadow-soft-md border border-[var(--color-subtle)]/60 ${
            error ? "animate-shake border-[var(--color-danger-200)]" : "animate-fade-in"
          }`}
        >
          <div className="flex flex-col space-y-3 mb-8">
            <div className="w-12 h-12 rounded-xl bg-canvas border border-[var(--color-subtle)] flex items-center justify-center mb-2">
              <ShieldCheck className="w-6 h-6 text-[var(--color-brand-500)]" />
            </div>
            <h2 className="font-serif text-3xl font-semibold tracking-tight text-[var(--color-ink)]">
              Xác thực hai bước
            </h2>
            <p className="text-sm text-[var(--color-ink-muted)] leading-relaxed">
              Nhập 6 chữ số từ ứng dụng xác thực (Google Authenticator / Authy).
            </p>
          </div>

          <form onSubmit={handleVerify} className="space-y-6">
            <div className="flex justify-between items-center gap-2">
              {code.map((digit, index) => (
                <input
                  key={index}
                  ref={(el) => {
                    inputRefs.current[index] = el;
                  }}
                  type="text"
                  inputMode="numeric"
                  pattern="\d*"
                  maxLength={1}
                  value={digit}
                  onChange={(e) => handleChange(e.target.value, index)}
                  onKeyDown={(e) => handleKeyDown(e, index)}
                  onPaste={handlePaste}
                  disabled={loading || expired}
                  className={`w-12 h-14 sm:w-14 sm:h-16 text-center text-2xl font-medium rounded-xl border bg-white transition-all duration-200 outline-none focus:scale-105 focus:-translate-y-1 focus:shadow-sm disabled:opacity-50 disabled:cursor-not-allowed ${
                    error
                      ? "border-[var(--color-danger-300)] text-[var(--color-danger-700)] bg-[var(--color-danger-50)]/50 focus:border-[var(--color-danger-400)] focus:ring-2 focus:ring-[var(--color-danger-400)]/20"
                      : "border-[var(--color-subtle)] text-[var(--color-ink)] focus:border-[var(--color-brand-500)] focus:ring-2 focus:ring-[var(--color-brand-500)]/40"
                  }`}
                  aria-label={`Chữ số ${index + 1}`}
                />
              ))}
            </div>

            <div className="h-5 flex items-center justify-center text-sm">
              {error ? (
                <span className="text-[var(--color-danger-600)] font-medium">{error}</span>
              ) : expired ? (
                <span className="text-[var(--color-ink-muted)]">
                  Mã hết hạn. Quay lại đăng nhập để bắt đầu lại.
                </span>
              ) : (
                <span className="text-[var(--color-ink-muted)]">
                  Phiên còn hiệu lực{" "}
                  <span className="font-medium tabular-nums text-[var(--color-ink)]">
                    {Math.floor(countdown / 60)
                      .toString()
                      .padStart(2, "0")}
                    :{(countdown % 60).toString().padStart(2, "0")}
                  </span>
                </span>
              )}
            </div>

            <Button
              type="submit"
              loading={loading}
              disabled={!filled || expired || !challenge}
              className="w-full"
            >
              Xác thực
            </Button>

            <div className="pt-4 text-center text-sm border-t border-[var(--color-subtle)]">
              <Link
                href="/login"
                className="inline-flex items-center font-medium text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] transition-colors group"
              >
                <ArrowLeft className="w-4 h-4 mr-2 group-hover:-translate-x-1 transition-transform" />
                Quay lại đăng nhập
              </Link>
            </div>
          </form>
        </div>
      </div>
    </div>
  );
}
