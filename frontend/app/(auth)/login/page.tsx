"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import Link from "next/link";
import { authApi } from "@/lib/api/client";
import { useAuth } from "@/lib/auth-store";
import { Button } from "@/components/ui/button";
import { Input, Label } from "@/components/ui/input";
import { useT } from "@/lib/i18n/provider";

export default function LoginPage() {
  const router   = useRouter();
  const { setAuth } = useAuth();
  const t        = useT();
  const [email,    setEmail]    = useState("");
  const [password, setPassword] = useState("");
  const [error,    setError]    = useState("");
  const [lockout,  setLockout]  = useState<number | null>(null);
  const [loading,  setLoading]  = useState(false);

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError("");
    setLockout(null);
    setLoading(true);
    try {
      const { data } = await authApi.login(email, password);
      // Hydrate Zustand + localStorage with canonical dot-notation keys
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
      // Also persist refresh token (auth store only stores access via setAuth)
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
    <div className="min-h-screen flex items-center justify-center bg-canvas">
      <div className="w-full max-w-md px-4">
        <div className="bg-surface rounded-2xl border border-subtle shadow-card p-8">
          {/* Wordmark */}
          <div className="text-center mb-8">
            <h1 className="text-h1 font-serif text-brand-700">Kaori</h1>
            <p className="text-small text-[#7A7266] mt-1">AI Data Analytics Platform</p>
          </div>

          <form onSubmit={handleSubmit} className="space-y-4">
            <div className="space-y-1.5">
              <Label htmlFor="email">{t('auth.login.email')}</Label>
              <Input
                id="email"
                type="email"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                required
                autoComplete="email"
                placeholder="you@company.com"
              />
            </div>

            <div className="space-y-1.5">
              <Label htmlFor="password">{t('auth.login.password')}</Label>
              <Input
                id="password"
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                required
                autoComplete="current-password"
                placeholder="••••••••"
              />
            </div>

            {error && (
              <div className="bg-danger-50 border border-danger-100 rounded-xl px-4 py-3">
                <p className="text-danger-700 text-small">{error}</p>
                {lockout != null && (
                  <p className="text-danger-500 text-tiny mt-1">Còn {lockout}s trước khi thử lại.</p>
                )}
              </div>
            )}

            <Button type="submit" loading={loading} className="w-full mt-2">
              {t('auth.login.submit')}
            </Button>
          </form>

          <div className="text-center mt-5">
            <Link href="/forgot-password" className="text-small text-brand-600 hover:text-brand-700">
              {t('auth.login.forgot')}
            </Link>
          </div>
        </div>
      </div>
    </div>
  );
}
