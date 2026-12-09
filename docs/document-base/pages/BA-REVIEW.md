---
code: BA-REVIEW
title: "Rà soát nghiệp vụ và câu hỏi mở"
doc_type: business
version: 0.7.0
status: in_review
updated: 2026-12-08
source: docs/source/pages/business/BA-REVIEW.md
hash: sha256:b15f72574b7f7d5323518596856ce8589f77e1141375d15c781ec64ba779f85b
---

# Rà soát nghiệp vụ và câu hỏi mở

Nơi gom những chỗ nghiệp vụ còn chưa rõ, mâu thuẫn giữa tài liệu và mã, và câu hỏi cần Product Owner trả lời. Một câu hỏi được trả lời thì chuyển thành change request hoặc thành sửa đổi ở dữ liệu phân hệ, rồi gỡ khỏi đây.

## 1. Câu hỏi mở theo phân hệ

**IDENTITY · Định danh và truy cập**

- Khoá tạm theo tài khoản để kẻ biết email khoá được tài khoản người khác (BASE mục 7). Chọn cách nào trước khi có khách production: khoá theo cặp IP và tài khoản, khoá tăng dần, hay thử thách sau N lần sai?
- SSO (D4 còn ở trạng thái đề xuất): Product Owner có xác nhận SSO là module sau, và khách nào cần trước?
- CR-007, SRS-CONSENT mục 9: người dùng không đồng ý phiên bản mới thì dữ liệu tài khoản được giữ bao lâu trước khi xoá?
- Quyền giới hạn theo chi nhánh hoặc phòng ban đã lưu nhưng RLS chưa lọc theo chi nhánh. Module nghiệp vụ đầu tiên có cần lọc dữ liệu theo chi nhánh không?
- Màn của khuôn mới phía doanh nghiệp (đăng nhập, MFA, bắt buộc bật MFA lần đầu, nhận lời mời kèm đồng ý, đồng ý lại, hồ sơ cá nhân, đổi pháp nhân): Product Owner duyệt danh sách ở BASE 12.3 trước bước B6.4?

**ORG · Tổ chức doanh nghiệp**

- Gửi lời mời qua thư: chọn nhà cung cấp gửi thư nào và khi nào? Cho tới lúc đó token lời mời phải chuyển tay.
- Tài khoản chờ không ai nhận giữ email đó mãi, nên khách khác không mời được (BASE mục 8). Giữ email của tài khoản chờ tối đa bao lâu?
- T-15 menu theo quyền: thêm tên hiển thị và đường dẫn trang vào danh mục quyền, hay thêm route `GET /api/v1/org/modules` riêng?
- T-09 tra cứu kiểm toán: MANAGER được xem `details` nào của dòng nhật ký (ví dụ địa chỉ IP, trình duyệt của người khác), phần nào phải che?

**DATA · Dữ liệu và pipeline**

- URD ghi VIEWER bị 403 khi tải file hoặc sửa ánh xạ, OPERATOR chỉ được Apply/Skip luật; backend hiện không kiểm tra role trên bất kỳ endpoint nào của phân hệ. Bản xây lại có áp phân quyền này không, và theo role hay theo permission claim?
- URD và CLAUDE.md yêu cầu cổng chất lượng Silver ≥ 80% trước khi lên Gold; mã hiện tại luôn phát silver.complete bất kể điểm. Có giữ cổng này không, ngưỡng theo tenant hay cố định?
- URD cho phép file tới 500 MB (gói ENT MID); mã giới hạn theo UPLOAD_MAX_SIZE_MB, mặc định 100 MB, không phân biệt gói. Trần đúng là bao nhiêu và có theo gói cước không?
- Không đoạn mã nào ghi trạng thái analysis_complete (hay analyzing) vào pipeline_runs, trong khi màn điều hướng wizard, dashboard và bộ lọc ?status= đều dựa vào nó; bộ lọc của GET /pipelines cũng chưa nhận cleaning và unstructured_pending. Vòng đời trạng thái chuẩn của một run gồm những gì?
- Báo cáo bias (EU AI Act Art 10, K-26) được tính nhưng không lưu và không hiển thị. Cần lưu ở đâu và ai là người xem?
- Auto Database Design (FR-ENT-09) có còn trong phạm vi không? Nếu không, 4 trang /p2/auto-db nên xoá.
- Nút tải CSV kết quả ở bước 5 và luồng SSE ở màn lịch sử chạy trỏ tới endpoint chưa tồn tại — làm tiếp hay gỡ khỏi giao diện?

**ANALYSIS · Phân tích và insight**

- North Star theo định nghĩa là tổng doanh thu rủi ro của khách có nhãn nguy cơ HIGH đã được xử lý; mã hiện dùng revenue_at_risk > 0 thay cho nhãn HIGH và lấy revenue_at_risk từ luật 90 ngày của tầng Gold, không từ mô hình rời bỏ. Định nghĩa nào là chuẩn?
- Sidebar đang trỏ tới 5 màn hình chưa dùng được: Phân tích > Phạm vi, Tổng quan > Tuỳ chỉnh, Biểu đồ > Chọn biểu đồ, Biểu đồ > Theo loại, Insight > Tạo Insight. Làm backend cho chúng hay ẩn khỏi menu?
- FRD liệt kê khung MoM và 5Why (FR-ENT-11); backend chỉ có swot, 6w, 2h, fishbone và ràng buộc DB cũng chỉ cho 4 mã này. MoM/YoY, 5Why và khung tuỳ biến có còn trong phạm vi không?

**AI · Trợ lý AI và cửa LLM**

- Guardrails (chặn prompt injection, giới hạn chủ đề, phát hiện bịa) có endpoint /guardrails/* riêng nhưng chưa nằm trong đường /v1/infer. Luật nào phải chặn cứng, luật nào chỉ ghi nhận?
- API thêm tri thức (POST /knowledge-base/documents) không kiểm tra vai trò. Vai trò nào được thêm tri thức riêng của doanh nghiệp, và có cần bước duyệt trước khi tri thức có hiệu lực không?
- Endpoint /rag/answer chưa có màn /p2 nào gọi; trợ lý hiện dùng tool search_business_knowledge. Hỏi đáp trên tài liệu sẽ đi qua trợ lý hay có màn riêng?
- Các node AI của workflow chưa truyền pinned_model và pinned_version. Việc ghim phiên bản model là bắt buộc cho mọi workflow hay chỉ cho workflow rủi ro cao?

**DOCS · Tài liệu, hợp đồng và phê duyệt**

- Uỷ quyền duyệt (GAP-026 đã có giải pháp): người được uỷ quyền được duyệt mọi yêu cầu của người uỷ quyền hay chỉ trong phạm vi phòng ban?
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

- Nhân viên Kaori quên mật khẩu (còn điện thoại): route đặt lại mật khẩu chỉ nhận người dùng doanh nghiệp, còn phát lại lời mời không dùng được vì tài khoản đã active. Làm theo cách nào?
- Đóng workspace thì email người dùng bị giữ mãi và chưa có đường xoá dữ liệu theo Nghị định 13 (BASE 12.6 E). Cần quyết định riêng trước khách production: giữ bao lâu, ai yêu cầu xoá?
- T-17: thêm route xuất bằng chứng đồng ý cho nhân viên Kaori (`/api/v1/platform/users/{user}/policy-consents`) vào BASE 12.2, hay nhân viên dùng chung route phía doanh nghiệp?

**RIVALS · Phân tích đối thủ**

- Các quán đối thủ dùng túi đá cùng cỡ với RJ không? Nếu khác, hệ số của từng quán đo thế nào?
- Ai biết quán đối thủ nào nhận đá hằng ngày, quán nào theo đợt, và có cần ghi giờ giao đá không?
- Lễ Việt Nam nào làm khách Nhật ở Hà Nội đổi thói quen (Tết âm lịch, 30/4–1/5, 2/9), để ưu tiên sinh tự động?
- Ngưỡng nóng 35 °C và lạnh 15 °C có hợp với Hà Nội không, hay cần ngưỡng khác cho mùa đông?
- Khi lên production, ai đứng tên và trả gói Open-Meteo trả phí?
- Nhân viên của từng chi nhánh có chỉ được ghi các quán quanh chi nhánh mình không?

## 2. Câu hỏi mở cấp dự án

| Mã | Nội dung | Mô tả | Tác động | Cách xử lý | Chủ trì |
|---|---|---|---|---|---|
| Q-03 | **Thứ tự ưu tiên giữa các phân hệ sau lát dữ liệu** | Quy trình, tài liệu hay trợ lý AI làm trước. | Trung bình | Product Owner chốt theo nhu cầu của khách đầu tiên | Product Owner |
## 3. Khoảng trống đã có giải pháp

Những chỗ còn thiếu đã có hướng giải quyết được ghi ở [GAPS](GAPS.md), mỗi chỗ một mã, kèm hiện trạng, giải pháp và lát cắt sẽ làm. Ba khoảng trống từng chờ quyết định (GAP-020, GAP-022, GAP-031) đã được quyết và có kế hoạch triển khai ở [PLAN-GAPS](PLAN-GAPS.md).

| Phạm vi | Số khoảng trống | Tác động cao | Trung bình | Thấp | Đã chạy trên nhánh chính |
|---|---|---|---|---|---|
| CHUNG | 15 | 8 | 5 | 2 | 0 |
| IDENTITY | 4 | 1 | 2 | 1 | 0 |
| ORG | 1 | 1 | 0 | 0 | 0 |
| DATA | 3 | 2 | 1 | 0 | 0 |
| ANALYSIS | 4 | 2 | 2 | 0 | 0 |
| AI | 7 | 3 | 4 | 0 | 0 |
| DOCS | 2 | 0 | 2 | 0 | 0 |
| WORKFLOW | 2 | 0 | 2 | 0 | 0 |
| DECISION | 1 | 1 | 0 | 0 | 0 |
| **Tổng** | 39 | 18 | 18 | 3 | 0 |
## 4. Quyết định về hạ tầng

Năm quyết định A1 tới A5 đã chốt (CR-008, [DEPLOY-AWS](DEPLOY-AWS.md) mục 7 và 8). Câu hỏi pháp lý còn mở ở [LEGAL](LEGAL.md) mục 4.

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
| `Corporate Tree` | 11 |
| `Enterprise Users` | 2 |
| `Health` | 1 |
| `Industry Compare (RAG)` | 1 |
| `Observability` | 6 |
| `Process Mining` | 9 |
| `ROI Billing` | 7 |
| `Role Templates` | 2 |
| `SSO` | 3 |
| `Strategy & AI` | 3 |
| `Workflow` | 1 |
Còn **72** bảng chưa gán phân hệ:

`admin_sessions`, `adoption_health_snapshots`, `agent_sessions`, `agent_transcripts`, `analysis_results_v1`, `analysis_runs_v1`, `api_request_log`, `bot_approval_callbacks`, `branches`, `business_divisions`, `corporate_groups`, `decision_outcomes`, `department_role_templates`, `distilled_decisions`, `enterprise_monthly_billing`, `enterprise_roi_billing_lines`, `enterprise_roi_subscriptions`, `enterprise_users`, `enterprises`, `etl_run_log`, `event_outbox`, `industry_benchmarks`, `intervention_outcomes`, `job_leases`, `kpi_definitions`, `kpi_measurements`, `lifecycle_state_transitions`, `mfa_backup_codes`, `mfa_challenges`, `mfa_secrets`, `notification_outbox`, `ontology_edge_types`, `password_reset_tokens`, `platform_admin_audit_log`, `platform_admin_password_resets`, `platform_admins`, `policy_rules`, `processed_events`, `silver_customers`, `silver_employees`, `silver_finance_periods`, `silver_inventory`, `silver_orders`, `silver_tickets`, `sso_exchange_codes`, `sso_identities`, `sso_oauth_state`, `subscription_change_requests`, `subscription_plans`, `tenant_quota_usage`, `tenant_quotas`, `tenant_settings`, `user_session_consent`, `user_session_recordings`, `v_billing_summary`, `v_corporate_tree`, `v_enterprise_kpis`, `v_industry_overview`, `v_pipeline_summary`, `v_workflow_cross_links_enriched`, `v_workflow_version_status`, `workflow_alerts`, `workflow_calendar_intake`, `workflow_change_requests`, `workflow_chat_intake`, `workflow_dashboard_tiles`, `workflow_export_files`, `workflow_insights`, `workflow_tasks`, `workspace_audit_log`, `workspace_keys`, `workspaces`
Còn **42** trang chưa có trong đặc tả màn hình:

`/login`, `/p2/about`, `/p2/authz/abac-builder`, `/p2/authz/custom-role`, `/p2/authz/rbac`, `/p2/authz/simulate`, `/p2/branding`, `/p2/branding/email`, `/p2/charts`, `/p2/dashboard`, `/p2/insights`, `/p2/org-tree`, `/p2/settings`, `/p2/subscription/quota-screen`, `/p2/subscription/upgrade`, `/p2/users/id-detail`, `/p2/users/invite`, `/p2/users/manager`, `/platform`, `/platform/admins`, `/platform/admins/[id]`, `/platform/admins/[id]/reset-password`, `/platform/admins/invite`, `/platform/billing`, `/platform/billing/enterprises/[id]`, `/platform/billing/export`, `/platform/billing/overview`, `/platform/billing/quota`, `/platform/login`, `/platform/login/mfa`, `/platform/security`, `/platform/security/mfa`, `/platform/security/sessions`, `/platform/workspaces`, `/platform/workspaces/[id]`, `/platform/workspaces/[id]/audit`, `/platform/workspaces/[id]/billing`, `/platform/workspaces/[id]/edit`, `/platform/workspaces/[id]/keys`, `/platform/workspaces/[id]/members`, `/platform/workspaces/new`, `/register`