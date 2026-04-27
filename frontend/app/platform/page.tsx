"use client";

import { useQuery } from "@tanstack/react-query";
import { Building2, Users, PlayCircle, Activity, Cpu, Wifi, AlertCircle } from "lucide-react";
import { api } from "@/lib/api";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { KpiCard } from "@/components/ui/kpi-card";
import { Badge, type BadgeTone } from "@/components/ui/badge";
import { Skeleton } from "@/components/ui/skeleton";

interface PlatformStats {
  total_workspaces:  number;
  active_workspaces: number;
  total_users:       number;
  total_runs:        number;
  runs_today:        number;
  ollama_online:     boolean;
  kafka_lag:         number;
  p95_latency_ms:    number;
}

export default function PlatformDashboardPage() {
  const { data, isLoading } = useQuery<{ data: PlatformStats }>({
    queryKey: ["platform-stats"],
    queryFn:  () => api("/api/v1/platform/stats"),
    staleTime: 30_000,
    refetchInterval: 60_000,
  });

  const s = data?.data;

  return (
    <div className="space-y-8">
      <div>
        <h1 className="text-h1 font-serif text-[#2F2F2F]">Platform Dashboard</h1>
        <p className="text-small text-[#8C8173] mt-1">Tổng quan toàn hệ thống Kaori SaaS.</p>
      </div>

      {isLoading ? (
        <div className="grid grid-cols-2 xl:grid-cols-4 gap-4">
          {Array.from({ length: 4 }).map((_, i) => <Skeleton key={i} className="h-24" />)}
        </div>
      ) : s && (
        <>
          <div className="grid grid-cols-2 xl:grid-cols-4 gap-4">
            <KpiCard label="Tổng workspaces"   value={s.total_workspaces}  icon={<Building2 className="w-5 h-5" />}   tone="brand" />
            <KpiCard label="Workspaces đang hoạt động" value={s.active_workspaces} icon={<Activity className="w-5 h-5" />} tone="success" />
            <KpiCard label="Tổng người dùng"   value={s.total_users}       icon={<Users className="w-5 h-5" />}       tone="neutral" />
            <KpiCard label="Runs hôm nay"       value={s.runs_today}        icon={<PlayCircle className="w-5 h-5" />}  tone="info" />
          </div>

          {/* Infrastructure health */}
          <Card>
            <CardHeader>
              <CardTitle>Trạng thái hạ tầng</CardTitle>
            </CardHeader>
            <CardContent className="pb-6">
              <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
                <InfraItem
                  label="Ollama (Qwen2.5)"
                  icon={Cpu}
                  status={s.ollama_online ? "ok" : "error"}
                  detail={s.ollama_online ? "Online" : "Offline"}
                />
                <InfraItem
                  label="Kafka Consumer Lag"
                  icon={Wifi}
                  status={s.kafka_lag > 1000 ? "warn" : "ok"}
                  detail={`${s.kafka_lag} messages`}
                />
                <InfraItem
                  label="P95 Latency"
                  icon={Activity}
                  status={s.p95_latency_ms > 2000 ? "warn" : "ok"}
                  detail={`${s.p95_latency_ms} ms`}
                />
              </div>
            </CardContent>
          </Card>

          <div className="flex items-center gap-2 text-tiny text-[#B0A698]">
            <span>Tổng số runs tất cả thời gian:</span>
            <span className="font-semibold text-[#8C8173]">{s.total_runs.toLocaleString("vi-VN")}</span>
          </div>
        </>
      )}
    </div>
  );
}

function InfraItem({
  label, icon: Icon, status, detail,
}: {
  label: string; icon: any; status: "ok" | "warn" | "error"; detail: string;
}) {
  const tone: BadgeTone = status === "ok" ? "success" : status === "warn" ? "warning" : "danger";
  return (
    <div className="flex items-center gap-3 p-3 rounded-xl border border-subtle bg-muted">
      <div className={`p-2 rounded-lg ${status === "ok" ? "bg-success-50 text-success-600" : status === "warn" ? "bg-warning-50 text-warning-600" : "bg-danger-50 text-danger-600"}`}>
        <Icon className="w-4 h-4" strokeWidth={1.75} />
      </div>
      <div className="flex-1 min-w-0">
        <p className="text-small text-[#2F2F2F] truncate">{label}</p>
        <p className="text-tiny text-[#B0A698]">{detail}</p>
      </div>
      <Badge tone={tone}>{status === "ok" ? "OK" : status === "warn" ? "Chú ý" : "Lỗi"}</Badge>
    </div>
  );
}
