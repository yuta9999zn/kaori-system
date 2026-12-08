---
code: RTM
title: "Ma trận truy vết yêu cầu"
doc_type: test
version: 0.8.0
status: in_review
updated: 2026-12-08
source: docs/source/pages/test/RTM.md
hash: sha256:dd565b29c4c33196d2c3314daaccb2aa1aecf32484f3c3e498230b4e0ef02171
---

# Ma trận truy vết yêu cầu

Mỗi yêu cầu chức năng được nối tới use case thực hiện nó, màn hình phục vụ nó và số ca kiểm thử kiểm nó. Yêu cầu ghi "chưa có use case" là khoảng trống cần bổ sung trước khi lát cắt tương ứng của bản xây lại bắt đầu.

## 1. Yêu cầu mức BRD

Mỗi yêu cầu nghiệp vụ, phi chức năng và ràng buộc được nối tới tài liệu thực hiện nó, bất biến bảo vệ nó, hoặc khoảng trống đang chờ làm.

| Mã | Yêu cầu | Mô tả | Ưu tiên | Nguồn | Thực hiện ở |
|---|---|---|---|---|---|
| BR-001 | **Đưa dữ liệu rời rạc về một nơi** | Doanh nghiệp nạp được dữ liệu từ tệp bảng tính và tài liệu mà không cần kỹ sư dữ liệu. | Must | PRN-02 | [FDD-DATA](FDD-DATA.md); GAP-024 |
| BR-002 | **Dữ liệu được làm sạch và chấm chất lượng** | Dữ liệu được chuẩn hoá, khử trùng, che dữ liệu cá nhân và chấm điểm chất lượng trước khi dùng. | Must | PRN-02 | [FDD-DATA](FDD-DATA.md); GAP-034 |
| BR-003 | **Phát hiện và đề xuất hành động** | Hệ thống chỉ ra điều đáng chú ý trong dữ liệu và đề xuất hành động cụ thể, kèm mức tin cậy. | Must | PRN-01, PRN-03 | [FDD-ANALYSIS](FDD-ANALYSIS.md), [FDD-AI](FDD-AI.md); GAP-020 |
| BR-004 | **Ghi nhận quyết định và kết quả** | Mỗi quyết định theo đề xuất được ghi lại cùng người quyết định, hành động và kết quả đo được. | Must | PRN-01, PRN-04 | [FDD-DECISION](FDD-DECISION.md); GAP-025 |
| BR-005 | **Số hoá quy trình và phê duyệt** | Quy trình nghiệp vụ được mô hình hoá, chạy và theo dõi được; bước cần duyệt có người duyệt. | Should | PRN-04 | [FDD-WORKFLOW](FDD-WORKFLOW.md); GAP-028 |
| BR-006 | **Quản lý tài liệu và hợp đồng** | Tài liệu của doanh nghiệp có kho lưu, phiên bản, phân loại; hợp đồng có vòng đời và chữ ký. | Should | docs/ba/1.2_BRD_Business_Requirements_Document.md | [FDD-DOCS](FDD-DOCS.md); GAP-026, GAP-027 |
| BR-007 | **Trợ lý AI trả lời dựa trên dữ liệu của doanh nghiệp** | Người dùng hỏi bằng ngôn ngữ tự nhiên và nhận câu trả lời có dẫn nguồn; thiếu nguồn thì hệ thống từ chối. | Should | PRN-03 | [FDD-AI](FDD-AI.md); GAP-019 |
| BR-008 | **Đánh giá mức trưởng thành số** | Doanh nghiệp được đánh giá mức trưởng thành số theo các trục, đối chiếu được với bộ chỉ số DBI và khung trưởng thành quản trị dữ liệu quốc gia khi ban hành; có điểm, khoảng cách so với ngành và lộ trình từng bước. | Should | PRN-07, TRENDS XH-01, XH-02 | [FDD-ANALYSIS](FDD-ANALYSIS.md); GAP-023 |
| BR-009 | **Đo giá trị nền tảng mang lại** | Báo cáo doanh thu giữ được, chi phí tiết kiệm và tỉ suất hoàn vốn theo kỳ, đo theo từng quy trình được số hoá hoặc giao cho AI. | Should | PRN-01, PRN-07, TRENDS XH-04 | [FDD-ANALYSIS](FDD-ANALYSIS.md), [FDD-DECISION](FDD-DECISION.md); GAP-025 |
| BR-010 | **Tổ chức nhiều cấp** | Mô hình hoá tập đoàn, mảng kinh doanh, pháp nhân, chi nhánh, phòng ban; phân quyền theo từng cấp. | Must | PRN-08 | [FDD-ORG](FDD-ORG.md); GAP-009 |
| BR-011 | **Xem hợp nhất theo phạm vi** | Người có thẩm quyền xem số liệu hợp nhất của các pháp nhân trong phạm vi được cấp. | Should | PRN-08 | [FDD-ORG](FDD-ORG.md); GAP-009 |
| BR-012 | **Tuân thủ quy định về AI và dữ liệu** | Phân loại rủi ro của từng cách dùng AI và từng tác tử AI, giám sát của con người, minh bạch, hồ sơ mô hình, sổ sự cố. | Must | PRN-04, PRN-05, TRENDS XH-05 | [FDD-COMPLIANCE](FDD-COMPLIANCE.md); K-22 tới K-26 |
| BR-013 | **Tính cước theo mức sử dụng thật** | Đơn vị tính cước là số khách hàng duy nhất mỗi tháng của doanh nghiệp; có hạn mức theo gói. | Must | K-11 | [FDD-PLATFORM](FDD-PLATFORM.md); K-11 |
| BR-014 | **Quản trị nền tảng** | Nhân viên Kaori quản lý workspace, gói cước, hạn mức, cấu hình mô hình AI và an ninh. | Must | docs/ba/1.2_BRD_Business_Requirements_Document.md | [FDD-PLATFORM](FDD-PLATFORM.md) |
| BR-015 | **Đồng ý chính sách trước khi có tài khoản** | Không tài khoản nào dùng được hệ thống khi chưa đồng ý phiên bản hiện hành của Điều khoản sử dụng và Chính sách bảo vệ dữ liệu cá nhân; hệ thống lưu bằng chứng của từng lần đồng ý. | Must | CR-007, SRS-CONSENT | [SRS-CONSENT](SRS-CONSENT.md); GAP-005 |
| BR-016 | **Quản trị dữ liệu doanh nghiệp** | Doanh nghiệp biết mình có những tập dữ liệu nào, ai chịu trách nhiệm, mức nhạy cảm, chất lượng theo thời gian, nguồn gốc và thời hạn lưu của từng tập. | Must | TRENDS XH-02 | [FDD-DATA](FDD-DATA.md); GAP-035 |
| BR-017 | **Tác tử AI làm việc dưới giám sát** | AI thực hiện được các việc nhiều bước trong quy trình với quyền hạn, ngân sách và danh tính riêng; bước có tác động không đảo ngược phải có người duyệt; mọi hành động của tác tử được ghi lại. | Should | TRENDS XH-03, XH-05 | [FDD-WORKFLOW](FDD-WORKFLOW.md), [FDD-AI](FDD-AI.md); GAP-036 |
| BR-018 | **Nhập hoá đơn điện tử và nguồn dữ liệu chuẩn** | Doanh nghiệp đưa dữ liệu vào trực tiếp từ hoá đơn điện tử và các nguồn chuẩn khác, không phải xuất bảng tính thủ công. | Should | TRENDS XH-07 | [FDD-DATA](FDD-DATA.md); GAP-024 |
| BR-019 | **Số liệu môi trường, xã hội, quản trị (ESG)** | Doanh nghiệp gom, kiểm chất lượng và báo cáo được số liệu ESG theo chuẩn mực trong nước khi ban hành. | Could | TRENDS XH-08 | GAP-037 |
| BR-020 | **Khả chuyển dữ liệu** | Doanh nghiệp xuất được toàn bộ dữ liệu của mình theo định dạng mở và kết nối được với hệ thống khác qua API có tài liệu. | Should | TRENDS XH-09 | [API](API.md); GAP-038 |
| NFR-001 | **Cách ly tenant** | Không request nào đọc hoặc ghi được dữ liệu của tenant khác. Ép ở tầng cơ sở dữ liệu bằng RLS và ở kiểu dữ liệu của mã. | Must | K-1, K-12 | [ARCH](ARCH.md) mục 6; K-1; GAP-001 |
| NFR-002 | **Dữ liệu ở đúng nơi** | Dữ liệu gốc và dữ liệu cá nhân của một pháp nhân chỉ nằm ở vùng được chỉ định cho pháp nhân đó. | Must | DEPLOY-AWS | [DEPLOY-AWS](DEPLOY-AWS.md) mục 5; GAP-009, GAP-033 |
| NFR-003 | **Scale ngang** | Tăng số bản chạy của tiến trình mà không đổi mã; việc nặng tách khỏi đường phục vụ request. | Must | ARCH | [ARCH](ARCH.md) mục 3; GAP-003 |
| NFR-004 | **Di động giữa các môi trường** | Cùng một image chạy trên máy lập trình, một máy chủ đơn và trên cloud; khác nhau chỉ ở cấu hình. | Must | ARCH | [ARCH](ARCH.md) mục 1 và 2 |
| NFR-005 | **Quan sát được** | Mỗi request có một dòng log có cấu trúc kèm mã dấu vết và tenant; mỗi lỗi có mã tra cứu. | Must | ERR-LOG, K-19 | [ERR-LOG](ERR-LOG.md) mục 5 và 6 |
| NFR-006 | **Lỗi nhất quán** | Mọi lỗi trả cùng một định dạng RFC 7807; nguyên nhân gốc không lộ ra ngoài. | Must | K-14 | [ERR-LOG](ERR-LOG.md) mục 2 tới 4; GAP-002 |
| NFR-007 | **Thử lại an toàn** | Gửi lại một request ghi dữ liệu với cùng Idempotency-Key không tạo bản ghi trùng. | Must | K-13 | K-13; [TEST-UNIT](TEST-UNIT.md) |
| NFR-008 | **Bảo vệ dữ liệu cá nhân** | Dữ liệu cá nhân được che trước khi gửi ra ngoài và không xuất hiện trong log. | Must | K-5 | K-5; GAP-016, GAP-034 |
| NFR-009 | **Kiểm toán được** | Mọi quyết định tự động và mọi lượt gọi AI có bản ghi chỉ ghi thêm. | Must | K-6 | K-6 |
| NFR-010 | **Độ chính xác số liệu** | Tiền và tỉ lệ dùng số thập phân chính xác, không dùng số thực dấu phẩy động. | Must | K-9 | K-9; [REBUILD-RUST](REBUILD-RUST.md) mục 3.1 |
| NFR-011 | **Đa ngôn ngữ** | Giao diện có tiếng Việt, Anh, Nhật, Hàn, Trung; thông báo dịch theo mã. | Should | frontend/lib/i18n | [WEB](WEB.md) mục 6 |
| NFR-012 | **Nhiều múi giờ và tiền tệ** | Ngày giờ hiển thị theo múi giờ của chi nhánh; số liệu hợp nhất quy về một tiền tệ có ghi tỉ giá. | Should | DEPLOY-AWS | [DEPLOY-AWS](DEPLOY-AWS.md) mục 5; GAP-009 |
| NFR-013 | **Khôi phục sau sự cố** | Có sao lưu và quy trình khôi phục được diễn tập; mục tiêu theo từng loại sự cố đã chốt ở DEPLOY-AWS mục 8 (CR-008). | Must | DEPLOY-AWS | [DEPLOY-AWS](DEPLOY-AWS.md) mục 8; GAP-011 |
| NFR-014 | **Một kho bí mật** | Bí mật ở môi trường production chỉ nằm trong kho bí mật, không nằm trong biến môi trường hay mã nguồn. | Must | K-18 | [ARCH](ARCH.md) mục 2 (`SecretStore`); K-18 |
| NFR-015 | **Bằng chứng đồng ý không sửa được** | Bản ghi đồng ý và các phiên bản chính sách đã phát hành chỉ ghi thêm; không sửa, không xoá. | Must | SRS-CONSENT | [SRS-CONSENT](SRS-CONSENT.md) mục 2 và 4 |
| CON-001 | **Backend viết bằng Rust** | Đích cuối: toàn bộ backend viết bằng Rust, không còn Java hay Python. Trong giai đoạn chuyển, động cơ phân tích Python còn phục vụ cho tới khi lát A4 nghiệm thu (CON-004). | Must | CR-002 | [REBUILD-RUST](REBUILD-RUST.md) |
| CON-002 | **Frontend là Next.js** | Giữ frontend Next.js; cổng doanh nghiệp duy nhất là /p2. | Must | CR-001, CR-002 | [WEB](WEB.md); CR-001 |
| CON-003 | **Postgres là cơ sở dữ liệu chính** | Giữ schema và RLS hiện có. | Must | REBUILD-RUST | [DOMAIN](DOMAIN.md) |
| CON-004 | **Phần phân tích xây sau** | Các động cơ phân tích hiện viết bằng Python được xây lại sau, theo bốn lát A1 tới A4; trong lúc chờ, động cơ cũ tiếp tục phục vụ sau lớp cửa vào. | Must | CR-003, CR-009 | [PLAN-GAPS](PLAN-GAPS.md) mục 2 |
| CON-005 | **Chưa có hạ tầng AWS** | Hệ thống phải chạy đầy đủ không cần dịch vụ cloud nào, và chuyển lên AWS chỉ bằng đổi cấu hình và thêm bộ nối. | Must | CR-006 | [ARCH](ARCH.md) |
| CON-006 | **Mô hình AI nội bộ là mặc định** | Không gọi nhà cung cấp AI bên ngoài khi khách chưa đồng ý. | Must | K-4 | K-4; GAP-013 |
| CON-007 | **Tài liệu đi trước mã** | Lát cắt nào của bản xây lại cũng bắt đầu từ tài liệu đã duyệt của lát đó. | Must | DOC-CONTROL | [DOC-CONTROL](DOC-CONTROL.md), [AGENT-OPS](AGENT-OPS.md) |
## 2. Yêu cầu chức năng theo phân hệ

### IDENTITY · Định danh và truy cập

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-IDENTITY-001 | Đăng nhập bằng email và mật khẩu | Một phần | UC-IDENTITY-01 | — | 6 |
| FR-IDENTITY-002 | Khoá tạm khi đăng nhập sai | Đã có | UC-IDENTITY-01, UC-IDENTITY-10 | — | 11 |
| FR-IDENTITY-003 | Cấp JWT có thời hạn (EdDSA) | Đã có | UC-IDENTITY-01 | — | 6 |
| FR-IDENTITY-004 | Làm mới token có xoay vòng | Một phần | UC-IDENTITY-05 | — | 7 |
| FR-IDENTITY-005 | Đăng xuất thu hồi phiên | Một phần | UC-IDENTITY-05 | — | 7 |
| FR-IDENTITY-006 | Yêu cầu đặt lại mật khẩu | Chưa có | UC-IDENTITY-03 | — | 6 |
| FR-IDENTITY-007 | Đặt lại mật khẩu bằng token | Một phần | UC-IDENTITY-03 | — | 6 |
| FR-IDENTITY-008 | Đổi mật khẩu khi đang đăng nhập | Chưa có | UC-IDENTITY-07 | — | 3 |
| FR-IDENTITY-009 | Đặt mật khẩu lần đầu khi nhận lời mời | Một phần | UC-IDENTITY-04 | — | 6 |
| FR-IDENTITY-010 | Kích hoạt workspace bằng activation key | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-011 | Đăng nhập SSO qua Google | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-012 | SSO chỉ cho người đã được mời | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-013 | Đăng nhập SSO qua Microsoft | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-014 | Kiểm token và phiên mỗi request | Đã có | **chưa có use case** | — | — |
| FR-IDENTITY-015 | Danh tính chỉ lấy từ token đã kiểm | Đã có | **chưa có use case** | — | — |
| FR-IDENTITY-016 | Lỗi xác thực theo RFC 7807 | Đã có | **chưa có use case** | — | — |
| FR-IDENTITY-017 | RBAC bốn vai trò doanh nghiệp | Đã có | UC-IDENTITY-06 | — | 4 |
| FR-IDENTITY-018 | Màn hình quản lý vai trò thành viên | Một phần | UC-IDENTITY-06 | — | 4 |
| FR-IDENTITY-019 | MFA TOTP cho người dùng doanh nghiệp | Một phần | UC-IDENTITY-10 | — | 5 |
| FR-IDENTITY-020 | Xoay khoá mã hoá trường dữ liệu | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-021 | Vai trò chức năng theo phòng ban | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-022 | ABAC và mô phỏng chính sách | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-023 | Vai trò tuỳ chỉnh | Hoãn | **chưa có use case** | — | — |
| FR-IDENTITY-024 | Nhật ký sự kiện phân quyền | Chưa có | **chưa có use case** | — | — |
| FR-IDENTITY-025 | Quyền đi trong token theo pháp nhân | Đã có | **chưa có use case** | — | — |
| FR-IDENTITY-026 | Đồng ý chính sách khi nhận lời mời | Một phần | UC-IDENTITY-04, UC-IDENTITY-08 | — | 10 |
| FR-IDENTITY-027 | Đồng ý ở lần đăng nhập đầu | Một phần | UC-IDENTITY-09 | — | 5 |
| FR-IDENTITY-028 | Chặn tài khoản chưa đồng ý | Đã có | UC-IDENTITY-09 | — | 5 |
| FR-IDENTITY-029 | Đồng ý lại khi chính sách đổi | Đã có | UC-IDENTITY-09 | — | 5 |
| FR-IDENTITY-030 | Lưu bằng chứng đồng ý | Đã có | UC-IDENTITY-08, UC-IDENTITY-09 | — | 9 |
| FR-IDENTITY-031 | Rút lại sự đồng ý | Chưa có | **chưa có use case** | — | — |
| FR-IDENTITY-032 | Xem toàn văn chính sách công khai | Một phần | UC-IDENTITY-08 | — | 4 |
| FR-IDENTITY-033 | Đổi pháp nhân làm việc | Một phần | UC-IDENTITY-11 | — | 3 |
| FR-IDENTITY-034 | Xem hồ sơ và quyền của mình | Một phần | UC-IDENTITY-11 | — | 3 |
| FR-IDENTITY-035 | Sửa hồ sơ của mình | Chưa có | **chưa có use case** | — | — |
| FR-IDENTITY-036 | Xem và thu hồi phiên của mình | Chưa có | **chưa có use case** | — | — |
| FR-IDENTITY-037 | Refresh token trong cookie | Chưa có | UC-IDENTITY-05 | — | 7 |
| FR-IDENTITY-038 | Bắt buộc bật MFA lần đầu | Chưa có | UC-IDENTITY-10 | — | 5 |
| FR-IDENTITY-039 | Đổi quyền có hiệu lực ngay | Đã có | UC-IDENTITY-05 | — | 7 |
| FR-IDENTITY-040 | Giới hạn tần suất route xác thực | Đã có | UC-IDENTITY-01 | — | 6 |
| FR-IDENTITY-041 | Ghi nhật ký xác thực | Đã có | **chưa có use case** | — | — |
| FR-IDENTITY-042 | Ghi kiểm toán lần bị từ chối quyền | Chưa có | **chưa có use case** | — | — |
| FR-IDENTITY-043 | Route xác thực theo origin của cổng | Chưa có | **chưa có use case** | — | — |

### ORG · Tổ chức doanh nghiệp

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-ORG-001 | Xem cơ cấu pháp nhân | Một phần | UC-ORG-01 | — | 3 |
| FR-ORG-002 | Quản lý tập đoàn | Hoãn | **chưa có use case** | — | — |
| FR-ORG-003 | Quản lý mảng kinh doanh | Hoãn | **chưa có use case** | — | — |
| FR-ORG-004 | Chuyển pháp nhân sang nút cha khác | Hoãn | **chưa có use case** | — | — |
| FR-ORG-005 | Xem chi nhánh và phòng ban | Chưa có | UC-ORG-01 | — | 3 |
| FR-ORG-006 | Quản lý chi nhánh | Hoãn | **chưa có use case** | — | — |
| FR-ORG-008 | Tạo phòng ban | Hoãn | **chưa có use case** | — | — |
| FR-ORG-009 | Sửa và ngừng phòng ban | Hoãn | **chưa có use case** | — | — |
| FR-ORG-010 | Liệt kê người dùng doanh nghiệp | Một phần | UC-ORG-09 | — | 4 |
| FR-ORG-011 | Mời người dùng | Một phần | UC-ORG-04, UC-ORG-10 | — | 14 |
| FR-ORG-012 | Đổi vai trò người dùng | Chưa có | UC-ORG-05 | — | 7 |
| FR-ORG-013 | Vô hiệu hoá và kích hoạt lại tài khoản | Chưa có | **chưa có use case** | — | — |
| FR-ORG-014 | Trang chi tiết người dùng | Chưa có | **chưa có use case** | — | — |
| FR-ORG-015 | Gợi ý vai trò theo phòng ban | Hoãn | **chưa có use case** | — | — |
| FR-ORG-016 | Onboard nhân viên từ CSV | Hoãn | **chưa có use case** | — | — |
| FR-ORG-017 | Xem và sửa cài đặt doanh nghiệp | Hoãn | **chưa có use case** | — | — |
| FR-ORG-018 | Thương hiệu doanh nghiệp | Hoãn | **chưa có use case** | — | — |
| FR-ORG-019 | Mẫu email theo thương hiệu | Hoãn | **chưa có use case** | — | — |
| FR-ORG-020 | Xem gói cước và mức dùng | Hoãn | **chưa có use case** | — | — |
| FR-ORG-021 | Gửi yêu cầu nâng cấp gói | Hoãn | **chưa có use case** | — | — |
| FR-ORG-022 | Danh mục mẫu ngành | Hoãn | **chưa có use case** | — | — |
| FR-ORG-023 | Khởi tạo tổ chức theo ngành | Hoãn | **chưa có use case** | — | — |
| FR-ORG-024 | Kiểm tra trạng thái bootstrap | Hoãn | **chưa có use case** | — | — |
| FR-ORG-025 | Thu hồi quyền ở một pháp nhân | Một phần | UC-ORG-05 | — | 7 |
| FR-ORG-026 | Danh mục quyền theo vai | Một phần | UC-ORG-11 | — | 2 |
| FR-ORG-027 | Tra cứu nhật ký kiểm toán doanh nghiệp | Chưa có | **chưa có use case** | — | — |
| FR-ORG-028 | Ghi kiểm toán thao tác tổ chức | Đã có | UC-ORG-04, UC-ORG-05 | — | 18 |
| FR-ORG-029 | Xuất bằng chứng đồng ý của người dùng | Chưa có | **chưa có use case** | — | — |
| FR-ORG-030 | Onboarding phía doanh nghiệp | Một phần | UC-ORG-10 | — | 3 |
| FR-ORG-031 | Giới hạn quyền theo chi nhánh, phòng ban | Một phần | UC-ORG-04 | — | 11 |
| FR-ORG-032 | Phát lại lời mời cho người do doanh nghiệp mời | Một phần | **chưa có use case** | — | — |

### DATA · Dữ liệu và pipeline

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-DATA-001 | Tải file dữ liệu bảng | Đã có | UC-DATA-01 | `/p2/pipelines/[id]/step-1-upload`<br>`/p2/pipelines/new`<br>`/p2/pipelines/new/upload` | 6 |
| FR-DATA-002 | Upload nền và poll trạng thái | Đã có | UC-DATA-01 | `/p2/pipelines/[id]/step-1-upload`<br>`/p2/pipelines/new`<br>`/p2/pipelines/new/upload` | 6 |
| FR-DATA-003 | Chống trùng file bằng SHA-256 | Đã có | UC-DATA-01 | `/p2/pipelines/[id]/step-1-upload`<br>`/p2/pipelines/new`<br>`/p2/pipelines/new/upload` | 6 |
| FR-DATA-004 | Lưu Bronze theo từng sheet | Đã có | UC-DATA-01 | `/p2/pipelines/[id]/step-1-upload`<br>`/p2/pipelines/new`<br>`/p2/pipelines/new/upload` | 6 |
| FR-DATA-005 | Nhận diện cột ba bước | Đã có | UC-DATA-02 | `/p2/pipelines/[id]/step-2-columns` | 6 |
| FR-DATA-006 | Từ vựng trường chuẩn | Đã có | UC-DATA-02 | `/p2/pipelines/[id]/step-2-columns` | 6 |
| FR-DATA-007 | Xác nhận và ghi đè ánh xạ | Đã có | UC-DATA-02 | `/p2/pipelines/[id]/step-2-columns` | 6 |
| FR-DATA-008 | Gợi ý luật làm sạch | Đã có | UC-DATA-03 | `/p2/pipelines/[id]/step-3-clean` | 7 |
| FR-DATA-009 | Áp luật và ghi Silver | Đã có | UC-DATA-03 | `/p2/pipelines/[id]/step-3-clean` | 7 |
| FR-DATA-010 | Làm sạch có canh bộ nhớ | Đã có | UC-DATA-03 | `/p2/pipelines/[id]/step-3-clean` | 7 |
| FR-DATA-011 | Scorecard chất lượng 7 chiều | Một phần | UC-DATA-03 | `/p2/pipelines/[id]/step-3-clean` | 7 |
| FR-DATA-012 | Kiểm tra thiên lệch đại diện | Một phần | UC-DATA-03 | `/p2/pipelines/[id]/step-3-clean` | 7 |
| FR-DATA-013 | Cổng chất lượng trước Gold | Chưa có | **chưa có use case** | — | — |
| FR-DATA-014 | Che PII ở tầng Silver | Chưa có | **chưa có use case** | — | — |
| FR-DATA-015 | Dấu vết làm sạch từng luật | Đã có | UC-DATA-04 | `/p2/pipelines/[id]/lineage` | 3 |
| FR-DATA-016 | Tổng hợp Gold theo khách hàng | Đã có | UC-DATA-03 | `/p2/pipelines/[id]/step-3-clean` | 7 |
| FR-DATA-017 | Lịch sử lần chạy pipeline | Đã có | UC-DATA-05 | `/p2/pipelines`<br>`/p2/pipelines/[id]` | 5 |
| FR-DATA-018 | Luồng trạng thái thời gian thực | Một phần | UC-DATA-05 | `/p2/pipelines`<br>`/p2/pipelines/[id]` | 5 |
| FR-DATA-019 | Tổng quan ba tầng dữ liệu | Đã có | UC-DATA-06 | `/p2/data`<br>`/p2/data/bronze`<br>`/p2/data/gold`<br>`/p2/data/silver` | 5 |
| FR-DATA-020 | Duyệt Bronze và Silver | Đã có | UC-DATA-06 | `/p2/data`<br>`/p2/data/bronze`<br>`/p2/data/gold`<br>`/p2/data/silver` | 5 |
| FR-DATA-021 | Duyệt Gold theo khách hàng | Đã có | UC-DATA-06 | `/p2/data`<br>`/p2/data/bronze`<br>`/p2/data/gold`<br>`/p2/data/silver` | 5 |
| FR-DATA-022 | Tải Silver và Gold về máy | Đã có | UC-DATA-07 | `/p2/data/gold`<br>`/p2/data/silver` | 5 |
| FR-DATA-023 | Truy vết file qua ba tầng | Đã có | UC-DATA-06 | `/p2/data`<br>`/p2/data/bronze`<br>`/p2/data/gold`<br>`/p2/data/silver` | 5 |
| FR-DATA-024 | Đóng run làm sạch mồ côi | Đã có | UC-DATA-08 | `/p2/pipelines` | 3 |
| FR-DATA-025 | Auto Database Design | Chưa có | **chưa có use case** | — | — |

### ANALYSIS · Phân tích và insight

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-ANALYSIS-001 | Danh mục mẫu và điều kiện đủ | Đã có | UC-ANALYSIS-01 | `/p2/pipelines/[id]/step-4-analyze`<br>`/p2/pipelines/[id]/step-5-results` | 8 |
| FR-ANALYSIS-002 | Chạy nhiều mẫu trên Silver | Đã có | UC-ANALYSIS-01 | `/p2/pipelines/[id]/step-4-analyze`<br>`/p2/pipelines/[id]/step-5-results` | 8 |
| FR-ANALYSIS-003 | Xem kết quả theo từng mẫu | Đã có | UC-ANALYSIS-01 | `/p2/pipelines/[id]/step-4-analyze`<br>`/p2/pipelines/[id]/step-5-results` | 8 |
| FR-ANALYSIS-004 | Nhận xét AI không chặn số liệu | Đã có | UC-ANALYSIS-01 | `/p2/pipelines/[id]/step-4-analyze`<br>`/p2/pipelines/[id]/step-5-results` | 8 |
| FR-ANALYSIS-005 | Dự báo rời bỏ và backtest | Đã có | UC-ANALYSIS-02 | `/p2/analysis/runs/[id]`<br>`/p2/pipelines/[id]/step-5-results` | 5 |
| FR-ANALYSIS-006 | Khối Kiểm chứng mô hình | Đã có | UC-ANALYSIS-02 | `/p2/analysis/runs/[id]`<br>`/p2/pipelines/[id]/step-5-results` | 5 |
| FR-ANALYSIS-007 | Phân nhóm kèm độ tách nhóm | Đã có | **chưa có use case** | — | — |
| FR-ANALYSIS-008 | Báo cáo dữ liệu thiếu | Đã có | **chưa có use case** | — | — |
| FR-ANALYSIS-009 | Chính sách ngoại lai dùng chung | Đã có | **chưa có use case** | — | — |
| FR-ANALYSIS-010 | Cảnh báo phân phối lệch | Đã có | **chưa có use case** | — | — |
| FR-ANALYSIS-011 | Chẩn đoán mô hình hồi quy | Đã có | **chưa có use case** | — | — |
| FR-ANALYSIS-012 | Phân tích theo ba tầng | Đã có | UC-ANALYSIS-03, UC-ANALYSIS-04 | `/p2/analysis`<br>`/p2/analysis/advanced`<br>`/p2/analysis/basic`<br>`/p2/analysis/intermediate`<br>`/p2/analysis/runs/[id]` | 11 |
| FR-ANALYSIS-013 | Duyệt lần chạy nâng cao | Đã có | UC-ANALYSIS-04 | `/p2/analysis/advanced`<br>`/p2/analysis/runs/[id]` | 6 |
| FR-ANALYSIS-014 | Danh sách và chi tiết lần chạy | Đã có | UC-ANALYSIS-03, UC-ANALYSIS-04 | `/p2/analysis`<br>`/p2/analysis/advanced`<br>`/p2/analysis/basic`<br>`/p2/analysis/intermediate`<br>`/p2/analysis/runs/[id]` | 11 |
| FR-ANALYSIS-015 | Chính sách phạm vi phân tích | Một phần | **chưa có use case** | — | — |
| FR-ANALYSIS-016 | Khung SWOT, 6W, 2H, Fishbone | Đã có | UC-ANALYSIS-05 | `/p2/frameworks`<br>`/p2/frameworks/2h`<br>`/p2/frameworks/6w`<br>`/p2/frameworks/fishbone-ishikawa`<br>`/p2/frameworks/swot` | 5 |
| FR-ANALYSIS-017 | Khung MoM/YoY và khung tuỳ biến | Một phần | UC-ANALYSIS-05 | `/p2/frameworks`<br>`/p2/frameworks/2h`<br>`/p2/frameworks/6w`<br>`/p2/frameworks/fishbone-ishikawa`<br>`/p2/frameworks/swot` | 5 |
| FR-ANALYSIS-018 | Biểu đồ render phía trình duyệt | Một phần | **chưa có use case** | — | — |
| FR-ANALYSIS-019 | Trang chủ doanh nghiệp | Đã có | UC-ANALYSIS-06 | `/p2/dashboard/overview`<br>`/p2/insights/list` | 6 |
| FR-ANALYSIS-020 | Tuỳ chỉnh bố cục dashboard | Một phần | **chưa có use case** | — | — |
| FR-ANALYSIS-021 | Ô North Star | Đã có | UC-ANALYSIS-06 | `/p2/dashboard/overview`<br>`/p2/insights/list` | 6 |
| FR-ANALYSIS-022 | Insight từ lần phân tích gần nhất | Đã có | UC-ANALYSIS-06 | `/p2/dashboard/overview`<br>`/p2/insights/list` | 6 |
| FR-ANALYSIS-023 | Tạo insight và chi tiết insight | Một phần | **chưa có use case** | — | — |
| FR-ANALYSIS-024 | Đánh giá sức khoẻ doanh nghiệp | Đã có | UC-ANALYSIS-07 | `/p2/maturity` | 5 |
| FR-ANALYSIS-025 | NOV theo tháng và trạng thái ROI | Đã có | UC-ANALYSIS-08 | `/p2/economics` | 4 |

### AI · Trợ lý AI và cửa LLM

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

### DOCS · Tài liệu, hợp đồng và phê duyệt

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-DOCS-001 | Thư mục phân cấp trong kho | Đã có | UC-DOCS-01 | `/p2/documents` | 6 |
| FR-DOCS-002 | Liệt kê và tải file trong thư mục | Đã có | UC-DOCS-01 | `/p2/documents` | 6 |
| FR-DOCS-003 | Ngày nghiệp vụ, cây thời gian, tìm kiếm | Một phần | **chưa có use case** | — | — |
| FR-DOCS-004 | Mẫu loại tài liệu | Đã có | UC-DOCS-02 | `/p2/document-templates`<br>`/p2/documents` | 6 |
| FR-DOCS-005 | Dựng bản nháp mẫu từ file | Đã có | UC-DOCS-02 | `/p2/document-templates`<br>`/p2/documents` | 6 |
| FR-DOCS-006 | Trang nghiệp vụ của thư mục | Đã có | UC-DOCS-02 | `/p2/document-templates`<br>`/p2/documents` | 6 |
| FR-DOCS-007 | Thuộc tính tài liệu theo mẫu | Đã có | UC-DOCS-02 | `/p2/document-templates`<br>`/p2/documents` | 6 |
| FR-DOCS-008 | Bảng chỉ mục tự sinh | Đã có | UC-DOCS-02 | `/p2/document-templates`<br>`/p2/documents` | 6 |
| FR-DOCS-009 | Soạn tài liệu trong hệ thống | Đã có | UC-DOCS-03 | `/p2/documents` | 6 |
| FR-DOCS-010 | Ghi chú theo tài liệu | Đã có | UC-DOCS-03 | `/p2/documents` | 6 |
| FR-DOCS-011 | Phân tích nhóm tài liệu | Đã có | **chưa có use case** | — | — |
| FR-DOCS-012 | Chấm độ sạch file bảng | Đã có | UC-DOCS-01 | `/p2/documents` | 6 |
| FR-DOCS-013 | Yêu cầu tài liệu theo bước workflow | Đã có | **chưa có use case** | — | — |
| FR-DOCS-014 | Vòng đời bảy trạng thái của tài liệu | Một phần | **chưa có use case** | — | — |
| FR-DOCS-015 | Phân tích một tài liệu | Đã có | **chưa có use case** | — | — |
| FR-DOCS-016 | Tạo hợp đồng nhiều bên | Đã có | UC-DOCS-04 | `/p2/contracts` | 8 |
| FR-DOCS-017 | Gửi ký, ký nội bộ và từ chối | Đã có | UC-DOCS-04 | `/p2/contracts` | 8 |
| FR-DOCS-018 | Hết hạn và thanh lý hợp đồng | Chưa có | **chưa có use case** | — | — |
| FR-DOCS-019 | Chuỗi phê duyệt nhiều cấp | Đã có | UC-DOCS-05, UC-DOCS-06 | `/p2/approvals` | 11 |
| FR-DOCS-020 | Hộp việc chờ duyệt | Đã có | UC-DOCS-06 | `/p2/approvals` | 6 |
| FR-DOCS-021 | Uỷ quyền duyệt khi vắng mặt | Một phần | UC-DOCS-06 | `/p2/approvals` | 6 |
| FR-DOCS-022 | Vai trò chức năng theo phòng ban | Đã có | UC-DOCS-05 | `/p2/approvals` | 5 |
| FR-DOCS-023 | Bộ hồ sơ gọi vốn sáu loại tài liệu | Đã có | UC-DOCS-07 | `/p2/dossiers`<br>`/p2/dossiers/[id]` | 8 |
| FR-DOCS-024 | Phân tích cả bộ và bắt mâu thuẫn chéo | Đã có | UC-DOCS-07 | `/p2/dossiers`<br>`/p2/dossiers/[id]` | 8 |

### WORKFLOW · Quy trình

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-WORKFLOW-001 | Thư viện và tạo workflow | Đã có | UC-WORKFLOW-02 | `/p2/departments`<br>`/p2/workflows`<br>`/p2/workflows/new` | 6 |
| FR-WORKFLOW-002 | Tạo workflow từ mẫu | Đã có | UC-WORKFLOW-02 | `/p2/departments`<br>`/p2/workflows`<br>`/p2/workflows/new` | 6 |
| FR-WORKFLOW-003 | Sửa bước và cạnh trong builder | Đã có | UC-WORKFLOW-03 | `/p2/workflows/[id]` | 8 |
| FR-WORKFLOW-004 | Sơ đồ BPMN 2.0 | Đã có | UC-WORKFLOW-03 | `/p2/workflows/[id]` | 8 |
| FR-WORKFLOW-005 | Danh mục loại node | Một phần | **chưa có use case** | — | — |
| FR-WORKFLOW-006 | Khai báo loại tác động của bước | Đã có | UC-WORKFLOW-03 | `/p2/workflows/[id]` | 8 |
| FR-WORKFLOW-007 | Cạnh có kiểu cổng nối | Đã có | UC-WORKFLOW-03 | `/p2/workflows/[id]` | 8 |
| FR-WORKFLOW-008 | Node trigger | Một phần | **chưa có use case** | — | — |
| FR-WORKFLOW-009 | Kiểm tra trước khi kích hoạt | Đã có | UC-WORKFLOW-04 | `/p2/workflows/[id]` | 6 |
| FR-WORKFLOW-010 | Chặn AI use bị cấm | Đã có | UC-WORKFLOW-04, UC-WORKFLOW-05 | `/p2/workflows/[id]` | 13 |
| FR-WORKFLOW-011 | Chạy thử khô | Đã có | UC-WORKFLOW-04 | `/p2/workflows/[id]` | 6 |
| FR-WORKFLOW-012 | Khởi chạy workflow | Đã có | UC-WORKFLOW-05 | `/p2/workflows/[id]` | 7 |
| FR-WORKFLOW-013 | Theo dõi lần chạy | Một phần | UC-WORKFLOW-05 | `/p2/workflows/[id]` | 7 |
| FR-WORKFLOW-014 | Chống trùng tác động theo bước | Đã có | UC-WORKFLOW-05 | `/p2/workflows/[id]` | 7 |
| FR-WORKFLOW-015 | Bù trừ saga khi lỗi | Đã có | UC-WORKFLOW-07 | — | 5 |
| FR-WORKFLOW-016 | Cổng phê duyệt của con người | Đã có | UC-WORKFLOW-06 | `/p2/approvals` | 5 |
| FR-WORKFLOW-017 | Cổng giám sát EU AI Act | Đã có | UC-WORKFLOW-06 | `/p2/approvals` | 5 |
| FR-WORKFLOW-018 | Dừng lần chạy | Một phần | UC-WORKFLOW-07 | — | 5 |
| FR-WORKFLOW-019 | Mẫu theo ngành và bootstrap | Đã có | UC-WORKFLOW-01 | `/p2/onboarding/bootstrap-preview`<br>`/p2/templates/industries` | 4 |
| FR-WORKFLOW-020 | Phiên bản và chế độ chỉnh sửa | Một phần | **chưa có use case** | — | — |
| FR-WORKFLOW-021 | Phòng ban và liên kết chéo | Một phần | UC-WORKFLOW-02 | `/p2/departments`<br>`/p2/workflows`<br>`/p2/workflows/new` | 6 |
| FR-WORKFLOW-022 | Cố vấn workflow | Đã có | UC-WORKFLOW-03 | `/p2/workflows/[id]` | 8 |
| FR-WORKFLOW-023 | Cộng tác trên workflow | Một phần | **chưa có use case** | — | — |
| FR-WORKFLOW-024 | Nhập và xuất workflow dạng YAML | Một phần | **chưa có use case** | — | — |
| FR-WORKFLOW-025 | Bảng điều khiển DLQ | Một phần | UC-WORKFLOW-08 | — | 4 |

### DECISION · Quyết định, rủi ro, chiến lược và báo cáo

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-DECISION-001 | Ghi nhật ký mọi quyết định tự động | Đã có | UC-DECISION-01 | `/p2/decisions`<br>`/p2/decisions/log` | 5 |
| FR-DECISION-002 | Nhật ký quyết định bất biến | Đã có | **chưa có use case** | — | — |
| FR-DECISION-003 | Liệt kê quyết định phân trang cursor | Đã có | UC-DECISION-01 | `/p2/decisions`<br>`/p2/decisions/log` | 5 |
| FR-DECISION-004 | Xuất nhật ký quyết định ra CSV | Đã có | UC-DECISION-03 | `/p2/decisions` | 4 |
| FR-DECISION-005 | Xem chi tiết quyết định | Đã có | UC-DECISION-02 | `/p2/decisions/[id]` | 6 |
| FR-DECISION-006 | Đánh dấu quyết định đã hành động | Đã có | UC-DECISION-01 | `/p2/decisions`<br>`/p2/decisions/log` | 5 |
| FR-DECISION-007 | Ghi đè quyết định của AI | Đã có | UC-DECISION-02 | `/p2/decisions/[id]` | 6 |
| FR-DECISION-008 | Thu hồi ghi đè | Đã có | UC-DECISION-02 | `/p2/decisions/[id]` | 6 |
| FR-DECISION-009 | Giải thích quyết định bằng AI | Đã có | UC-DECISION-02 | `/p2/decisions/[id]` | 6 |
| FR-DECISION-010 | Quản lý sổ đăng ký rủi ro | Chưa có | UC-DECISION-04 | `/p2/risks`<br>`/p2/risks/[riskId]` | 6 |
| FR-DECISION-011 | Tự tính điểm và mức rủi ro | Đã có | UC-DECISION-04 | `/p2/risks`<br>`/p2/risks/[riskId]` | 6 |
| FR-DECISION-012 | Xuất sổ rủi ro ra tệp | Một phần | UC-DECISION-05 | `/p2/risks/export` | 4 |
| FR-DECISION-013 | Quản lý quy tắc cảnh báo | Chưa có | UC-DECISION-06 | `/p2/alerts` | 6 |
| FR-DECISION-014 | Cảnh báo ngưỡng quota billing | Chưa có | UC-DECISION-06 | `/p2/alerts` | 6 |
| FR-DECISION-015 | Xử lý từng cảnh báo | Chưa có | **chưa có use case** | — | — |
| FR-DECISION-016 | Quản lý OKR theo quý | Chưa có | UC-DECISION-07 | `/p2/strategy`<br>`/p2/strategy/okr` | 6 |
| FR-DECISION-017 | Tự tính trạng thái OKR | Chưa có | UC-DECISION-07 | `/p2/strategy`<br>`/p2/strategy/okr` | 6 |
| FR-DECISION-018 | Liên kết OKR với workflow | Một phần | **chưa có use case** | — | — |
| FR-DECISION-019 | Lộ trình chiến lược và họp đánh giá | Chưa có | **chưa có use case** | — | — |
| FR-DECISION-020 | Sinh báo cáo tự động bằng AI | Đã có | UC-DECISION-08 | `/p2/reports/auto`<br>`/p2/reports/hub` | 5 |
| FR-DECISION-021 | Danh sách và chi tiết báo cáo | Đã có | UC-DECISION-08 | `/p2/reports/auto`<br>`/p2/reports/hub` | 5 |
| FR-DECISION-022 | Xuất báo cáo PDF | Một phần | **chưa có use case** | — | — |
| FR-DECISION-023 | Phân phối báo cáo qua email | Đã có | UC-DECISION-09 | `/p2/reports/distribution`<br>`/p2/reports/hub` | 5 |
| FR-DECISION-024 | Trình dựng báo cáo và thư viện mẫu | Chưa có | **chưa có use case** | — | — |
| FR-DECISION-025 | Lập lịch báo cáo định kỳ | Chưa có | UC-DECISION-08 | `/p2/reports/auto`<br>`/p2/reports/hub` | 5 |

### CUSTOMER · Khách hàng và đối tác

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-CUSTOMER-001 | Danh sách khách hàng | Đã có | UC-CUSTOMER-01 | `/p2/customers`<br>`/p2/customers/[id]` | 4 |
| FR-CUSTOMER-002 | Chi tiết khách hàng kèm hợp đồng | Đã có | UC-CUSTOMER-01 | `/p2/customers`<br>`/p2/customers/[id]` | 4 |
| FR-CUSTOMER-003 | Danh sách nhà cung cấp | Đã có | UC-CUSTOMER-02 | `/p2/vendors`<br>`/p2/vendors/[id]` | 3 |
| FR-CUSTOMER-004 | Chi tiết nhà cung cấp kèm hợp đồng | Đã có | UC-CUSTOMER-02 | `/p2/vendors`<br>`/p2/vendors/[id]` | 3 |
| FR-CUSTOMER-005 | Danh sách hợp đồng khách hàng | Đã có | UC-CUSTOMER-03 | `/p2/contracts/partners`<br>`/p2/customers/[id]`<br>`/p2/vendors/[id]` | 4 |
| FR-CUSTOMER-006 | Danh sách hợp đồng nhà cung cấp | Đã có | UC-CUSTOMER-03 | `/p2/contracts/partners`<br>`/p2/customers/[id]`<br>`/p2/vendors/[id]` | 4 |
| FR-CUSTOMER-007 | Tạo và sửa hồ sơ đối tác | Hoãn | UC-CUSTOMER-03 | `/p2/contracts/partners`<br>`/p2/customers/[id]`<br>`/p2/vendors/[id]` | 4 |
| FR-CUSTOMER-008 | Tính doanh thu có nguy cơ mất | Đã có | UC-CUSTOMER-04 | `/p2/customers/at-risk` | 4 |
| FR-CUSTOMER-009 | Chỉ số North Star | Đã có | UC-CUSTOMER-04 | `/p2/customers/at-risk` | 4 |
| FR-CUSTOMER-010 | Danh sách khách hàng có rủi ro | Đã có | UC-CUSTOMER-04 | `/p2/customers/at-risk` | 4 |
| FR-CUSTOMER-011 | Đánh dấu khách hàng đã xử lý | Đã có | UC-CUSTOMER-05 | `/p2/customers/at-risk` | 4 |
| FR-CUSTOMER-012 | Lưu vết người và thời điểm xử lý | Đã có | UC-CUSTOMER-05 | `/p2/customers/at-risk` | 4 |
| FR-CUSTOMER-013 | Nhãn rủi ro churn riêng | Chưa có | **chưa có use case** | — | — |
| FR-CUSTOMER-014 | Hộp thư và chi tiết ticket CSKH | Chưa có | **chưa có use case** | — | — |
| FR-CUSTOMER-015 | Bảng NPS và quy tắc follow-up | Chưa có | **chưa có use case** | — | — |
| FR-CUSTOMER-016 | Hàng chờ duyệt hoàn tiền | Chưa có | **chưa có use case** | — | — |
| FR-CUSTOMER-017 | Không gian giữ chân khách hàng | Chưa có | **chưa có use case** | — | — |

### COMPLIANCE · Tuân thủ và kiểm toán

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-COMPLIANCE-001 | Phân loại rủi ro AI-use | Đã có | UC-COMPLIANCE-01 | `/p2/compliance` | 5 |
| FR-COMPLIANCE-002 | Suy ra kiểm soát theo mức rủi ro | Đã có | UC-COMPLIANCE-01 | `/p2/compliance` | 5 |
| FR-COMPLIANCE-003 | Sổ đăng ký AI-use của tenant | Đã có | UC-COMPLIANCE-02 | `/p2/compliance` | 4 |
| FR-COMPLIANCE-004 | Tra phân loại mới nhất của workflow | Đã có | UC-COMPLIANCE-02 | `/p2/compliance` | 4 |
| FR-COMPLIANCE-005 | Chặn workflow bị cấm | Đã có | UC-COMPLIANCE-03 | `/p2/compliance` | 3 |
| FR-COMPLIANCE-006 | Cổng giám sát của con người | Đã có | UC-COMPLIANCE-04 | `/p2/approvals` | 6 |
| FR-COMPLIANCE-007 | Dừng run dưới giám sát con người | Một phần | UC-COMPLIANCE-04 | `/p2/approvals` | 6 |
| FR-COMPLIANCE-008 | Disclosure cho nội dung do AI tạo | Đã có | UC-COMPLIANCE-05 | — | 3 |
| FR-COMPLIANCE-009 | Chatbot tự nhận là AI | Đã có | UC-COMPLIANCE-05 | — | 3 |
| FR-COMPLIANCE-010 | Soạn model card | Một phần | **chưa có use case** | — | — |
| FR-COMPLIANCE-011 | Đánh giá độ đầy đủ model card | Đã có | **chưa có use case** | — | — |
| FR-COMPLIANCE-012 | Tra cứu model card | Một phần | **chưa có use case** | — | — |
| FR-COMPLIANCE-013 | Ghi nhận sự cố AI | Một phần | UC-COMPLIANCE-06 | — | 5 |
| FR-COMPLIANCE-014 | Theo dõi vòng đời sự cố | Một phần | UC-COMPLIANCE-06 | — | 5 |
| FR-COMPLIANCE-015 | Tổng hợp giám sát sau triển khai | Một phần | UC-COMPLIANCE-06 | — | 5 |
| FR-COMPLIANCE-016 | Kiểm tra thiên lệch dữ liệu | Đã có | **chưa có use case** | — | — |
| FR-COMPLIANCE-017 | Nhật ký lời gọi AI | Đã có | UC-COMPLIANCE-05 | — | 3 |
| FR-COMPLIANCE-018 | Nhật ký lời gọi AI bất biến | Đã có | UC-COMPLIANCE-05 | — | 3 |
| FR-COMPLIANCE-019 | Tra cứu và xuất nhật ký lời gọi AI | Một phần | **chưa có use case** | — | — |
| FR-COMPLIANCE-020 | Nhật ký truy cập chéo tenant | Một phần | **chưa có use case** | — | — |
| FR-COMPLIANCE-021 | Nhật ký sự kiện phân quyền | Chưa có | **chưa có use case** | — | — |
| FR-COMPLIANCE-022 | Mã hoá trường theo khoá tenant | Đã có | UC-COMPLIANCE-07 | — | 5 |
| FR-COMPLIANCE-023 | Xoay khoá mã hoá trường | Một phần | UC-COMPLIANCE-07 | — | 5 |
| FR-COMPLIANCE-024 | Mã hoá lại sau khi xoay khoá | Một phần | UC-COMPLIANCE-07 | — | 5 |

### PLATFORM · Quản trị nền tảng

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-PLATFORM-001 | Đăng nhập riêng cho nhân viên Kaori | Một phần | UC-PLATFORM-01 | — | 5 |
| FR-PLATFORM-002 | Bước hai MFA khi đăng nhập | Một phần | UC-PLATFORM-01 | — | 5 |
| FR-PLATFORM-003 | Bật MFA TOTP cho nhân viên | Một phần | UC-PLATFORM-02 | — | 3 |
| FR-PLATFORM-004 | Bắt buộc MFA với mọi nhân viên Kaori | Đã có | UC-PLATFORM-01, UC-PLATFORM-02 | — | 8 |
| FR-PLATFORM-005 | Xem và thu hồi phiên đăng nhập | Chưa có | UC-PLATFORM-08 | — | 2 |
| FR-PLATFORM-006 | Phiên tự hết hạn | Đã có | **chưa có use case** | — | — |
| FR-PLATFORM-007 | Làm mới token có xoay vòng | Một phần | **chưa có use case** | — | — |
| FR-PLATFORM-008 | Chặn API quản trị theo vai | Một phần | **chưa có use case** | — | — |
| FR-PLATFORM-009 | Tạo và liệt kê workspace | Một phần | UC-PLATFORM-03 | — | 7 |
| FR-PLATFORM-010 | Sửa, đình chỉ, đóng workspace | Chưa có | UC-PLATFORM-04 | — | 3 |
| FR-PLATFORM-011 | Quản lý thành viên workspace | Một phần | UC-PLATFORM-05 | — | 9 |
| FR-PLATFORM-012 | Sinh và thu hồi activation key | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-013 | Nhật ký kiểm toán của workspace | Chưa có | **chưa có use case** | — | — |
| FR-PLATFORM-014 | Billing theo từng workspace | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-015 | Mời và quản lý nhân viên Kaori | Một phần | UC-PLATFORM-06 | — | 6 |
| FR-PLATFORM-016 | Nhân viên đặt mật khẩu bằng lời mời | Một phần | UC-PLATFORM-06 | — | 6 |
| FR-PLATFORM-017 | Tổng quan billing nền tảng | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-018 | Danh sách quota theo doanh nghiệp | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-019 | Xuất CSV billing | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-020 | Chạy tổng hợp billing thủ công | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-021 | Bảng số liệu nền tảng | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-022 | Tinh chỉnh tham số AI | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-023 | Ghi kiểm toán hành động của nhân viên | Đã có | **chưa có use case** | — | — |
| FR-PLATFORM-024 | Cấu hình gói cước | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-025 | Theo dõi chuyển đổi pilot | Hoãn | **chưa có use case** | — | — |
| FR-PLATFORM-026 | Phát hành phiên bản chính sách | Một phần | UC-PLATFORM-11 | — | 4 |
| FR-PLATFORM-027 | Xuất bằng chứng đồng ý | Chưa có | **chưa có use case** | — | — |
| FR-PLATFORM-028 | Tạo SUPER_ADMIN đầu tiên | Đã có | UC-PLATFORM-10 | — | 4 |
| FR-PLATFORM-029 | Gán nhân viên vào workspace | Một phần | UC-PLATFORM-06 | — | 6 |
| FR-PLATFORM-030 | Tạo và liệt kê pháp nhân | Một phần | UC-PLATFORM-03 | — | 7 |
| FR-PLATFORM-031 | Thêm chi nhánh, phòng ban | Một phần | UC-PLATFORM-03 | — | 7 |
| FR-PLATFORM-032 | Liệt kê chi nhánh, phòng ban | Chưa có | **chưa có use case** | — | — |
| FR-PLATFORM-033 | Danh sách, chi tiết người dùng | Chưa có | UC-PLATFORM-12 | — | 6 |
| FR-PLATFORM-034 | Đặt lại mật khẩu người dùng | Một phần | UC-PLATFORM-12 | — | 6 |
| FR-PLATFORM-035 | Phát lại lời mời | Một phần | UC-PLATFORM-05 | — | 9 |
| FR-PLATFORM-036 | Đặt lại MFA khi mất điện thoại | Chưa có | **chưa có use case** | — | — |
| FR-PLATFORM-037 | Lịch sử phiên bản chính sách | Chưa có | UC-PLATFORM-11 | — | 4 |
| FR-PLATFORM-038 | Hàng đợi việc nền | Một phần | UC-PLATFORM-13 | — | 3 |
| FR-PLATFORM-039 | Phiên nhân viên ngắn hơn | Chưa có | **chưa có use case** | — | — |
| FR-PLATFORM-040 | Đình chỉ pháp nhân | Chưa có | **chưa có use case** | — | — |
| FR-PLATFORM-041 | Đặc tả API đầy đủ cho nhân viên | Đã có | **chưa có use case** | — | — |
| FR-PLATFORM-042 | Khôi phục khi mất cả hai yếu tố | Chưa có | UC-PLATFORM-12 | — | 6 |

### RIVALS · Phân tích đối thủ

| Yêu cầu | Tính năng | Hiện trạng | Use case | Màn hình | Số ca kiểm thử |
|---|---|---|---|---|---|
| FR-RIVALS-001 | Danh sách và thêm quán theo dõi | Một phần | UC-RIVALS-01 | — | 6 |
| FR-RIVALS-002 | Lưu trữ và khôi phục quán | Một phần | UC-RIVALS-08 | — | 4 |
| FR-RIVALS-003 | Quán mình, hệ số, cách nhận đá | Một phần | UC-RIVALS-01 | — | 6 |
| FR-RIVALS-004 | Ghi số liệu một ngày | Một phần | UC-RIVALS-02 | — | 7 |
| FR-RIVALS-005 | Xoá số liệu một ngày | Một phần | UC-RIVALS-02 | — | 7 |
| FR-RIVALS-006 | Bảng theo ngày và theo tuần | Một phần | UC-RIVALS-03 | — | 5 |
| FR-RIVALS-007 | Ước tính số khách | Một phần | UC-RIVALS-03 | — | 5 |
| FR-RIVALS-008 | Hai cách tính tỉ lệ | Một phần | UC-RIVALS-01 | — | 6 |
| FR-RIVALS-009 | Xuất Excel | Một phần | UC-RIVALS-04 | — | 3 |
| FR-RIVALS-010 | In PDF | Chưa có | UC-RIVALS-04 | — | 3 |
| FR-RIVALS-011 | Quản lý yếu tố | Một phần | UC-RIVALS-05 | — | 8 |
| FR-RIVALS-012 | Sinh ngày lễ Nhật | Một phần | UC-RIVALS-05 | — | 8 |
| FR-RIVALS-013 | Thời tiết tự động | Một phần | UC-RIVALS-06 | — | 10 |
| FR-RIVALS-014 | Thời tiết nhập tay | Một phần | UC-RIVALS-06 | — | 10 |
| FR-RIVALS-015 | Đặt vị trí lấy thời tiết | Một phần | UC-RIVALS-01 | — | 6 |
| FR-RIVALS-016 | Ảnh hưởng của từng yếu tố | Một phần | UC-RIVALS-07 | — | 5 |
| FR-RIVALS-017 | Giải thích từng kỳ | Một phần | UC-RIVALS-07 | — | 5 |
| FR-RIVALS-018 | Thị phần ước tính | Một phần | UC-RIVALS-03, UC-RIVALS-07 | — | 10 |
| FR-RIVALS-019 | Ghi nguồn thời tiết | Một phần | UC-RIVALS-03, UC-RIVALS-06 | — | 15 |
| FR-RIVALS-020 | Cách ly pháp nhân | Đã có | **chưa có use case** | — | — |
| FR-RIVALS-021 | Ba mức quyền | Đã có | **chưa có use case** | — | — |
| FR-RIVALS-022 | Nhật ký thao tác | Đã có | **chưa có use case** | — | — |
| FR-RIVALS-023 | Sinh lễ Việt Nam | Chưa có | **chưa có use case** | — | — |
