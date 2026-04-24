"use client";

import { Suspense, useState } from "react";
import { useRouter, useSearchParams } from "next/navigation";
import Link from "next/link";
import { AlertCircle } from "lucide-react";
import { authApi } from "@/lib/api/client";
import { Button } from "@/components/ui/button";
import { Input, Label } from "@/components/ui/input";
import { useT } from "@/lib/i18n/provider";

function ResetPasswordForm() {
  const router  = useRouter();
  const params  = useSearchParams();
  const t       = useT();
  const token   = params.get("token") ?? "";

  const [password, setPassword] = useState("");
  const [confirm,  setConfirm]  = useState("");
  const [error,    setError]    = useState("");
  const [loading,  setLoading]  = useState(false);

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    if (password !== confirm) { setError("Mật khẩu không khớp."); return; }
    if (password.length < 8)  { setError("Mật khẩu phải có ít nhất 8 ký tự."); return; }
    setError("");
    setLoading(true);
    try {
      await authApi.resetPassword(token, password);
      router.push("/login?reset=success");
    } catch {
      setError("Link không hợp lệ hoặc đã hết hạn. Vui lòng yêu cầu link mới.");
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

          {!token ? (
            <div className="text-center space-y-4">
              <div className="flex justify-center">
                <div className="w-14 h-14 rounded-full bg-danger-50 flex items-center justify-center">
                  <AlertCircle className="w-7 h-7 text-danger-600" strokeWidth={1.5} />
                </div>
              </div>
              <p className="text-small text-danger-700">Link không hợp lệ.</p>
              <Link href="/forgot-password" className="text-small text-brand-600 hover:text-brand-700 block">
                Yêu cầu link mới →
              </Link>
            </div>
          ) : (
            <>
              <div className="text-center mb-6">
                <h2 className="text-h2 font-serif text-[#2E2A24]">{t("auth.reset.title")}</h2>
              </div>

              <form onSubmit={handleSubmit} className="space-y-4">
                <div className="space-y-1.5">
                  <Label htmlFor="password">Mật khẩu mới</Label>
                  <Input
                    id="password"
                    type="password"
                    value={password}
                    onChange={(e) => setPassword(e.target.value)}
                    required
                    minLength={8}
                    autoComplete="new-password"
                    placeholder="••••••••"
                  />
                </div>

                <div className="space-y-1.5">
                  <Label htmlFor="confirm">Xác nhận mật khẩu</Label>
                  <Input
                    id="confirm"
                    type="password"
                    value={confirm}
                    onChange={(e) => setConfirm(e.target.value)}
                    required
                    autoComplete="new-password"
                    placeholder="••••••••"
                  />
                </div>

                {error && (
                  <div className="bg-danger-50 border border-danger-100 rounded-xl px-4 py-3 flex items-start gap-2">
                    <AlertCircle className="w-4 h-4 text-danger-600 mt-0.5 shrink-0" />
                    <p className="text-danger-700 text-small">{error}</p>
                  </div>
                )}

                <Button type="submit" loading={loading} className="w-full mt-2">
                  {loading ? "Đang lưu…" : "Đặt lại mật khẩu"}
                </Button>
              </form>
            </>
          )}
        </div>
      </div>
    </div>
  );
}

export default function ResetPasswordPage() {
  return (
    <Suspense fallback={
      <div className="min-h-screen flex items-center justify-center bg-canvas">
        <div className="w-8 h-8 rounded-full border-2 border-brand-200 border-t-brand-500 animate-spin" />
      </div>
    }>
      <ResetPasswordForm />
    </Suspense>
  );
}
