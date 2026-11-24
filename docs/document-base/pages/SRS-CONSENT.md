---
code: SRS-CONSENT
title: "Đặc tả: đồng ý chính sách trước khi có tài khoản"
doc_type: srs
version: 0.4.0
status: in_review
updated: 2026-11-24
source: docs/source/pages/spec/SRS-CONSENT.md
hash: sha256:a2300e50235c39739d324d5e253295c87c7591c6c38f839305e43c62fbcacaa6
---

# Đặc tả: đồng ý chính sách trước khi có tài khoản

> Yêu cầu của Product Owner ngày 22/11/2026 (CR-007): mọi tài khoản đăng ký vào hệ thống phải có bản chính sách, và người dùng phải đồng ý thì mới đăng ký và đăng nhập được. Căn cứ pháp lý ở [LEGAL](LEGAL.md). Đã cài đặt ở nền Rust ([BASE](BASE.md) mục 7, 8); giao diện ở B6 ([BASE](BASE.md) mục 12). Hệ thống hiện tại không có bước đồng ý nào, và liên kết "Chính sách bảo mật" ở trang đăng nhập chưa trỏ tới đâu.

## 1. Phạm vi

| Loại tài khoản | Đồng ý ở đâu |
|---|---|
| Doanh nghiệp tự đăng ký bằng khoá kích hoạt | Hoãn: khoá kích hoạt nằm ngoài nền ([BASE](BASE.md) D12); doanh nghiệp vào bằng lời mời |
| Người dùng được doanh nghiệp mời | Ở lần đăng nhập đầu tiên, trước khi vào hệ thống |
| Người dùng đăng nhập một lần (SSO) | Ở lần đăng nhập đầu tiên qua SSO |
| Nhân viên Kaori ở cổng quản trị | Ở lần đăng nhập đầu tiên; dùng chung hai văn bản bắt buộc |
| Tài khoản đã có trước khi tính năng này chạy | Ở lần đăng nhập kế tiếp |

Hai văn bản bắt buộc với mọi tài khoản: [POLICY-TERMS](POLICY-TERMS.md) và [POLICY-PRIVACY](POLICY-PRIVACY.md).

Ngoài phạm vi: sự đồng ý của doanh nghiệp cho phép gửi dữ liệu tới nhà cung cấp AI bên ngoài. Đó là quyết định cấp tenant, đã có ở K-4, và không thay được sự đồng ý của từng người dùng ở đây.

## 2. Quy tắc

| Mã | Quy tắc |
|---|---|
| CS-01 | Không có tài khoản nào dùng được hệ thống khi chưa đồng ý phiên bản hiện hành của cả hai văn bản bắt buộc |
| CS-02 | Ô đồng ý không được đánh dấu sẵn. Mỗi văn bản một ô riêng. Nút đăng ký chỉ bật khi cả hai ô đã được chính người dùng đánh dấu |
| CS-03 | Người dùng mở được toàn văn từng văn bản ngay tại chỗ đồng ý, bằng ngôn ngữ giao diện đang dùng |
| CS-04 | Backend là nơi quyết định. Request đăng ký thiếu mã phiên bản đã đồng ý, hoặc mã phiên bản không phải bản hiện hành, bị từ chối. Kiểm ở giao diện chỉ để phản hồi nhanh |
| CS-05 | Mỗi lần đồng ý tạo một bản ghi chỉ ghi thêm: ai, văn bản nào, phiên bản nào, băm nội dung, thời điểm, cách đồng ý, ngôn ngữ đã hiển thị, địa chỉ mạng và trình duyệt. Bản ghi không sửa, không xoá |
| CS-06 | Mỗi văn bản có phiên bản. Phát hành phiên bản mới có thay đổi nghĩa thì mọi tài khoản phải đồng ý lại ở lần đăng nhập kế tiếp. Sửa biên tập không đổi nghĩa thì không bắt đồng ý lại |
| CS-07 | Phiên bản đã phát hành không sửa được. Sửa là phát hành phiên bản mới |
| CS-08 | Token đăng nhập của tài khoản chưa đồng ý bản hiện hành chỉ gọi được các endpoint xem chính sách, đồng ý, đăng xuất. Mọi endpoint khác trả lỗi lớp `forbidden`, mã `POLICY.CONSENT_REQUIRED` |
| CS-09 | Người dùng rút lại sự đồng ý được bất cứ lúc nào, sau khi được báo rõ hệ quả. Rút xong thì tài khoản ngừng dùng được hệ thống |
| CS-10 | Doanh nghiệp và nhân viên Kaori xuất được bằng chứng đồng ý của một người dùng khi có yêu cầu hợp lệ |

CS-04 và CS-08 là hai quy tắc dễ bị bỏ qua nhất: chỉ chặn ở giao diện thì ai gọi thẳng API cũng tạo được tài khoản chưa đồng ý.

## 3. Luồng

```mermaid
flowchart TB
    A["Mở form đăng ký"] --> B["Xem toàn văn hai văn bản"]
    B --> C{"Đánh dấu cả hai ô?"}
    C -- "Chưa" --> B
    C -- "Rồi" --> D["Gửi đăng ký kèm mã phiên bản đã đồng ý"]
    D --> E{"Backend: đúng bản hiện hành?"}
    E -- "Không" --> F["Từ chối: POLICY.VERSION_OUTDATED<br/>giao diện tải bản mới"]
    F --> B
    E -- "Đúng" --> G["Tạo tài khoản và bản ghi đồng ý trong cùng một giao dịch"]
    G --> H["Đăng nhập"]
```

```mermaid
flowchart TB
    L["Đăng nhập thành công"] --> M{"Đã đồng ý bản hiện hành?"}
    M -- "Rồi" --> N["Vào hệ thống"]
    M -- "Chưa" --> O["Màn hình đồng ý: nêu điều đã thay đổi, toàn văn, hai ô"]
    O --> P{"Người dùng chọn"}
    P -- "Đồng ý" --> Q["Ghi bản ghi đồng ý"] --> N
    P -- "Không đồng ý" --> R["Đăng xuất; tài khoản giữ nguyên, chưa dùng được"]
```

Tài khoản và bản ghi đồng ý được tạo trong cùng một giao dịch: không có trạng thái "có tài khoản mà chưa có bản ghi đồng ý" với tài khoản tự đăng ký.

## 4. Dữ liệu

| Bảng | Nội dung | Ghi chú |
|---|---|---|
| `policy_documents` | Một dòng cho mỗi loại văn bản: mã (`terms`, `privacy`; thêm loại khác khi cần), tên, đối tượng áp dụng, có bắt buộc không | Dùng chung toàn hệ thống, không thuộc tenant nào |
| `policy_versions` | Một dòng cho mỗi phiên bản đã phát hành: văn bản, số phiên bản, ngôn ngữ, nội dung, băm nội dung, ngày hiệu lực, tóm tắt thay đổi, có bắt đồng ý lại không | Chỉ ghi thêm (CS-07) |
| `user_policy_consents` | Một dòng cho mỗi lần đồng ý hoặc rút lại: người dùng, phiên bản, hành động (`grant`, `withdraw`), thời điểm, cách thức, ngôn ngữ, địa chỉ mạng, trình duyệt | Chỉ ghi thêm (CS-05); có RLS theo doanh nghiệp của người dùng |

Khoá chính dùng UUIDv7 (K-21). Băm nội dung cho phép chứng minh người dùng đã đồng ý đúng văn bản nào kể cả khi bảng nội dung bị nghi ngờ.

## 5. Rút lại sự đồng ý

1. Người dùng mở mục "Quyền riêng tư" trong cài đặt tài khoản.
2. Hệ thống nêu hệ quả: tài khoản ngừng dùng được; dữ liệu của doanh nghiệp không bị xoá vì thuộc về doanh nghiệp; dữ liệu tài khoản được giữ trong thời hạn pháp luật yêu cầu rồi xoá.
3. Người dùng xác nhận. Hệ thống ghi bản ghi `withdraw`, thu hồi mọi phiên đăng nhập, và báo cho quản lý của doanh nghiệp.
4. Người dùng đăng nhập lại sau đó sẽ gặp màn hình đồng ý; đồng ý lại thì dùng tiếp được.

Nếu người rút là `MANAGER` duy nhất của doanh nghiệp, hệ thống yêu cầu chỉ định `MANAGER` khác trước.

## 6. Hợp đồng API

| Endpoint | Ai gọi | Việc |
|---|---|---|
| `GET /auth/policies/current?audience=` | Công khai | Phiên bản hiện hành của các văn bản bắt buộc: mã phiên bản, tiêu đề, ngày hiệu lực, tóm tắt thay đổi |
| `GET /auth/policies/{version_id}` | Công khai | Toàn văn một phiên bản |
| `POST /auth/register` | Công khai | Thêm trường bắt buộc `accepted_policy_versions`; thiếu hoặc không phải bản hiện hành thì từ chối |
| `POST /auth/policies/consent` | Đã đăng nhập, kể cả khi chưa đồng ý | Ghi sự đồng ý cho các phiên bản nêu trong request |
| `POST /auth/policies/withdraw` | Đã đăng nhập | Rút lại sự đồng ý (mục 5) |
| `GET /users/{id}/policy-consents` | `MANAGER` của doanh nghiệp, nhân viên Kaori | Bằng chứng đồng ý của một người dùng |
| `POST /platform/policies/versions` | `SUPER_ADMIN` | Phát hành phiên bản mới (cả hai văn bản trong một request) |

Phản hồi đăng nhập và làm mới token có thêm `policy_consent_required` (đúng hoặc sai) và danh sách phiên bản còn thiếu.

Mã lỗi mới, theo [ERR-LOG](ERR-LOG.md): `POLICY.CONSENT_REQUIRED` (lớp `forbidden`), `POLICY.VERSION_OUTDATED` (lớp `conflict`), `POLICY.CONSENT_MISSING` (lớp `validation`).

## 7. Tiêu chí chấp nhận

1. Gọi thẳng `POST /auth/register` không kèm `accepted_policy_versions` thì không có tài khoản nào được tạo.
2. Đăng ký thành công luôn kèm đúng hai bản ghi đồng ý, tạo cùng giao dịch với tài khoản.
3. Sau khi phát hành phiên bản mới có bắt đồng ý lại, mọi token đang dùng chỉ gọi được endpoint chính sách cho tới khi chủ tài khoản đồng ý.
4. Bản ghi đồng ý không sửa và không xoá được, kể cả bằng tài khoản quản trị của ứng dụng.
5. Với một người dùng bất kỳ, xuất được: họ đã đồng ý văn bản nào, phiên bản nào, lúc nào, bằng cách nào.
6. Ô đồng ý không bao giờ được đánh dấu sẵn; kiểm bằng ca kiểm thử giao diện.
7. Người dùng được mời và người dùng SSO không vào được hệ thống trước khi đồng ý.

## 8. Thứ tự làm

| Việc | Lát cắt |
|---|---|
| Ba bảng, phát hành phiên bản đầu của hai văn bản | S1 (xác thực) |
| Đăng ký, đăng nhập, màn hình đồng ý, chặn token chưa đồng ý | S1 |
| Phát hành phiên bản ở cổng quản trị | S2 |
| Rút lại sự đồng ý, xuất bằng chứng | S3 |

Tính năng nằm ở lớp xác thực nên được cài đặt một lần trong bản Rust, không cài vào auth-service Java (đã xoá ngày 23/11/2026). Nếu cần bật sớm trên hệ thống hiện tại, đó là một change request riêng.

## 9. Câu hỏi mở

Các câu hỏi pháp lý ở [LEGAL](LEGAL.md) mục 4. Thêm: người dùng không đồng ý phiên bản mới thì dữ liệu tài khoản được giữ bao lâu trước khi xoá. Đề xuất mặc định cho nhân viên Kaori: dùng chung hai văn bản bắt buộc; quy định bảo mật nội bộ của nhân viên nằm ngoài hệ thống. Product Owner đổi được khi duyệt.
