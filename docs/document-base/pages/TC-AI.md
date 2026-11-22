---
code: TC-AI
title: "Ca kiểm thử: Trợ lý AI và cửa LLM"
doc_type: test
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/tc.md + docs/source/data/modules/AI.json
hash: sha256:f32fe8e76f455d8d77944c352d9c131089b6a732624c56f0ccd7739a7fc16e1e
---

# Ca kiểm thử: Trợ lý AI và cửa LLM

| Mục | Nội dung |
|---|---|
| Phân hệ | Trợ lý AI và cửa LLM (AI) |
| Tài liệu liên quan | [TEST](TEST.md) · [PRD-AI](PRD-AI.md) · [RTM](RTM.md) |

Ca kiểm thử sinh từ luồng của use case: một ca cho luồng chính, một ca cho mỗi luồng phụ và mỗi luồng ngoại lệ. Sửa luồng ở dữ liệu của phân hệ thì ca kiểm thử đổi theo.

### UC-AI-01 · Hỏi trợ lý Kaori

Điều kiện trước: Người dùng đã đăng nhập; gateway gắn X-Enterprise-ID, X-User-ID, X-User-Role từ JWT.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-AI-01-MAIN | Luồng chính | Người dùng gửi câu hỏi. → Hệ thống mở luồng SSE và phát sự kiện thinking, sau đó disclosure. → Hệ thống chấm điểm câu hỏi có cần tool hay không và gửi câu hỏi kèm danh sách tool phạm vi doanh nghiệp sang llm-gateway. → Model yêu cầu gọi tool; hệ thống chạy tool với tenant lấy từ JWT và phát tool_call, tool_result. → Hệ thống đưa kết quả tool lại cho model và nhận câu trả lời cuối. → Hệ thống phát sự kiện message rồi done. | Câu trả lời hiển thị theo dòng; mỗi lần gọi tool có một dòng decision_audit_log; lời gọi model có một dòng ai_decision_audit. |
| TC-AI-01-AF01 | Luồng phụ | Model trả lời ngay không cần tool | hệ thống phát message và done. |
| TC-AI-01-AF02 | Luồng phụ | Câu hỏi có điểm cần-tool cao | hệ thống ép tool_choice=required để model phải gọi tool. |
| TC-AI-01-EX01 | Ngoại lệ | Model xin quá 4 tool trong một vòng | hệ thống cắt bớt và báo lại cho model phần bị bỏ. |
| TC-AI-01-EX02 | Ngoại lệ | Hết 3 vòng gọi tool | hệ thống dừng và trả phần văn bản model đã có. |
| TC-AI-01-EX03 | Ngoại lệ | Tham số tool chứa định danh tenant | registry từ chối lần gọi đó. |
| TC-AI-01-EX04 | Ngoại lệ | Không mở được luồng | giao diện hiện 'Lỗi khi mở stream.' |

### UC-AI-02 · Chọn động cơ AI và nhập khoá vendor

Điều kiện trước: Người dùng có vai trò MANAGER (hoặc SUPER_ADMIN, ADMIN).

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-AI-02-MAIN | Luồng chính | Hệ thống hiển thị động cơ hiện tại, trạng thái khoá từng nhà cung cấp (4 ký tự cuối), danh sách model và chi tiêu tháng này. → MANAGER nhập khoá API cho nhà cung cấp muốn dùng, tuỳ chọn khai endpoint riêng. → Hệ thống mã hoá khoá bằng khoá field của tenant và lưu. → MANAGER chọn động cơ, model theo loại việc, cho phép hội thoại ra vendor hay không, ngân sách tháng, rồi lưu. → Hệ thống kiểm tra model thuộc đúng nhà cung cấp rồi lưu sở thích. | tenant_ai_preferences và tenant_llm_api_keys được cập nhật; mỗi thay đổi có một dòng decision_audit_log. |
| TC-AI-02-AF01 | Luồng phụ | MANAGER chọn lại Qwen tại chỗ | hệ thống lưu engine=local, các lời gọi sau chạy nội bộ. |
| TC-AI-02-AF02 | Luồng phụ | MANAGER xoá khoá của một nhà cung cấp | hệ thống xoá khoá; lời gọi external tới nhà cung cấp đó hạ về Qwen. |
| TC-AI-02-EX01 | Ngoại lệ | Người dùng không phải MANAGER | 403 'Chỉ MANAGER mới đổi được cài đặt AI của doanh nghiệp.' |
| TC-AI-02-EX02 | Ngoại lệ | Chọn vendor khi tenant chưa bật consent gửi ra ngoài | hệ thống vẫn lưu nhưng trả effective_local=true và màn hình cảnh báo chưa có hiệu lực. |
| TC-AI-02-EX03 | Ngoại lệ | Chọn model không có trong llm_models, không còn active hoặc sai nhà cung cấp | 422, không lưu. |

### UC-AI-03 · Chạy thử một câu

Điều kiện trước: llm-gateway đang chạy.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-AI-03-MAIN | Luồng chính | Người dùng bấm chạy thử. → Hệ thống gửi một prompt cố định sang llm-gateway với consent hiện tại của tenant. → Gateway định tuyến như một lời gọi thật và trả kết quả. → Hệ thống hiển thị model đã chạy, nơi chạy và độ trễ. | Màn hình hiện model_used, nơi chạy, độ trễ và disclosure của lần gọi. |
| TC-AI-03-AF01 | Luồng phụ | Đã chọn vendor nhưng thiếu khoá hoặc thiếu consent | kết quả cho thấy model nội bộ đã chạy. |
| TC-AI-03-EX01 | Ngoại lệ | Gateway lỗi hoặc không trả lời trong thời gian chờ (KAORI_AI_PROBE_TIMEOUT_S, mặc định 60 giây) | 502 'Không gọi được động cơ AI. Thử lại sau ít phút.' |

### UC-AI-04 · Thêm tri thức riêng của doanh nghiệp

Điều kiện trước: Người dùng đã đăng nhập; dịch vụ embedding nội bộ đang chạy.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-AI-04-MAIN | Luồng chính | Người dùng nhập tiêu đề, nội dung, danh mục, nguồn, thẻ. → Hệ thống tạo embedding bằng BGE-M3 nội bộ. → Hệ thống lưu tài liệu với tier=4 và tenant_id của người gọi. → Màn hình tải lại danh sách và hiện tài liệu mới. | Một dòng knowledge_documents tầng 4 của tenant được tạo, đã có vector và tìm được ngay. |
| TC-AI-04-AF01 | Luồng phụ | Người dùng lọc danh sách theo danh mục trước khi thêm. | Theo mô tả của nhánh |
| TC-AI-04-EX01 | Ngoại lệ | Thiếu tiêu đề hoặc nội dung | hệ thống trả 422. |
| TC-AI-04-EX02 | Ngoại lệ | Embedding thất bại | hệ thống trả 503 và không lưu tài liệu. |

### UC-AI-05 · Tra cứu kho tri thức

Điều kiện trước: Kho có tri thức toàn cục hoặc tri thức riêng của tenant.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-AI-05-MAIN | Luồng chính | Người dùng nhập câu hỏi và bấm tìm. → Hệ thống tạo embedding cho câu hỏi. → Hệ thống tìm theo khoảng cách cosine trên tri thức toàn cục và tri thức của tenant. → Hệ thống trả tối đa 20 kết quả kèm similarity. | Danh sách kết quả hiển thị kèm tầng, phạm vi và độ tương đồng. |
| TC-AI-05-AF01 | Luồng phụ | Người dùng giới hạn tìm kiếm theo danh mục. | Theo mô tả của nhánh |
| TC-AI-05-EX01 | Ngoại lệ | Không có kết quả | màn hình hiện trạng thái rỗng. |
| TC-AI-05-EX02 | Ngoại lệ | Embedding thất bại | hệ thống trả 503. |

### UC-AI-06 · Gọi suy luận qua cửa LLM

Điều kiện trước: llm-gateway và Ollama đang chạy.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-AI-06-MAIN | Luồng chính | Gateway chọn model: model ghim, rồi model_hint, rồi sở thích của tenant, rồi llm_task_routing, cuối cùng là Qwen. → Nếu là external, gateway kiểm tra trần ngân sách và tìm khoá vendor. → Nếu vẫn là external, gateway che PII trong prompt. → Gateway trừ hạn mức token theo loại external hoặc local. → Gateway gọi model và nhận kết quả. → Nếu có output_schema, gateway kiểm tra và sửa tối đa một vòng. → Gateway ghi audit và trả kết quả kèm disclosure. | Kết quả có model_used, method, disclosure; hạn mức đã bị trừ; có dòng ai_decision_audit. |
| TC-AI-06-AF01 | Luồng phụ | Có messages thay cho prompt | gateway chạy đường chat và trả thêm tool_calls, finish_reason. |
| TC-AI-06-AF02 | Luồng phụ | Chạm trần ngân sách hoặc không có khoá | gateway chuyển sang model nội bộ trước khi che PII và trừ hạn mức. |
| TC-AI-06-EX01 | Ngoại lệ | Thiếu cả prompt và messages | 422. |
| TC-AI-06-EX02 | Ngoại lệ | Chỉ có một trong hai trường pinned_model, pinned_version | 422. |
| TC-AI-06-EX03 | Ngoại lệ | Vượt hạn mức token | 429. |
| TC-AI-06-EX04 | Ngoại lệ | Vendor lỗi | gateway gọi lại bằng model nội bộ; nếu model nội bộ cũng lỗi → 502. |
| TC-AI-06-EX05 | Ngoại lệ | Kết quả sai schema sau vòng sửa | 502. |

### UC-AI-07 · Chỉnh tham số AI cấp nền tảng

Điều kiện trước: Người dùng là SUPER_ADMIN hoặc ADMIN của nền tảng.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-AI-07-MAIN | Luồng chính | Hệ thống liệt kê các tham số kèm kiểu, khoảng cho phép, mô tả và cờ applied. → Admin sửa giá trị một tham số và lưu. → Hệ thống kiểm tra kiểu và khoảng min/max rồi cập nhật. | Giá trị mới được lưu trong platform_ai_config. |
| TC-AI-07-AF01 | Luồng phụ | Tham số có applied=false | màn hình vẫn hiển thị nhưng tham số chưa được mã nguồn đọc. |
| TC-AI-07-EX01 | Ngoại lệ | Vai trò không phải SUPER_ADMIN hoặc ADMIN | 403. |
| TC-AI-07-EX02 | Ngoại lệ | Giá trị sai kiểu hoặc ngoài khoảng | hệ thống từ chối. |

### UC-AI-08 · Hỏi đáp trên tài liệu qua RAG

Điều kiện trước: Tenant lấy từ header do gateway gắn; có ít nhất một engine RAG sẵn sàng.

| Mã ca | Loại | Bước hoặc điều kiện | Kết quả mong đợi |
|---|---|---|---|
| TC-AI-08-MAIN | Luồng chính | Hệ thống kiểm tra câu hỏi có thiếu mốc thời gian hay không. → Hệ thống chọn engine theo đặc điểm câu hỏi và danh sách engine cho phép của tenant. → Engine truy xuất và trả câu trả lời kèm trích dẫn. → Hệ thống đánh dấu trích dẫn có ngày nằm ngoài kỳ được hỏi. | Trả về answer, danh sách citations và engine đã dùng. |
| TC-AI-08-AF01 | Luồng phụ | Câu hỏi thiếu mốc thời gian | hệ thống trả needs_clarification=true kèm câu hỏi lại và các lựa chọn nhanh. |
| TC-AI-08-AF02 | Luồng phụ | Client gửi skip_clarify=true sau khi người dùng đã trả lời | hệ thống bỏ bước hỏi lại. |
| TC-AI-08-EX01 | Ngoại lệ | Engine được chọn không sẵn sàng | 503. |
