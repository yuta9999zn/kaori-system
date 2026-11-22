---
code: FDD-AI
title: "Thiết kế chức năng: Trợ lý AI và cửa LLM"
doc_type: fdd
version: 0.2.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/fdd.md + docs/source/data/modules/AI.json
hash: sha256:4cefd2600af8ffa6ded46328d36274c39a08468c1b87bf83f5f511ad6d641701
---

# Thiết kế chức năng: Trợ lý AI và cửa LLM

| Mục | Nội dung |
|---|---|
| Phân hệ | Trợ lý AI và cửa LLM (AI) · AI Assistant and LLM Gateway |
| Tài liệu liên quan | [BRD](BRD.md) · [PRINCIPLES](PRINCIPLES.md) · [PRD-AI](PRD-AI.md) · [SRD-AI](SRD-AI.md) · [ENT-AI](ENT-AI.md) · [API-AI](API-AI.md) · [TC-AI](TC-AI.md) |

## 1. Mục đích và phạm vi

Phân hệ gom mọi lời gọi mô hình ngôn ngữ về một cửa duy nhất (llm-gateway) và cung cấp trợ lý hội thoại, kho tri thức, RAG và bộ nhớ cho các phân hệ khác dùng chung. Mặc định mọi suy luận chạy bằng Qwen tại chỗ; vendor bên ngoài chỉ chạy khi doanh nghiệp đồng ý và lời gọi tự yêu cầu.

Doanh nghiệp đưa dữ liệu kinh doanh vào hệ thống nên cần biết chắc dữ liệu đó được mô hình nào xử lý và có rời khỏi máy chủ hay không. Phân hệ đặt một điểm kiểm soát duy nhất cho định tuyến model, che PII, hạn mức token, ngân sách và ghi vết, để các phân hệ khác không tự gọi SDK của vendor. Trợ lý hội thoại và kho tri thức cho người dùng không chuyên hỏi số liệu bằng tiếng Việt và nhận câu trả lời có nguồn. Cổng độ phủ tri thức buộc AI từ chối khi thiếu căn cứ thay vì tự suy diễn. Màn Cài đặt AI cho MANAGER tự chọn động cơ, nhập khoá riêng và xem model thật đã chạy.

**Trong phạm vi**

- Cửa LLM: POST /v1/infer, /v1/embed, /v1/ocr của llm-gateway
- Định tuyến model theo task, sở thích động cơ của tenant và consent gửi ra ngoài
- Che PII trước khi gọi vendor; hạn mức token; trần ngân sách vendor; ghi vết ai_decision_audit
- Kiểm tra đầu ra theo JSON Schema kèm một vòng sửa
- Công bố nội dung do AI tạo (disclosure) và ghim phiên bản model
- Trợ lý hội thoại streaming (SSE) có gọi tool, phạm vi doanh nghiệp và phạm vi nền tảng
- Kho tri thức 4 tầng (knowledge_documents) và cổng độ phủ tri thức
- RAG ba engine (pgvector, pageindex, docsage) qua POST /rag/answer
- Bộ nhớ 4 tầng có điểm tin cậy suy giảm theo thời gian
- Màn Cài đặt AI (động cơ, BYOK, ngân sách, chạy thử) và màn cấu hình tham số AI cấp nền tảng
- Ghi kết quả phân tích số vào kho tri thức tầng 4 của tenant

**Ngoài phạm vi**

- Mô hình thị giác và embedding của vendor bên ngoài (OCR và embedding chỉ chạy local; mở ra vendor cần ADR riêng)
- Semantic cache cho lời gọi LLM (cache_hit luôn False, ghi chú TODO trong services/llm-gateway/router.py)
- Tự lưu trữ và huấn luyện model riêng (Phase 3)
- Phân loại rủi ro, model card và sổ sự cố theo EU AI Act (thuộc phân hệ tuân thủ)
- Bật/tắt consent gửi dữ liệu ra ngoài (nằm ở màn Cài đặt chung, không phải màn Cài đặt AI)
- Guardrails chặn prompt trong đường suy luận: bộ luật có endpoint riêng nhưng chưa được gọi từ /v1/infer
## 2. Quy trình nghiệp vụ

| # | Tác nhân | Bước | Tham chiếu |
|---|---|---|---|
| 1 | Người dùng | MANAGER mở Cài đặt AI, xem động cơ đang dùng, khoá đã nhập và chi tiêu tháng này | `/p2/settings/ai` |
| 2 | Người dùng | MANAGER chọn động cơ (Qwen tại chỗ, Claude hoặc ChatGPT), nhập khoá vendor và lưu | UC-AI-02 |
| 3 | Hệ thống | Lưu sở thích vào tenant_ai_preferences, mã hoá khoá bằng khoá field của tenant, ghi decision_audit_log | UC-AI-02 |
| 4 | Người dùng | Người dùng đặt câu hỏi cho trợ lý ở cột Trợ lý Kaori | UC-AI-01 |
| 5 | Hệ thống | Orchestrator đọc consent của tenant, gửi yêu cầu sang llm-gateway kèm task và danh sách tool | UC-AI-06 |
| 6 | Hệ thống | llm-gateway chọn model, kiểm tra ngân sách và khoá, che PII nếu ra vendor, trừ hạn mức rồi gọi model | UC-AI-06 |
| 7 | AI | Model trả lời hoặc yêu cầu gọi tool; trợ lý chạy tool theo JWT của người dùng và đưa kết quả lại cho model | UC-AI-01 |
| 8 | Hệ thống | Ghi ai_decision_audit, gắn disclosure vào kết quả và trả câu trả lời theo dòng SSE | UC-AI-01 |
| 9 | Người dùng | Người dùng bổ sung tri thức riêng để các câu hỏi sau có căn cứ | `/p2/insights/knowledge-base` |

```mermaid
flowchart TB
    s1["1. Người dùng: MANAGER mở Cài đặt AI, xem động cơ đang dùng, khoá đã nhập"]
    s2["2. Người dùng: MANAGER chọn động cơ  Qwen tại chỗ, Claude hoặc ChatGPT , "]
    s3["3. Hệ thống: Lưu sở thích vào tenant_ai_preferences, mã hoá khoá bằng kho"]
    s4["4. Người dùng: Người dùng đặt câu hỏi cho trợ lý ở cột Trợ lý Kaori"]
    s5["5. Hệ thống: Orchestrator đọc consent của tenant, gửi yêu cầu sang llm-ga"]
    s6["6. Hệ thống: llm-gateway chọn model, kiểm tra ngân sách và khoá, che PII "]
    s7["7. AI: Model trả lời hoặc yêu cầu gọi tool  trợ lý chạy tool theo JWT của"]
    s8["8. Hệ thống: Ghi ai_decision_audit, gắn disclosure vào kết quả và trả câu"]
    s9["9. Người dùng: Người dùng bổ sung tri thức riêng để các câu hỏi sau có că"]
    s1 --> s2
    s2 --> s3
    s3 --> s4
    s4 --> s5
    s5 --> s6
    s6 --> s7
    s7 --> s8
    s8 --> s9
```
## 3. Vai trò và quyền

| Vai trò | Làm được gì trong phân hệ |
|---|---|
| `MANAGER` | Chọn động cơ AI, nhập và xoá khoá vendor, đặt ngân sách tháng, chạy thử một câu; hỏi trợ lý; thêm tri thức riêng của doanh nghiệp |
| `OPERATOR` | Hỏi trợ lý, tra cứu và thêm tri thức riêng; xem màn Cài đặt AI và chạy thử nhưng không đổi được cấu hình |
| `ANALYST` | Hỏi trợ lý, tra cứu kho tri thức; API thêm tri thức hiện không kiểm tra vai trò nên cũng thêm được |
| `VIEWER` | Hỏi trợ lý, tra cứu kho tri thức; API thêm tri thức hiện không kiểm tra vai trò nên cũng thêm được |
| `SUPER_ADMIN` | Chỉnh tham số AI cấp nền tảng tại /platform/llm-config; gọi trợ lý phạm vi nền tảng qua API |
| `ADMIN` | Chỉnh tham số AI cấp nền tảng; gọi trợ lý phạm vi nền tảng qua API |
| `SUPPORT` | Gọi trợ lý phạm vi nền tảng qua API |
| `Hệ thống` | Các service nội bộ gọi suy luận, embedding và OCR qua llm-gateway |
## 4. Phân rã chức năng

Cột "Hiện trạng" phản ánh mã nguồn của hệ thống hiện tại, là điểm xuất phát của bản xây lại ([REBUILD-RUST](REBUILD-RUST.md)).

| Mã | Tính năng | Yêu cầu | Ưu tiên | Hiện trạng | Nguồn |
|---|---|---|---|---|---|
| FR-AI-001 | **Một cửa cho mọi lời gọi LLM** | Hệ thống phải gửi mọi lời gọi mô hình ngôn ngữ từ ai-orchestrator qua llm-gateway (POST /v1/infer), không gọi trực tiếp SDK của vendor. | Must | Đã có | `services/ai-orchestrator/engine/llm_router.py` |
| FR-AI-002 | **Mặc định chạy Qwen tại chỗ** | Hệ thống phải dùng model nội bộ theo biến OLLAMA_MODEL (mặc định qwen2.5:14b) khi task không có rule định tuyến hoặc tenant không có sở thích động cơ. | Must | Đã có | `services/llm-gateway/routing.py` |
| FR-AI-003 | **Vendor ngoài chỉ khi có đồng ý** | Hệ thống phải chỉ chuyển cờ consent_external sang gateway khi tenant_settings.consent_external_ai của tenant đang bật, và gateway phải hạ model external về model nội bộ khi cờ này là False. | Must | Đã có | `services/ai-orchestrator/engine/llm_router.py` |
| FR-AI-004 | **Che PII trước khi gọi vendor** | Hệ thống phải thay email, số điện thoại Việt Nam và dãy 9–12 chữ số bằng nhãn [email], [phone], [id_number] trong prompt và trong tin nhắn vai user/system trước khi gửi ra vendor; hiện chưa che tên người và chưa khôi phục giá trị gốc trong câu trả lời. | Must | Một phần | `services/llm-gateway/pii.py` |
| FR-AI-005 | **Hạn mức token theo tenant** | Hệ thống phải trừ hạn mức llm_tokens_external hoặc llm_tokens_local trước khi gọi model và trả 429 khi vượt hạn mức; lỗi hạ tầng của bảng hạn mức không được chặn lời gọi. | Must | Đã có | `services/llm-gateway/tenant_quotas.py` |
| FR-AI-006 | **Trần chi tiêu vendor theo tenant** | Hệ thống phải chuyển lời gọi external sang model nội bộ, không trả lỗi, khi tổng cost_cents của các lời gọi external trong ai_decision_audit đạt trần llm_budget_cents_external của tenant. | Should | Đã có | `services/llm-gateway/external_budget.py` |
| FR-AI-007 | **Kiểm tra đầu ra theo schema** | Hệ thống phải kiểm tra kết quả theo output_schema khi caller truyền vào, thử sửa đúng một vòng khi sai, và trả 502 nếu vòng sửa vẫn sai. | Should | Đã có | `services/llm-gateway/output_validator.py` |
| FR-AI-008 | **Công bố nội dung do AI tạo** | Hệ thống phải gắn vào mỗi kết quả suy luận một khối disclosure gồm generated_by_ai, model đã chạy, nơi chạy (internal/external) và câu thông báo tiếng Việt, tiếng Anh. | Must | Đã có | `services/llm-gateway/models.py` |
| FR-AI-009 | **Ghim phiên bản model** | Hệ thống phải nhận cặp pinned_model và pinned_version cùng nhau (thiếu một trong hai trả 422) và ưu tiên model ghim hơn định tuyến theo task; hiện chỉ trace distiller truyền cặp này, các node AI của workflow chưa truyền. | Should | Một phần | `services/llm-gateway/router.py` |
| FR-AI-010 | **Ghi vết mỗi lời gọi AI** | Hệ thống phải ghi một dòng ai_decision_audit cho mỗi lời gọi suy luận, embedding và OCR, gồm phiên bản model, nhà cung cấp, consent, cờ đã che PII, độ trễ và chi phí. | Must | Đã có | `services/llm-gateway/ai_governance.py` |
| FR-AI-011 | **Tự hạ về Qwen khi vendor lỗi** | Hệ thống phải gọi lại bằng model nội bộ khi vendor trả lỗi, thiếu khoá hoặc cầu dao đang mở, và phải ghi đúng model cùng nơi chạy thực tế vào kết quả, audit và disclosure. | Should | Đã có | `services/llm-gateway/router.py` |
| FR-AI-012 | **Embedding và OCR chỉ chạy tại chỗ** | Hệ thống phải chạy /v1/embed bằng BGE-M3 và /v1/ocr bằng model thị giác nội bộ, không có tham số nào cho phép gửi văn bản hay ảnh ra vendor. | Must | Đã có | `services/llm-gateway/router.py` |
| FR-AI-013 | **Chọn động cơ AI theo doanh nghiệp** | Hệ thống phải cho MANAGER chọn động cơ local, anthropic hoặc openai, chọn model riêng cho phân tích, hội thoại và tài liệu, và chỉ nhận model có trong llm_models đúng nhà cung cấp. | Should | Đã có | `PUT /ai-preferences` |
| FR-AI-014 | **Tự đưa khoá vendor (BYOK)** | Hệ thống phải lưu khoá API của vendor do MANAGER nhập ở dạng mã hoá bằng khoá field của tenant, cho phép khai endpoint riêng, và chỉ trả về 4 ký tự cuối của khoá. | Should | Đã có | `POST /ai-preferences/keys/{provider_key}` |
| FR-AI-015 | **Chạy thử để biết model thật** | Hệ thống phải cho người dùng chạy thử một câu và trả về model đã chạy, nơi chạy, độ trễ và disclosure của chính lần gọi đó. | Could | Đã có | `POST /ai-preferences/test` |
| FR-AI-016 | **Ngân sách tháng cho vendor** | Hệ thống phải lưu ngân sách tháng (monthly_budget_cents) và hiển thị cạnh chi tiêu tháng này; giá trị này hiện chưa được gateway dùng để chặn hay hạ lời gọi. | Should | Một phần | `services/ai-orchestrator/routers/ai_preferences.py` |
| FR-AI-017 | **Trợ lý hội thoại trả lời theo dòng** | Hệ thống phải nhận câu hỏi của người dùng doanh nghiệp và trả câu trả lời dạng text/event-stream gồm các sự kiện thinking, tool_call, tool_result, message, error, done. | Must | Đã có | `POST /chat/enterprise/stream` |
| FR-AI-018 | **Gọi tool có kiểm soát** | Hệ thống phải chạy tool của trợ lý qua một registry: lấy tenant và người dùng từ header do gateway gắn, từ chối tham số chứa định danh tenant, kiểm tra phạm vi và ghi decision_audit_log cho mỗi lần gọi. | Must | Đã có | `services/ai-orchestrator/chat/registry.py` |
| FR-AI-019 | **Trợ lý tự giới thiệu là AI** | Hệ thống phải phát sự kiện SSE loại disclosure ở đầu mỗi lượt hội thoại; phía giao diện hook useChatStream chưa xử lý loại sự kiện này nên thông báo chưa hiển thị. | Must | Một phần | `services/ai-orchestrator/chat/agent.py` |
| FR-AI-020 | **Trợ lý cho nhân viên nền tảng** | Hệ thống phải cung cấp trợ lý phạm vi nền tảng chỉ cho vai trò SUPER_ADMIN, ADMIN, SUPPORT với ba tool tổng hợp nền tảng; hiện chưa có giao diện nào gọi endpoint này. | Could | Một phần | `POST /chat/platform/stream` |
| FR-AI-021 | **Kho tri thức bốn tầng** | Hệ thống phải cho tenant thêm tri thức riêng (tầng 4), liệt kê và tìm kiếm ngữ nghĩa trên tri thức toàn cục (tầng 1–3) cùng tri thức riêng của tenant. | Should | Đã có | `POST /knowledge-base/documents` |
| FR-AI-022 | **Cổng độ phủ tri thức** | Hệ thống phải tính độ phủ của tri thức nền (tầng 1 và 2) cho một câu hỏi và trả về một trong ba mức: đủ để khái quát, khái quát thận trọng, hoặc chưa đủ và không khái quát. | Must | Đã có | `services/ai-orchestrator/reasoning/knowledge/grounding.py` |
| FR-AI-023 | **Hỏi đáp RAG kèm trích dẫn** | Hệ thống phải trả lời câu hỏi tự nhiên kèm danh sách trích dẫn, hỏi lại khi câu hỏi thiếu mốc thời gian, và trả 503 khi engine được chọn không sẵn sàng; chưa có màn /p2 nào gọi endpoint này. | Should | Một phần | `POST /rag/answer` |
| FR-AI-024 | **Bộ nhớ có điểm tin cậy suy giảm** | Hệ thống phải tính điểm tin cậy của mỗi bản ghi bộ nhớ bằng confidence nhân 0,5 mũ (tuổi/chu kỳ bán rã theo loại) và xếp mức fresh, aging, stale; tác vụ gộp và thăng hạng định kỳ chỉ chạy khi bật Temporal worker. | Should | Một phần | `services/ai-orchestrator/reasoning/memory/types.py` |
| FR-AI-025 | **Tham số AI cấp nền tảng** | Hệ thống phải cho SUPER_ADMIN hoặc ADMIN xem và sửa từng tham số trong platform_ai_config, kiểm tra giá trị theo kiểu và khoảng min/max khai trong chính dòng đó. | Should | Đã có | `PATCH /platform/llm/config/{config_key}` |
## 5. Quy tắc nghiệp vụ

| Mã | Quy tắc | Nguồn |
|---|---|---|
| RULE-AI-01 | Không có consent_external thì mọi model external đều bị hạ về model nội bộ, ở cả ba nhánh: model_hint, sở thích của tenant và bảng llm_task_routing. | `services/llm-gateway/routing.py` |
| RULE-AI-02 | Task có tên bắt đầu bằng chat. chỉ được ra vendor khi tenant bật riêng allow_chat_external. | `services/llm-gateway/routing.py` |
| RULE-AI-03 | Sở thích động cơ của tenant do gateway tự đọc từ bảng tenant_ai_preferences; không nhận từ body của request. Tenant chưa có dòng nào thì chạy local. | `services/llm-gateway/preferences.py` |
| RULE-AI-04 | Tenant chọn nhà cung cấp nhưng không chọn model thì gateway dùng fallback_model_id của task nếu cùng nhà cung cấp, nếu không thì dùng model đang active rẻ nhất của nhà cung cấp đó. | `services/llm-gateway/routing.py` |
| RULE-AI-05 | Thứ tự lấy khoá vendor: khoá của tenant trước, khoá nền tảng sau và chỉ khi được phép (tắt ở production). Không có khoá thì hạ về Qwen, không trả lỗi 500. | `services/llm-gateway/tenant_keys.py` |
| RULE-AI-06 | Tool của trợ lý không nhận enterprise_id, tenant_id, workspace_id, user_id, actor_id, admin_id từ tham số do model sinh ra; có một trong các khoá này thì lần gọi bị từ chối. | `services/ai-orchestrator/chat/registry.py` |
| RULE-AI-07 | Mỗi lượt hội thoại chạy tối đa 3 vòng gọi tool, mỗi vòng tối đa 4 lần gọi tool. | `services/ai-orchestrator/chat/agent.py` |
| RULE-AI-08 | Tenant chỉ ghi được tri thức tầng 4 của chính mình; tri thức tầng 1–3 do nền tảng seed và tenant chỉ đọc. | `services/ai-orchestrator/routers/knowledge_base.py` |
| RULE-AI-09 | Độ phủ tri thức chỉ tính tài liệu tầng 1 và 2. Độ phủ từ 0,60 trở lên thì khái quát; từ 0,30 đến dưới 0,60 thì khái quát thận trọng; dưới 0,30 thì không khái quát. Hai ngưỡng chỉnh được bằng KAORI_KB_GEN_MIN và KAORI_KB_GEN_CAUTION. | `services/ai-orchestrator/reasoning/knowledge/grounding.py` |
| RULE-AI-10 | Chu kỳ bán rã mặc định của bộ nhớ: SEMANTIC và PROCEDURAL 365 ngày, DECISION và OPERATIONAL 60 ngày, EPISODIC 30 ngày. Điểm từ 0,66 là fresh, từ 0,33 là aging, thấp hơn là stale. | `services/ai-orchestrator/reasoning/memory/types.py` |
## 6. Dữ liệu

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `knowledge_documents` | 22 | Có | document_id | `enterprises` |
| `memory_l3` | 18 | Có | record_id | `enterprises` |
| `llm_providers` | 12 | Không | provider_id | — |
| `llm_models` | 8 | Không | model_id | — |
| `llm_task_routing` | 7 | Không | task_type | `llm_models` |
| `llm_token_usage_daily` | 11 | Không | enterprise_id, provider_id, period_day | `enterprises`, `llm_providers` |
| `llm_upgrade_tests` | 16 | Không | test_id | `enterprises`, `llm_providers` |
| `tenant_ai_preferences` | 9 | Có | enterprise_id | `enterprises` |
| `tenant_llm_api_keys` | 10 | Có | key_id | `enterprises`, `llm_providers` |
| `platform_ai_config` | 9 | Không | config_key | — |
| `ai_decision_audit` | 26 | Có | audit_id | `enterprises` |
| `guardrail_violations` | 12 | Không | violation_id, created_at | — |
| `bronze_file_embeddings` | 5 | Có | file_id | `bronze_files` |
| `pageindex_trees` | 14 | Có | id | — |
| `docsage_schemas` | 9 | Có | schema_id | `enterprises` |
| `docsage_extractions` | 9 | Có | extraction_id | `docsage_schemas`, `enterprises` |
```mermaid
erDiagram
    enterprises ||--o{ ai_decision_audit : ""
    bronze_files ||--o{ bronze_file_embeddings : ""
    docsage_schemas ||--o{ docsage_extractions : ""
    enterprises ||--o{ docsage_extractions : ""
    enterprises ||--o{ docsage_schemas : ""
    enterprises ||--o{ knowledge_documents : ""
    llm_models ||--o{ llm_task_routing : ""
    enterprises ||--o{ llm_token_usage_daily : ""
    llm_providers ||--o{ llm_token_usage_daily : ""
    enterprises ||--o{ llm_upgrade_tests : ""
    llm_providers ||--o{ llm_upgrade_tests : ""
    enterprises ||--o{ memory_l3 : ""
    enterprises ||--o{ tenant_ai_preferences : ""
    enterprises ||--o{ tenant_llm_api_keys : ""
    llm_providers ||--o{ tenant_llm_api_keys : ""
```
Chi tiết từng cột: [ENT-AI](ENT-AI.md).

## 7. Use case

| Mã | Use case | Tác nhân | Mục tiêu | Yêu cầu |
|---|---|---|---|---|
| UC-AI-01 | Hỏi trợ lý Kaori | MANAGER, OPERATOR, ANALYST, VIEWER | Nhận câu trả lời bằng tiếng Việt dựa trên số liệu thật của doanh nghiệp. | FR-AI-017, FR-AI-018, FR-AI-019, FR-AI-001 |
| UC-AI-02 | Chọn động cơ AI và nhập khoá vendor | MANAGER | Quyết định doanh nghiệp dùng Qwen tại chỗ hay vendor bên ngoài, bằng khoá của chính mình. | FR-AI-013, FR-AI-014, FR-AI-016, FR-AI-003 |
| UC-AI-03 | Chạy thử một câu | MANAGER, OPERATOR, ANALYST, VIEWER | Biết chắc câu hỏi của mình đang được model nào xử lý và ở đâu. | FR-AI-015, FR-AI-008, FR-AI-011 |
| UC-AI-04 | Thêm tri thức riêng của doanh nghiệp | MANAGER, OPERATOR, ANALYST, VIEWER | Đưa quy trình, mục tiêu, quy định nội bộ vào kho để AI có căn cứ khi trả lời. | FR-AI-021, FR-AI-012 |
| UC-AI-05 | Tra cứu kho tri thức | MANAGER, OPERATOR, ANALYST, VIEWER | Tìm tri thức liên quan tới một câu hỏi theo ngữ nghĩa. | FR-AI-021 |
| UC-AI-06 | Gọi suy luận qua cửa LLM | Hệ thống | Một service nội bộ nhận kết quả suy luận đã qua đủ các bước kiểm soát. | FR-AI-001, FR-AI-002, FR-AI-003, FR-AI-004, FR-AI-005, FR-AI-006, FR-AI-007, FR-AI-008, FR-AI-009, FR-AI-010, FR-AI-011 |
| UC-AI-07 | Chỉnh tham số AI cấp nền tảng | SUPER_ADMIN, ADMIN | Điều chỉnh các ngưỡng vận hành AI mà không phải triển khai lại. | FR-AI-025 |
| UC-AI-08 | Hỏi đáp trên tài liệu qua RAG | Hệ thống | Nhận câu trả lời có trích dẫn từ kho dữ liệu của tenant. | FR-AI-023, FR-AI-022 |
Luồng chi tiết của từng use case: [PRD-AI](PRD-AI.md).

## 8. Bản đồ màn hình

```mermaid
flowchart LR
    n0["Bảng điều khiển — cột Trợ lý Kaori"]
    n1["Knowledge Base (kho tri thức)"]
    n2["Cài đặt AI"]
    n3["Cấu hình tham số AI"]
```
| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-AI-1 | `/p2/settings/ai` | Cài đặt AI | MANAGER | Đã nối API | 5 |
| SRD-AI-2 | `/p2/insights/knowledge-base` | Knowledge Base (kho tri thức) | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 3 |
| SRD-AI-3 | `/p2/dashboard/overview` | Bảng điều khiển — cột Trợ lý Kaori | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-AI-4 | `/platform/llm-config` | Cấu hình tham số AI | SUPER_ADMIN, ADMIN | Đã nối API | 2 |
## 9. Khoảng trống và giải pháp

Những chỗ phân hệ còn thiếu so với yêu cầu, mỗi chỗ kèm giải pháp đề xuất và lát cắt sẽ làm. Sổ đầy đủ: [GAPS](GAPS.md).

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-013 | **Cờ lưu dữ liệu trong nước không được đọc khi chọn mô hình**<br>Tên cờ `data_residency_strict` chỉ xuất hiện trong chú thích của cửa LLM, không có trong logic định tuyến. | Cao | Chính sách chọn mô hình là một hàm thuần: đầu vào gồm cờ lưu trong nước, consent của tenant, lựa chọn của lượt gọi, có dữ liệu cá nhân hay không; đầu ra là nhà cung cấp. Cờ lưu trong nước thắng mọi thứ. Kiểm thử bảng chân trị mang mã K-4. | S5 · kaori-llm | Đề xuất | Đã kiểm trong mã |
| GAP-014 | **Không có lựa chọn dùng mô hình ngoài cho từng lượt gọi**<br>Tài liệu kiến trúc mô tả consent hai tầng (tenant và từng lượt gọi) nhưng mã không có trường `prefer_external`. | Trung bình | Thêm trường lựa chọn của lượt gọi vào yêu cầu suy luận; mặc định là không. Gọi ra ngoài chỉ khi cả hai tầng cùng đồng ý. | S5 · kaori-llm | Đề xuất | Đã kiểm trong mã |
| GAP-015 | **Hai nơi ghi ngân sách AI, chỉ một nơi được ép**<br>Màn hình cài đặt AI ghi `monthly_budget_cents`; việc chặn khi hết ngân sách lại đọc hạn mức `llm_budget_cents_external`. Số người dùng đặt có thể không có tác dụng. | Trung bình | Một nguồn ngân sách duy nhất cho mỗi tenant. Màn hình cài đặt đọc và ghi đúng nguồn đó; hết ngân sách thì chuyển về mô hình nội bộ và báo cho người dùng. | S5 · kaori-llm | Đề xuất | Đã kiểm trong mã |
| GAP-016 | **Che dữ liệu cá nhân trước khi gọi ra ngoài chưa đủ**<br>Việc che chỉ đi một chiều (không khôi phục khi nhận trả lời) và chưa che họ tên. | Cao | Che theo từng lượt gọi có bảng ánh xạ: thay bằng nhãn trước khi gửi, khôi phục khi nhận. Bộ nhận diện gồm thư điện tử, số điện thoại, số giấy tờ, họ tên tiếng Việt. Kiểm thử mang mã K-5 chặn và đọc lượt gọi ra ngoài. | S5 · kaori-llm | Đề xuất | Agent báo, chưa kiểm lại |
| GAP-017 | **Nhãn công bố nội dung AI chưa tới người dùng ở trợ lý**<br>Backend phát sự kiện công bố nhưng giao diện trợ lý không xử lý; khung trợ lý chưa gắn vào cổng doanh nghiệp. | Trung bình | Giao diện hiển thị nhãn AI từ sự kiện công bố ở mọi câu trả lời; khung trợ lý là thành phần của khung cổng doanh nghiệp. Ca kiểm thử giao diện mang mã K-24. | S5 · frontend | Đề xuất | Agent báo, chưa kiểm lại |
| GAP-018 | **Bộ kiểm tra an toàn đầu vào và đầu ra không nằm trên đường suy luận chính**<br>Có mô-đun kiểm tra an toàn nhưng endpoint suy luận chính không gọi tới. | Trung bình | Một đường ống cố định cho mọi lượt gọi: kiểm đầu vào, chọn mô hình, che dữ liệu, gọi, kiểm lược đồ đầu ra, kiểm đầu ra, ghi kiểm toán. Không có đường tắt. | S5 · kaori-llm | Đề xuất | Agent báo, chưa kiểm lại |
| GAP-019 | **Nhánh từ chối khi thiếu căn cứ gần như không bao giờ chạy**<br>Điểm phủ tri thức cộng dồn độ tương đồng của nhiều trích dẫn, nên nhiều trích dẫn yếu vẫn vượt ngưỡng. | Cao | Đặt ngưỡng tối thiểu cho từng trích dẫn và lấy trích dẫn tốt nhất làm căn cứ. Bộ câu hỏi ngoài kho tri thức trong kiểm thử AI phải bị từ chối toàn bộ. | S5 · kaori-llm | Đề xuất | Theo tài liệu |
## 10. Câu hỏi mở

- Ngân sách tháng nhập ở màn Cài đặt AI (monthly_budget_cents) chưa được gateway dùng; trần đang có hiệu lực là llm_budget_cents_external trong tenant_quotas, tính trên toàn bộ thời gian. Trần nào là chuẩn, và khi chạm trần thì hạ về Qwen im lặng hay phải báo cho MANAGER?
- Tài liệu ghi tenant có data_residency_strict=true luôn chạy Qwen kể cả khi đã consent, nhưng gateway chưa có nhánh định tuyến nào đọc cờ này. Có cần bổ sung, và cờ lưu ở bảng nào?
- Tài liệu mô tả che PII có khôi phục (nhãn <EMAIL_1>, <NAME_1>, khôi phục trong câu trả lời). Mã hiện tại che một chiều và không che tên người. Có chấp nhận câu trả lời của vendor chứa nhãn [email], [phone] hay phải làm bước khôi phục?
- Guardrails (chặn prompt injection, giới hạn chủ đề, phát hiện bịa) có endpoint /guardrails/* riêng nhưng chưa nằm trong đường /v1/infer. Luật nào phải chặn cứng, luật nào chỉ ghi nhận?
- Sự kiện disclosure của trợ lý chưa được giao diện hiển thị, và trong khung /p2 trợ lý chỉ xuất hiện ở trang chủ. Thông báo 'bạn đang trò chuyện với AI' hiện ở đâu, và có cần ngăn kéo hội thoại ở mọi màn /p2 cùng giao diện cho trợ lý phạm vi nền tảng không?
- API thêm tri thức (POST /knowledge-base/documents) không kiểm tra vai trò. Vai trò nào được thêm tri thức riêng của doanh nghiệp, và có cần bước duyệt trước khi tri thức có hiệu lực không?
- Endpoint /rag/answer chưa có màn /p2 nào gọi; trợ lý hiện dùng tool search_business_knowledge. Hỏi đáp trên tài liệu sẽ đi qua trợ lý hay có màn riêng?
- Các node AI của workflow chưa truyền pinned_model và pinned_version. Việc ghim phiên bản model là bắt buộc cho mọi workflow hay chỉ cho workflow rủi ro cao?
