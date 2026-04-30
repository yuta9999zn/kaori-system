"use client";

/**
 * Platform admin MFA verification — second leg of the 2-step gate.
 *
 * <p>Shape mirrors the template <code>2Kaori MFA Verification.jsx</code> at
 * <code>D:\Kaori Document\frontend template\platform tenant\</code>, adapted
 * to TOTP semantics (no "Resend code" — TOTP rolls every 30s
 * automatically; we surface a live countdown instead).
 *
 * <p>Flow:
 *  1. Lands here from <code>/platform/login</code> with
 *     <code>kaori.mfa_challenge_token</code> + email + expires_at in
 *     sessionStorage. If missing, redirects back to the login page.
 *  2. 6-digit OTP input with auto-advance, paste support, backspace nav,
 *     auto-submit when complete.
 *  3. POST /auth/platform/mfa/verify → on success setAuth + redirect to
 *     /platform. On failure (401), shake the inputs and clear them.
 *  4. RFC 7807 codes drive copy:
 *       - AUTH.MFA_INVALID_CODE        → "Mã không đúng" (shake, retry)
 *       - AUTH.MFA_CHALLENGE_EXPIRED   → bounce to /platform/login
 *       - AUTH.MFA_CHALLENGE_INVALID   → bounce to /platform/login
 */

import { useEffect, useRef, useState } from "react";
import { useRouter } from "next/navigation";
import Link from "next/link";
import { ArrowLeft, ShieldCheck } from "lucide-react";
import { authApi } from "@/lib/api/client";
import { useAuth, type Role } from "@/lib/auth-store";
import { Button } from "@/components/ui/button";
import { KaoriLogo } from "@/components/brand/KaoriLogo";

const TOTP_STEP_SECONDS = 30;

export default function PlatformMfaVerifyPage() {
  const router = useRouter();
  const { setAuth } = useAuth();

  // Hydrated from sessionStorage on mount. We don't read on the server side
  // — the redirect-when-missing check has to happen client-side because
  // sessionStorage is not available during SSR.
  const [challengeToken, setChallengeToken] = useState<string | null>(null);
  const [email,          setEmail]          = useState<string>("");
  const [expiresAt,      setExpiresAt]      = useState<number>(0);

  const [code,    setCode]    = useState<string[]>(Array(6).fill(""));
  const [error,   setError]   = useState<string>("");
  const [shake,   setShake]   = useState<boolean>(false);
  const [loading, setLoading] = useState<boolean>(false);

  /** Seconds until the current TOTP step rolls. Decrements every 1s. */
  const [stepRemaining, setStepRemaining] = useState<number>(
    TOTP_STEP_SECONDS - (Math.floor(Date.now() / 1000) % TOTP_STEP_SECONDS),
  );

  /** Seconds until the challenge JWT itself expires (5 min from issue). */
  const [challengeRemaining, setChallengeRemaining] = useState<number>(0);

  const inputRefs = useRef<(HTMLInputElement | null)[]>([]);

  // ─── Hydrate sessionStorage state on mount ────────────────────────────
  useEffect(() => {
    const t = sessionStorage.getItem("kaori.mfa_challenge_token");
    const e = sessionStorage.getItem("kaori.mfa_challenge_email");
    const x = sessionStorage.getItem("kaori.mfa_challenge_expires_at");
    if (!t || !x) {
      router.replace("/platform/login");
      return;
    }
    setChallengeToken(t);
    setEmail(e ?? "");
    setExpiresAt(Number(x));
  }, [router]);

  // ─── Countdown timers ─────────────────────────────────────────────────
  useEffect(() => {
    const id = setInterval(() => {
      setStepRemaining(TOTP_STEP_SECONDS - (Math.floor(Date.now() / 1000) % TOTP_STEP_SECONDS));
      if (expiresAt > 0) {
        const left = Math.max(0, Math.ceil((expiresAt - Date.now()) / 1000));
        setChallengeRemaining(left);
        if (left === 0) {
          // Challenge JWT expired — bounce to login. The verify call would
          // 401 anyway; the redirect saves a round trip.
          sessionStorage.removeItem("kaori.mfa_challenge_token");
          sessionStorage.removeItem("kaori.mfa_challenge_email");
          sessionStorage.removeItem("kaori.mfa_challenge_expires_at");
          router.replace("/platform/login?mfa_expired=1");
        }
      }
    }, 1000);
    return () => clearInterval(id);
  }, [expiresAt, router]);

  // ─── Auto-submit when all 6 digits filled ─────────────────────────────
  useEffect(() => {
    const filled = code.every((d) => d !== "");
    if (filled && !loading && !error && challengeToken) {
      void handleVerify(code.join(""));
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [code]);

  async function handleVerify(fullCode: string) {
    if (!challengeToken || fullCode.length !== 6) return;
    setLoading(true);
    setError("");
    try {
      const res = await authApi.platformVerifyMfa(challengeToken, fullCode);
      const d = (res.data?.data ?? res.data) as {
        access_token:  string;
        refresh_token: string;
        session_id?:   string;
        admin_id:      string;
        role:          Role;
      };
      // Burn the one-time challenge from sessionStorage now that we've
      // exchanged it for a real session.
      sessionStorage.removeItem("kaori.mfa_challenge_token");
      sessionStorage.removeItem("kaori.mfa_challenge_email");
      sessionStorage.removeItem("kaori.mfa_challenge_expires_at");
      setAuth(
        {
          id:         d.admin_id,
          email,
          role:       d.role,
          session_id: d.session_id,
        },
        d.access_token,
        d.refresh_token,
        "platform",
      );
      router.push("/platform");
    } catch (err: unknown) {
      const res = (err as { response?: { status?: number; data?: { code?: string } } })?.response;
      const code = res?.data?.code;
      if (code === "AUTH.MFA_CHALLENGE_EXPIRED" || code === "AUTH.MFA_CHALLENGE_INVALID") {
        // Burned challenge — push back to login with a hint.
        sessionStorage.removeItem("kaori.mfa_challenge_token");
        sessionStorage.removeItem("kaori.mfa_challenge_email");
        sessionStorage.removeItem("kaori.mfa_challenge_expires_at");
        router.replace("/platform/login?mfa_expired=1");
        return;
      }
      // Default: invalid code. Shake + clear so the user can retype.
      setError("Mã xác thực không đúng. Vui lòng thử lại.");
      setShake(true);
      setCode(Array(6).fill(""));
      setTimeout(() => setShake(false), 500);
      inputRefs.current[0]?.focus();
    } finally {
      setLoading(false);
    }
  }

  // ─── OTP input handlers (mirror the template) ─────────────────────────
  function handleKeyDown(e: React.KeyboardEvent<HTMLInputElement>, index: number) {
    if (e.key === "Backspace") {
      if (!code[index] && index > 0) {
        const next = [...code];
        next[index - 1] = "";
        setCode(next);
        inputRefs.current[index - 1]?.focus();
      }
    } else if (e.key === "ArrowLeft" && index > 0) {
      inputRefs.current[index - 1]?.focus();
    } else if (e.key === "ArrowRight" && index < 5) {
      inputRefs.current[index + 1]?.focus();
    }
  }

  function handleChange(e: React.ChangeEvent<HTMLInputElement>, index: number) {
    const value = e.target.value;
    if (!/^\d*$/.test(value)) return;
    const next = [...code];
    if (value.length > 1) {
      const pasted = value.slice(0, 6).split("");
      for (let i = 0; i < pasted.length && index + i < 6; i++) {
        next[index + i] = pasted[i];
      }
      setCode(next);
      const nextIdx = Math.min(index + pasted.length, 5);
      inputRefs.current[nextIdx]?.focus();
      return;
    }
    next[index] = value;
    setCode(next);
    if (value && index < 5) inputRefs.current[index + 1]?.focus();
    if (error) setError("");
  }

  function handlePaste(e: React.ClipboardEvent<HTMLInputElement>) {
    e.preventDefault();
    const pasted = e.clipboardData.getData("text").replace(/\D/g, "").slice(0, 6);
    if (!pasted) return;
    const next = [...code];
    for (let i = 0; i < pasted.length; i++) next[i] = pasted[i];
    setCode(next);
    inputRefs.current[Math.min(pasted.length, 5)]?.focus();
    if (error) setError("");
  }

  // Mask local-part of the email when displaying ("a***@kaori.io").
  const maskedEmail = email
    ? email.replace(/^(.).+(@.+)$/, (_m, a, b) => `${a}***${b}`)
    : "";

  return (
    <div className="min-h-screen w-full flex bg-canvas overflow-hidden selection:bg-[var(--color-brand-500)]/30">
      {/* ── LEFT — brand panel (lg only) ─────────────────────────────── */}
      <div className="relative hidden lg:flex w-1/2 flex-col justify-between p-12 overflow-hidden bg-gradient-to-br from-[#FAF7F2] via-[#F4EFE6] to-[#E9E7E2]">
        <div className="absolute inset-0 bg-pattern z-0" />
        <div className="absolute -top-32 -left-32 w-96 h-96 bg-[#D9C6C6] rounded-full mix-blend-multiply filter blur-3xl opacity-20 animate-pulse" />
        <div className="absolute bottom-10 -right-20 w-[30rem] h-[30rem] bg-[#AFC3B1] rounded-full mix-blend-multiply filter blur-[100px] opacity-20" />

        <div className="relative z-10 flex items-center gap-3">
          <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-white shadow-sm border border-[var(--color-subtle)]">
            <KaoriLogo size={24} detailed className="text-[var(--color-brand-500)]" />
          </div>
          <span className="font-serif text-xl font-semibold text-[var(--color-ink)] tracking-wide">Kaori</span>
        </div>

        <div className="relative z-10 flex flex-col max-w-lg mb-20 animate-fade-in">
          <h1 className="font-serif text-5xl leading-[1.15] text-[var(--color-ink)] font-medium mb-6">
            Một bước nữa,<br />
            <span className="text-[var(--color-ink-muted)] italic">xác minh danh tính.</span>
          </h1>
          <p className="text-[var(--color-ink-muted)] text-lg leading-relaxed">
            Tài khoản này đã bật MFA. Mở ứng dụng xác thực (Google
            Authenticator / 1Password) và nhập mã 6 chữ số đang hiển thị.
          </p>
        </div>

        <div className="relative z-10 flex items-center gap-4 text-sm text-[var(--color-ink-muted)]">
          <span>© 2026 Kaori Platform</span>
          <span className="w-1 h-1 rounded-full bg-[var(--color-brand-500)]" />
          <a href="#" className="hover:text-[var(--color-ink)] transition-colors">Chính sách bảo mật</a>
        </div>
      </div>

      {/* ── RIGHT — MFA card ─────────────────────────────────────────── */}
      <div className="relative flex w-full lg:w-1/2 flex-col items-center justify-center p-6 sm:p-12">
        <div className="absolute top-8 left-8 flex items-center gap-2 lg:hidden">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-white shadow-sm border border-[var(--color-subtle)]">
            <KaoriLogo size={20} />
          </div>
          <span className="font-serif text-lg font-medium text-[var(--color-ink)]">Kaori Platform</span>
        </div>

        <div
          className={`w-full max-w-[420px] rounded-2xl bg-white p-8 shadow-soft-md border border-[var(--color-subtle)]/60 backdrop-blur-sm transition-all duration-300 ${
            shake ? "animate-shake border-[var(--color-danger-200)]" : "animate-fade-in"
          }`}
        >
          <div className="flex flex-col space-y-3 mb-8">
            <div className="w-12 h-12 rounded-xl bg-canvas border border-[var(--color-subtle)] flex items-center justify-center mb-2">
              <ShieldCheck className="w-6 h-6 text-[var(--color-brand-500)]" />
            </div>
            <h2 className="font-serif text-3xl font-semibold tracking-tight text-[var(--color-ink)]">
              Xác minh danh tính
            </h2>
            <p className="text-sm text-[var(--color-ink-muted)] leading-relaxed">
              Nhập mã 6 chữ số từ ứng dụng xác thực
              {maskedEmail && (
                <>
                  {" "}cho{" "}
                  <span className="font-medium text-[var(--color-ink)]">{maskedEmail}</span>
                </>
              )}
              .
            </p>
          </div>

          <form onSubmit={(e) => { e.preventDefault(); void handleVerify(code.join("")); }} className="space-y-6">
            {/* OTP inputs */}
            <div className="flex justify-between items-center gap-2">
              {code.map((digit, index) => (
                <input
                  key={index}
                  ref={(el) => { inputRefs.current[index] = el; }}
                  type="text"
                  inputMode="numeric"
                  pattern="\d*"
                  maxLength={6}
                  value={digit}
                  onChange={(e) => handleChange(e, index)}
                  onKeyDown={(e) => handleKeyDown(e, index)}
                  onPaste={handlePaste}
                  disabled={loading}
                  aria-label={`Chữ số thứ ${index + 1}`}
                  className={`
                    w-12 h-14 sm:w-14 sm:h-16 text-center text-2xl font-medium rounded-xl border bg-white
                    transition-all duration-200 outline-none tabular-nums
                    focus:scale-105 focus:-translate-y-1 focus:shadow-sm
                    disabled:opacity-50 disabled:cursor-not-allowed
                    ${error
                      ? "border-[var(--color-danger-300)] text-[var(--color-danger-700)] bg-[var(--color-danger-50)] focus:border-[var(--color-danger-400)] focus:ring-2 focus:ring-[var(--color-danger-400)]/20"
                      : "border-[var(--color-subtle)] text-[var(--color-ink)] focus:border-[var(--color-brand-500)] focus:ring-2 focus:ring-[var(--color-brand-500)]/40"
                    }
                  `}
                />
              ))}
            </div>

            {/* Status / error message */}
            <div className="h-5 flex items-center justify-center text-sm">
              {error ? (
                <span className="text-[var(--color-danger-600)] font-medium">{error}</span>
              ) : challengeRemaining > 0 ? (
                <span className="text-[var(--color-ink-muted)]">
                  Mã làm mới sau{" "}
                  <span className="font-medium tabular-nums text-[var(--color-ink)]">
                    00:{stepRemaining.toString().padStart(2, "0")}
                  </span>
                  {" "}— phiên hết hạn sau{" "}
                  <span className="font-medium tabular-nums text-[var(--color-ink)]">
                    {Math.floor(challengeRemaining / 60)}:{(challengeRemaining % 60).toString().padStart(2, "0")}
                  </span>
                </span>
              ) : (
                <span className="text-[var(--color-ink-muted)]">Đang khôi phục phiên...</span>
              )}
            </div>

            <Button
              type="submit"
              loading={loading}
              disabled={code.some((d) => !d) || !challengeToken}
              className="w-full"
            >
              Xác minh
            </Button>
          </form>
        </div>

        <div className="mt-8 animate-fade-in">
          <Link
            href="/platform/login"
            className="inline-flex items-center text-sm font-medium text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] transition-colors group"
          >
            <ArrowLeft className="w-4 h-4 mr-2 group-hover:-translate-x-1 transition-transform" />
            Quay lại đăng nhập
          </Link>
        </div>
      </div>
    </div>
  );
}
