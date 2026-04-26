"use client";

import Link from "next/link";
import { useQuery } from "@tanstack/react-query";
import { ShieldCheck, Headphones, UserCog, UserPlus, ChevronRight } from "lucide-react";
import { api } from "@/lib/api";
import { Card, CardContent } from "@/components/ui/card";
import { Badge, type BadgeTone } from "@/components/ui/badge";
import { Skeleton } from "@/components/ui/skeleton";
import { Button } from "@/components/ui/button";
import { fmtDateTime } from "@/lib/format";

type PlatformRole = "SUPER_ADMIN" | "ADMIN" | "SUPPORT";

interface PlatformAdmin {
  id: string;
  email: string;
  full_name?: string;
  role: PlatformRole;
  is_active: boolean;
  created_at: string;
}

const ROLE_META: Record<PlatformRole, { tone: BadgeTone; label: string; icon: any }> = {
  SUPER_ADMIN: { tone: "danger",  label: "Super Admin",     icon: ShieldCheck },
  ADMIN:       { tone: "brand",   label: "Quản trị viên",   icon: UserCog },
  SUPPORT:     { tone: "info",    label: "Hỗ trợ kỹ thuật", icon: Headphones },
};

export default function PlatformAdminsPage() {
  const { data, isLoading } = useQuery<{ data: PlatformAdmin[] }>({
    queryKey: ["platform-admins"],
    queryFn:  () => api("/api/v1/platform/admins"),
    staleTime: 60_000,
  });

  return (
    <div className="space-y-8">
      <div className="flex items-start justify-between gap-4">
        <div>
          <h1 className="text-h1 font-serif text-[#2E2A24]">Quản trị viên Platform</h1>
          <p className="text-small text-[#7A7266] mt-1">Tài khoản có quyền quản trị toàn hệ thống.</p>
        </div>
        <Button asChild>
          <Link href="/platform/admins/invite">
            <UserPlus className="w-4 h-4" />
            Mời quản trị viên
          </Link>
        </Button>
      </div>

      {isLoading && (
        <div className="space-y-3">
          {Array.from({ length: 3 }).map((_, i) => <Skeleton key={i} className="h-16" />)}
        </div>
      )}

      {!isLoading && (
        <div className="space-y-3">
          {(data?.data ?? []).map((admin) => {
            const meta   = ROLE_META[admin.role];
            const Icon   = meta.icon;
            return (
              <Link key={admin.id} href={`/platform/admins/${admin.id}`} className="block">
                <Card className="hover:bg-muted/40 transition-colors cursor-pointer">
                  <CardContent className="py-4 flex items-center gap-4">
                    <div className={`p-2.5 rounded-xl shrink-0 ${
                      admin.role === "SUPER_ADMIN" ? "bg-danger-50 text-danger-600" :
                      admin.role === "ADMIN"       ? "bg-brand-50  text-brand-600"  :
                                                     "bg-info-50   text-info-600"
                    }`}>
                      <Icon className="w-5 h-5" strokeWidth={1.75} />
                    </div>

                    <div className="flex-1 min-w-0">
                      <div className="flex items-center gap-2">
                        <p className="text-body-strong text-[#2E2A24]">{admin.full_name ?? admin.email}</p>
                        <Badge tone={meta.tone}>{meta.label}</Badge>
                        {!admin.is_active && <Badge tone="neutral">Vô hiệu</Badge>}
                      </div>
                      <p className="text-tiny text-[#A89F90] mt-0.5">{admin.email}</p>
                    </div>

                    <p className="text-tiny text-[#C0B8A8] shrink-0 hidden sm:block">
                      {fmtDateTime(admin.created_at)}
                    </p>
                    <ChevronRight className="w-4 h-4 text-[#A89F90] shrink-0" />
                  </CardContent>
                </Card>
              </Link>
            );
          })}
        </div>
      )}
    </div>
  );
}
