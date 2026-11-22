---
code: GAPS
title: "Sổ khoảng trống và giải pháp"
doc_type: business
version: 0.5.0
status: in_review
updated: 2026-11-22
source: docs/source/pages/business/GAPS.md
hash: sha256:f9cbe9bd04c93eb7a1daf17502ccc398189ab61a64328472bba93ef998a98d99
---

# Sổ khoảng trống và giải pháp

Mỗi chỗ hệ thống còn thiếu so với yêu cầu được ghi một mã GAP, theo cùng một cấu trúc: **hiện trạng** (kèm căn cứ), **tác động**, **giải pháp đề xuất**, **làm ở lát cắt nào**, và **trạng thái**. Không có khoảng trống nào được ghi mà thiếu giải pháp; công cụ từ chối dựng tài liệu nếu thiếu.

Khác với câu hỏi mở ở [BA-REVIEW](BA-REVIEW.md): câu hỏi mở chờ Product Owner trả lời; khoảng trống đã có hướng giải quyết và chờ được làm.

## 1. Tổng hợp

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
Cột "Căn cứ" ở các bảng dưới cho biết mức chắc chắn của hiện trạng:

| Căn cứ | Nghĩa |
|---|---|
| Đã gặp khi chạy thật | Lỗi đã xảy ra trên hệ thống đang chạy và đã được tái hiện |
| Đã kiểm trong mã | Đã tìm trong mã nguồn và xác nhận |
| Agent báo, chưa kiểm lại | Agent rà mã báo; cần một người hoặc agent rà soát xác nhận trước khi làm |
| Theo tài liệu | Suy ra từ tài liệu và kế hoạch; chưa có trong mã để kiểm |

## 2. Dùng chung cho mọi phân hệ

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-001 | **Cách ly tenant dựa vào kỷ luật của người viết mã**<br>Đoạn đặt ngữ cảnh tenant được chép tay ở ba service. Cùng một lỗi (biến phiên rỗng bị ép kiểu) làm hỏng việc nền ở hai service và trang quản trị ở service thứ ba. | Cao | Một lớp truy cập dữ liệu duy nhất. Handler chỉ nhận `TenantTx` dựng từ token; truy vấn nhiều tenant phải xin `AdminTx`, kiểu này tự ghim ngữ cảnh tenant về giá trị rỗng hợp lệ. Không có hàm công khai nào trả kết nối trần. Kiểm thử tích hợp trên Postgres thật, dùng lại kết nối. | S0 · kaori-db | Đề xuất | Đã gặp khi chạy thật |
| GAP-002 | **Lỗi tới người dùng không nhất quán và có thể che mất nguyên nhân**<br>Lỗi cơ sở dữ liệu ở trang quản trị hiện ra thành mã 403 thân rỗng; người dùng không có mã lỗi để báo. | Cao | Một kiểu lỗi duy nhất, chín lớp; lớp cửa vào là nơi duy nhất dựng phản hồi lỗi và ghi log; mỗi lỗi có mã tra cứu. | S0 · kaori-core, kaori-server | Đã viết ở bản Rust (PR #461, chưa gộp) | Đã gặp khi chạy thật |
| GAP-003 | **Việc nặng chạy trong tiến trình phục vụ request**<br>Nạp khoảng 31 nghìn dòng trong tiến trình có 768 MiB cho hai worker làm tiến trình bị hệ điều hành dừng; lần chạy kẹt ở trạng thái đang chạy. | Cao | Tách vai `api` và `worker` từ cùng một image, nối bằng hàng đợi. Mỗi việc có thời hạn, thử lại có giới hạn, hết lượt thì vào hàng đợi lỗi kèm lý do. Xử lý tệp theo lô, không nạp cả tệp vào bộ nhớ. | S0 (vòng chạy, đã có) · S0 (hàng đợi bền vững) · S4 (xử lý theo lô) | Một phần đã viết ở bản Rust (PR #461, chưa gộp) | Đã gặp khi chạy thật |
| GAP-004 | **Việc định kỳ hỏng mà không ai biết**<br>Việc quét định kỳ lỗi ở mọi lượt; một service ghi 91 dòng cảnh báo mà không có báo động. | Cao | Mỗi việc định kỳ phát nhịp tim và ghi thời điểm lần thành công gần nhất. Báo động đặt trên sự vắng mặt của thành công quá hai chu kỳ, không chỉ trên sự có mặt của lỗi. | S0 (nhịp tim, đã có) · khi có hạ tầng giám sát (báo động) | Một phần đã viết ở bản Rust (PR #461, chưa gộp) | Đã gặp khi chạy thật |
| GAP-010 | **Bốn service chưa có đặc tả API**<br>api-gateway, auth-service, llm-gateway và notification-service không xuất OpenAPI; endpoint đăng nhập, quản trị và suy luận nằm ngoài sổ API và ngoài kiểm thử hợp đồng. | Trung bình | Bản Rust sinh một đặc tả duy nhất cho toàn bộ backend từ mã; frontend sinh kiểu dữ liệu từ đặc tả đó; CI báo khi đặc tả lệch. | S1 trở đi · kaori-server | Đề xuất | Đã kiểm trong mã |
| GAP-011 | **Chưa có sao lưu và khôi phục được diễn tập**<br>Hệ thống chạy trên máy lập trình; chưa có quy trình sao lưu, chưa có lần khôi phục thử nào. | Cao | Trước khi có AWS: bản triển khai máy chủ đơn sao lưu cơ sở dữ liệu hằng ngày ra nơi khác, mục tiêu RPO 24 giờ, RTO 4 giờ, có kịch bản khôi phục vào máy sạch và diễn tập trước khi có khách. Trên AWS: mục tiêu theo từng loại sự cố ở DEPLOY-AWS mục 8. | Sau S0 · vận hành | Đề xuất | Theo tài liệu |
| GAP-012 | **Chưa có kiểm thử xâm nhập và quy trình ứng phó sự cố an ninh**<br>Chưa có bên độc lập nào kiểm; chưa có quy trình bằng văn bản khi lộ dữ liệu. | Cao | Bộ kiểm thử an ninh tự động theo từng lớp tấn công chạy trong CI. Thuê kiểm thử xâm nhập trước khi có khách production. Viết quy trình ứng phó: ai quyết định, báo cho ai, trong bao lâu. | Trước khi có khách production | Đề xuất | Theo tài liệu |
| GAP-029 | **Nhiều màn hình còn là bản dựng tĩnh**<br>Một phần màn hình của cổng doanh nghiệp hiển thị dữ liệu viết cứng; bảng hiện trạng theo phân hệ ở tài liệu FDD đếm chính xác. | Trung bình | Mỗi lát cắt nối các màn hình của lát đó với backend mới. Màn hình chưa nối được gắn nhãn rõ hoặc ẩn khỏi menu cho tới khi có dữ liệu thật. | Theo từng lát cắt · frontend | Đề xuất | Đã kiểm trong mã |
| GAP-030 | **Liên kết tới trang chi tiết chưa tồn tại**<br>Một số màn hình liên kết tới trang chi tiết theo mã (phát hiện, người dùng, cảnh báo, báo cáo) nhưng chưa có trang. | Thấp | Tạo trang chi tiết theo mã khi lát cắt tương ứng nối API; trước đó gỡ liên kết để người dùng không gặp trang lỗi. | Theo từng lát cắt · frontend | Đề xuất | Đã kiểm trong mã |
| GAP-031 | **Sổ thông báo và quy tắc nhập liệu tự mâu thuẫn**<br>Mật khẩu, số điện thoại, ngày giờ được định nghĩa hai lần với giới hạn khác nhau; có quy tắc dẫn tới mã thông báo không tồn tại; quy tắc mã định danh chỉ nhận kiểu cũ; không có bản tiếng Anh trong sổ. | Trung bình | Mỗi trường một định nghĩa: mật khẩu 12–128 ký tự, không bắt buộc thành phần, chặn mật khẩu phổ biến (OWASP ASVS); số điện thoại lưu E.164; ngày giờ RFC 3339 khi giao tiếp, UTC khi lưu; mã định danh nhận mọi UUID (RFC 9562), mã của tenant khác trả 404. Sổ quy tắc đã sửa. Chi tiết: PLAN-GAPS mục 4. | S1 · công cụ sinh mã | Đang làm: hàm kiểm đã có ở bản Rust (PR #461); còn sinh mã từ sổ, danh sách mật khẩu đầy đủ, argon2id, frontend | Agent báo, chưa kiểm lại |
| GAP-032 | **Hướng dẫn cho agent và tri thức vận hành nằm rải rác**<br>Tệp hướng dẫn gốc dài 365 dòng, có số liệu tự lệch nhau; tri thức vận hành nằm trong bộ nhớ riêng của agent, ngoài repo. | Trung bình | Tệp hướng dẫn gốc rút còn một bộ định tuyến ngắn trỏ vào bộ tài liệu. Tri thức vận hành chuyển vào repo sau khi lọc bí mật. Bộ agent rà soát nằm trong repo. | Song song với S0 | Đang làm | Đã kiểm trong mã |
| GAP-033 | **Chưa có thủ tục chuyển dữ liệu cá nhân ra nước ngoài**<br>Vùng AWS chính đã chốt là Tokyo (CR-008). Theo cách hiểu của đội sản phẩm, lưu dữ liệu cá nhân của khách Việt Nam tại đó nhiều khả năng là chuyển dữ liệu ra nước ngoài; chưa có hồ sơ đánh giá tác động, hồ sơ chuyển dữ liệu ra nước ngoài, hay thoả thuận xử lý dữ liệu với nhà cung cấp hạ tầng. | Cao | Pháp chế xác nhận thủ tục bắt buộc và thời điểm (LEGAL mục 4 câu 2), rồi lập hồ sơ trước khi đưa dữ liệu thật của khách Việt Nam lên Tokyo. Hợp đồng với khách nêu rõ nơi lưu. Khách bắt buộc lưu trong nước được phục vụ bằng một cell tại Việt Nam; mã không đổi nhờ bộ định tuyến tenant theo cell nhà. | Trước khi lên AWS · pháp chế | Đề xuất | Theo tài liệu |
| GAP-037 | **Chưa gom được số liệu ESG**<br>Không có mô hình dữ liệu hay báo cáo nào cho số liệu môi trường, xã hội, quản trị. | Thấp | Theo dõi lộ trình chuẩn mực báo cáo trong nước. Khi IFRS S1, S2 hoặc chuẩn tương đương được ban hành chính thức: thêm loại dữ liệu ESG vào pipeline (dữ liệu hoạt động, hệ số phát thải, chỉ số nhân sự), kiểm chất lượng như dữ liệu khác, và mẫu báo cáo theo chuẩn. Trước đó chỉ ghi nhận nhu cầu của khách. | Sau các lát A · theo lộ trình chuẩn mực | Đề xuất | Theo tài liệu |
| GAP-038 | **Chưa xuất được toàn bộ dữ liệu của doanh nghiệp**<br>Có xuất tệp Silver, Gold và kết quả từng phần; chưa có cách xuất toàn bộ dữ liệu của một doanh nghiệp, chưa có webhook, và một phần API chưa có đặc tả. | Trung bình | Việc nền xuất toàn bộ dữ liệu của một tenant ra kho tệp theo định dạng mở (CSV, JSON, Parquet) kèm mô tả cấu trúc, tải về qua liên kết có hạn. Đặc tả OpenAPI duy nhất cho toàn bộ backend (GAP-010). Webhook cho sự kiện chính (nạp xong, phân tích xong, cần duyệt). Cùng cơ chế xuất phục vụ quyền của chủ thể dữ liệu (POLICY-PRIVACY mục 8) và việc chấm dứt hợp đồng (POLICY-TERMS mục 8). | S3 và S4 · kaori-server, kaori-infra | Đề xuất | Đã kiểm trong mã |
| GAP-039 | **Lớp truy cập dữ liệu bản Rust còn dựa vào kỷ luật ở bốn chỗ**<br>Rà soát kaori-db (22/11/2026) đã sửa ngay: rò bảng tạm và biến phiên giữa các tenant trên kết nối dùng lại, quyền đọc xuyên tenant không cần cấp phép, lỗi tạm thời của cơ sở dữ liệu bị coi là lỗi 500. Còn bốn chỗ chưa ép được bằng kiểu: (1) ai cũng dựng được TenantContext từ một UUID bất kỳ; (2) quyền quản trị là biến phiên app.is_admin mà tài khoản ứng dụng tự đặt được, nên một lỗi SQL injection thành rò xuyên tenant; (3) conn() trả &mut PgConnection, dùng được để tráo kết nối giữa hai giao dịch hoặc chạy COMMIT, SET thô; crate nghiệp vụ có sqlx thì tự mở kết nối được; (4) xung đột tuần tự hoá (40001, 40P01) chưa được tự thử lại; giao dịch chưa mang span có tenant_id (K-19); giao dịch quản trị của nhân viên chưa ghi nhật ký kiểm toán (K-6). | Cao | (1) Lát S1: TenantContext chỉ dựng từ VerifiedClaims của bộ kiểm token và từ việc đã nhận khỏi hàng đợi; constructor công khai bị cấm ngoài hai chỗ đó bằng clippy disallowed-methods theo từng crate. (2) Chính sách quản trị dựa vào role của Postgres thay vì biến phiên: AdminTx chạy SET LOCAL ROLE kaori_admin (role không đăng nhập được, tài khoản ứng dụng là thành viên), chính sách quản trị viết TO kaori_admin; trước khi có bản gốc MIG-151, CI chặn set_config, SET ROLE, CREATE TEMP xuất hiện ngoài kaori-db. (3) Trả handle theo giá trị có cài Executor thay vì &mut PgConnection; clippy disallowed-methods cấm PgPool::connect và Connection::connect ngoài kaori-db. (4) Db::tenant_retry thử lại tối đa ba lần với 40001 và 40P01 rồi mới trả DB.RETRY; TenantTx mở span có tenant_id; AdminTx do nhân viên mở ghi vào nhật ký kiểm toán. | S1 (1, 4) · trước khi gộp bản gốc MIG-151 (2) · S1 (3) · kaori-db, kaori-auth | Đề xuất | Đã kiểm trong mã |
## 3. Định danh và truy cập

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-005 | **Không có bước đồng ý chính sách khi tạo tài khoản**<br>Form đăng ký không có ô đồng ý; liên kết Chính sách bảo mật ở trang đăng nhập chưa trỏ tới đâu; không có bảng lưu bằng chứng đồng ý. | Cao | Hai văn bản bắt buộc có phiên bản; backend từ chối đăng ký thiếu sự đồng ý; token chưa đồng ý chỉ gọi được endpoint chính sách; bản ghi đồng ý chỉ ghi thêm; đồng ý lại khi chính sách đổi. | S1 · kaori-auth | Đã có đặc tả | Đã kiểm trong mã |
| GAP-006 | **Hai cổng dùng chung kho đăng nhập của trình duyệt**<br>Đăng nhập cổng quản trị ở một tab làm tab doanh nghiệp bị đăng xuất. | Thấp | Mỗi cổng một kho token riêng (khoá lưu khác nhau) và một hàm làm mới token riêng; token của cổng này không dùng được ở cổng kia (đã được backend kiểm theo loại token). | S1 · frontend | Đề xuất | Đã gặp khi chạy thật |
| GAP-007 | **Xác thực nhiều lớp của người dùng doanh nghiệp chưa hoạt động trọn vẹn**<br>Có endpoint thiết lập xác thực nhiều lớp cho người dùng doanh nghiệp nhưng cửa vào chưa định tuyến, và bước đăng nhập không kiểm. | Trung bình | Đăng nhập hai bước dùng chung cho cả hai cổng. Doanh nghiệp đặt chính sách: bắt buộc với `MANAGER`, tuỳ chọn với vai khác. Product Owner chốt mặc định. | S1 · kaori-auth | Đề xuất | Agent báo, chưa kiểm lại |
| GAP-008 | **Đăng xuất không thu hồi được token**<br>Đăng xuất chỉ xoá token ở trình duyệt; token truy cập vẫn dùng được tới khi hết hạn. | Trung bình | Mỗi lần đăng nhập là một phiên có mã; token mang mã phiên; đăng xuất và rút lại sự đồng ý thu hồi phiên; lớp cửa vào kiểm phiên qua bộ đệm. | S1 · kaori-auth | Đề xuất | Agent báo, chưa kiểm lại |
## 4. Tổ chức doanh nghiệp

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-009 | **Chưa mô hình hoá được doanh nghiệp ở nhiều nước**<br>Pháp nhân chưa có cột quốc gia, tiền tệ hạch toán, nơi lưu dữ liệu. Quyền chỉ có hai mức: một pháp nhân, hoặc quản trị toàn hệ thống. | Cao | Thêm `country_code`, `base_currency`, `locale`, `home_cell` cho pháp nhân; bảng tỉ giá theo ngày. Phiên làm việc mang phạm vi pháp nhân lấy từ quyền đã cấp; policy RLS so với phạm vi đó. Báo cáo hợp nhất chỉ đọc số liệu tổng hợp. | S1 (phạm vi trong token) · S3 (cột và quyền) | Đề xuất | Đã kiểm trong mã |
## 5. Dữ liệu và pipeline

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-024 | **Dữ liệu chỉ vào được bằng tệp tải lên; chưa nhập được hoá đơn điện tử**<br>Chưa có kết nối trực tiếp tới phần mềm kế toán, bán hàng, quản lý khách hàng của doanh nghiệp. | Trung bình | Thêm cổng `Connector`: mỗi nguồn là một bộ nối đưa dữ liệu vào tầng Bronze theo đúng đường của tệp tải lên. Ưu tiên một: nhập hoá đơn điện tử dạng XML theo định dạng của cơ quan thuế (Nghị định 70/2025/NĐ-CP), vì mọi doanh nghiệp đều có và dữ liệu đã chuẩn hoá. Sau đó nhập qua API và webhook; kết nối theo từng phần mềm kế toán, bán hàng làm theo nhu cầu của khách. | Sau S4 · kaori-pipeline | Đề xuất | Theo tài liệu |
| GAP-034 | **Tầng Silver chưa che dữ liệu cá nhân**<br>Tài liệu kiến trúc mô tả bước che dữ liệu cá nhân ở tầng Silver và mã xuất tệp ghi chú rằng Silver đã được che, nhưng danh mục luật làm sạch không có luật che nào; tệp Silver và Gold tải về có thể chứa dữ liệu cá nhân nguyên văn. | Cao | Bước che dữ liệu cá nhân là bước bắt buộc của pipeline Silver (K-5): nhận diện cột chứa thư điện tử, số điện thoại, số giấy tờ, họ tên theo tên cột và theo mẫu dữ liệu; thay bằng giá trị băm có khoá riêng của tenant để vẫn nối được bảng. Bản gốc chỉ nằm ở tầng Bronze, quyền đọc hạn chế. Tệp xuất chỉ chứa dữ liệu đã che, trừ khi người có quyền yêu cầu bản không che và việc đó được ghi kiểm toán. | S4 · kaori-pipeline | Đề xuất | Agent báo, chưa kiểm lại |
| GAP-035 | **Chưa có quản trị dữ liệu**<br>Hệ thống có nạp, làm sạch, chấm chất lượng và dấu vết làm sạch từng luật, nhưng chưa có danh mục tập dữ liệu, chủ sở hữu, phân loại mức nhạy cảm, lịch sử chất lượng hay thời hạn lưu. | Cao | Danh mục dữ liệu trong `kaori-pipeline`: mỗi tập dữ liệu có chủ sở hữu (một người dùng), mức nhạy cảm (công khai, nội bộ, mật, dữ liệu cá nhân), điểm chất lượng theo từng lần nạp, nguồn gốc nối với dấu vết làm sạch đã có, thời hạn lưu và việc định kỳ xoá khi hết hạn. Mức nhạy cảm quyết định quyền xem và việc che dữ liệu. Thiết kế các trường để ánh xạ được sang khung trưởng thành quản trị dữ liệu quốc gia khi ban hành. | S4 và sau S4 · kaori-pipeline | Đề xuất | Theo tài liệu |
## 6. Phân tích và insight

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-020 | **Cờ tin cậy của dự đoán tự mâu thuẫn**<br>Cờ chỉ dựa vào khả năng xếp hạng. Trên dữ liệu thật, giao diện báo đủ tin trong khi mô hình chỉ ngang đoán bừa. | Cao | Cờ tin cậy cần đủ năm điều kiện: AUC ≥ 0,65; nhóm nguy cơ cao trúng ≥ 1,2 lần đoán bừa; nhóm có ≥ 30 khách; nhóm ≤ 40% số khách; mức hơn tối đa có thể đạt (1 / tỉ lệ rời bỏ) ≥ 1,2. Khoảng thời gian định nghĩa rời bỏ suy ra từ dữ liệu. Chi tiết: PLAN-GAPS mục 3. | Lát phân tích | Đã quyết, có kế hoạch | Đã gặp khi chạy thật |
| GAP-021 | **Chấm điểm khách hàng sập khi dữ liệu trùng nhiều**<br>Khi một giá trị chiếm quá một phần năm số khách, mọi khách nhận cùng điểm giữa ở chiều đó và không ai bị xếp nguy cơ cao. | Trung bình | Chấm theo hạng phần trăm, khách bằng nhau lấy hạng trung bình. Đã sửa ở hệ thống hiện tại; mang đúng cách chấm này sang bản mới. | Lát phân tích | Đã sửa ở hệ thống cũ (PR #460, chưa gộp) | Đã gặp khi chạy thật |
| GAP-022 | **Phần phân tích phải được xây lại mà khách không mất tính năng**<br>Dự đoán rời bỏ, phân nhóm, thống kê hiện viết bằng Python và không nằm trong tám lát cắt đầu. | Cao | Động cơ cũ tiếp tục phục vụ sau lớp cửa vào; bản Rust thay theo bốn lát A1 tới A4 ngay sau S4, mỗi lát qua phép so tương đương trên bộ dữ liệu mẫu rồi mới tắt phần tương ứng của động cơ cũ. Chi tiết: PLAN-GAPS mục 2. | Lát A1–A4, sau S4 | Đã quyết, có kế hoạch | Theo tài liệu |
| GAP-023 | **Đánh giá mức trưởng thành chưa đối chiếu được với chuẩn quốc gia**<br>Phân hệ đánh giá theo năm trục riêng; chưa có ánh xạ sang sáu trụ cột của bộ chỉ số DBI. | Trung bình | Lập bảng ánh xạ từng trục của Kaori sang trụ cột DBI; xuất được báo cáo theo khung DBI từ cùng dữ liệu đánh giá. Cần đối chiếu văn bản gốc của Quyết định 2158/QĐ-BTTTT. | Sau S4 | Đề xuất | Theo tài liệu |
## 7. Trợ lý AI và cửa LLM

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-013 | **Cờ lưu dữ liệu trong nước không được đọc khi chọn mô hình**<br>Tên cờ `data_residency_strict` chỉ xuất hiện trong chú thích của cửa LLM, không có trong logic định tuyến. | Cao | Chính sách chọn mô hình là một hàm thuần: đầu vào gồm cờ lưu trong nước, consent của tenant, lựa chọn của lượt gọi, có dữ liệu cá nhân hay không; đầu ra là nhà cung cấp. Cờ lưu trong nước thắng mọi thứ. Kiểm thử bảng chân trị mang mã K-4. | S5 · kaori-llm | Đề xuất | Đã kiểm trong mã |
| GAP-014 | **Không có lựa chọn dùng mô hình ngoài cho từng lượt gọi**<br>Tài liệu kiến trúc mô tả consent hai tầng (tenant và từng lượt gọi) nhưng mã không có trường `prefer_external`. | Trung bình | Thêm trường lựa chọn của lượt gọi vào yêu cầu suy luận; mặc định là không. Gọi ra ngoài chỉ khi cả hai tầng cùng đồng ý. | S5 · kaori-llm | Đề xuất | Đã kiểm trong mã |
| GAP-015 | **Hai nơi ghi ngân sách AI, chỉ một nơi được ép**<br>Màn hình cài đặt AI ghi `monthly_budget_cents`; việc chặn khi hết ngân sách lại đọc hạn mức `llm_budget_cents_external`. Số người dùng đặt có thể không có tác dụng. | Trung bình | Một nguồn ngân sách duy nhất cho mỗi tenant. Màn hình cài đặt đọc và ghi đúng nguồn đó; hết ngân sách thì chuyển về mô hình nội bộ và báo cho người dùng. | S5 · kaori-llm | Đề xuất | Đã kiểm trong mã |
| GAP-016 | **Che dữ liệu cá nhân trước khi gọi ra ngoài chưa đủ**<br>Việc che chỉ đi một chiều (không khôi phục khi nhận trả lời) và chưa che họ tên. | Cao | Che theo từng lượt gọi có bảng ánh xạ: thay bằng nhãn trước khi gửi, khôi phục khi nhận. Bộ nhận diện gồm thư điện tử, số điện thoại, số giấy tờ, họ tên tiếng Việt. Kiểm thử mang mã K-5 chặn và đọc lượt gọi ra ngoài. | S5 · kaori-llm | Đề xuất | Agent báo, chưa kiểm lại |
| GAP-017 | **Nhãn công bố nội dung AI chưa tới người dùng ở trợ lý**<br>Backend phát sự kiện công bố nhưng giao diện trợ lý không xử lý; khung trợ lý chưa gắn vào cổng doanh nghiệp. | Trung bình | Giao diện hiển thị nhãn AI từ sự kiện công bố ở mọi câu trả lời; khung trợ lý là thành phần của khung cổng doanh nghiệp. Ca kiểm thử giao diện mang mã K-24. | S5 · frontend | Đề xuất | Agent báo, chưa kiểm lại |
| GAP-018 | **Bộ kiểm tra an toàn đầu vào và đầu ra không nằm trên đường suy luận chính**<br>Có mô-đun kiểm tra an toàn nhưng endpoint suy luận chính không gọi tới. | Trung bình | Một đường ống cố định cho mọi lượt gọi: kiểm đầu vào, chọn mô hình, che dữ liệu, gọi, kiểm lược đồ đầu ra, kiểm đầu ra, ghi kiểm toán. Không có đường tắt. | S5 · kaori-llm | Đề xuất | Agent báo, chưa kiểm lại |
| GAP-019 | **Nhánh từ chối khi thiếu căn cứ gần như không bao giờ chạy**<br>Điểm phủ tri thức cộng dồn độ tương đồng của nhiều trích dẫn, nên nhiều trích dẫn yếu vẫn vượt ngưỡng. | Cao | Đặt ngưỡng tối thiểu cho từng trích dẫn và lấy trích dẫn tốt nhất làm căn cứ. Bộ câu hỏi ngoài kho tri thức trong kiểm thử AI phải bị từ chối toàn bộ. | S5 · kaori-llm | Đề xuất | Theo tài liệu |
## 8. Tài liệu, hợp đồng và phê duyệt

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-026 | **Uỷ quyền duyệt không được xét khi duyệt**<br>Có chức năng tạo uỷ quyền duyệt nhưng bước xác định người duyệt không tính tới uỷ quyền đang hiệu lực. | Trung bình | Hàm xác định người được duyệt trả cả người được uỷ quyền còn hiệu lực; bản ghi duyệt ghi rõ duyệt thay ai. Ca kiểm thử cho uỷ quyền hết hạn và bị thu hồi. | S6 · kaori-documents | Đề xuất | Agent báo, chưa kiểm lại |
| GAP-027 | **Hợp đồng không có bước hết hạn và chấm dứt**<br>Vòng đời hợp đồng dừng ở ký; không có endpoint hay việc định kỳ cho hết hạn và chấm dứt. | Trung bình | Bổ sung trạng thái hết hạn và chấm dứt; việc định kỳ chuyển trạng thái theo ngày hiệu lực và nhắc trước hạn. | S6 · kaori-documents | Đề xuất | Agent báo, chưa kiểm lại |
## 9. Quy trình

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-028 | **Vận hành quy trình chỉ có API, chưa có màn hình**<br>Theo dõi lần chạy, dừng lần chạy, hàng đợi lỗi, danh mục node có endpoint nhưng không có màn hình tương ứng. | Trung bình | Màn hình vận hành quy trình: danh sách lần chạy, trạng thái từng bước, nút dừng, việc trong hàng đợi lỗi kèm lý do và nút chạy lại. | S6 · frontend | Đề xuất | Agent báo, chưa kiểm lại |
| GAP-036 | **Chưa có tác tử AI thực hiện việc trong quy trình**<br>Trợ lý AI trả lời câu hỏi và gọi công cụ đọc dữ liệu; quy trình chạy được các node có sẵn; chưa có tác tử AI tự thực hiện việc nhiều bước với quyền hạn và ngân sách riêng. | Trung bình | Tác tử là một loại node của quy trình: khai mục tiêu, danh sách công cụ được phép, ngân sách token và thời gian, loại tác động (K-17). Mỗi tác tử chạy bằng một danh tính máy riêng với phạm vi tenant thu hẹp; công cụ nhận danh tính từ ngữ cảnh, không từ tham số của mô hình (K-16). Bước có tác động không đảo ngược dừng chờ người duyệt (K-23). Mọi hành động ghi vào nhật ký kiểm toán; tác tử có trong sổ đăng ký cách dùng AI (K-22). Đo giá trị theo quy trình (BR-009). | S6 và sau S6 · kaori-workflow, kaori-llm | Đề xuất | Theo tài liệu |
## 10. Quyết định, rủi ro, chiến lược

| Mã | Khoảng trống và hiện trạng | Tác động | Giải pháp | Làm ở | Trạng thái | Căn cứ |
|---|---|---|---|---|---|---|
| GAP-025 | **Ghi được quyết định nhưng chưa đo được kết quả của nó**<br>Sổ quyết định lưu ai quyết định gì; chưa có bước tự đo lại chỉ số sau khi hành động. | Cao | Mỗi hành động theo một phát hiện khai chỉ số theo dõi và kỳ đo lại. Việc định kỳ đo chỉ số ở cuối kỳ và ghi kết quả cạnh quyết định. Báo cáo giá trị lấy từ đó. | S7 · sau lát phân tích | Đề xuất | Theo tài liệu |
## 11. Cách thêm một khoảng trống

1. Thêm một mục vào `docs/source/data/gaps.json` với mã kế tiếp và đủ các trường: `area` (mã phân hệ hoặc `CHUNG`), `title`, `current`, `verified`, `impact`, `solution`, `where`, `related`, `status`.
2. Chạy `kdocs sync`. Khoảng trống hiện ở trang này và ở mục "Khoảng trống và giải pháp" trong FDD của phân hệ.
3. Khi giải pháp đã chạy được, đổi `status` và ghi PR hoặc lát cắt đã làm.
