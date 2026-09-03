# Hướng DA/DS cho Kaori — Design (chờ anh duyệt)

> **Ngày:** 2026-09-03 · **Trạng thái:** SUPERSEDED — anh chốt phương án A cùng ngày;
> bản chi tiết: `2026-09-03-analyst-workbench-multi-llm-design.md`. Kết luận từ khảo sát toàn cảnh 03/09 (PHASE_JOURNAL entry
> "GĐ1f + Khảo sát 03/09").

## 1. Bối cảnh — Kaori hôm nay là gì

Ba lần đổi hướng để lại **ba lõi cùng chạy thật** trên một nền:

| Lõi | Cho ai | Ship | Chạy thật? |
|---|---|---|---|
| Pipeline Bronze→Silver→Gold + 10 mẫu phân tích + scorecard 7 chiều | SME / analyst | Phase 1-2.8 | ✅ 828 test data-pipeline; đã thử 3 bộ Kaggle qua API thật |
| Bộ hồ sơ gọi vốn — mâu thuẫn chéo có trích dẫn (mig 145) | founder | 03/08 | ✅ 21 test; chưa thử bộ hồ sơ thật đủ 6 loại |
| Sức khoẻ DN 5 trục + so sánh ngành (mig 146/147) | chủ SME | GĐ1b/1f | ✅ verify sống Đồng Xanh |

Cộng: KB + chat có trích dẫn (GĐ1d), PDF (GĐ1e), churn ML backtest + cờ
tin cậy (GĐ1c), i18n 5 ngôn ngữ, EU AI Act K-22..K-26.

**Nền kỹ thuật đã thành hệ thống** (không phải bộ script rời): 4 service
+ gateway Java, 147 migration, RLS, 26 bất biến K-*, 42 ADR, drift gates
(openapi / FE types / schema snapshot / RouteConfigTest), nếp PHASE_JOURNAL.

**Chưa thành hệ thống** (điểm cần tối ưu):
1. **Định vị**: không có chỗ nói phần mềm để làm gì → tab Về Kaori (ship 03/09).
2. **Nav 25 nhóm** cho ba chân dung khác nhau; 3 nhóm ẩn; vài trang chỉ
   là landing (`/p2/insights`, `/p2/charts` redirect). Khách không biết
   bắt đầu ở đâu.
3. **Tham số phân tích không lộ ra UI**: `target_col` phải lồng JSON theo
   template; `statistical.py` lấy `num_cols[0]` → đo nhầm chỉ tiêu.
4. **File lớn chết lặng** (1,07tr dòng, trần RAM 1,5GB, watchdog không
   canh `pipeline_runs`).
5. **Ba lỗi "đúng kết quả sai tầng"** chỉ lộ khi chạy dữ liệu thật:
   narrative nói sai số của chính nó; khách nguy cơ xếp theo recency;
   scorecard coi trả hàng là lỗi.
6. **Vận hành**: Vault dev-mode, không backup có diễn tập, LLM 7B chậm
   (`NARRATIVE_TIMEOUT_S=180`), Kafka `NotLeaderForPartition` tái phát.

## 2. Câu hỏi cần anh chốt

**Q1. "Phần mềm chuyên dùng cho DA/DS" nghĩa là gì với anh?**
- (a) *Tầng chuyên gia trên cùng sản phẩm* — SME vẫn là khách trả tiền, DA/DS
  là người vận hành trong DN đó (chọn chỉ tiêu, xem lineage, tải Silver/Gold,
  tin vào backtest). **Em đề xuất (a).**
- (b) *Sản phẩm riêng cho DA/DS tự do* — notebook/SQL workspace cạnh tranh
  với Jupyter/Metabase. Rủi ro: mất điểm khác biệt (AI trung thực + tiếng
  kinh doanh), đụng đối thủ mạnh, cần đổi cả billing.

**Q2. Founder gọi vốn có còn là chân dung chính không?** Nếu không, nhóm
"Bộ hồ sơ" rời khỏi vị trí đầu sidebar (BE giữ nguyên).

## 3. Phương án cho Q1(a) — Analyst Workbench

### 3.1 Phạm vi (YAGNI)
| # | Việc | Có sẵn | Thiếu |
|---|---|---|---|
| W1 | Chọn `target_col`, `date_col`, `group_col` trên UI bước 4 của wizard | template config JSON lồng theo template, eligibility `?run_id=` | ô chọn cột + FE ghi đúng shape config; BE bỏ `num_cols[0]` |
| W2 | Lineage từng bước làm sạch: rule nào chạm bao nhiêu dòng, mẫu trước/sau | `lineage_tag` step 8 Silver, `rule_catalog` trả `parsed` count | endpoint `/pipelines/{id}/lineage` + bảng UI |
| W3 | Tải Silver/Gold (Parquet + CSV) | Silver Parquet trong MinIO/fs | endpoint export có RLS + quota, nút trên màn Silver/Gold |
| W4 | Backtest report so mẫu (RFM vs ML, AUC/precision/recall theo thời gian) | GĐ1c đã tính | màn hiển thị + lịch sử theo run |
| W5 | Chunked cleaning + watchdog `pipeline_runs` | watchdog `analysis_runs` | xử lý theo lô N dòng, `memory.peak` log, sweep run treo |

### 3.2 Kiến trúc
- Không service mới. W1-W4 là router + template FE trên data-pipeline /
  ai-orchestrator hiện có. W5 nằm trong `data_plane/silver`.
- Không hardcode: ngưỡng lô `KAORI_CLEAN_CHUNK_ROWS`, trần RAM đọc từ
  cgroup thay vì giả định.
- K-1/K-21/K-13 như thường; export file phải đi qua `acquire_for_tenant`.

### 3.3 Nav sau khi ship (đề xuất)
```
Bắt đầu        Về Kaori
Dữ liệu        Nạp dữ liệu (wizard) · Lịch sử chạy · Khám phá Bronze/Silver/Gold
Hiểu DN        Sức khoẻ DN · Phân tích (runs) · Kho tri thức & hỏi đáp
Hành động      Báo cáo · Cảnh báo · Khách nguy cơ
Hồ sơ gọi vốn  (giữ nếu Q2 = có)
Hệ thống       Người dùng · Gói cước · Tuân thủ AI · Cài đặt
```
Nhóm không có BE thật (Chiến lược timeline/họp, Biểu đồ theo loại…) ẩn
bằng `HIDDEN_NAV_GROUPS`, giống Auto DB.

### 3.4 Thứ tự
1. W5 + lỗi lệch 15/08 (nợ chất lượng — DA không tin thì mọi thứ sau vô nghĩa)
2. W1 (giá trị/chi phí cao nhất, chạm đúng lỗi `num_cols[0]`)
3. W3 → W2 → W4
4. Thu gọn nav (sau khi W1-W3 có màn thật để trỏ tới)

Song song: GĐ2 production (Vault, deploy, backup, alert, GPU) theo tiêu
chuẩn đã ghi ở PHASE_JOURNAL entry GĐ1.

## 4. Tiêu chuẩn nghiệm thu
- W1: DA chọn cột trên UI → `analysis_runs.config` đúng shape → xu hướng
  đo đúng cột (test với Online Retail II: amount, không phải quantity).
- W2: mỗi rule ghi `rows_touched` + 3 mẫu trước/sau; UI hiện đủ.
- W3: file tải về mở bằng pandas, dtype khớp dictionary; tenant khác 403.
- W4: màn hiển thị đúng số của `backtest` GĐ1c, có cờ tin cậy.
- W5: 1,07tr dòng → `done`/`error`, không treo; peak RAM < trần.
