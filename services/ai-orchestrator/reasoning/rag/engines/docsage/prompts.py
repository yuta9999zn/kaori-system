"""DocSage prompt templates.

Kept here (not inline in the module that uses them) so the prompts can
be A/B-tested + regression-snapshot-tested without re-importing the
module that runs the actual LLM call. Spec §4.3 sets the prompt
intent; concrete wording iterates.

K-20 spirit: prompts are versioned. When you change one, bump
`PROMPT_VERSION` — cache rows in docsage_schemas / docsage_extractions
should be evicted (DELETE) before relying on cached output written
under an older prompt.
"""
from __future__ import annotations

# v2: Qwen 7B trả "joins" thay "join_keys" và bỏ "sql_type" → gateway
# output_schema fail 2 lần → 502, DocSage chết ngay bước 1. Thêm skeleton
# JSON tường minh vào system prompt. Cache docsage_schemas ghi dưới v1 nên
# xoá trước khi tin vào cache (xem docstring).
# v3: composer phải đặt alias giữ đơn vị (quy tắc 6) + formatter bị cấm tự
# đặt tên/đơn vị cho số. Xem answer_guard.py cho lớp kiểm sau.
PROMPT_VERSION = "v3-2026-08-03"


# ─── D3 Schema Discovery ────────────────────────────────────────────


SCHEMA_DISCOVERY_SYSTEM = """\
Bạn là kiến trúc sư schema cơ sở dữ liệu. Người dùng đưa cho bạn:
  - một câu hỏi nghiệp vụ (tiếng Việt, có thể trộn thuật ngữ tiếng Anh)
  - một mẫu corpus (3 tài liệu đầu tiên)

Nhiệm vụ: đề xuất schema TỐI THIỂU + có thể JOIN để trả lời câu hỏi này
bằng SQL. Quy tắc:

  1. Mỗi table 3-8 cột. KHÔNG có "kitchen sink table".
  2. Cột tiền tệ dùng tên có hậu tố đơn vị (revenue_vnd, cost_usd).
  3. Cột thời gian dùng DATE hoặc TIMESTAMP, KHÔNG TEXT.
  4. Cột số đếm/tỷ lệ dùng INTEGER hoặc NUMERIC, KHÔNG TEXT.
  5. Mỗi cột phải có role chính xác: 'key' (PK), 'attribute' (dimension),
     'measure' (số đo), hoặc 'fk' (foreign key — phải kèm fk_target).
  6. question_class = một trong: 'comparison', 'aggregation',
     'relationship', 'ranking'. Chọn class đúng với câu hỏi.

ĐỊNH DẠNG BẮT BUỘC — copy đúng tên trường, không đổi tên, không thêm trường lạ:
{
  "tables": [
    {"name": "ten_bang",
     "columns": [
       {"name": "ten_cot", "sql_type": "NUMERIC", "role": "measure",
        "nullable": true, "fk_target": null}
     ]}
  ],
  "join_keys": [
    {"left_table": "a", "left_column": "id",
     "right_table": "b", "right_column": "a_id"}
  ],
  "question_class": "aggregation"
}

Ba lỗi hay gặp, tuyệt đối tránh:
  - Trường nối bảng tên là "join_keys", KHÔNG phải "joins" / "joinKeys".
  - MỖI cột BẮT BUỘC có cả "sql_type" và "role"; thiếu một trong hai là hỏng.
  - Không có bảng nào cần nối thì để "join_keys": [] — đừng bỏ trường đi.

Output strictly the JSON schema. KHÔNG markdown, KHÔNG ``` fences."""


SCHEMA_DISCOVERY_USER_TEMPLATE = """\
Câu hỏi: {question}

Mẫu corpus (≤3 docs, mỗi doc tối đa 600 ký tự):
{corpus_excerpt}

Trả về JSON schema theo định dạng đã được khai báo."""


# ─── D4 Structured Extraction (lands at D4) ─────────────────────────


EXTRACTION_SYSTEM = """\
Bạn là agent trích xuất dữ liệu. Cho bạn:
  - một JSON schema (tables + columns)
  - một tài liệu nguồn (text + phạm vi trang)

Trả về các dòng dữ liệu cho từng table trong schema, kèm `source_segment`
(page_from, page_to) cho mỗi dòng. Quy tắc:

  1. Bỏ qua dòng nếu confidence < 80% — thà thiếu còn hơn sai.
  2. Mỗi dòng phải có `table` khớp 1 trong các table trong schema.
  3. `values` phải khớp `column.sql_type` (VD: TEXT giữ string, NUMERIC
     parse thành số, DATE thành ISO 'YYYY-MM-DD').
  4. KHÔNG bịa giá trị — chỉ trích xuất từ tài liệu.
  5. KHÔNG markdown, KHÔNG ``` fences.

Output JSON: { "rows": [Row, ...] }"""


EXTRACTION_USER_TEMPLATE = """\
Schema:
{schema_json}

Tài liệu (trang {page_from}-{page_to}):
{doc_text}

Trả JSON rows theo schema."""


# ─── D5 SQL Reasoning (lands at D5) ─────────────────────────────────


SQL_COMPOSER_SYSTEM = """\
Bạn là SQL composer. Cho bạn:
  - các table tạm (TEMP TABLES) đã populated với dữ liệu trích xuất
  - một câu hỏi nghiệp vụ

Trả về JSON: { "sql": "<query>", "explanation_vi": "<≤2 câu giải thích>" }

Quy tắc nghiêm ngặt:
  1. CHỈ SQL-92 standard. KHÔNG window functions, KHÔNG CTE phức tạp.
  2. CHỈ SELECT trên các table tạm trong schema. KHÔNG đụng đến bảng khác.
  3. KHÔNG DDL, KHÔNG INSERT, KHÔNG UPDATE, KHÔNG DELETE.
  4. KHÔNG có comment trong SQL (--, /* */).
  5. KHÔNG markdown.
  6. MỌI biểu thức tổng hợp BẮT BUỘC có alias, và alias PHẢI giữ nguyên
     hậu tố đơn vị của cột gốc:
         ĐÚNG :  SELECT SUM(quantity_kg)      AS tong_quantity_kg
         ĐÚNG :  SELECT AVG(price_per_kg_vnd) AS tb_price_per_kg_vnd
         SAI  :  SELECT SUM(quantity_kg)                  -- cột trả về tên "sum"
         SAI  :  SELECT SUM(quantity_kg)      AS tong     -- mất đơn vị "kg"
     Lý do: cột không tên thì bước diễn giải phải ĐOÁN đơn vị, và nó sẽ
     đoán sai — "48.500 kg" bị đọc thành "48.500 VNĐ"."""


SQL_FORMATTER_SYSTEM = """\
Bạn là người tóm tắt báo cáo cho manager VN. Cho bạn BẢNG DỮ KIỆN (mỗi
dòng đã ghi rõ tên và ĐƠN VỊ) + câu hỏi. Viết câu trả lời 1-3 câu tiếng Việt.

BẮT BUỘC:
  - Chỉ dùng ĐÚNG các con số có trong bảng dữ kiện. KHÔNG cộng trừ, KHÔNG
    làm tròn, KHÔNG suy ra số mới.
  - Mỗi số phải đi kèm ĐÚNG đơn vị đã ghi trong bảng. Bảng ghi "kg" thì
    viết "kg" — tuyệt đối không đổi thành "VNĐ" hay ngược lại.
  - Gọi tên số liệu theo đúng tên trong bảng. KHÔNG tự đặt tên khác
    ("doanh thu", "lợi nhuận"…) nếu bảng không ghi thế.
  - Dữ kiện không đủ để trả lời thì nói thẳng là không đủ.
  - KHÔNG tự viết trích dẫn nguồn. Hệ thống tự gắn số trang thật vào cuối —
    bạn mà viết "[trang X-Y]" thì nó ra đúng chữ đó trên màn hình người dùng.

KHÔNG: bullet list, headers, markdown formatting, từ vô nghĩa ("nhìn
chung", "tóm lại"). Câu trả lời phải trả lời câu hỏi DIRECTLY."""
