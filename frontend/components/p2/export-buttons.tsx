'use client';

// ============================================================================
// ExportButtons — W3: tải toàn bộ một bộ Silver / Gold về máy.
// ----------------------------------------------------------------------------
// Hai nút "CSV" / "Parquet" gọi endpoint export của data-pipeline:
//   GET /api/v1/data/silver/datasets/{file_id}/export?fmt=csv|parquet
//   GET /api/v1/data/gold/customers/export?fmt=csv|parquet
//
// CSV để mở bằng Excel; Parquet mang kiểu cột thật (số, ngày) cho người làm
// phân tích mở bằng pandas. Lỗi (vd. 413 vượt giới hạn dòng) trả về nơi gọi
// qua `onError` để hiện bằng ErrorBanner sẵn có của màn.
// ============================================================================

import React, { useState } from 'react';
import { Download, Loader2 } from 'lucide-react';

import { Button, downloadFile, type ProblemDetails } from '@/components/p2/foundation';
import { useT } from '@/lib/i18n/provider';

type ExportFormat = 'csv' | 'parquet';

export function ExportButtons({
  exportPath, fileStem, onError,
}: {
  /** Đường dẫn endpoint export, chưa có `?fmt=`. */
  exportPath: string;
  /** Tên file không kèm đuôi. */
  fileStem: string;
  onError: (problem: ProblemDetails | null) => void;
}) {
  const t = useT();
  const [busy, setBusy] = useState<ExportFormat | null>(null);

  async function run(fmt: ExportFormat) {
    setBusy(fmt);
    onError(null);
    try {
      await downloadFile(`${exportPath}?fmt=${fmt}`, `${fileStem}.${fmt}`);
    } catch (e) {
      onError(e as ProblemDetails);
    } finally {
      setBusy(null);
    }
  }

  return (
    <>
      {(['csv', 'parquet'] as const).map((fmt) => (
        <Button
          key={fmt}
          variant="tertiary" size="sm"
          onClick={() => run(fmt)}
          disabled={busy !== null}
          title={t(fmt === 'csv' ? 'dataExport.csvHint' : 'dataExport.parquetHint')}
        >
          {busy === fmt
            ? <Loader2 className="w-3.5 h-3.5 mr-1 animate-spin" />
            : <Download className="w-3.5 h-3.5 mr-1" />}
          {t(fmt === 'csv' ? 'dataExport.csv' : 'dataExport.parquet')}
        </Button>
      ))}
    </>
  );
}
