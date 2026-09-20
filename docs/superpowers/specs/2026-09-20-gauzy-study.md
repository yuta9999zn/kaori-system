# Nghiên cứu Ever Gauzy — lấy được gì, không lấy gì

> **Ngày:** 2026-09-20 · **Trạng thái:** STUDY (không phải cam kết ship)
> **Nguồn:** https://github.com/ever-co/ever-gauzy — AGPL-3.0, 7.791 sao,
> commit gần nhất 2026-09-20 (dự án sống, không phải kho chết).
> **Bối cảnh:** anh hỏi ngày 20/09 "nghiên cứu đây để triển khai thêm được ko".
> Kết luận ngắn: **đóng góp đúng 3 thứ, không đổi kế hoạch GĐ2.**

---

## 1. Gauzy là gì

ERP + CRM + HRM + ATS + Project Management mã nguồn mở, định vị cho
"collaborative / on-demand / sharing economy".

| Mặt | Gauzy |
|---|---|
| Stack | NestJS + TypeORM/MikroORM · Angular (+ `ui-react` mới) · Nx/Lerna monorepo · TypeScript |
| DB | PostgreSQL (khuyến nghị prod) · MySQL · SQLite (demo) |
| Hạ tầng | Docker/K8s · Redis · OpenSearch · MinIO · **Cube** · Zipkin |
| Kiến trúc | Headless API + FE tách rời; 24 package lõi; **80+ plugin**; desktop timer (Win/Mac/Linux) |
| Nghiệp vụ | Chấm công/activity tracking · nhân sự · tuyển dụng · khách hàng/lead · dự án/task · OKR-KPI · sales pipeline · hoá đơn/estimate/thanh toán · thu chi · nghỉ phép · kho/thiết bị · help center |

**Quan hệ với Kaori:** Gauzy là **hệ thống ghi nhận giao dịch** (system of
record). Kaori là **tầng phân tích nằm trên** dữ liệu kinh doanh. Gauzy sinh
ra đúng loại dữ liệu Kaori muốn ăn ⇒ quan hệ là **nguồn dữ liệu**, không phải
đối thủ, càng không phải kho tính năng để bê về.

---

## 2. Rào cản pháp lý — đọc trước khi mơ

**AGPL-3.0** (xác nhận qua GitHub API `license.spdx_id = "AGPL-3.0"`).

| Hành vi | Được? | Vì sao |
|---|---|---|
| Chép file / vendor package của Gauzy vào Kaori | ❌ **KHÔNG** | Kéo toàn bộ server-side Kaori thành AGPL → phải công bố mã nguồn cho mọi người dùng qua mạng (AGPL §13). Chết SaaS thương mại. |
| "Phỏng theo file X" rồi sửa | ❌ **KHÔNG** | Vẫn là tác phẩm phái sinh. |
| Đọc lấy **ý tưởng kiến trúc**, tự viết lại | ✅ Được | Ý tưởng/pattern không có bản quyền. **Đây là con đường duy nhất cho mục 3.** |
| Chạy Gauzy **nguyên bản** như tiến trình riêng, nói chuyện qua REST API | 🟡 Nhiều khả năng được | Lập luận "chương trình riêng biệt" nói chung được chấp nhận, nhưng **không zero-risk**. Ever Co có bán commercial license cho đúng tình huống này — nếu đi hướng này phải hỏi luật sư, không tự quyết. |
| Chạy Gauzy demo local, dùng **dữ liệu nó sinh ra** để thử pipeline | ✅ Được | Chạy phần mềm AGPL nguyên bản; dữ liệu output không dính copyleft. |

**Quy tắc cho mọi PR sau này:** không có dòng code nào của Gauzy trong repo
Kaori, không có comment "adapted from gauzy". Nếu một pattern đến từ đây thì
ghi nguồn trong **spec** (file này), không ghi trong code.

---

## 3. Ba thứ đáng lấy

### 3.1 `AiProviderRegistry` — xác nhận L1/L2 đúng hướng ✅ LÀM NGAY

Gauzy tách mỗi nhà cung cấp AI thành **một plugin tự đăng ký lúc bootstrap**
(`ai-provider-openai`, `-anthropic`, `-mistral`, `-localai`, `-openrouter`,
`-gemini`, `-groq`, `-grok`, `-deepgram`, `-elevenlabs`, `-whisper-cpp`…),
đăng ký vào `AiProviderRegistry`; model tạo lazy; và —
**"tenant credentials override environment variables"**.

Đó **đúng y** thứ tự spec L1 của mình đã chốt 03/09
(`khoá tenant → khoá platform ENV → downgrade Qwen`). Không cần đổi gì.
Giá trị của lần soi này là **xác nhận** chứ không phải phát hiện.

**Cái spec mình CHƯA có mà nên bổ sung ngay:** Gauzy cho mỗi provider một
**`OPENAI_BASE_URL`** cấu hình được. Kaori nên có `base_url` per-provider
(cột trong `llm_providers`, override được ở `tenant_llm_api_keys`) để tenant
trỏ sang **Azure OpenAI · OpenRouter · vLLM/LiteLLM riêng của họ** mà không
cần adapter mới.

- Chi phí **bây giờ** (đang viết mig 148/149): gần bằng 0.
- Chi phí **sau khi ship**: một migration + sửa adapter + sửa màn `/settings/ai`.
- ⇒ **Chèn vào PR 1 (BYOK).** Đây là hành động cụ thể duy nhất của file này
  vào GĐ2.

Ghi chú phân biệt: Kaori **không** đi theo mô hình "mỗi provider một package".
`PROVIDER_ADAPTERS` dict trong `providers.py` (spec L2) đủ cho 3 provider và
hợp với nguyên tắc "không service mới". Mô hình plugin chỉ đáng khi có >10
provider và bên thứ ba viết provider — chưa phải bài toán của mình.

### 3.2 MCP server — mở hướng DA/DS 🔵 GĐ3, cần anh quyết

Gauzy đã ship `packages/mcp-server`: **323 tool / 22 nhóm** phủ gần hết
nghiệp vụ, để trợ lý AI của khách gọi vào hệ thống của họ.

Với **phương án A** (tầng chuyên gia DA/DS trên cùng sản phẩm) đây là đòn
mạnh: analyst hỏi Kaori **từ Claude Desktop / Cursor / agent của chính họ** —
"churn tháng này thế nào", "tải Silver của run X" — thay vì phải vào UI Kaori.
Đúng tinh thần "người vận hành là DA/DS" của Q1.

Kaori đã có nền: **K-15** (MCP tool call phải authz theo tenant + audit mọi
call) và **K-16** (tool không bao giờ nhận `tenant_id` từ argument, chỉ JWT
qua `ToolContext`).

⚠️ **Không bắt chước phần auth của họ.** README Gauzy mô tả auth per-user
login/token + auto-login qua env, và **không nói rõ cơ chế cô lập tenant**.
Kaori bắt buộc K-15/K-16: tenant chỉ đến từ JWT, mọi tool call ghi audit.

Quy mô: một epic riêng. Không nhét vào GĐ2.

### 3.3 Khung integration — chỗ hở lớn nhất của Kaori 🔵 GĐ3, cần anh quyết

**Phát hiện khi rà repo ngày 20/09:** `services/data-pipeline/ingestion/connectors/`
có 8 thư mục, **7 là vỏ rỗng**:

| Connector | Dòng | `NotImplementedError` |
|---|---|---|
| `generic_webhook` | 220 | 0 ← cái duy nhất có thân |
| `gmail_outlook` | 307 | 2 |
| `calendar_metadata` | 287 | 1 |
| `excel_filesystem` | 259 | 1 |
| `microsoft_sharepoint` | 137 | 1 |
| `slack_teams` | 130 | 1 |
| `zalo_metadata` | 61 | 1 |
| `postgres_cdc` | 44 | 2 |

`ingestion/base.py` tự nói ra điều này: *"contract surface only. Concrete
connectors raise NotImplementedError until Sprint P1-S7"* — P1-S7 đã trôi qua
từ lâu. **Đường nạp dữ liệu thật duy nhất hôm nay là upload file.**

Danh sách connector của Gauzy (GitHub · Jira · Hubstaff · Upwork · Wakatime ·
Plane · Zapier · Make.com · ActivePieces) cho thấy hình hài một framework
**chạy được**, và các mảnh đó Kaori đều thiếu:

1. Lưu credential OAuth **per-tenant** (Kaori có `tenant_llm_api_keys` cho LLM,
   chưa có cho nguồn dữ liệu).
2. **Cursor sync tăng dần** (lần trước đồng bộ tới đâu).
3. Bảng **ánh xạ entity** nguồn ↔ entity Kaori.
4. **Job đồng bộ có retry** + trạng thái hiển thị cho khách.

**Khuyến nghị dứt khoát: đừng thêm stub thứ 9.** Kaori đã tuyên bố
`Connector` ABC từ Phase 1 rồi bỏ trống 7 cái — thêm nữa là lặp lại đúng lỗi.
Đường đúng: `tenant_integrations` + **một** worker sync thật, rồi **một**
connector chạy trọn đời (tạo → OAuth → sync → Bronze → pipeline).

Ứng viên đầu tiên cho SME Việt, theo thứ tự:
**Google Sheets** (rẻ nhất, khách nào cũng có) → MISA · KiotViet · Sapo ·
Nhanh.vn (đúng thị trường) — **không phải** Upwork/Hubstaff/Jira như Gauzy.

Ghi chú chiến lược: thay vì tự viết 20 connector, publish Kaori thành app trên
**Zapier / Make.com** để khách tự đẩy dữ liệu vào — Gauzy làm đúng vậy. Ít
công, phủ rộng. Xét ở GĐ3 cùng mục này.

---

## 4. Dùng được ngay, rủi ro pháp lý bằng 0 — Gauzy làm dữ liệu thử

Kaori hiện thử bằng: **Online Retail II** (Kaggle, 1,07 tr dòng, **một bảng
phẳng**) và dữ liệu Đồng Xanh. Cả hai đều không bắt được lỗi **phân tích chéo
bảng**.

Dựng demo Gauzy local (`docker compose`, có sẵn seed) → dump Postgres của nó ⇒
có ngay bộ dữ liệu SME **nhiều bảng có quan hệ thật**: khách hàng · đơn hàng ·
hoá đơn · nhân viên · dự án · chi phí · thời gian làm việc.

Giá trị cho Kaori:
- Thử Silver/Gold trên schema nhiều bảng (hiện chỉ từng thử một bảng).
- Ép lộ lỗi nhóm #8 GĐ2 (`num_cols[0]`, `detected_purpose` NULL, scorecard
  hardcode VND) trên dữ liệu không phải bán lẻ.
- Có bộ dữ liệu **lặp lại được** cho test hồi quy, không phụ thuộc file khách.

Xếp: **cuối GĐ2**, khi làm W5 (chunked cleaning) và nhóm lỗi #8.

---

## 5. Thứ KHÔNG lấy — và vì sao

| Không lấy | Lý do |
|---|---|
| Toàn bộ module ERP (chấm công · payroll · ATS · hoá đơn · kho · nghỉ phép · OKR) | Khảo sát 03/09 kết luận vấn đề **số một** của Kaori là *ba lõi chồng nhau, nav 25 nhóm, khách mở lên không biết phần mềm để làm gì*. Thêm module ERP lúc này = **lõi thứ tư**. Nước đi tệ nhất có thể. Ngược hẳn mục 10 GĐ2 ("thu gọn nav quanh 3 việc"). |
| Desktop timer / activity tracking / camshot · soundshot | Chụp màn hình + ghi âm nhân viên đi **ngược hẳn** định vị "AI trung thực, dữ liệu ở lại máy" và tinh thần K-4/K-5. Bán được cho outsourcing, không bán được cho SME Việt bằng thông điệp hiện tại. |
| Mô hình plugin 80+ package | Chi phí monorepo (Nx/Lerna) không đáng khi Kaori có 6 service và một đội. Xem 3.1. |
| **Cube** (semantic layer) | *Hay* cho Analyst Workbench — định nghĩa metric một lần, truy vấn nhiều đường; Gold hiện là Postgres MV + view. Nhưng spec 03/09 đã chốt **"không service mới"**. Để dành GĐ3, ghi vào đây để không quên. |
| Angular / `ui-react` | Kaori là Next.js 16. Không bàn. |

---

## 6. Kết luận — tác động lên kế hoạch

**Không đổi hướng.** Hàng đợi GĐ2 giữ nguyên. Gauzy chèn đúng 3 điểm:

| # | Việc | Khi nào | Quy mô |
|---|---|---|---|
| 1 | `base_url` per-provider vào `llm_providers` / mig 149 | **PR 1 (BYOK) — ngay** | vài dòng |
| 2 | Dựng Gauzy demo lấy bộ dữ liệu nhiều bảng để thử pipeline | cuối GĐ2 (cùng W5 + nhóm lỗi #8) | nửa ngày |
| 3 | MCP server cho Kaori · khung integration + 1 connector thật | **GĐ3, cần anh quyết** | mỗi cái 1 epic |

Mục 3 **không** nhét vào GĐ2 được, và cũng không nên — GĐ2 là production hoá
(Vault · deploy · backup · GPU · lịch báo cáo · onboarding), không phải mở
mặt trận mới.

---

## 7. Tham chiếu

- Repo: `ever-co/ever-gauzy` (AGPL-3.0) · demo `demo.gauzy.co`
- Spec đang thực thi: `docs/superpowers/specs/2026-09-03-analyst-workbench-multi-llm-design.md`
- Khảo sát hiện trạng: `docs/PHASE_JOURNAL.md` — entry GĐ1f + khảo sát 03/09
- Invariant liên quan: K-4 (consent external) · K-15/K-16 (MCP + tool tenant) ·
  K-18 (Vault) · K-20 (pin model)
