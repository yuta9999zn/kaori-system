# experiments/ — thí nghiệm liên quan Kaori gom về một chỗ (2026-09-03)

Thư mục này **không commit nội dung** (`.gitignore`: `experiments/*` trừ README).
Mục đích: mọi thí nghiệm/prototype liên quan Kaori nằm trong đúng một project
thay vì rải rác ổ `D:\`. Mỗi thư mục con tự chứa README riêng.

| Thư mục | Nguồn gốc | Là gì | Trạng thái |
|---|---|---|---|
| `kaori-train/` | `D:\kaori-train` (không git) | Pretrain GPT-NeoX nhỏ + cổng lọc CDFL (`test_cdfl_gate.py`) — bản CLI của notebook Colab H100 | thí nghiệm, chưa nối vào sản phẩm |
| `nnl-harness/` | `D:\NNL-Harness` (không git) | Harness 6 lớp R-M-C-S-O-G trên Qwen/Ollama — nguồn nghiên cứu cho ADR-0030/0032/0033/0034/0035 | đã "hút" vào `reasoning/{memory,knowledge}`; giữ để tra cứu |
| `cdfl-harness-ruby/` | `D:\CDFL harness` (git local, không remote) | Gem Ruby `cdfl_harness` port ngữ nghĩa llm-gateway + agents + tầng NNL-NTHT | spec + plan P1/P2 committed trong .git nội bộ; code chưa viết |

Đã xoá khỏi `D:\` (khôi phục được bằng `git clone`): `kaori-public-build`
(= `github.com/yuta9999zn/kaori-ai`, HEAD 54b214c khớp origin/main).
Không đụng: `D:\Kaori Document` (docx canonical), `D:\Kaori AI\kaori-dict`
(sản phẩm khác), `D:\AABW Guide` (bot đang chạy trên VPS, `.env.local` ngoài git).
