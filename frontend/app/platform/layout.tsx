"use client";

import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import { LayoutDashboard, Building2, ShieldCheck, LogOut } from "lucide-react";
import { cn } from "@/lib/cn";
import { useAuth } from "@/lib/auth-store";

const PLATFORM_NAV = [
  { href: "/platform",            label: "Tổng quan",      icon: LayoutDashboard },
  { href: "/platform/workspaces", label: "Workspaces",     icon: Building2 },
  { href: "/platform/admins",     label: "Quản trị viên",  icon: ShieldCheck },
];

export default function PlatformLayout({ children }: { children: React.ReactNode }) {
  const path   = usePathname();
  const router = useRouter();
  const { user, clear } = useAuth();

  function logout() {
    clear();
    router.push("/login");
  }

  return (
    <div className="min-h-screen flex bg-canvas">
      {/* Platform sidebar — slate to distinguish from main app */}
      <aside className="w-52 bg-[#1E1B18] flex flex-col shrink-0">
        <div className="px-5 py-5 border-b border-white/10">
          <div>
            <span className="text-h3 font-serif text-brand-400">Kaori</span>
            <span className="ml-2 text-tiny text-white/40 uppercase tracking-widest">Platform</span>
          </div>
        </div>

        <nav className="p-3 flex-1 space-y-0.5">
          {PLATFORM_NAV.map(({ href, label, icon: Icon }) => {
            const active = href === "/platform" ? path === href : path.startsWith(href);
            return (
              <Link
                key={href}
                href={href}
                className={cn(
                  "flex items-center gap-2.5 px-3 py-2 rounded-xl text-small transition-colors",
                  active
                    ? "bg-brand-500/20 text-brand-300"
                    : "text-white/50 hover:text-white/80 hover:bg-white/5",
                )}
              >
                <Icon className="w-4 h-4 shrink-0" strokeWidth={1.75} />
                {label}
              </Link>
            );
          })}
        </nav>

        <div className="p-3 border-t border-white/10">
          <p className="text-tiny text-white/30 px-3 mb-2 truncate">{user?.email}</p>
          <button
            onClick={logout}
            className="flex items-center gap-2.5 px-3 py-2 w-full rounded-xl text-small text-white/50 hover:text-white/80 hover:bg-white/5 transition-colors"
          >
            <LogOut className="w-4 h-4 shrink-0" strokeWidth={1.75} />
            Đăng xuất
          </button>
        </div>
      </aside>

      {/* Main content */}
      <main className="flex-1 min-w-0 p-8 overflow-y-auto">
        {children}
      </main>
    </div>
  );
}
