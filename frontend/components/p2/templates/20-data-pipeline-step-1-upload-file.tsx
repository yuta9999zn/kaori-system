// @ts-nocheck — template import; tighten types when wiring to real API
'use client';

// ============================================================================
// 20. /p2/pipelines/{id}/step-1-upload — Step 1 Upload File (F-017)
// ----------------------------------------------------------------------------
// Drag-drop or click-to-browse. Compute SHA-256 client-side (Web Crypto API)
// before upload to give an immediate dedup hint (K-8). Backend recomputes the
// hash and checks `bronze_files` — on hit returns 200 with `is_duplicate=true`
// and the existing bronze_file_id; on miss creates a new bronze record.
//
// Idempotency-Key auto-attached by api() helper (K-13).
// Status enum after upload: schema_review (next: step-2-columns).
// ============================================================================

import React, { useState, useEffect, useRef } from 'react';
import {
  UploadCloud, FileSpreadsheet, X, AlertCircle, CheckCircle2,
  ChevronRight, Hash, Info, ShieldCheck, FileDigit,
} from 'lucide-react';

import {
  Button, Badge, ErrorBanner,
  api, cn,
  type ProblemDetails,
} from '@/components/p2/foundation';
import { AppShell, PageHeader } from '@/components/p2/shell';
import { WizardStepper } from '@/components/p2/foundation-wizard';
// (NOTE: file 20-24 share the wizard stepper from _foundation_wizard.tsx.)

interface UploadResponse {
  bronze_file_id: string;
  pipeline_run_id: string;
  is_duplicate:   boolean;     // K-8 hit
  rows:           number;
  size_bytes:     number;
  detected_format: 'csv' | 'xlsx' | 'parquet' | 'json';
  next_step_path: string;       // e.g. /p2/pipelines/{id}/step-2-columns
}

const ACCEPT = '.csv,.xlsx,.xls,.parquet,.json';
const MAX_BYTES = 500 * 1024 * 1024; // 500 MB

export default function PipelineStep1Upload() {
  const pipelineId = window.location.pathname.match(/\/pipelines\/([^\/?]+)/)?.[1] ?? '';

  const [file,     setFile]     = useState<File | null>(null);
  const [sha256,   setSha256]   = useState<string>('');
  const [hashing,  setHashing]  = useState(false);
  const [progress, setProgress] = useState(0);
  const [uploading, setUploading] = useState(false);
  const [problem,   setProblem]   = useState<ProblemDetails | null>(null);
  const [result,    setResult]    = useState<UploadResponse | null>(null);
  const [dragOver,  setDragOver]  = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);

  async function pickFile(f: File | null) {
    setProblem(null);
    setResult(null);
    setSha256('');
    setProgress(0);
    if (!f) { setFile(null); return; }
    if (f.size > MAX_BYTES) {
      setProblem({ title: 'File quá lớn', detail: `Tối đa 500 MB. File hiện ${humanBytes(f.size)}.` });
      return;
    }
    setFile(f);
    // Compute SHA-256 client-side for K-8 dedup hint
    setHashing(true);
    try {
      const buf = await f.arrayBuffer();
      const hash = await crypto.subtle.digest('SHA-256', buf);
      setSha256(Array.from(new Uint8Array(hash)).map((b) => b.toString(16).padStart(2, '0')).join(''));
    } catch {
      // Hashing is a hint only; fall back to server-side hashing.
    } finally {
      setHashing(false);
    }
  }

  async function upload() {
    if (!file) return;
    setUploading(true);
    setProblem(null);
    setProgress(0);
    try {
      const fd = new FormData();
      fd.append('file', file);
      fd.append('pipeline_run_id', pipelineId);
      if (sha256) fd.append('sha256_hint', sha256);

      const xhr = new XMLHttpRequest();
      xhr.upload.onprogress = (e) => {
        if (e.lengthComputable) setProgress(Math.round((e.loaded / e.total) * 100));
      };
      const res: UploadResponse = await new Promise((resolve, reject) => {
        xhr.onload = () => {
          if (xhr.status >= 200 && xhr.status < 300) {
            try { resolve(JSON.parse(xhr.responseText)); } catch (e) { reject(e); }
          } else {
            try { reject(JSON.parse(xhr.responseText)); } catch { reject({ title: `HTTP ${xhr.status}` }); }
          }
        };
        xhr.onerror = () => reject({ title: 'Mạng lỗi khi upload' });
        xhr.open('POST', '/api/v1/upload');
        const tok = window.localStorage.getItem('kaori_jwt');
        if (tok) xhr.setRequestHeader('Authorization', `Bearer ${tok}`);
        xhr.setRequestHeader('Idempotency-Key', `upload-${pipelineId}-${sha256 || Date.now()}`);
        xhr.send(fd);
      });
      setResult(res);
    } catch (err: any) {
      setProblem(err);
    } finally {
      setUploading(false);
    }
  }

  return (
    <AppShell currentPath={`/p2/pipelines/${pipelineId}/step-1-upload`}>
      <PageHeader
        title="Upload file"
        description="Bước 1 / 5 — tải file dữ liệu gốc để bắt đầu pipeline."
      />

      <div className="px-6 lg:px-8 py-6 max-w-[900px] mx-auto space-y-6">
        <WizardStepper current={1} pipelineId={pipelineId} />

        <ErrorBanner problem={problem} />

        {result?.is_duplicate ? (
          <DuplicateHit result={result} pipelineId={pipelineId} />
        ) : result ? (
          <UploadSuccess result={result} pipelineId={pipelineId} />
        ) : (
          <>
            <div
              onDragOver={(e) => { e.preventDefault(); setDragOver(true); }}
              onDragLeave={() => setDragOver(false)}
              onDrop={(e) => {
                e.preventDefault();
                setDragOver(false);
                const f = e.dataTransfer.files?.[0];
                if (f) pickFile(f);
              }}
              onClick={() => inputRef.current?.click()}
              className={cn(
                'rounded-lg-custom border-2 border-dashed p-12 text-center cursor-pointer transition-all',
                dragOver
                  ? 'border-[var(--primary-gold)] bg-[var(--primary-gold)]/8'
                  : 'border-[var(--border-color)] hover:border-[var(--primary-gold)]/40 hover:bg-[var(--bg-app)]/40',
              )}
            >
              <input
                ref={inputRef}
                type="file"
                accept={ACCEPT}
                onChange={(e) => pickFile(e.target.files?.[0] ?? null)}
                className="hidden"
              />
              <UploadCloud className="w-12 h-12 mx-auto text-[var(--primary-gold-dark)] mb-3" />
              <p className="font-serif text-lg text-[var(--text-primary)] mb-1">
                Kéo thả file vào đây
              </p>
              <p className="text-sm text-[var(--text-secondary)] mb-4">
                hoặc bấm để chọn từ máy tính
              </p>
              <p className="text-xs text-[var(--text-secondary)]">
                CSV · Excel (.xlsx, .xls) · Parquet · JSON · tối đa 500 MB
              </p>
            </div>

            {file && (
              <div className="rounded-lg-custom bg-[var(--bg-card)] border border-[var(--border-color)] p-5 shadow-soft-sm space-y-4">
                <div className="flex items-center gap-3">
                  <FileSpreadsheet className="w-5 h-5 text-[var(--primary-gold-dark)]" />
                  <div className="flex-1 min-w-0">
                    <p className="text-sm font-medium text-[var(--text-primary)] truncate">{file.name}</p>
                    <p className="text-xs text-[var(--text-secondary)]">{humanBytes(file.size)}</p>
                  </div>
                  <button
                    onClick={() => pickFile(null)}
                    disabled={uploading}
                    className="text-[var(--text-secondary)] hover:text-[var(--state-error)]"
                  >
                    <X className="w-4 h-4" />
                  </button>
                </div>

                {/* SHA-256 hint */}
                <div className="flex items-start gap-2 p-3 rounded-md-custom bg-[var(--bg-app)]/60 border border-[var(--border-color)]">
                  <Hash className="w-4 h-4 text-[var(--primary-gold-dark)] mt-0.5 shrink-0" />
                  <div className="flex-1 min-w-0">
                    <p className="text-[11px] uppercase tracking-wider text-[var(--text-secondary)]">
                      SHA-256 fingerprint (K-8)
                    </p>
                    {hashing ? (
                      <p className="text-xs text-[var(--text-secondary)] mt-0.5">Đang tính hash trên trình duyệt...</p>
                    ) : sha256 ? (
                      <p className="text-[11px] font-mono text-[var(--text-primary)] mt-0.5 break-all">{sha256}</p>
                    ) : (
                      <p className="text-xs text-[var(--text-secondary)] mt-0.5 italic">Bỏ qua — server sẽ tính khi nhận file.</p>
                    )}
                  </div>
                </div>

                {uploading && (
                  <div className="space-y-1.5">
                    <div className="flex items-baseline justify-between text-xs">
                      <span className="text-[var(--text-secondary)]">Đang upload...</span>
                      <span className="font-medium text-[var(--text-primary)]">{progress}%</span>
                    </div>
                    <div className="h-2 w-full rounded-full bg-[var(--border-color)]/40 overflow-hidden">
                      <div className="h-full bg-[var(--primary-gold)] transition-all duration-200" style={{ width: `${progress}%` }} />
                    </div>
                  </div>
                )}

                <Button onClick={upload} isLoading={uploading} disabled={hashing} className="w-full">
                  <UploadCloud className="w-4 h-4 mr-2" />
                  Tải lên Bronze
                </Button>
              </div>
            )}

            <div className="flex items-start gap-3 p-3 rounded-md-custom bg-[var(--bg-app)]/40 border border-[var(--border-color)] text-xs text-[var(--text-secondary)]">
              <ShieldCheck className="w-4 h-4 text-[var(--primary-gold-dark)] shrink-0 mt-0.5" />
              <p>
                File gốc được lưu nguyên vẹn ở <span className="font-medium text-[var(--text-primary)]">Bronze layer</span> (append-only, K-2).
                SHA-256 fingerprint chống upload trùng — nếu file đã tồn tại, hệ thống sẽ tái dùng record cũ thay vì ingest lại.
              </p>
            </div>
          </>
        )}
      </div>
    </AppShell>
  );
}

function DuplicateHit({ result, pipelineId }: any) {
  return (
    <div className="rounded-lg-custom bg-[var(--state-info)]/10 border border-[var(--state-info)]/30 p-6 shadow-soft-sm">
      <div className="flex items-start gap-4">
        <div className="w-12 h-12 rounded-full bg-[var(--state-info)]/15 flex items-center justify-center shrink-0">
          <FileDigit className="w-6 h-6 text-[var(--state-info)]" />
        </div>
        <div className="flex-1 min-w-0">
          <h3 className="font-serif text-lg text-[var(--text-primary)]">File này đã được upload trước đó</h3>
          <p className="text-sm text-[#52647D] mt-1">
            SHA-256 trùng với <span className="font-mono">{result.bronze_file_id}</span>. Kaori đã tái dùng record gốc — không phát sinh upload mới.
            Pipeline sẽ tiếp tục trên dữ liệu đã có.
          </p>
          <Button
            className="mt-4"
            onClick={() => (window.location.href = result.next_step_path || `/p2/pipelines/${pipelineId}/step-2-columns`)}
          >
            Sang Bước 2 — Cột
            <ChevronRight className="w-4 h-4 ml-2" />
          </Button>
        </div>
      </div>
    </div>
  );
}

function UploadSuccess({ result, pipelineId }: any) {
  return (
    <div className="rounded-lg-custom bg-[var(--state-success)]/10 border border-[var(--state-success)]/30 p-6 shadow-soft-sm">
      <div className="flex items-start gap-4">
        <div className="w-12 h-12 rounded-full bg-[var(--state-success)]/15 flex items-center justify-center shrink-0">
          <CheckCircle2 className="w-6 h-6 text-[var(--state-success)]" />
        </div>
        <div className="flex-1 min-w-0">
          <h3 className="font-serif text-lg text-[var(--text-primary)]">Đã tải lên thành công</h3>
          <p className="text-sm text-[#5C856A] mt-1">
            Định dạng phát hiện: <span className="font-medium">{result.detected_format.toUpperCase()}</span>{' '}
            · {result.rows.toLocaleString('vi-VN')} hàng · {humanBytes(result.size_bytes)}
          </p>
          <Button
            className="mt-4"
            onClick={() => (window.location.href = result.next_step_path || `/p2/pipelines/${pipelineId}/step-2-columns`)}
          >
            Sang Bước 2 — Cột
            <ChevronRight className="w-4 h-4 ml-2" />
          </Button>
        </div>
      </div>
    </div>
  );
}

function humanBytes(b: number): string {
  if (b < 1024 * 1024) return `${(b / 1024).toFixed(1)} KB`;
  if (b < 1024 * 1024 * 1024) return `${(b / 1024 / 1024).toFixed(1)} MB`;
  return `${(b / 1024 / 1024 / 1024).toFixed(2)} GB`;
}
