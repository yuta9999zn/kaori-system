import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  output: "standalone",
  async redirects() {
    return [
      // P2 has no login screen of its own — the shared (auth)/login page
      // serves enterprise users. These are the addresses people type or
      // legacy code links to (the old P2 logout pointed at /p2/auth/login).
      { source: "/p2/login", destination: "/login", permanent: false },
      { source: "/p2/auth/login", destination: "/login", permanent: false },

      // Ver 1 enterprise UI removed 2026-11-22 — /p2 is the only enterprise
      // portal. Old addresses (bookmarks, emails) land on the ver 2 screen.
      { source: "/dashboard", destination: "/p2/dashboard", permanent: false },
      { source: "/analytics/:path*", destination: "/p2/analysis", permanent: false },
      { source: "/pipeline/new", destination: "/p2/pipelines/new", permanent: false },
      { source: "/pipeline", destination: "/p2/pipelines", permanent: false },
      { source: "/insights", destination: "/p2/insights", permanent: false },
      { source: "/decisions", destination: "/p2/decisions", permanent: false },
      { source: "/users", destination: "/p2/users/manager", permanent: false },
      { source: "/subscription", destination: "/p2/subscription/quota-screen", permanent: false },
      { source: "/customers/:path*", destination: "/p2/customers/:path*", permanent: false },
      { source: "/vendors/:path*", destination: "/p2/vendors/:path*", permanent: false },
      { source: "/contracts", destination: "/p2/contracts/partners", permanent: false },
      { source: "/settings/:path*", destination: "/p2/settings/:path*", permanent: false },

      // Section roots and aliases that ver 2 templates link to but that
      // have no page of their own.
      { source: "/p2", destination: "/p2/dashboard", permanent: false },
      { source: "/p2/users", destination: "/p2/users/manager", permanent: false },
      { source: "/p2/reports", destination: "/p2/reports/hub", permanent: false },
      { source: "/p2/reports/templates", destination: "/p2/reports/template", permanent: false },
      { source: "/p2/subscription", destination: "/p2/subscription/quota-screen", permanent: false },
      { source: "/p2/strategy/review-meetings", destination: "/p2/strategy/review-meeting", permanent: false },
      { source: "/p2/authz/abac/builder", destination: "/p2/authz/abac-builder", permanent: false },
      { source: "/p2/authz/abac/simulate", destination: "/p2/authz/simulate", permanent: false },
      { source: "/p2/auto-db/forms/generate", destination: "/p2/auto-db/form-generate", permanent: false },
      { source: "/p2/frameworks/custom", destination: "/p2/frameworks/custom-analyst", permanent: false },
      { source: "/p2/frameworks/fishbone", destination: "/p2/frameworks/fishbone-ishikawa", permanent: false },
      { source: "/p2/frameworks/mom-yoy", destination: "/p2/frameworks/mom-yoy-analysis", permanent: false },
    ];
  },
};

export default nextConfig;
