---
code: PRD-AI
title: "Yêu cầu sản phẩm: Trợ lý AI và cửa LLM"
doc_type: prd
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/prd.md + docs/source/data/modules/AI.json
hash: sha256:ffeb46f9c2fe7820e0da748c86a0144d447d24542be18abddaf10bd473961a68
---

# Yêu cầu sản phẩm: Trợ lý AI và cửa LLM

| Mục | Nội dung |
|---|---|
| Phân hệ | Trợ lý AI và cửa LLM (AI) |
| Tài liệu liên quan | [FDD-AI](FDD-AI.md) · [SRD-AI](SRD-AI.md) · [RTM](RTM.md) |

## 1. Mô tả

Phân hệ gom mọi lời gọi mô hình ngôn ngữ về một cửa duy nhất (llm-gateway) và cung cấp trợ lý hội thoại, kho tri thức, RAG và bộ nhớ cho các phân hệ khác dùng chung. Mặc định mọi suy luận chạy bằng Qwen tại chỗ; vendor bên ngoài chỉ chạy khi doanh nghiệp đồng ý và lời gọi tự yêu cầu.

## 2. Danh sách tính năng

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
## 3. User story

| Mã | User story | Use case |
|---|---|---|
| US-AI-01 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Nhận câu trả lời bằng tiếng Việt dựa trên số liệu thật của doanh nghiệp. | UC-AI-01 |
| US-AI-02 | Là **MANAGER**, tôi muốn Quyết định doanh nghiệp dùng Qwen tại chỗ hay vendor bên ngoài, bằng khoá của chính mình. | UC-AI-02 |
| US-AI-03 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Biết chắc câu hỏi của mình đang được model nào xử lý và ở đâu. | UC-AI-03 |
| US-AI-04 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Đưa quy trình, mục tiêu, quy định nội bộ vào kho để AI có căn cứ khi trả lời. | UC-AI-04 |
| US-AI-05 | Là **MANAGER, OPERATOR, ANALYST, VIEWER**, tôi muốn Tìm tri thức liên quan tới một câu hỏi theo ngữ nghĩa. | UC-AI-05 |
| US-AI-06 | Là **Hệ thống**, tôi muốn Một service nội bộ nhận kết quả suy luận đã qua đủ các bước kiểm soát. | UC-AI-06 |
| US-AI-07 | Là **SUPER_ADMIN, ADMIN**, tôi muốn Điều chỉnh các ngưỡng vận hành AI mà không phải triển khai lại. | UC-AI-07 |
| US-AI-08 | Là **Hệ thống**, tôi muốn Nhận câu trả lời có trích dẫn từ kho dữ liệu của tenant. | UC-AI-08 |
## 4. Use case và luồng

Mỗi use case có luồng chính, luồng phụ và luồng ngoại lệ. Ca kiểm thử ở [TC-AI](TC-AI.md) sinh từ chính các luồng này.

### UC-AI-01 · Hỏi trợ lý Kaori

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Nhận câu trả lời bằng tiếng Việt dựa trên số liệu thật của doanh nghiệp. |
| Kích hoạt | Người dùng gõ câu hỏi hoặc bấm một câu gợi ý ở cột Trợ lý Kaori. |
| Điều kiện trước | Người dùng đã đăng nhập; gateway gắn X-Enterprise-ID, X-User-ID, X-User-Role từ JWT. |
| Kết quả sau | Câu trả lời hiển thị theo dòng; mỗi lần gọi tool có một dòng decision_audit_log; lời gọi model có một dòng ai_decision_audit. |
| Yêu cầu | FR-AI-017, FR-AI-018, FR-AI-019, FR-AI-001 |
| Màn hình | `/p2/dashboard/overview` |

**Luồng chính**

1. Người dùng gửi câu hỏi.
2. Hệ thống mở luồng SSE và phát sự kiện thinking, sau đó disclosure.
3. Hệ thống chấm điểm câu hỏi có cần tool hay không và gửi câu hỏi kèm danh sách tool phạm vi doanh nghiệp sang llm-gateway.
4. Model yêu cầu gọi tool; hệ thống chạy tool với tenant lấy từ JWT và phát tool_call, tool_result.
5. Hệ thống đưa kết quả tool lại cho model và nhận câu trả lời cuối.
6. Hệ thống phát sự kiện message rồi done.

**Luồng phụ**

- AF-01: Model trả lời ngay không cần tool → hệ thống phát message và done.
- AF-02: Câu hỏi có điểm cần-tool cao → hệ thống ép tool_choice=required để model phải gọi tool.

**Luồng ngoại lệ**

- EX-01: Model xin quá 4 tool trong một vòng → hệ thống cắt bớt và báo lại cho model phần bị bỏ.
- EX-02: Hết 3 vòng gọi tool → hệ thống dừng và trả phần văn bản model đã có.
- EX-03: Tham số tool chứa định danh tenant → registry từ chối lần gọi đó.
- EX-04: Không mở được luồng → giao diện hiện 'Lỗi khi mở stream.'

### UC-AI-02 · Chọn động cơ AI và nhập khoá vendor

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER |
| Mục tiêu | Quyết định doanh nghiệp dùng Qwen tại chỗ hay vendor bên ngoài, bằng khoá của chính mình. |
| Kích hoạt | MANAGER mở màn Cài đặt AI. |
| Điều kiện trước | Người dùng có vai trò MANAGER (hoặc SUPER_ADMIN, ADMIN). |
| Kết quả sau | tenant_ai_preferences và tenant_llm_api_keys được cập nhật; mỗi thay đổi có một dòng decision_audit_log. |
| Yêu cầu | FR-AI-013, FR-AI-014, FR-AI-016, FR-AI-003 |
| Màn hình | `/p2/settings/ai`, `/p2/settings` |

**Luồng chính**

1. Hệ thống hiển thị động cơ hiện tại, trạng thái khoá từng nhà cung cấp (4 ký tự cuối), danh sách model và chi tiêu tháng này.
2. MANAGER nhập khoá API cho nhà cung cấp muốn dùng, tuỳ chọn khai endpoint riêng.
3. Hệ thống mã hoá khoá bằng khoá field của tenant và lưu.
4. MANAGER chọn động cơ, model theo loại việc, cho phép hội thoại ra vendor hay không, ngân sách tháng, rồi lưu.
5. Hệ thống kiểm tra model thuộc đúng nhà cung cấp rồi lưu sở thích.

**Luồng phụ**

- AF-01: MANAGER chọn lại Qwen tại chỗ → hệ thống lưu engine=local, các lời gọi sau chạy nội bộ.
- AF-02: MANAGER xoá khoá của một nhà cung cấp → hệ thống xoá khoá; lời gọi external tới nhà cung cấp đó hạ về Qwen.

**Luồng ngoại lệ**

- EX-01: Người dùng không phải MANAGER → 403 'Chỉ MANAGER mới đổi được cài đặt AI của doanh nghiệp.'
- EX-02: Chọn vendor khi tenant chưa bật consent gửi ra ngoài → hệ thống vẫn lưu nhưng trả effective_local=true và màn hình cảnh báo chưa có hiệu lực.
- EX-03: Chọn model không có trong llm_models, không còn active hoặc sai nhà cung cấp → 422, không lưu.

### UC-AI-03 · Chạy thử một câu

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Biết chắc câu hỏi của mình đang được model nào xử lý và ở đâu. |
| Kích hoạt | Người dùng bấm nút chạy thử trên màn Cài đặt AI. |
| Điều kiện trước | llm-gateway đang chạy. |
| Kết quả sau | Màn hình hiện model_used, nơi chạy, độ trễ và disclosure của lần gọi. |
| Yêu cầu | FR-AI-015, FR-AI-008, FR-AI-011 |
| Màn hình | `/p2/settings/ai` |

**Luồng chính**

1. Người dùng bấm chạy thử.
2. Hệ thống gửi một prompt cố định sang llm-gateway với consent hiện tại của tenant.
3. Gateway định tuyến như một lời gọi thật và trả kết quả.
4. Hệ thống hiển thị model đã chạy, nơi chạy và độ trễ.

**Luồng phụ**

- AF-01: Đã chọn vendor nhưng thiếu khoá hoặc thiếu consent → kết quả cho thấy model nội bộ đã chạy.

**Luồng ngoại lệ**

- EX-01: Gateway lỗi hoặc không trả lời trong thời gian chờ (KAORI_AI_PROBE_TIMEOUT_S, mặc định 60 giây) → 502 'Không gọi được động cơ AI. Thử lại sau ít phút.'

### UC-AI-04 · Thêm tri thức riêng của doanh nghiệp

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Đưa quy trình, mục tiêu, quy định nội bộ vào kho để AI có căn cứ khi trả lời. |
| Kích hoạt | Người dùng mở form thêm tri thức trên màn Knowledge Base. |
| Điều kiện trước | Người dùng đã đăng nhập; dịch vụ embedding nội bộ đang chạy. |
| Kết quả sau | Một dòng knowledge_documents tầng 4 của tenant được tạo, đã có vector và tìm được ngay. |
| Yêu cầu | FR-AI-021, FR-AI-012 |
| Màn hình | `/p2/insights/knowledge-base` |

**Luồng chính**

1. Người dùng nhập tiêu đề, nội dung, danh mục, nguồn, thẻ.
2. Hệ thống tạo embedding bằng BGE-M3 nội bộ.
3. Hệ thống lưu tài liệu với tier=4 và tenant_id của người gọi.
4. Màn hình tải lại danh sách và hiện tài liệu mới.

**Luồng phụ**

- AF-01: Người dùng lọc danh sách theo danh mục trước khi thêm.

**Luồng ngoại lệ**

- EX-01: Thiếu tiêu đề hoặc nội dung → hệ thống trả 422.
- EX-02: Embedding thất bại → hệ thống trả 503 và không lưu tài liệu.

### UC-AI-05 · Tra cứu kho tri thức

| Mục | Nội dung |
|---|---|
| Tác nhân | MANAGER, OPERATOR, ANALYST, VIEWER |
| Mục tiêu | Tìm tri thức liên quan tới một câu hỏi theo ngữ nghĩa. |
| Kích hoạt | Người dùng nhập câu tìm kiếm trên màn Knowledge Base. |
| Điều kiện trước | Kho có tri thức toàn cục hoặc tri thức riêng của tenant. |
| Kết quả sau | Danh sách kết quả hiển thị kèm tầng, phạm vi và độ tương đồng. |
| Yêu cầu | FR-AI-021 |
| Màn hình | `/p2/insights/knowledge-base` |

**Luồng chính**

1. Người dùng nhập câu hỏi và bấm tìm.
2. Hệ thống tạo embedding cho câu hỏi.
3. Hệ thống tìm theo khoảng cách cosine trên tri thức toàn cục và tri thức của tenant.
4. Hệ thống trả tối đa 20 kết quả kèm similarity.

**Luồng phụ**

- AF-01: Người dùng giới hạn tìm kiếm theo danh mục.

**Luồng ngoại lệ**

- EX-01: Không có kết quả → màn hình hiện trạng thái rỗng.
- EX-02: Embedding thất bại → hệ thống trả 503.

### UC-AI-06 · Gọi suy luận qua cửa LLM

| Mục | Nội dung |
|---|---|
| Tác nhân | Hệ thống |
| Mục tiêu | Một service nội bộ nhận kết quả suy luận đã qua đủ các bước kiểm soát. |
| Kích hoạt | Service nội bộ gửi POST /v1/infer với task, prompt hoặc messages, enterprise_id. |
| Điều kiện trước | llm-gateway và Ollama đang chạy. |
| Kết quả sau | Kết quả có model_used, method, disclosure; hạn mức đã bị trừ; có dòng ai_decision_audit. |
| Yêu cầu | FR-AI-001, FR-AI-002, FR-AI-003, FR-AI-004, FR-AI-005, FR-AI-006, FR-AI-007, FR-AI-008, FR-AI-009, FR-AI-010, FR-AI-011 |
| Màn hình |  |

**Luồng chính**

1. Gateway chọn model: model ghim, rồi model_hint, rồi sở thích của tenant, rồi llm_task_routing, cuối cùng là Qwen.
2. Nếu là external, gateway kiểm tra trần ngân sách và tìm khoá vendor.
3. Nếu vẫn là external, gateway che PII trong prompt.
4. Gateway trừ hạn mức token theo loại external hoặc local.
5. Gateway gọi model và nhận kết quả.
6. Nếu có output_schema, gateway kiểm tra và sửa tối đa một vòng.
7. Gateway ghi audit và trả kết quả kèm disclosure.

**Luồng phụ**

- AF-01: Có messages thay cho prompt → gateway chạy đường chat và trả thêm tool_calls, finish_reason.
- AF-02: Chạm trần ngân sách hoặc không có khoá → gateway chuyển sang model nội bộ trước khi che PII và trừ hạn mức.

**Luồng ngoại lệ**

- EX-01: Thiếu cả prompt và messages → 422.
- EX-02: Chỉ có một trong hai trường pinned_model, pinned_version → 422.
- EX-03: Vượt hạn mức token → 429.
- EX-04: Vendor lỗi → gateway gọi lại bằng model nội bộ; nếu model nội bộ cũng lỗi → 502.
- EX-05: Kết quả sai schema sau vòng sửa → 502.

### UC-AI-07 · Chỉnh tham số AI cấp nền tảng

| Mục | Nội dung |
|---|---|
| Tác nhân | SUPER_ADMIN, ADMIN |
| Mục tiêu | Điều chỉnh các ngưỡng vận hành AI mà không phải triển khai lại. |
| Kích hoạt | Admin mở màn /platform/llm-config. |
| Điều kiện trước | Người dùng là SUPER_ADMIN hoặc ADMIN của nền tảng. |
| Kết quả sau | Giá trị mới được lưu trong platform_ai_config. |
| Yêu cầu | FR-AI-025 |
| Màn hình | `/platform/llm-config` |

**Luồng chính**

1. Hệ thống liệt kê các tham số kèm kiểu, khoảng cho phép, mô tả và cờ applied.
2. Admin sửa giá trị một tham số và lưu.
3. Hệ thống kiểm tra kiểu và khoảng min/max rồi cập nhật.

**Luồng phụ**

- AF-01: Tham số có applied=false → màn hình vẫn hiển thị nhưng tham số chưa được mã nguồn đọc.

**Luồng ngoại lệ**

- EX-01: Vai trò không phải SUPER_ADMIN hoặc ADMIN → 403.
- EX-02: Giá trị sai kiểu hoặc ngoài khoảng → hệ thống từ chối.

### UC-AI-08 · Hỏi đáp trên tài liệu qua RAG

| Mục | Nội dung |
|---|---|
| Tác nhân | Hệ thống |
| Mục tiêu | Nhận câu trả lời có trích dẫn từ kho dữ liệu của tenant. |
| Kích hoạt | Client gọi POST /rag/answer với query_text. |
| Điều kiện trước | Tenant lấy từ header do gateway gắn; có ít nhất một engine RAG sẵn sàng. |
| Kết quả sau | Trả về answer, danh sách citations và engine đã dùng. |
| Yêu cầu | FR-AI-023, FR-AI-022 |
| Màn hình |  |

**Luồng chính**

1. Hệ thống kiểm tra câu hỏi có thiếu mốc thời gian hay không.
2. Hệ thống chọn engine theo đặc điểm câu hỏi và danh sách engine cho phép của tenant.
3. Engine truy xuất và trả câu trả lời kèm trích dẫn.
4. Hệ thống đánh dấu trích dẫn có ngày nằm ngoài kỳ được hỏi.

**Luồng phụ**

- AF-01: Câu hỏi thiếu mốc thời gian → hệ thống trả needs_clarification=true kèm câu hỏi lại và các lựa chọn nhanh.
- AF-02: Client gửi skip_clarify=true sau khi người dùng đã trả lời → hệ thống bỏ bước hỏi lại.

**Luồng ngoại lệ**

- EX-01: Engine được chọn không sẵn sàng → 503.

## 5. Màn hình

| Mã | Địa chỉ | Màn hình | Tác nhân | Hiện trạng | Số API |
|---|---|---|---|---|---|
| SRD-AI-1 | `/p2/settings/ai` | Cài đặt AI | MANAGER | Đã nối API | 5 |
| SRD-AI-2 | `/p2/insights/knowledge-base` | Knowledge Base (kho tri thức) | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 3 |
| SRD-AI-3 | `/p2/dashboard/overview` | Bảng điều khiển — cột Trợ lý Kaori | MANAGER, OPERATOR, ANALYST, VIEWER | Đã nối API | 1 |
| SRD-AI-4 | `/platform/llm-config` | Cấu hình tham số AI | SUPER_ADMIN, ADMIN | Đã nối API | 2 |
Đặc tả từng màn hình: [SRD-AI](SRD-AI.md).

## 6. Truy vết

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-AI-001 | Một cửa cho mọi lời gọi LLM | Đã có | UC-AI-01, UC-AI-06 | `/p2/dashboard/overview` | 15 |
| FR-AI-002 | Mặc định chạy Qwen tại chỗ | Đã có | UC-AI-06 | — | 8 |
| FR-AI-003 | Vendor ngoài chỉ khi có đồng ý | Đã có | UC-AI-02, UC-AI-06 | `/p2/settings`<br>`/p2/settings/ai` | 14 |
| FR-AI-004 | Che PII trước khi gọi vendor | Một phần | UC-AI-06 | — | 8 |
| FR-AI-005 | Hạn mức token theo tenant | Đã có | UC-AI-06 | — | 8 |
| FR-AI-006 | Trần chi tiêu vendor theo tenant | Đã có | UC-AI-06 | — | 8 |
| FR-AI-007 | Kiểm tra đầu ra theo schema | Đã có | UC-AI-06 | — | 8 |
| FR-AI-008 | Công bố nội dung do AI tạo | Đã có | UC-AI-03, UC-AI-06 | `/p2/settings/ai` | 11 |
| FR-AI-009 | Ghim phiên bản model | Một phần | UC-AI-06 | — | 8 |
| FR-AI-010 | Ghi vết mỗi lời gọi AI | Đã có | UC-AI-06 | — | 8 |
| FR-AI-011 | Tự hạ về Qwen khi vendor lỗi | Đã có | UC-AI-03, UC-AI-06 | `/p2/settings/ai` | 11 |
| FR-AI-012 | Embedding và OCR chỉ chạy tại chỗ | Đã có | UC-AI-04 | `/p2/insights/knowledge-base` | 4 |
| FR-AI-013 | Chọn động cơ AI theo doanh nghiệp | Đã có | UC-AI-02 | `/p2/settings`<br>`/p2/settings/ai` | 6 |
| FR-AI-014 | Tự đưa khoá vendor (BYOK) | Đã có | UC-AI-02 | `/p2/settings`<br>`/p2/settings/ai` | 6 |
| FR-AI-015 | Chạy thử để biết model thật | Đã có | UC-AI-03 | `/p2/settings/ai` | 3 |
| FR-AI-016 | Ngân sách tháng cho vendor | Một phần | UC-AI-02 | `/p2/settings`<br>`/p2/settings/ai` | 6 |
| FR-AI-017 | Trợ lý hội thoại trả lời theo dòng | Đã có | UC-AI-01 | `/p2/dashboard/overview` | 7 |
| FR-AI-018 | Gọi tool có kiểm soát | Đã có | UC-AI-01 | `/p2/dashboard/overview` | 7 |
| FR-AI-019 | Trợ lý tự giới thiệu là AI | Một phần | UC-AI-01 | `/p2/dashboard/overview` | 7 |
| FR-AI-020 | Trợ lý cho nhân viên nền tảng | Một phần | **chưa có use case** | — | — |
| FR-AI-021 | Kho tri thức bốn tầng | Đã có | UC-AI-04, UC-AI-05 | `/p2/insights/knowledge-base` | 8 |
| FR-AI-022 | Cổng độ phủ tri thức | Đã có | UC-AI-08 | — | 4 |
| FR-AI-023 | Hỏi đáp RAG kèm trích dẫn | Một phần | UC-AI-08 | — | 4 |
| FR-AI-024 | Bộ nhớ có điểm tin cậy suy giảm | Một phần | **chưa có use case** | — | — |
| FR-AI-025 | Tham số AI cấp nền tảng | Đã có | UC-AI-07 | `/platform/llm-config` | 4 |
