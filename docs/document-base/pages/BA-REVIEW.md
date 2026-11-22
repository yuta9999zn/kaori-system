---
code: BA-REVIEW
title: "Rà soát nghiệp vụ và câu hỏi mở"
doc_type: business
version: 0.1.1
status: in_review
updated: 2026-11-22
source: docs/source/pages/business/BA-REVIEW.md
hash: sha256:07ddc22e35e6396029f70bf52ed5c44b2dbf4e0560f487c934d887b9a26f7424
---

# Rà soát nghiệp vụ và câu hỏi mở

Nơi gom những chỗ nghiệp vụ còn chưa rõ, mâu thuẫn giữa tài liệu và mã, và câu hỏi cần Product Owner trả lời. Một câu hỏi được trả lời thì chuyển thành change request hoặc thành sửa đổi ở dữ liệu phân hệ, rồi gỡ khỏi đây.

## 1. Câu hỏi mở theo phân hệ

**IDENTITY · Định danh và truy cập**

- MFA cho người dùng doanh nghiệp: endpoint /p2/auth/mfa/* đã có nhưng gateway chưa định tuyến và POST /auth/login không kiểm tra MFA. Vai trò nào bắt buộc MFA và khi nào bật?
- Người dùng được mời có cờ must_change_password nhưng /login không xử lý cờ. Có cần màn hình đổi mật khẩu bắt buộc, hay chỉ dựa vào liên kết đặt lại trong email mời?
- Đăng xuất trên giao diện chỉ xoá token ở trình duyệt, không gọi POST /auth/logout, nên access token vẫn dùng được tới khi hết hạn 15 phút. Có chấp nhận rủi ro này không?
- Mỗi người dùng chỉ có một refresh token, nên đăng nhập trên thiết bị thứ hai làm thiết bị thứ nhất không làm mới phiên được. Đây là chủ ý hay cần hỗ trợ nhiều thiết bị?
- Sau SSO, giao diện chuyển tới /dashboard của giao diện ver 1 thay vì /p2/dashboard. Đích đúng là gì?
- Các endpoint /auth/* của người dùng doanh nghiệp trả ErrorResponse thay vì RFC 7807 như gateway và cổng platform. Có chuẩn hoá về một dạng lỗi không?
- Bốn màn hình /p2/authz/custom-role, abac-builder, simulate, audits gọi /api/v2 chưa tồn tại. Giữ route chờ Phase 2 hay gỡ khỏi bản phát hành?
- Permission Claims (FR-CLM-01..08) được tài liệu BA ghi là đã áp dụng cho một số route, nhưng JWT hiện không có claim permissions. Phạm vi và thời điểm triển khai thực tế là gì?

**ORG · Tổ chức doanh nghiệp**

- Sidebar trỏ tới /p2/users và /p2/subscription nhưng hai địa chỉ này không có trang; trang thật là /p2/users/manager và /p2/subscription/quota-screen. Địa chỉ chính thức của hai màn hình này là gì?
- Hai màn hình gói cước /p2 gọi /api/v1/subscription/* chưa tồn tại, trong khi backend phục vụ ở /api/v1/enterprises/me/subscription. Sửa giao diện theo backend hay thêm đường dẫn mới?
- Yêu cầu nâng cấp gói được ghi vào subscription_change_requests nhưng chưa có API nào để nhân viên Kaori duyệt hay đổi gói. Ai xử lý yêu cầu và bằng công cụ nào?
- Phạm vi thương hiệu doanh nghiệp: tài liệu và màn hình nói tới logo tải lên, khẩu hiệu, tên người gửi email và giới hạn theo gói, còn backend chỉ lưu URL logo và màu nhấn. Phần nào thuộc bản phát hành hiện tại?
- Các API tập đoàn, mảng kinh doanh, chuyển doanh nghiệp và tạo phòng ban không kiểm tra vai trò người gọi. Có giới hạn các thao tác ghi này cho MANAGER không?
- Phòng ban tạo rồi không sửa, ngừng hay xoá được; chi nhánh không có API quản lý. Có cần các thao tác này trước khi mở cho khách hàng nhiều chi nhánh?
- GET /enterprises/{enterprise_id}/bootstrap-status và các endpoint workflow-mode có ở ai-orchestrator nhưng gateway không định tuyến. Có cần mở để giao diện biết doanh nghiệp đã bootstrap chưa?
- Màn hình chi tiết người dùng gọi ba endpoint chưa có và nằm ở route tĩnh /p2/users/id-detail. Có làm tiếp màn hình này với route động, hay bỏ?

**DATA · Dữ liệu và pipeline**

- URD ghi VIEWER bị 403 khi tải file hoặc sửa ánh xạ, OPERATOR chỉ được Apply/Skip luật; backend hiện không kiểm tra role trên bất kỳ endpoint nào của phân hệ. Bản xây lại có áp phân quyền này không, và theo role hay theo permission claim?
- URD và CLAUDE.md yêu cầu cổng chất lượng Silver ≥ 80% trước khi lên Gold; mã hiện tại luôn phát silver.complete bất kể điểm. Có giữ cổng này không, ngưỡng theo tenant hay cố định?
- PIPELINE_UNIFIED mô tả che PII ở Silver, và mã export ghi chú rằng Silver đã được che PII, nhưng danh mục luật làm sạch không có luật che PII nào. Silver/Gold tải về hiện chứa PII nguyên văn — có chấp nhận không?
- URD cho phép file tới 500 MB (gói ENT MID); mã giới hạn theo UPLOAD_MAX_SIZE_MB, mặc định 100 MB, không phân biệt gói. Trần đúng là bao nhiêu và có theo gói cước không?
- Không đoạn mã nào ghi trạng thái analysis_complete (hay analyzing) vào pipeline_runs, trong khi màn điều hướng wizard, dashboard và bộ lọc ?status= đều dựa vào nó; bộ lọc của GET /pipelines cũng chưa nhận cleaning và unstructured_pending. Vòng đời trạng thái chuẩn của một run gồm những gì?
- Báo cáo bias (EU AI Act Art 10, K-26) được tính nhưng không lưu và không hiển thị. Cần lưu ở đâu và ai là người xem?
- Auto Database Design (FR-ENT-09) có còn trong phạm vi không? Nếu không, 4 trang /p2/auto-db nên xoá.
- Nút tải CSV kết quả ở bước 5 và luồng SSE ở màn lịch sử chạy trỏ tới endpoint chưa tồn tại — làm tiếp hay gỡ khỏi giao diện?

**ANALYSIS · Phân tích và insight**

- Bản xây lại bằng Rust (quyết định 2026-11-22) hoãn engine Python trong services/ai-orchestrator/reasoning/legacy_analytics/. Các yêu cầu FR-ANALYSIS-001 đến FR-ANALYSIS-011 và tầng basic của FR-ANALYSIS-012 hiện 'Đã có' nhưng sẽ bị hoãn. Bước 4–5 của wizard hiển thị gì trong thời gian đó?
- Insight (FR-ANALYSIS-022), hai trục doanh thu và khách hàng của bản đồ sức khoẻ (FR-ANALYSIS-024) và ô lần phân tích gần nhất trên trang chủ đều đọc analysis_results do engine Python ghi. Khi engine bị hoãn, các màn này lấy dữ liệu từ đâu?
- Cờ tin cậy của backtest rời bỏ chỉ dựa trên AUC: khi gần như mọi khách đều rời đi, AUC vẫn có thể vượt ngưỡng dù nhóm nguy cơ cao không tốt hơn đoán bừa. Có cần thêm ngưỡng hiệu quả so với tỉ lệ rời bỏ nền không?
- Điểm RFM lùi về điểm trung tính khi một chiều không chia được thành 5 nhóm (ví dụ đa số khách chỉ mua một lần), có thể khiến không khách nào được gắn nguy cơ cao. Đây là hành vi chấp nhận được hay phải sửa?
- Watchdog lần chạy mồ côi mở kết nối xuyên tenant chỉ bằng cờ app.is_admin; đã ghi nhận trường hợp lượt quét lỗi vì biến tenant rỗng trên kết nối tái dùng và bản vá chưa nằm trên nhánh main. Bản xây lại bảo đảm lần chạy mồ côi luôn được đóng bằng cách nào?
- North Star theo định nghĩa là tổng doanh thu rủi ro của khách có nhãn nguy cơ HIGH đã được xử lý; mã hiện dùng revenue_at_risk > 0 thay cho nhãn HIGH và lấy revenue_at_risk từ luật 90 ngày của tầng Gold, không từ mô hình rời bỏ. Định nghĩa nào là chuẩn?
- Sidebar đang trỏ tới 5 màn hình chưa dùng được: Phân tích > Phạm vi, Tổng quan > Tuỳ chỉnh, Biểu đồ > Chọn biểu đồ, Biểu đồ > Theo loại, Insight > Tạo Insight. Làm backend cho chúng hay ẩn khỏi menu?
- FRD liệt kê khung MoM và 5Why (FR-ENT-11); backend chỉ có swot, 6w, 2h, fishbone và ràng buộc DB cũng chỉ cho 4 mã này. MoM/YoY, 5Why và khung tuỳ biến có còn trong phạm vi không?

**AI · Trợ lý AI và cửa LLM**

- Ngân sách tháng nhập ở màn Cài đặt AI (monthly_budget_cents) chưa được gateway dùng; trần đang có hiệu lực là llm_budget_cents_external trong tenant_quotas, tính trên toàn bộ thời gian. Trần nào là chuẩn, và khi chạm trần thì hạ về Qwen im lặng hay phải báo cho MANAGER?
- Tài liệu ghi tenant có data_residency_strict=true luôn chạy Qwen kể cả khi đã consent, nhưng gateway chưa có nhánh định tuyến nào đọc cờ này. Có cần bổ sung, và cờ lưu ở bảng nào?
- Tài liệu mô tả che PII có khôi phục (nhãn <EMAIL_1>, <NAME_1>, khôi phục trong câu trả lời). Mã hiện tại che một chiều và không che tên người. Có chấp nhận câu trả lời của vendor chứa nhãn [email], [phone] hay phải làm bước khôi phục?
- Guardrails (chặn prompt injection, giới hạn chủ đề, phát hiện bịa) có endpoint /guardrails/* riêng nhưng chưa nằm trong đường /v1/infer. Luật nào phải chặn cứng, luật nào chỉ ghi nhận?
- Sự kiện disclosure của trợ lý chưa được giao diện hiển thị, và trong khung /p2 trợ lý chỉ xuất hiện ở trang chủ. Thông báo 'bạn đang trò chuyện với AI' hiện ở đâu, và có cần ngăn kéo hội thoại ở mọi màn /p2 cùng giao diện cho trợ lý phạm vi nền tảng không?
- API thêm tri thức (POST /knowledge-base/documents) không kiểm tra vai trò. Vai trò nào được thêm tri thức riêng của doanh nghiệp, và có cần bước duyệt trước khi tri thức có hiệu lực không?
- Endpoint /rag/answer chưa có màn /p2 nào gọi; trợ lý hiện dùng tool search_business_knowledge. Hỏi đáp trên tài liệu sẽ đi qua trợ lý hay có màn riêng?
- Các node AI của workflow chưa truyền pinned_model và pinned_version. Việc ghim phiên bản model là bắt buộc cho mọi workflow hay chỉ cho workflow rủi ro cao?

**DOCS · Tài liệu, hợp đồng và phê duyệt**

- Uỷ quyền duyệt đã lưu được nhưng chưa được xét khi duyệt và chưa có màn hình. Người được uỷ quyền có được duyệt mọi yêu cầu của người uỷ quyền hay chỉ theo phòng ban, và có cần ghi rõ 'duyệt thay' trong nhật ký không?
- Hợp đồng chưa có cách chuyển sang hết hạn hay thanh lý. Hết hạn tính theo trường nào, ai được thanh lý, và có cần nhắc trước ngày hết hạn không?
- Ký hợp đồng hiện là thao tác bấm của người dùng nội bộ; bên ngoài (external_name, external_email) không có cách tự ký. Có cần gửi liên kết ký cho bên ngoài hoặc tích hợp nhà cung cấp chữ ký số không?
- Kiểm soát quyền theo vai trò chức năng chỉ áp dụng khi phòng ban đã gán vai trò, và mới áp cho quyết định duyệt tài liệu và từ chối hợp đồng. Các thao tác xem, tải, nộp, sửa, xoá có phải áp cùng ma trận không?
- Vòng đời bảy trạng thái của tài liệu bước workflow có backend nhưng giao diện chưa có nút chuyển trạng thái, phân loại hay nộp phiên bản mới. Ai thao tác các bước này và ở màn nào?
- Bộ hồ sơ khoá ở sáu loại tài liệu cho founder gọi vốn. Có cần loại bộ hồ sơ khác (vay ngân hàng, đấu thầu) dùng chung cơ chế đối chiếu chéo không?
- Màn quản lý mẫu loại tài liệu không có trong sidebar. Người dùng vào từ đâu và vai trò nào được sửa mẫu? API hiện không kiểm tra vai trò.
- Ngày nghiệp vụ của tài liệu có API sửa nhưng giao diện chưa có chỗ nhập. Ngày này do người dùng nhập tay hay hệ thống đọc từ nội dung tài liệu?

**WORKFLOW · Quy trình**

- Nhóm 'Quy trình' trên sidebar đã bị ẩn khi tái định vị sản phẩm ngày 2026-08-03; trong mã hiện tại HIDDEN_NAV_GROUPS đang rỗng (ghi chú 2026-11-13 mở lại đủ tính năng) nên nhóm này đang hiển thị. Nhóm Quy trình có ở lại trong sản phẩm chính thức không, hay sẽ ẩn lại?
- Backend có theo dõi lần chạy, trạng thái từng bước và lệnh dừng, nhưng giao diện chỉ có nút chạy. Người dùng theo dõi và dừng một lần chạy ở màn nào, và vai trò nào được dừng?
- Node trigger (lịch, webhook, email) mới là nhãn trong builder, workflow chưa tự chạy. Loại trigger nào cần chạy thật trước, và ai chịu trách nhiệm khi workflow tự chạy sai?
- Runner hiện chạy trong tiến trình ai-orchestrator, lần chạy bị kẹt ở running nếu tiến trình chết. Khi nào bật Temporal worker, và trước đó có cần tác vụ tự dọn lần chạy mồ côi không?
- Các API của builder không kiểm tra vai trò MANAGER/OPERATOR/VIEWER; quyền hiện chỉ dựa vào tenant và phòng ban. Vai trò nào được sửa, kích hoạt và chạy workflow?
- Cổng giám sát EU AI Act giao cố định cho vai trò MANAGER với SLA 240 phút. Có cho cấu hình người duyệt và SLA theo workflow không, và quá SLA thì xử lý thế nào?
- Màn /p2/workflows/id-test là dữ liệu giả trong khi chạy thử khô thật đã có ở màn chi tiết. Xoá màn này hay nối nó vào endpoint dry-run?
- Bảng điều khiển DLQ, cộng tác (người sửa, bình luận, khoá sửa), nhập/xuất YAML và phiên bản tuỳ chỉnh đều chỉ có API. Phần nào cần màn hình trong giai đoạn tới?

**DECISION · Quyết định, rủi ro, chiến lược và báo cáo**

- OKR đang có hai bản song song: auth-service (bảng okr_objectives / okr_key_results, màn hình đang dùng) và ai-orchestrator /p2/strategy/okr (bảng okrs / key_results / workflow_okr_links, chưa màn hình nào dùng). Bản nào là chuẩn, bản nào bỏ?
- Các endpoint ghi đè, thu hồi ghi đè và đánh dấu đã hành động không kiểm tra vai trò. Vai trò nào được phép ghi đè quyết định của AI — chỉ MANAGER hay cả OPERATOR/ANALYST?
- Màn hình nhật ký gửi bộ lọc framework, risk, actioned nhưng backend chỉ lọc type, from, to, q. Có cần bổ sung các bộ lọc này ở backend hay bỏ khỏi màn hình?
- Sidebar trỏ /p2/reports, /p2/reports/templates và /p2/strategy/review-meetings nhưng route thật là /p2/reports/hub, /p2/reports/template và /p2/strategy/review-meeting. Chốt tên route nào?
- Quy tắc cảnh báo tự đặt được lưu nhưng chưa bao giờ bắn (dispatcher chỉ xử lý cảnh báo mặc định 80%/95% quota billing), và chỉ nhận metric billing_quota_pct, kênh email. Có nối quy tắc tự đặt vào dispatcher không, metric nghiệp vụ và kênh nào làm trước?
- Báo cáo định kỳ: người dùng chọn chu kỳ nhưng chưa có scheduler. Có cần lập lịch thật trước khi mở cho khách hay bỏ lựa chọn chu kỳ khỏi màn hình?
- Rủi ro hiện chỉ nhập tay. Có cần tự sinh rủi ro từ bất thường dữ liệu hoặc từ cảnh báo, và ai xác nhận rủi ro tự sinh?

**CUSTOMER · Khách hàng và đối tác**

- Bảng customers (hồ sơ đối tác, khoá customer_id / code) và gold_features (khách hàng có rủi ro, khoá customer_external_id) hiện không liên kết với nhau. Có cần nối hai nguồn để từ danh sách rủi ro mở được hồ sơ khách hàng không, và khoá nối là gì?
- North Star theo định nghĩa chỉ tính khách có churn_risk_label = 'HIGH', nhưng mã nguồn dùng revenue_at_risk > 0 làm đại diện. Khi nào thay bằng nhãn từ mô hình churn, và ngưỡng HIGH do ai quyết định?
- Endpoint đánh dấu khách hàng đã xử lý không kiểm tra vai trò. Vai trò nào được phép đánh dấu và bỏ đánh dấu, vì thao tác này thay đổi trực tiếp chỉ số North Star?
- 'Đã xử lý' hiện chỉ là một cờ bật/tắt kèm ghi chú. Có cần ghi loại hành động (gọi điện, ưu đãi…) và kết quả giữ chân để đo hiệu quả thật không?
- Dữ liệu khách hàng, nhà cung cấp, hợp đồng hiện chỉ vào bằng migration seed cho tenant demo. Doanh nghiệp thật nhập dữ liệu bằng cách nào: nhập tay, import tệp hay đồng bộ từ pipeline?
- Nhóm màn hình chăm sóc khách hàng (/p2/cs/*) mới có khung giao diện và không có trên sidebar. Giữ trong lộ trình hay gỡ khỏi bản phát hành hiện tại?
- Ngưỡng 90 ngày không mua hàng để tính revenue_at_risk đang viết cứng. Có cho mỗi doanh nghiệp tự chỉnh theo chu kỳ mua hàng của ngành không?

**COMPLIANCE · Tuân thủ và kiểm toán**

- Endpoint phân loại rủi ro và soạn model card không kiểm tra vai trò. Vai trò nào được phân loại AI-use, và có cần người thứ hai duyệt khi hạ mức rủi ro của một workflow không?
- Cổng giám sát fail-open khi lỗi kiểm tra, và một workflow chưa phân loại thì không bị cổng nào chặn. Có bắt buộc phân loại trước khi publish workflow, và có chấp nhận fail-open với workflow mức high không?
- docs/K_RULES_INDEX.md ghi K-25 là 'planned — not yet enforced' trong khi mã nguồn đã có model card (mig 137, /compliance/model-cards). Model card thiếu mục hiện chỉ bị gắn cờ: có cần chặn chạy workflow mức high khi model card chưa đầy đủ?
- Sổ sự cố, model card, nhật ký lời gọi AI và khoá mã hoá chỉ có API, chưa có màn hình. Đặt các màn hình này ở cổng doanh nghiệp (/p2) hay cổng quản trị (/platform), và ai là người dùng chính?
- API sổ sự cố yêu cầu SUPER_ADMIN/ADMIN (vai trò nền tảng) nhưng dữ liệu theo tenant. MANAGER của doanh nghiệp có được tự ghi và xem sự cố của mình không?
- Hàm ghi cross_tenant_attempts chưa được gọi ở đâu trong mã nghiệp vụ. Có nối vào acquire_for_tenant để tự ghi mọi lần RLS từ chối không, và ai rà soát nhật ký này?
- Endpoint xoay khoá và mã hoá lại không kiểm tra vai trò. Chỉ SUPER_ADMIN hay cả MANAGER của tenant được xoay khoá?
- Sự cố mức serious phải báo cáo theo Art 73 trong thời hạn luật định. Quy trình báo cáo ra bên ngoài và người chịu trách nhiệm là ai khi Kaori bán vào EU?

**PLATFORM · Quản trị nền tảng**

- Tài liệu BA yêu cầu bắt buộc MFA với SUPER_ADMIN, nhưng mã nguồn chỉ hỏi MFA khi admin đã tự bật. Có chặn đăng nhập của SUPER_ADMIN chưa bật MFA không, và từ khi nào?
- Admin được mời hoặc được reset nhận email có liên kết /reset-password?token=...&platform=1, nhưng không có endpoint nào tiêu thụ token trong platform_admin_password_resets. Admin mới đặt mật khẩu bằng cách nào?
- Gateway và SecurityConfig cho cả ba vai trò SUPER_ADMIN, ADMIN, SUPPORT gọi mọi API /api/v1/platform/**, trong khi ghi chú trong mã nguồn nói SUPPORT chỉ đọc và quản lý admin chỉ dành cho SUPER_ADMIN. Ma trận quyền chính thức theo vai trò là gì?
- Sửa platform admin không có kiểm tra tự vô hiệu hoá chính mình hay hạ vai trò SUPER_ADMIN cuối cùng. Có cần ràng buộc tương tự quy tắc MANAGER cuối cùng không?
- Workspace tạo không có ngành thì không có bản ghi doanh nghiệp, nên activation key của nó không kích hoạt được. Ngành có nên là trường bắt buộc khi tạo workspace?
- workspace_audit_log lấy email người thực hiện từ header X-User-Email, nhưng gateway không sinh header này. Người thực hiện cần được ghi nhận bằng thông tin nào?
- Vai trò CSM có trong tài liệu BA và danh mục màn hình nhưng không có trong mã nguồn. CSM có phải một vai trò platform riêng không?
- Đăng xuất trên giao diện /platform chỉ xoá token ở trình duyệt, không gọi POST /auth/logout nên phiên trong admin_sessions vẫn sống tới khi hết hạn idle. Có cần thu hồi phiên ngay khi đăng xuất không?

## 2. Câu hỏi mở cấp dự án

| Mã | Nội dung | Mô tả | Tác động | Cách xử lý | Chủ trì |
|---|---|---|---|---|---|
| Q-01 | **Vùng cloud đầu tiên và mục tiêu khôi phục** | Các quyết định A1 tới A5 ở tài liệu triển khai chưa chốt. | Trung bình | Product Owner trả lời | Product Owner |
| Q-02 | **Ngưỡng tin cậy của dự đoán** | Cờ tin cậy hiện chỉ dựa vào khả năng xếp hạng; cần thêm điều kiện về hiệu quả so với đoán bừa. | Trung bình | Chốt khi xây lại phần phân tích | Product Owner |
| Q-03 | **Thứ tự ưu tiên giữa các phân hệ sau lát dữ liệu** | Quy trình, tài liệu hay trợ lý AI làm trước. | Trung bình | Product Owner chốt theo nhu cầu của khách đầu tiên | Product Owner |
## 3. Phát hiện khi chuyển sổ thông báo và quy tắc ràng buộc

| # | Phát hiện | Cần quyết định |
|---|---|---|
| 1 | Mật khẩu, số điện thoại và ngày giờ mỗi thứ được định nghĩa hai lần với giới hạn khác nhau trong tài liệu cũ | Chọn một định nghĩa cho mỗi trường |
| 2 | Một số quy tắc dẫn tới mã thông báo không tồn tại | Bổ sung thông báo hoặc sửa dẫn chiếu |
| 3 | Biểu thức kiểm UUID trong tài liệu cũ chỉ nhận UUIDv4, trái với K-21 (UUIDv7) | Sửa quy tắc để nhận UUIDv7 |
| 4 | Không thông báo nào có bản tiếng Anh trong sổ; bản dịch nằm rải trong mã frontend | Đưa bản dịch về sổ thông báo |
| 5 | Hai mã lỗi của cửa LLM có trong danh mục nhưng mã nguồn không bao giờ phát ra | Bỏ khỏi danh mục hoặc cài đặt |
| 6 | Backend dùng một mã lỗi nghiệp vụ cho trạng thái 503 | Theo [ERR-LOG](ERR-LOG.md), 503 thuộc lớp `unavailable` |

## 4. Khoảng trống so với mục tiêu chuyển đổi số

| # | Khoảng trống | Liên quan |
|---|---|---|
| 1 | Đánh giá mức trưởng thành chưa đối chiếu được với bộ chỉ số DBI | [PRINCIPLES](PRINCIPLES.md) mục 2, BR-008 |
| 2 | Chưa có kết nối trực tiếp tới phần mềm kế toán và bán hàng; dữ liệu vào bằng tệp | BR-001 |
| 3 | Vòng "quyết định rồi đo kết quả" mới ghi được quyết định, chưa tự đo kết quả sau đó | PRN-01, BR-004 |
| 4 | Cờ tin cậy của dự đoán chỉ dựa vào khả năng xếp hạng | PRN-03, I-02 |
| 5 | Chưa có cột quốc gia, tiền tệ, nơi lưu dữ liệu cho pháp nhân | PRN-08, [DEPLOY-AWS](DEPLOY-AWS.md) |

## 5. Độ phủ của bộ tài liệu

Nhóm API, bảng và trang chưa được phân hệ nào nhận là dấu hiệu của tính năng chưa có tài liệu nghiệp vụ.

| Nhóm API chưa gán phân hệ | Số endpoint |
|---|---|
| `(không tag)` | 5 |
| `Admin` | 2 |
| `Adoption` | 1 |
| `Agent Studio Builder` | 1 |
| `Agents` | 2 |
| `CDFL Planner` | 1 |
| `Health` | 1 |
| `Industry Compare (RAG)` | 1 |
| `Observability` | 6 |
| `Process Mining` | 9 |
| `ROI Billing` | 7 |
| `Strategy & AI` | 3 |
| `Workflow` | 1 |
Còn **48** bảng chưa gán phân hệ:

`adoption_health_snapshots`, `agent_sessions`, `agent_transcripts`, `analysis_results_v1`, `analysis_runs_v1`, `api_request_log`, `bot_approval_callbacks`, `decision_outcomes`, `distilled_decisions`, `enterprise_roi_billing_lines`, `enterprise_roi_subscriptions`, `etl_run_log`, `event_outbox`, `industry_benchmarks`, `intervention_outcomes`, `job_leases`, `kpi_definitions`, `kpi_measurements`, `lifecycle_state_transitions`, `notification_outbox`, `ontology_edge_types`, `policy_rules`, `processed_events`, `silver_customers`, `silver_employees`, `silver_finance_periods`, `silver_inventory`, `silver_orders`, `silver_tickets`, `tenant_quota_usage`, `tenant_quotas`, `user_session_consent`, `user_session_recordings`, `v_billing_summary`, `v_corporate_tree`, `v_enterprise_kpis`, `v_industry_overview`, `v_pipeline_summary`, `v_workflow_cross_links_enriched`, `v_workflow_version_status`, `workflow_alerts`, `workflow_calendar_intake`, `workflow_change_requests`, `workflow_chat_intake`, `workflow_dashboard_tiles`, `workflow_export_files`, `workflow_insights`, `workflow_tasks`
Còn **6** trang chưa có trong đặc tả màn hình:

`/p2/about`, `/p2/charts`, `/p2/dashboard`, `/p2/insights`, `/platform/billing`, `/platform/security`