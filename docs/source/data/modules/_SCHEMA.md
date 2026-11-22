# Khuôn dữ liệu một phân hệ — docs/source/data/modules/<CODE>.json

Mỗi tệp là MỘT đối tượng JSON, UTF-8, đúng các khoá dưới đây. Văn bản viết tiếng Việt, giữ thuật ngữ kỹ thuật
tiếng Anh (API, endpoint, workflow, pipeline…). Câu ngắn, cụ thể, không quảng cáo. KHÔNG bịa: mọi yêu cầu, quy
tắc, màn hình phải có trong mã nguồn hoặc tài liệu BA hiện có, và ghi nguồn.

```json
{
  "code": "DATA",
  "name": "Tên phân hệ tiếng Việt",
  "name_en": "English name",
  "description": "1–2 câu: phân hệ làm gì.",
  "purpose": "3–5 câu: vì sao phân hệ tồn tại, đóng góp gì vào chuyển đổi số của doanh nghiệp.",
  "scope_in": ["…"],
  "scope_out": ["… (kèm lý do nếu biết)"],
  "actors": [{"role": "MANAGER", "can": "làm được gì trong phân hệ này"}],
  "process": [{"actor": "Người dùng | Hệ thống | AI", "step": "một bước của quy trình nghiệp vụ chính", "ref": "/p2/route hoặc UC-DATA-01"}],
  "requirements": [
    {"code": "FR-DATA-001", "title": "≤ 8 từ", "description": "Hệ thống phải … (một câu kiểm chứng được)",
     "priority": "Must | Should | Could",
     "status": "Đã có | Một phần | Chưa có | Hoãn",
     "source": "đường dẫn tệp tương đối từ gốc repo, HOẶC 'API: GET /pipelines/{run_id}'"}
  ],
  "rules": [{"code": "RULE-DATA-01", "rule": "một quy tắc nghiệp vụ", "source": "đường dẫn tệp hoặc 'API: …'"}],
  "use_cases": [
    {"code": "UC-DATA-01", "name": "Động từ + đối tượng", "actor": "MANAGER", "goal": "người dùng muốn đạt gì",
     "trigger": "điều gì bắt đầu", "preconditions": "…", "postconditions": "…",
     "main": ["bước 1", "bước 2"], "alt": ["AF-01: nhánh phụ …"], "exceptions": ["EX-01: điều kiện → hệ thống làm gì"],
     "requirements": ["FR-DATA-001"], "screens": ["/p2/pipelines/new"]}
  ],
  "screens": [
    {"route": "/p2/pipelines", "name": "Tên màn hình", "actor": "MANAGER, OPERATOR", "goal": "màn hình để làm gì",
     "state": "wired | partial | mock", "apis": ["GET /pipelines"], "notes": "tuỳ chọn"}
  ],
  "api_tags": ["tên tag OpenAPI thuộc phân hệ, đúng chữ"],
  "tables": ["tên bảng Postgres thuộc phân hệ"],
  "open_questions": ["câu hỏi nghiệp vụ còn mở, cần Product Owner trả lời"]
}
```

Quy ước:
- Mã: `FR-<CODE>-NNN` (3 chữ số), `RULE-<CODE>-NN`, `UC-<CODE>-NN`. Đánh số liên tục từ 1.
- `status` phản ánh MÃ NGUỒN HIỆN TẠI: "Đã có" = có endpoint/logic chạy được; "Một phần" = có backend nhưng màn
  hình chưa nối, hoặc ngược lại; "Chưa có" = chỉ có trong tài liệu/backlog; "Hoãn" = bị hoãn theo quyết định.
- `state` của màn hình: "wired" = component gọi API thật (`api(`, `useQuery`, `fetch`); "mock" = dữ liệu viết
  cứng trong component; "partial" = lẫn cả hai.
- `apis` của màn hình: viết "METHOD /path" đúng như trong OpenAPI (bỏ tiền tố /api/v1).
- Màn hình doanh nghiệp chỉ có dưới `/p2/…`; màn hình admin dưới `/platform/…`; đăng nhập `/login`, `/register`.
  Giao diện ver 1 (`/dashboard`, `/pipeline`, `/users`…) ĐÃ BỊ XOÁ, không ghi vào. Bốn nhóm trang đã chuyển:
  `/p2/customers`, `/p2/customers/[id]`, `/p2/vendors`, `/p2/vendors/[id]`, `/p2/contracts/partners`, `/p2/settings`,
  `/p2/settings/ai`.
- Route động viết như Next.js: `/p2/pipelines/[id]/lineage`.
- Số lượng mỗi phân hệ: 12–25 yêu cầu, 5–10 quy tắc, 5–10 use case (có đủ main/alt/exceptions), MỌI màn hình
  của phân hệ, 3–8 câu hỏi mở.
