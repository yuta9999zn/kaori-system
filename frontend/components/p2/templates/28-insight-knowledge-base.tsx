// @ts-nocheck
'use client';

// ============================================================================
// 28. /p2/insights/knowledge-base — Knowledge Base (F-061 🔵 Phase 2)
// ----------------------------------------------------------------------------
// Phase 2 vault for past insights + decisions, with semantic search via
// Neo4j knowledge graph (or pgvector fallback per CLAUDE.md §2 Phase 2).
//
// Phase 1 status: placeholder shell. Real wiring happens once knowledge-graph
// service ships in Phase 2 (F-061 — currently 🔵 not started).
// ============================================================================

import React from 'react';
import {
  BookOpen, Search, Sparkles, Network, Lightbulb, ChevronRight,
  Lock, ShieldCheck,
} from 'lucide-react';

import { Button, Badge, cn } from '@/components/p2/foundation';
import { AppShell, PageHeader } from '@/components/p2/shell';

const SAMPLE_TOPICS = [
  {
    title:    'Churn prevention',
    count:    24,
    snippet:  'Insights về dấu hiệu rời bỏ + workflow cứu vãn khách hàng',
    icon:     'churn',
  },
  {
    title:    'Revenue recovery',
    count:    17,
    snippet:  'Recommendation tăng doanh thu cho khách VIP và mid-tier',
    icon:     'revenue',
  },
  {
    title:    'Cost optimization',
    count:    11,
    snippet:  'Cắt giảm chi phí infra + marketing không hiệu quả',
    icon:     'cost',
  },
  {
    title:    'Pricing strategy',
    count:    8,
    snippet:  'Test định giá + co-giãn theo segment',
    icon:     'pricing',
  },
];

export default function KnowledgeBasePage() {
  return (
    <AppShell currentPath="/p2/insights/knowledge-base">
      <PageHeader
        title="Knowledge Base"
        description="Tủ kiến thức từ insight + quyết định đã có. Phase 2 sẽ mở semantic search."
        actions={<Badge variant="info">Phase 2 · Sắp ra mắt</Badge>}
      />

      <div className="px-6 lg:px-8 py-6 max-w-[1100px] mx-auto space-y-6">
        {/* Coming-soon banner */}
        <div className="bg-[var(--primary-gold)]/8 rounded-lg-custom border border-[var(--primary-gold)]/30 p-5 shadow-soft-sm">
          <div className="flex items-start gap-3">
            <div className="w-12 h-12 rounded-md-custom bg-[var(--primary-gold)]/15 flex items-center justify-center shrink-0">
              <BookOpen className="w-5 h-5 text-[var(--primary-gold-dark)]" />
            </div>
            <div className="flex-1">
              <h2 className="font-serif text-lg text-[var(--text-primary)]">
                Trong Phase 2, đây sẽ là nơi mọi kiến thức của workspace được lưu lại
              </h2>
              <p className="text-sm text-[var(--text-secondary)] mt-1 leading-relaxed">
                Mỗi insight + quyết định đều được index vào knowledge graph (Neo4j hoặc pgvector fallback).
                Bạn sẽ tìm được "lần trước team xử lý vấn đề tương tự thế nào" chỉ bằng câu hỏi tự nhiên.
              </p>
              <div className="mt-3 flex items-center gap-2 flex-wrap">
                <Badge variant="default">F-061 Phase 2</Badge>
                <Badge variant="default">Neo4j / pgvector</Badge>
                <Badge variant="default">Semantic search</Badge>
              </div>
            </div>
          </div>
        </div>

        {/* Disabled search bar (preview UX) */}
        <div className="relative">
          <Search className="w-4 h-4 text-[var(--text-secondary)]/50 absolute left-3 top-1/2 -translate-y-1/2" />
          <input
            type="text"
            disabled
            placeholder="Tìm kiến thức theo câu hỏi tự nhiên — Phase 2"
            className="w-full pl-9 pr-12 py-3 bg-[var(--bg-app)] border border-[var(--border-color)] rounded-md-custom text-sm cursor-not-allowed opacity-60"
          />
          <Lock className="w-4 h-4 text-[var(--text-secondary)] absolute right-3 top-1/2 -translate-y-1/2" />
        </div>

        {/* Topic preview grid */}
        <div>
          <h3 className="font-serif text-base text-[var(--text-primary)] mb-3">Chủ đề dự kiến</h3>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            {SAMPLE_TOPICS.map((t) => (
              <div
                key={t.title}
                className="bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)] p-4 shadow-soft-sm opacity-70"
              >
                <div className="flex items-start gap-3">
                  <div className="w-9 h-9 rounded-md-custom bg-[var(--primary-gold)]/10 flex items-center justify-center shrink-0">
                    <Lightbulb className="w-4 h-4 text-[var(--primary-gold-dark)]" />
                  </div>
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center justify-between gap-2">
                      <p className="font-medium text-sm text-[var(--text-primary)]">{t.title}</p>
                      <Badge variant="default">{t.count} mục</Badge>
                    </div>
                    <p className="text-xs text-[var(--text-secondary)] mt-1 leading-relaxed">{t.snippet}</p>
                  </div>
                </div>
              </div>
            ))}
          </div>
        </div>

        {/* What you can do today */}
        <div className="bg-[var(--bg-card)] rounded-lg-custom border border-[var(--border-color)] p-5 shadow-soft-sm">
          <div className="flex items-start gap-3">
            <Sparkles className="w-5 h-5 text-[var(--primary-gold-dark)] shrink-0 mt-1" />
            <div className="flex-1">
              <p className="font-serif text-base text-[var(--text-primary)]">Hiện tại bạn có thể</p>
              <ul className="mt-2 space-y-1.5 text-sm text-[var(--text-primary)]">
                <li className="flex items-center gap-2">
                  <ChevronRight className="w-3.5 h-3.5 text-[var(--text-secondary)]" />
                  Xem toàn bộ insight đã tạo ở
                  <a href="/p2/insights" className="text-[var(--primary-gold-dark)] hover:underline ml-1">/p2/insights</a>
                </li>
                <li className="flex items-center gap-2">
                  <ChevronRight className="w-3.5 h-3.5 text-[var(--text-secondary)]" />
                  Đánh dấu (bookmark) các insight quan trọng để truy xuất nhanh
                </li>
                <li className="flex items-center gap-2">
                  <ChevronRight className="w-3.5 h-3.5 text-[var(--text-secondary)]" />
                  Xem nhật ký quyết định và lý do đã chốt ở
                  <a href="/p2/decisions" className="text-[var(--primary-gold-dark)] hover:underline ml-1">/p2/decisions</a>
                </li>
              </ul>
            </div>
          </div>
        </div>

        <div className="flex items-start gap-2 p-3 rounded-md-custom bg-[var(--bg-app)]/40 border border-[var(--border-color)] text-xs text-[var(--text-secondary)]">
          <ShieldCheck className="w-4 h-4 text-[var(--primary-gold-dark)] shrink-0 mt-0.5" />
          <p>
            Knowledge Base của Phase 2 sẽ tôn trọng RLS — workspace của bạn không bao giờ thấy insight của
            workspace khác. Embedding được sinh bằng BGE-M3 nội bộ (K-3), không gọi OpenAI/Cohere.
          </p>
        </div>

        <div className="flex justify-end">
          <Button onClick={() => (window.location.href = '/p2/insights')}>
            Quay lại danh sách Insight
          </Button>
        </div>
      </div>
    </AppShell>
  );
}
