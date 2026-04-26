'use client';

import { useEffect, useRef, useState } from 'react';
import { useMutation } from '@tanstack/react-query';
import QRCode from 'qrcode';
import {
  ShieldCheck,
  ShieldOff,
  Copy,
  Check,
  AlertTriangle,
  QrCode,
  Smartphone,
} from 'lucide-react';
import {
  platformSecurityApi,
  type MfaEnableResult,
} from '@/lib/api/platform';
import { Card, CardContent } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input, Label } from '@/components/ui/input';
import { Badge } from '@/components/ui/badge';

type Step = 'idle' | 'pending' | 'verified';

export default function PlatformMfaPage() {
  const [step, setStep] = useState<Step>('idle');
  const [enrol, setEnrol] = useState<MfaEnableResult | null>(null);
  const [code, setCode] = useState('');
  const [verifyError, setVerifyError] = useState('');
  const [copiedSecret, setCopiedSecret] = useState(false);
  const [copiedUrl, setCopiedUrl] = useState(false);
  const qrCanvasRef = useRef<HTMLCanvasElement | null>(null);

  // Render the QR onto the canvas whenever a fresh enrolment lands. We use
  // QRCode.toCanvas (vs toDataURL) so the secret never touches the URL bar
  // or the next/image cache — only the canvas pixel buffer holds it.
  useEffect(() => {
    if (!enrol || !qrCanvasRef.current) return;
    QRCode.toCanvas(qrCanvasRef.current, enrol.otpauth_url, {
      errorCorrectionLevel: 'M',
      width: 200,
      margin: 2,
      color: { dark: '#2E2A24', light: '#FFFFFF' },
    }).catch(() => { /* fallback: manual entry block stays visible */ });
  }, [enrol]);

  const enableMut = useMutation({
    mutationFn: () => platformSecurityApi.enableMfa(),
    onSuccess: (res) => {
      setEnrol(res.data);
      setStep('pending');
      setVerifyError('');
      setCode('');
    },
  });

  const verifyMut = useMutation({
    mutationFn: () => platformSecurityApi.verifyMfa(code),
    onSuccess: () => {
      setStep('verified');
      setVerifyError('');
    },
    onError: (e: any) =>
      setVerifyError(e?.message ?? 'Không thể xác thực. Hãy chắc chắn đồng hồ điện thoại đúng giờ.'),
  });

  const copy = async (text: string, which: 'secret' | 'url') => {
    try {
      await navigator.clipboard.writeText(text);
      if (which === 'secret') {
        setCopiedSecret(true);
        setTimeout(() => setCopiedSecret(false), 2000);
      } else {
        setCopiedUrl(true);
        setTimeout(() => setCopiedUrl(false), 2000);
      }
    } catch { /* clipboard blocked — manual select still works */ }
  };

  return (
    <div className="space-y-5 max-w-2xl">
      {/* Status card */}
      <Card>
        <CardContent className="pt-6 flex items-start gap-4">
          <div className={
            step === 'verified'
              ? 'w-10 h-10 rounded-xl bg-success-50 text-success-700 flex items-center justify-center shrink-0'
              : 'w-10 h-10 rounded-xl bg-muted/60 text-[#7A7266] flex items-center justify-center shrink-0'
          }>
            {step === 'verified'
              ? <ShieldCheck className="w-5 h-5" />
              : <ShieldOff   className="w-5 h-5" />}
          </div>
          <div className="flex-1">
            <div className="flex items-center gap-2 flex-wrap">
              <h2 className="text-body-strong text-[#2E2A24]">Xác thực 2 lớp (TOTP)</h2>
              {step === 'verified'
                ? <Badge tone="success">Đã bật</Badge>
                : <Badge tone="neutral">Chưa bật</Badge>}
            </div>
            <p className="text-small text-[#7A7266] mt-1">
              Mỗi lần đăng nhập sẽ yêu cầu mã 6 chữ số từ ứng dụng xác thực (Google Authenticator, 1Password,
              Authy…). Khoá bí mật được lưu mã hoá AES-256-GCM trên máy chủ.
            </p>
          </div>
          {step === 'idle' && (
            <Button
              loading={enableMut.isPending}
              onClick={() => enableMut.mutate()}
            >
              <ShieldCheck className="w-4 h-4" />
              Bật MFA
            </Button>
          )}
        </CardContent>
      </Card>

      {/* Enrolment + verify */}
      {step === 'pending' && enrol && (
        <Card>
          <CardContent className="pt-6 space-y-5">
            <div className="flex items-start gap-2 text-tiny text-warning-700 bg-warning-50/60 border border-warning-100 rounded-xl px-3 py-2">
              <AlertTriangle className="w-4 h-4 shrink-0 mt-0.5" />
              <span>
                Khoá bí mật chỉ hiển thị MỘT LẦN. Quét bằng ứng dụng xác thực hoặc lưu lại trước khi đóng trang.
              </span>
            </div>

            {/* Step 1 — QR / manual */}
            <div className="grid md:grid-cols-2 gap-5">
              <div>
                <h3 className="text-body-strong text-[#2E2A24] flex items-center gap-2">
                  <QrCode className="w-4 h-4" />
                  Bước 1: Quét QR
                </h3>
                <p className="text-small text-[#7A7266] mt-1">
                  Mở Google Authenticator → "+" → "Quét mã QR" rồi đưa camera đến mã bên dưới.
                </p>
                <div className="mt-3 inline-block rounded-xl border border-subtle bg-white p-2">
                  <canvas
                    ref={qrCanvasRef}
                    width={200}
                    height={200}
                    aria-label="QR code chứa khoá TOTP — quét bằng Google Authenticator"
                    className="block"
                  />
                </div>
                <p className="mt-2 text-tiny text-[#A89F90]">
                  Không quét được? Dùng cách nhập thủ công bên cạnh.
                </p>
              </div>

              <div>
                <h3 className="text-body-strong text-[#2E2A24] flex items-center gap-2">
                  <Smartphone className="w-4 h-4" />
                  Hoặc nhập thủ công
                </h3>
                <div className="space-y-3 mt-3">
                  <div className="space-y-1.5">
                    <Label htmlFor="mfa-secret">Khoá bí mật (Base32)</Label>
                    <div className="flex gap-2">
                      <Input
                        id="mfa-secret"
                        readOnly
                        value={enrol.secret}
                        onFocus={(e) => e.currentTarget.select()}
                        className="font-mono text-small"
                      />
                      <Button variant="outline" size="sm" onClick={() => copy(enrol.secret, 'secret')}>
                        {copiedSecret ? <Check className="w-4 h-4" /> : <Copy className="w-4 h-4" />}
                      </Button>
                    </div>
                  </div>
                  <div className="space-y-1.5">
                    <Label htmlFor="mfa-url">otpauth URL</Label>
                    <div className="flex gap-2">
                      <Input
                        id="mfa-url"
                        readOnly
                        value={enrol.otpauth_url}
                        onFocus={(e) => e.currentTarget.select()}
                        className="font-mono text-tiny"
                      />
                      <Button variant="outline" size="sm" onClick={() => copy(enrol.otpauth_url, 'url')}>
                        {copiedUrl ? <Check className="w-4 h-4" /> : <Copy className="w-4 h-4" />}
                      </Button>
                    </div>
                  </div>
                  <p className="text-tiny text-[#A89F90]">
                    Tài khoản: <code className="font-mono">{enrol.issuer}: {enrol.account}</code>
                  </p>
                </div>
              </div>
            </div>

            {/* Step 2 — verify */}
            <div className="border-t border-subtle pt-5">
              <h3 className="text-body-strong text-[#2E2A24]">Bước 2: Nhập mã 6 chữ số</h3>
              <p className="text-small text-[#7A7266] mt-1">
                Nhập mã hiện tại đang hiển thị trên ứng dụng. Mã đổi mỗi 30 giây.
              </p>
              <div className="mt-3 flex gap-2 max-w-xs">
                <Input
                  value={code}
                  onChange={(e) => setCode(e.target.value.replace(/\D/g, '').slice(0, 6))}
                  maxLength={6}
                  inputMode="numeric"
                  pattern="\d{6}"
                  placeholder="123456"
                  className="font-mono text-h3 text-center tracking-[0.4em]"
                />
                <Button
                  loading={verifyMut.isPending}
                  disabled={code.length !== 6}
                  onClick={() => { setVerifyError(''); verifyMut.mutate(); }}
                >
                  <Check className="w-4 h-4" />
                  Xác thực
                </Button>
              </div>
              {verifyError && (
                <div className="mt-3 bg-danger-50 border border-danger-100 rounded-xl px-3 py-2">
                  <p className="text-danger-700 text-small">{verifyError}</p>
                </div>
              )}
            </div>
          </CardContent>
        </Card>
      )}

      {step === 'verified' && (
        <Card className="border-success-100 bg-success-50/30">
          <CardContent className="pt-6 flex items-start gap-3">
            <Check className="w-5 h-5 text-success-700 shrink-0 mt-0.5" />
            <div>
              <p className="text-body-strong text-success-700">MFA đã được bật.</p>
              <p className="text-small text-success-700/80 mt-1">
                Lần đăng nhập tiếp theo bạn sẽ cần nhập mã 6 chữ số từ ứng dụng xác thực.
              </p>
            </div>
          </CardContent>
        </Card>
      )}
    </div>
  );
}
