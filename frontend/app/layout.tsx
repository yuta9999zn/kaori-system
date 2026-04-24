import type { Metadata } from "next";
import { Plus_Jakarta_Sans, Lora, JetBrains_Mono } from "next/font/google";
import "./globals.css";
import { QueryProvider } from "@/lib/query-client";
import { LocaleProvider } from "@/lib/i18n/provider";
import { MockProvider } from "@/components/dev/MockProvider";

const sans = Plus_Jakarta_Sans({
  subsets: ["latin", "vietnamese"],
  variable: "--font-sans",
  weight: ["400", "500", "600", "700"],
  display: "swap",
});

const serif = Lora({
  subsets: ["latin", "vietnamese"],
  variable: "--font-serif",
  display: "swap",
});

const mono = JetBrains_Mono({
  subsets: ["latin"],
  variable: "--font-mono",
  weight: ["400", "500", "600"],
  display: "swap",
});

export const metadata: Metadata = {
  title: "Kaori — AI Data Analytics",
  description: "Upload, clean, and analyse any business data with AI-powered insights.",
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  const cls = `${sans.variable} ${serif.variable} ${mono.variable}`;
  return (
    <html lang="vi" className={cls}>
      <body
        className="font-sans bg-canvas text-[#2E2A24] antialiased"
        style={{ fontFamily: "var(--font-sans, 'Plus Jakarta Sans', system-ui, sans-serif)" }}
      >
        <QueryProvider>
          <LocaleProvider>
            <MockProvider>
              {children}
            </MockProvider>
          </LocaleProvider>
        </QueryProvider>
      </body>
    </html>
  );
}
