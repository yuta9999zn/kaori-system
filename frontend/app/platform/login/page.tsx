"use client";

/**
 * Platform admin login — separate path/page from the enterprise /login.
 *
 * Backend: POST /auth/platform/login (Batch 3.1.a / PlatformAuthController).
 *   • success (no MFA) → 200 { data: { access_token, refresh_token,
 *                                       session_id, admin_id, role,
 *                                       mfa_enabled, mfa_required:false,
 *                                       expires_in_sec } }
 *   • B3 PR #8 — MFA required → 200 { data: { mfa_required:true,
 *                                       mfa_challenge_token,
 *                                       mfa_challenge_expires_in_sec,
 *                                       admin_id } } — page stashes the
 *                                       challenge in sessionStorage and
 *                                       routes to /platform/login/mfa.
 *   • bad creds → 401 RFC 7807 problem+json
 *   • lockout   → 423 RFC 7807 with `lockout_remaining_seconds`
 */

import { useState } from "react";
import { useRouter } from "next/navigation";
import Link from "next/link";
import { Eye, EyeOff, Shield } from "lucide-react";
import { authApi } from "@/lib/api/client";
import { useAuth, type Role } from "@/lib/auth-store";
import { Button } from "@/components/ui/button";
import { Input, Label } from "@/components/ui/input";
import { KaoriLogo } from "@/components/brand/KaoriLogo";

export default function PlatformLoginPage() {
  const router      = useRouter();
  const { setAuth } = useAuth();
  const [email,    setEmail]    = useState("");
  const [password, setPassword] = useState("");
  const [showPwd,  setShowPwd]  = useState(false);
  const [error,    setError]    = useState("");
  const [lockout,  setLockout]  = useState<number | null>(null);
  const [loading,  setLoading]  = useState(false);

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError("");
    setLockout(null);
    setLoading(true);
    try {
      const res = await authApi.platformLogin(email, password);
      // backend wraps under {data:{...}}; tolerate either flat or wrapped
      const d = (res.data?.data ?? res.data) as {
        // Either MFA-required first leg ...
        mfa_required?:                  boolean;
        mfa_challenge_token?:           string;
        mfa_challenge_expires_in_sec?:  number;
        // ... or a full session.
        access_token?:  string;
        refresh_token?: string;
        session_id?:    string;
        admin_id:       string;
        role?:          Role;
        mfa_enabled?:   boolean;
      };

      // B3 PR #8 — first leg of the 2-step gate. Stash the challenge in
      // sessionStorage (NOT localStorage — short-lived, must die when the
      // tab closes) and bounce to the MFA verify page.
      if (d.mfa_required && d.mfa_challenge_token) {
        sessionStorage.setItem("kaori.mfa_challenge_token", d.mfa_challenge_token);
        sessionStorage.setItem("kaori.mfa_challenge_email", email);
        sessionStorage.setItem(
          "kaori.mfa_challenge_expires_at",
          String(Date.now() + (d.mfa_challenge_expires_in_sec ?? 300) * 1000),
        );
        router.push("/platform/login/mfa");
        return;
      }

      if (!d.access_token || !d.refresh_token || !d.role) {
        // Defence in depth — server returned an unexpected shape.
        setError("Phản hồi không hợp lệ từ máy chủ. Vui lòng thử lại.");
        return;
      }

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
      const res = (err as { response?: { status?: number; data?: Record<string, unknown> } })?.response;
      if (res?.status === 423) {
        const secs = (res.data?.lockout_remaining_seconds as number | undefined) ?? 900;
        setLockout(secs);
        setError(`Tài khoản bị khóa. Thử lại sau ${Math.ceil(secs / 60)} phút.`);
      } else if (res?.status === 401) {
        setError("Email hoặc mật khẩu không đúng.");
      } else {
        setError("Không thể đăng nhập. Vui lòng thử lại.");
      }
    } finally {
      setLoading(false);
    }
  }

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
          <span className="ml-1 inline-flex items-center gap-1 rounded-full border border-[var(--color-brand-500)]/40 bg-white/70 px-2 py-0.5 text-[11px] font-medium text-[var(--color-brand-700)]">
            <Shield className="h-3 w-3" /> Platform
          </span>
        </div>

        <div className="relative z-10 flex flex-col max-w-lg mb-20 animate-fade-in">
          <h1 className="font-serif text-5xl leading-[1.15] text-[var(--color-ink)] font-medium mb-6">
            Khu vực vận hành,<br />
            <span className="text-[var(--color-ink-muted)] italic">dành cho đội Kaori.</span>
          </h1>
          <p className="text-[var(--color-ink-muted)] text-lg leading-relaxed">
            Trang đăng nhập cho quản trị viên nền tảng. Cần MFA + phiên kiểm soát chặt;
            khách hàng doanh nghiệp vui lòng dùng cổng /login.
          </p>
        </div>

        <div className="relative z-10 flex items-center gap-4 text-sm text-[var(--color-ink-muted)]">
          <span>© 2026 Kaori Platform</span>
          <span className="w-1 h-1 rounded-full bg-[var(--color-brand-500)]" />
          <a href="#" className="hover:text-[var(--color-ink)] transition-colors">Chính sách bảo mật</a>
        </div>
      </div>

      {/* ── RIGHT — login form ───────────────────────────────────────── */}
      <div className="relative flex w-full lg:w-1/2 flex-col items-center justify-center p-6 sm:p-12">
        {/* Mobile logo */}
        <div className="absolute top-8 left-8 flex items-center gap-2 lg:hidden">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-white shadow-sm border border-[var(--color-subtle)]">
            <KaoriLogo size={20} />
          </div>
          <span className="font-serif text-lg font-medium text-[var(--color-ink)]">Kaori Platform</span>
        </div>

        <div className="w-full max-w-[420px] rounded-2xl bg-white p-8 shadow-soft-md border border-[var(--color-subtle)]/60 animate-fade-in">
          <div className="flex flex-col space-y-2 mb-8">
            <span className="inline-flex w-fit items-center gap-1 rounded-full bg-[var(--color-brand-500)]/10 px-2.5 py-1 text-[11px] font-semibold uppercase tracking-wide text-[var(--color-brand-700)]">
              <Shield className="h-3 w-3" /> Platform admin
            </span>
            <h2 className="font-serif text-3xl font-semibold tracking-tight text-[var(--color-ink)]">
              Đăng nhập quản trị
            </h2>
            <p className="text-sm text-[var(--color-ink-muted)]">
              Tài khoản nhân sự Kaori (SUPER_ADMIN / ADMIN / SUPPORT).
            </p>
          </div>

          <form onSubmit={handleSubmit} className="space-y-5">
            {error && (
              <div className="rounded-xl bg-[var(--color-danger-50)] p-3 text-sm text-[var(--color-danger-700)] border border-[var(--color-danger-100)]">
                {error}
                {lockout != null && (
                  <p className="text-[var(--color-danger-600)] text-tiny mt-1">
                    Còn {lockout}s trước khi thử lại.
                  </p>
                )}
              </div>
            )}

            <div className="space-y-2">
              <Label htmlFor="email">Email công vụ</Label>
              <Input
                id="email"
                type="email"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                required
                autoComplete="email"
                placeholder="ops@kaori.io"
                disabled={loading}
              />
            </div>

            <div className="space-y-2">
              <Label htmlFor="password">Mật khẩu</Label>
              <div className="relative">
                <Input
                  id="password"
                  type={showPwd ? "text" : "password"}
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  required
                  autoComplete="current-password"
                  placeholder="••••••••"
                  disabled={loading}
                  className="pr-10"
                />
                <button
                  type="button"
                  onClick={() => setShowPwd((v) => !v)}
                  disabled={loading}
                  aria-label={showPwd ? "Ẩn mật khẩu" : "Hiện mật khẩu"}
                  className="absolute right-3 top-1/2 -translate-y-1/2 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] transition-colors p-1"
                >
                  {showPwd ? <EyeOff className="h-4 w-4" /> : <Eye className="h-4 w-4" />}
                </button>
              </div>
            </div>

            <Button type="submit" loading={loading} className="w-full mt-2">
              Đăng nhập vào Platform
            </Button>
          </form>

          <p className="mt-6 text-center text-xs text-[var(--color-ink-muted)]">
            Sau khi đăng nhập, anh/chị có thể bật MFA tại{" "}
            <span className="font-medium text-[var(--color-ink)]">Bảo mật → MFA</span>.
          </p>
        </div>

        <p className="mt-8 text-center text-sm text-[var(--color-ink-muted)] animate-fade-in">
          Không phải nhân sự Kaori?{" "}
          <Link
            href="/login"
            className="font-medium text-[var(--color-ink)] hover:text-[var(--color-brand-500)] transition-colors underline-offset-4 hover:underline"
          >
            Cổng đăng nhập doanh nghiệp
          </Link>
        </p>
      </div>
    </div>
  );
}
