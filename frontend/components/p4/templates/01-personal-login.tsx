// @ts-nocheck — scaffold; tighten when design template lands.
'use client';

// ============================================================================
// P4-01 — Personal Signup / Login
// Phase 2.8 scaffold 2026-05-23. Signup + login flow cho freelancer / cá nhân.
// Route: /p4/login (public — không gate qua P4 layout)
// ============================================================================

import { Badge, Button, Input, Label } from '@/components/p4/foundation';

export default function PersonalLoginPage() {
  return (
    <div className="mx-auto max-w-md py-12">
      <Badge variant="outline">Scaffold</Badge>
      <h1 className="mt-4 text-2xl font-medium">Đăng nhập Kaori Personal</h1>
      <p className="mt-1 text-sm text-muted-foreground">Cho freelancer + cá nhân — gói PILOT bắt đầu miễn phí.</p>
      <div className="mt-6 space-y-4">
        <div><Label>Email</Label><Input type="email" placeholder="email@example.com" /></div>
        <div><Label>Mật khẩu</Label><Input type="password" /></div>
        <Button className="w-full">Đăng nhập</Button>
        <div className="text-center text-xs text-muted-foreground">
          [TODO P4-01: signup link · forgot password · SSO Google/Microsoft buttons]
        </div>
      </div>
    </div>
  );
}
