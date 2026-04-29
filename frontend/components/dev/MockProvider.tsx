"use client";

import { useEffect } from "react";

export function MockProvider({ children }: { children: React.ReactNode }) {
  useEffect(() => {
    if (process.env.NODE_ENV !== "development") return;
    // Set NEXT_PUBLIC_DISABLE_MSW=1 in .env.local when you want `npm run dev`
    // to talk to the real Docker stack (8080 gateway) instead of the mock
    // handlers — the prod build (FE container) never loads MSW so it's
    // already real-backend by default.
    if (process.env.NEXT_PUBLIC_DISABLE_MSW === "1") return;
    if (typeof window === "undefined") return;
    // Lazy-load MSW so it's tree-shaken out of production builds
    import("@/mocks/browser").then(({ worker }) => {
      worker.start({ onUnhandledRequest: "bypass" }).catch(console.error);
    });
  }, []);

  return <>{children}</>;
}
