# Build Week Demo Script — Kaori AI Workflow-First Story (8/7/2026)

> **Created:** 2026-05-15 (Tuần 8 wrap)
> **Target run-time:** 8-12 phút
> **Audience:** Hội đồng Build Week (technical + business mix)
> **Backup video:** record local trước demo day (slot ngày 4/7)

---

## Setup checklist (làm 30 phút trước demo)

1. `docker compose up -d postgres redis` — đợi postgres healthy
2. Apply migrations (auth-service boot apply Flyway tự động hoặc):
   ```powershell
   docker exec kaori-postgres-1 psql -U kaori_user -d kaori -f /migrations/053_workflow_builder_tables.sql
   docker exec kaori-postgres-1 psql -U kaori_user -d kaori -f /migrations/054_workflow_templates_seed.sql
   ```
3. Seed Olist + demo workflow:
   ```powershell
   $env:DATABASE_URL = "postgresql://kaori_user:kaori_pass@localhost:5432/kaori"
   python scripts/seed_olist_into_kaori.py --real --sample-rows 1000
   ```
   Expected output:
   ```
   → Demo workflow ready: <uuid>
       attached customers → card seq=1
       attached orders → card seq=3
       attached sellers → card seq=4
   ```
4. Start services:
   ```powershell
   docker compose up -d auth-service data-pipeline ai-orchestrator notification-service
   cd frontend && npm run dev
   ```
5. Open browser tab pre-loaded: `http://localhost:3000/p2/workflows`
6. Backup tab pre-loaded: `http://localhost:3000/p2/dashboard/overview` (fallback nếu workflows trượt)

---

## Script (8-12 phút)

### Phần 1 — Opening (1 phút)

> **Mở slide 1.** "Hôm nay em demo Kaori AI — biến dữ liệu kinh doanh thành quyết định. Sự khác biệt: không bắt user học SQL hay BI tool. Họ chỉ cần kéo thả quy trình quen thuộc, upload file vào từng bước, hệ thống tự dọn dẹp + tự ra insight."
>
> **Mở slide 2 — 3-layer Medallion.**
> "Bronze → Silver → Gold. Mỗi lớp một việc, không chồng chéo. Anh quan trọng nhất là: dữ liệu thô (Bronze) bất biến, lớp giữa (Silver) là dữ liệu đã được làm sạch + đánh typed, lớp ngoài (Gold) là báo cáo + KPI."

### Phần 2 — Workflow Hub (1.5 phút)

> **Switch tab `/p2/workflows`.**
>
> "Đây là trang chính — workflow hub. Mỗi phòng ban có nhiều workflow. Ví dụ Sales có 'Thẩm định lead', 'Báo giá đến thanh toán', 'Đánh giá rủi ro deal'. Marketing có chiến dịch email, onboarding khách mới, phục hồi giỏ bỏ rơi. Tổng cộng 18 template sẵn dùng cho 6 phòng ban."
>
> **Bấm "Từ template" → mở picker.**
>
> "Khi doanh nghiệp mới onboard, chọn template — 5 bước có sẵn, hashtag + tài liệu cần upload đã định nghĩa. Tiết kiệm thời gian setup từ vài tuần xuống vài phút."
>
> **Đóng picker. Bấm vào workflow demo "Lead Qualification Workflow".**

### Phần 3 — Workflow Builder (2 phút)

> **Trên trang detail, tab Builder đang mở mặc định.**
>
> "5 bước (em gọi là card). Mỗi card có ghi chú, hashtag, danh sách tài liệu cần upload. Click vào card 1 'Tiếp nhận lead'..."
>
> **Click card 1 → drawer phải.**
>
> "...em thấy phải có file 'Lead list' dạng CSV — bắt buộc. Hashtag 'prospect_data' để sau này filter toàn workspace lấy tất cả file prospect. Note giải thích bối cảnh cho người mới."
>
> **Sửa note thêm "Q1/2026" hoặc thêm hashtag mới `#vip_pilot` → tự lưu.**
>
> "Mọi thay đổi tự lưu vào DB. Workflow versioned (v1) — Phase 2 sẽ có diff khi sửa workflow đang chạy."
>
> **Bấm chevron lên/xuống để reorder 1 card (ví dụ swap card 2 và 3).**
>
> "Sắp xếp lại bằng mũi tên lên/xuống. Phase 2 sẽ có drag-drop thật bằng React Flow nhưng Build Week thế này đủ rồi."

### Phần 4 — Tree Viewer (2 phút) ⭐ key moment

> **Switch sang tab 'Cây tài liệu'.**
>
> "Đây là cây tài liệu — anh quan trọng nhất. Workflow → bước → file đã upload. Card 1 đã có file `olist_customers_dataset.csv` (1000 dòng — sample), card 3 có `olist_orders_dataset.csv`, card 4 có `olist_sellers_dataset.csv`. File auto-attach khi user upload qua đúng card."
>
> **Bấm 'Tải lên' trên card 2 'Chấm điểm BANT'.**
>
> "Bấm tải lên trên card 2... redirect sang Pipeline Wizard với banner 'Đang tải lên cho workflow Lead Qualification — bước Chấm điểm BANT'."
>
> **Trên Pipeline Wizard banner vàng — point at nó.**
>
> "Banner vàng confirm rõ context. File em chọn sẽ tự gắn vào card 2."
>
> **Drag-drop 1 file CSV bất kỳ (chuẩn bị sẵn) hoặc giả lập upload.**
>
> "Upload xong... quay lại workflow."
>
> **Bấm 'Quay lại workflow' → /p2/workflows/[id] → tab Cây tài liệu.**
>
> "Refresh tab. File mới đã xuất hiện dưới card 2. Doanh nghiệp giờ có 'tủ hồ sơ số hóa' — biết đâu là tài liệu nào của bước nào của workflow nào của phòng ban nào."

### Phần 5 — Underlying pipeline (1.5 phút)

> **Switch tab `/p2/data/bronze`.**
>
> "Sau khi file gắn vào card, vẫn chạy qua đường Bronze → Silver → Gold như thường. Bronze raw JSONB ngay đây — append-only, SHA-256 dedupe."
>
> **Switch tab `/p2/data/silver`.**
>
> "Silver — đã làm sạch + typed. silver_customers, silver_orders, silver_tickets... Mỗi domain một bảng riêng, KHÔNG chồng chéo với Bronze."
>
> **Switch tab `/p2/data/gold`.**
>
> "Gold — view aggregate. customer_360_marketing, sales_pipeline, kpi_finance... 6 view cho 6 phòng ban. Phase 2 thêm caching Redis, drill-down."

### Phần 6 — KPI engine + Reasoning (1.5 phút)

> **Mở terminal — chạy curl:**
>
> ```powershell
> curl -X POST http://localhost:8093/economics/nov/current `
>   -H "X-Enterprise-ID: <olist-enterprise-uuid>"
> ```
>
> "KPI engine — SQL-first reasoning theo anh chỉ đạo. Đây là deterministic compute: SQL → threshold → industry benchmark → RAG enrich → LLM chỉ render. LLM KHÔNG compute."
>
> "Em xin show CDFL plan-next-action — port từ luận văn nhị nguyên giao thoa của em, giải bài toán balance khai phá vs khai thác trong reasoning AI."
>
> ```powershell
> curl -X POST http://localhost:8093/cdfl/plan-next-action `
>   -H "X-Enterprise-ID: <uuid>" `
>   -d '{"current_state":"reviewing_q1_pipeline"}'
> ```
>
> "Trả về top 3 hành động chưa thử + giá trị thông tin (IG). Doanh nghiệp được gợi ý hành động novel — KHÔNG bị mắc kẹt làm lại điều đã làm."

### Phần 7 — Closing (1 phút)

> **Mở slide cuối — Net Operational Value (NOV).**
>
> "Ngôn ngữ manager — lời/lỗ tháng. Workflow tiết kiệm bao nhiêu nhân lực × bao nhiêu thời gian × bao nhiêu chi phí AI/infra. Phase 2 có A/B test 90 ngày để confirm workflow mới có thực sự tốt hơn."
>
> "Build Week scope: drag-drop workflow + tree storage + Bronze/Silver/Gold pipeline + KPI engine + CDFL reasoning. Phase 2: Temporal execution + Process Mining auto-discovery + Adoption Intelligence."
>
> "Em sẵn sàng cho câu hỏi."

---

## Câu hỏi anh có thể bị hỏi (chuẩn bị trước)

| Câu hỏi | Trả lời |
|---|---|
| "Workflow này có chạy được không?" | Build Week = static digital twin (file organizer). Phase 2 = Temporal execution engine với K-17 side_effect_class. |
| "Tại sao chọn medallion strict?" | Anh chốt 2026-05-15: mỗi lớp một việc, không chồng chéo. Bronze immutable, Silver typed, Gold aggregated. Nếu Gold đọc JSONB từ Bronze = Silver fail. |
| "AI có ảo giác KPI không?" | Không. KPI là SQL deterministic. LLM chỉ render câu chữ. Mig 049 có 30 KPI canonical formula + industry benchmark; LLM nhận structured result, không tự compute. |
| "Multi-tenancy?" | RLS K-1 (enterprise_id) + ABAC §16.4 (department_id). Mọi bảng dữ liệu có policy isolation + abac_dept_scope. Mig 047, 051, 053 đều áp. |
| "Olist là Brazil, customer VN khác chứ?" | Olist là demo dataset (99k khách, 100k đơn, 3095 seller). Khi onboard khách Việt thật, mapping CSV → silver_* thay đổi nhưng pipeline + workflow giống nhau. |
| "Drag-drop thật khi nào?" | Phase 2 với React Flow. Build Week ship vertical chain + chevron up/down. Trade-off: kéo thả mượt vs ship đúng deadline. |
| "Process Mining đâu?" | Skeleton endpoint có (Tuần 4 ngày 4). Auto-discovery hoàn chỉnh là Phase 2 (docx PART IV). |

---

## Backup plan nếu lỗi runtime

| Lỗi | Workaround live |
|---|---|
| Postgres không lên | Pre-record video phần 2-4 trên USB, switch sang play video |
| Seed thiếu file Olist | Show seed script `--dry-run` + giải thích shape |
| FE không build | `next build && next start` đã pre-build sẵn, fallback bằng port 3001 |
| API gateway 500 | Curl trực tiếp port 8093 (ai-orchestrator), bypass gateway — vẫn show được KPI engine |
| Câu hỏi khó về Phase 2 | "Anh nói đúng — đó là roadmap Phase 2. Build Week scope giới hạn để ship deadline. Em ghi note để follow-up sau demo." |

---

## Slide deck — 5 slide tối thiểu

1. **Slide 1 — Title + Vision**: "Kaori AI — Quyết định từ dữ liệu, không cần SQL"
2. **Slide 2 — 3-layer Medallion**: Bronze/Silver/Gold sơ đồ + đặc tính từng lớp
3. **Slide 3 — Workflow-first**: Drag-drop card → tree storage diagram
4. **Slide 4 — SQL-first reasoning**: SQL → threshold → benchmark → LLM render pipeline
5. **Slide 5 — NOV manager language**: doanh thu - chi phí = lời/lỗ tháng

**Optional slide 6** (nếu có thời gian): CDFL — port luận văn nhị nguyên giao thoa, balance explore vs exploit trong reasoning AI.

---

## Pre-demo dry-run schedule

| Ngày | Việc | Owner |
|---|---|---|
| 2026-07-03 | Dry-run 1 — toàn bộ flow, ghi note lỗi | Em |
| 2026-07-04 | Sửa lỗi từ dry-run 1, record backup video | Em |
| 2026-07-05 | Dry-run 2 — timing với đồng hồ bấm giờ; nhắm 9-10 phút | Em |
| 2026-07-06 | Buffer day — fix bất kỳ lỗi nào còn lại | Em |
| 2026-07-07 | Demo day morning prep | Em |
| 2026-07-08 | **Demo day** — sáng 9h | — |
