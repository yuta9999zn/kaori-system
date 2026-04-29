"use client";

/**
 * Login — split-screen brand panel + form, mirroring template
 * `D:\Kaori Document\frontend template\platform tenant\1KaoriLogin.jsx`.
 *
 * Logic preserved from the prior version:
 *   - authApi.login() against MSW or real backend
 *   - 423 lockout response surfaces lockoutRemainingSeconds
 *   - useAuth Zustand hydrate + refresh token persisted to localStorage
 */

import { useState } from "react";
import { useRouter } from "next/navigation";
import Link from "next/link";
import { Eye, EyeOff } from "lucide-react";
import { authApi } from "@/lib/api/client";
import { useAuth } from "@/lib/auth-store";
import { Button } from "@/components/ui/button";
import { Input, Label } from "@/components/ui/input";
import { useT } from "@/lib/i18n/provider";
import { KaoriLogo } from "@/components/brand/KaoriLogo";

export default function LoginPage() {
  const router      = useRouter();
  const { setAuth } = useAuth();
  const t           = useT();
  const [email,     setEmail]    = useState("");
  const [password,  setPassword] = useState("");
  const [showPwd,   setShowPwd]  = useState(false);
  const [error,     setError]    = useState("");
  const [lockout,   setLockout]  = useState<number | null>(null);
  const [loading,   setLoading]  = useState(false);

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError("");
    setLockout(null);
    setLoading(true);
    try {
      const { data } = await authApi.login(email, password);
      setAuth(
        {
          id:              data.userId ?? data.id,
          email:           data.email ?? email,
          full_name:       data.fullName ?? data.full_name,
          role:            data.role,
          enterprise_id:   data.enterpriseId ?? data.enterprise_id,
          enterprise_name: data.enterpriseName ?? data.enterprise_name,
        },
        data.accessToken,
        data.refreshToken,
      );
      localStorage.setItem("kaori.refresh_token", data.refreshToken);
      router.push("/dashboard");
    } catch (err: unknown) {
      const res = (err as any)?.response;
      if (res?.status === 423) {
        const secs = res.data?.lockoutRemainingSeconds ?? 900;
        setLockout(secs);
        setError(`Tài khoản bị khóa. Thử lại sau ${Math.ceil(secs / 60)} phút.`);
      } else {
        setError("Email hoặc mật khẩu không đúng.");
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
        </div>

        <div className="relative z-10 flex flex-col max-w-lg mb-20 animate-fade-in">
          <h1 className="font-serif text-5xl leading-[1.15] text-[var(--color-ink)] font-medium mb-6">
            Trí tuệ,<br />
            <span className="text-[var(--color-ink-muted)] italic">được trao một cách bình thản.</span>
          </h1>
          <p className="text-[var(--color-ink-muted)] text-lg leading-relaxed">
            Nền tảng phân tích dữ liệu B2B đa khách hàng. Quy mô vững vàng, giao diện rõ ràng, vận hành nhẹ nhàng.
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
          <span className="font-serif text-lg font-medium text-[var(--color-ink)]">Kaori</span>
        </div>

        <div className="w-full max-w-[420px] rounded-2xl bg-white p-8 shadow-soft-md border border-[var(--color-subtle)]/60 animate-fade-in">
          <div className="flex flex-col space-y-2 mb-8">
            <h2 className="font-serif text-3xl font-semibold tracking-tight text-[var(--color-ink)]">
              Chào mừng trở lại
            </h2>
            <p className="text-sm text-[var(--color-ink-muted)]">
              Đăng nhập vào workspace của bạn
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
              <Label htmlFor="email">{t("auth.login.email")}</Label>
              <Input
                id="email"
                type="email"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                required
                autoComplete="email"
                placeholder="you@company.com"
                disabled={loading}
              />
            </div>

            <div className="space-y-2">
              <Label htmlFor="password">{t("auth.login.password")}</Label>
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

            <div className="flex items-center justify-end pt-1">
              <Link
                href="/forgot-password"
                className="text-sm font-medium text-[var(--color-ink)] hover:text-[var(--color-brand-500)] transition-colors"
              >
                {t("auth.login.forgot")}
              </Link>
            </div>

            <Button type="submit" loading={loading} className="w-full mt-2">
              {t("auth.login.submit")}
            </Button>
          </form>

          {/* New-tenant CTA — promoted out of the footer so customers landing
              for the first time see the registration path without scrolling.
              The /register page still asks for the activation key (Kaori is
              sales-assist, not free-tier self-serve), but the surface area is
              framed as registration so the language matches user expectation. */}
          <div className="mt-6 pt-6 border-t border-[var(--color-subtle)]/60">
            <p className="text-xs text-[var(--color-ink-muted)] text-center mb-3">
              Doanh nghiệp lần đầu sử dụng Kaori?
            </p>
            <Link
              href="/register"
              className="block w-full text-center px-4 py-2.5 rounded-md-custom border border-[var(--color-subtle)] text-sm font-medium text-[var(--color-ink)] bg-white hover:bg-canvas hover:border-[var(--color-brand-500)]/40 transition-colors"
            >
              Đăng ký doanh nghiệp với khoá kích hoạt
            </Link>
          </div>
        </div>
      </div>
    </div>
  );
}
