"""
General-purpose analysis template registry.
Templates are auto-selected based on detected column types.

Unlike Kise AI's hardcoded retail templates,
Kaori templates adapt to whatever data structure the user uploads.
"""
from dataclasses import dataclass, field
from typing import Callable


@dataclass
class AnalysisTemplate:
    template_id: str
    display_name: str
    description: str
    required_types: list[str]          # Required canonical data types
    required_purposes: list[str]       # Required sheet purposes (empty = any)
    min_rows: int                      # Minimum rows needed
    optional_types: list[str] = field(default_factory=list)
    model_hint: str = "llm_narrative"  # "statistical", "ml_clustering", etc.
    # Default semantics: ``required_types`` is "any of" (one match is enough).
    # Some templates need *all* listed types simultaneously (e.g.
    # bank_classify needs both currency AND text). Setting this flag flips
    # the eligibility check from ``any`` to ``all``.
    require_all_types: bool = False

    def is_eligible(self, detected_types: set[str], detected_purpose: str | None, row_count: int) -> bool:
        if row_count < self.min_rows:
            return False
        if self.required_types:
            if self.require_all_types:
                if not all(t in detected_types for t in self.required_types):
                    return False
            else:
                if not any(t in detected_types for t in self.required_types):
                    return False
        if self.required_purposes and detected_purpose not in self.required_purposes:
            return False
        return True


TEMPLATE_REGISTRY: list[AnalysisTemplate] = [
    AnalysisTemplate(
        template_id="summary_stats",
        display_name="Thống kê tổng quan",
        description="Mean, median, std, min/max, quartiles cho tất cả cột số",
        required_types=["integer", "decimal", "currency"],
        required_purposes=[],
        min_rows=5,
        model_hint="statistical",
    ),
    AnalysisTemplate(
        template_id="time_series",
        display_name="Chuỗi thời gian",
        description="Xu hướng, mùa vụ, dự báo — cần cột ngày + số",
        required_types=["date"],
        optional_types=["integer", "decimal", "currency"],
        required_purposes=[],
        min_rows=14,
        model_hint="statistical",
    ),
    AnalysisTemplate(
        template_id="distribution",
        display_name="Phân phối dữ liệu",
        description="Histogram (biểu đồ phân bố), ngoại lệ, độ lệch/độ nhọn",
        required_types=["integer", "decimal", "currency"],
        required_purposes=[],
        min_rows=30,
        model_hint="statistical",
    ),
    AnalysisTemplate(
        template_id="correlation",
        display_name="Ma trận tương quan",
        description="Tương quan Pearson/Spearman giữa các biến số — cần ≥2 cột số",
        required_types=["integer", "decimal", "currency"],
        required_purposes=[],
        min_rows=20,
        model_hint="statistical",
    ),
    AnalysisTemplate(
        template_id="clustering",
        display_name="Phân nhóm (Clustering)",
        description="K-means (phân cụm tự động), silhouette (độ tách cụm) — cần ≥3 cột số",
        required_types=["integer", "decimal", "currency"],
        required_purposes=[],
        min_rows=50,
        model_hint="ml_clustering",
    ),
    AnalysisTemplate(
        template_id="cohort",
        display_name="Cohort Retention",
        description="Bảng giữ chân khách hàng theo tháng",
        required_types=["date"],
        required_purposes=["customer_master", "transaction_list"],
        min_rows=100,
        model_hint="statistical",
    ),
    AnalysisTemplate(
        template_id="churn",
        display_name="Nguy cơ rời bỏ (Churn)",
        description="RFM (Gần đây–Tần suất–Chi tiêu) + dự đoán churn (khách rời bỏ) — cần mã khách hàng + ngày + giá trị",
        required_types=["date"],
        required_purposes=["customer_master", "transaction_list"],
        min_rows=100,
        model_hint="ml_classification",
    ),
    AnalysisTemplate(
        template_id="anomaly",
        display_name="Phát hiện bất thường",
        description="Ngoại lệ theo IQR (khoảng tứ phân vị) + Z-score (độ lệch chuẩn), bất thường theo chuỗi thời gian",
        required_types=["integer", "decimal", "currency", "date"],
        required_purposes=[],
        min_rows=30,
        model_hint="statistical",
    ),
    AnalysisTemplate(
        template_id="regression",
        display_name="Hồi quy dự đoán",
        description="Hồi quy tuyến tính/gradient boosting — cần cột mục tiêu + các biến đầu vào",
        required_types=["integer", "decimal", "currency"],
        required_purposes=[],
        min_rows=50,
        model_hint="ml_regression",
    ),
    AnalysisTemplate(
        template_id="bank_classify",
        display_name="Phân loại giao dịch ngân hàng",
        description="Phân loại sao kê theo danh mục chi tiêu",
        # Both types are mandatory: currency for the amount column, text for
        # the description column (the thing being classified). Without text,
        # there is nothing to assign to a category.
        required_types=["currency", "text"],
        require_all_types=True,
        required_purposes=["transaction_list", "bank_statement"],
        min_rows=10,
        model_hint="statistical",
    ),
]


# ─── W1: tham số mỗi mẫu hỏi người dùng ──────────────────────────────
#
# Trước W1, mẫu nào cần "cột chỉ tiêu" thì engine tự lấy cột số đầu
# tiên — người dùng không có đường nào can thiệp ngoài sửa tay JSON.
# Bảng này khai mẫu nào hỏi gì, để giao diện dựng form ở bước 4 của
# wizard. Thêm mẫu mới = thêm một dòng ở đây, không sửa giao diện.

TEMPLATE_PARAMS: dict[str, tuple[str, ...]] = {
    "time_series":  ("target_col", "date_col"),
    "distribution": ("target_col",),
    "anomaly":      ("target_col", "date_col"),
    "regression":   ("target_col",),
    "cohort":       ("date_col", "group_col"),
    "churn":        ("target_col", "date_col", "group_col"),
}

_PARAM_META: dict[str, dict] = {
    "target_col": {
        "label_vi": "Cột chỉ tiêu",
        "hint_vi": "Con số cần đo — ví dụ doanh thu, thành tiền.",
        "kind": "numeric",
    },
    "date_col": {
        "label_vi": "Cột thời gian",
        "hint_vi": "Trục ngày dùng để xếp theo thời gian.",
        "kind": "date",
    },
    "group_col": {
        "label_vi": "Cột nhóm theo",
        "hint_vi": "Xẻ kết quả theo khách hàng, khu vực, danh mục…",
        "kind": "text",
    },
}

def _options_for(key: str, columns: dict[str, list[str]] | None) -> list[str]:
    """Danh sách cột được phép chọn cho một tham số.

    `group_col` KHÔNG chỉ lấy cột text: mã khách hàng thường là số
    (`Customer ID` của Online Retail II), mà đó lại chính là thứ cohort
    và churn cần nhóm theo. Bỏ sót nó thì gợi ý rơi vào `Invoice` —
    nhóm theo từng hoá đơn, tức mỗi nhóm một dòng, cohort vô nghĩa.
    Bắt được khi chạy thật 2026-09-20.
    """
    cols = columns or {}
    if key == "target_col":
        # Giữ nguyên mọi cột số, kể cả cột trông như mã: người dùng có
        # quyền ghi đè, và bộ đoán đã tự tránh cột mã khi chọn mặc định.
        return list(cols.get("numeric", []))
    if key == "date_col":
        return list(cols.get("date", []))
    if key == "group_col":
        from .column_picker import is_identifier_like
        numeric_ids = [c for c in cols.get("numeric", []) if is_identifier_like(c)]
        return list(cols.get("text", [])) + numeric_ids
    return []


def columns_from_df(df) -> dict[str, list[str]]:
    """Tên cột theo nhóm kiểu, để giao diện đổ vào ô chọn.

    Tách khỏi `profile_from_df` (chỉ trả tập KIỂU) vì form cần TÊN cột
    thật của chính lần chạy đó — không suy ra được từ tập kiểu.
    """
    import pandas as pd

    out: dict[str, list[str]] = {"numeric": [], "date": [], "text": []}
    for col in df.columns:
        dtype = df[col].dtype
        if pd.api.types.is_datetime64_any_dtype(dtype):
            out["date"].append(str(col))
        elif pd.api.types.is_numeric_dtype(dtype) and not pd.api.types.is_bool_dtype(dtype):
            out["numeric"].append(str(col))
        else:
            out["text"].append(str(col))
    return out


def params_for_template(
    template_id: str,
    columns: dict[str, list[str]] | None,
) -> list[dict]:
    """Mô tả form tham số cho một mẫu.

    `default` là gợi ý của Kaori — cùng bộ luật tên mà engine dùng khi
    người dùng không chọn gì (`column_picker`). Nhờ vậy ô select mở ra
    đã trỏ đúng cột engine sẽ chạy, không có cảnh "màn hình nói một
    đằng, kết quả chạy một nẻo".
    """
    keys = TEMPLATE_PARAMS.get(template_id, ())
    if not keys:
        return []
    from .column_picker import (
        suggest_date_column,
        suggest_group_column,
        suggest_measure_column,
    )

    suggesters = {
        "target_col": suggest_measure_column,
        "date_col": suggest_date_column,
        "group_col": suggest_group_column,
    }
    out: list[dict] = []
    for key in keys:
        meta = _PARAM_META[key]
        options = _options_for(key, columns)
        if not options:
            # Không có cột nào thuộc kiểu này trong lần chạy (hoặc caller
            # không truyền `columns`) ⇒ bỏ hẳn tham số. Một ô select rỗng
            # chỉ làm người dùng bối rối; engine vẫn tự đoán như cũ.
            continue
        out.append({
            "key": key,
            "label_vi": meta["label_vi"],
            "hint_vi": meta["hint_vi"],
            "kind": meta["kind"],
            # Không bắt buộc: bỏ trống thì engine tự đoán và khai
            # `target_col_source='heuristic'` trong kết quả.
            "required": False,
            "options": options,
            "default": suggesters[key](options),
        })
    return out


def profile_from_df(df) -> tuple[set[str], str | None, int]:
    """Derive (detected_types, detected_purpose, row_count) from a loaded
    Silver DataFrame so /analytics/templates?run_id= can compute eligibility
    server-side (the FE picker has no profile of its own — incident
    2026-07-10, every template showed "chưa đủ điều kiện" on clean data).

    Canonical types mirror the registry vocabulary: datetime64 → "date",
    integer → "integer", float → "decimal", anything else → "text".
    Purpose is a shape heuristic, not Stage-2 semantics: a date axis plus a
    numeric measure is the transaction-list shape the churn/cohort
    templates ask for; without a date axis we claim nothing.
    """
    import pandas as pd

    types: set[str] = set()
    for col in df.columns:
        dtype = df[col].dtype
        if pd.api.types.is_datetime64_any_dtype(dtype):
            types.add("date")
        elif pd.api.types.is_integer_dtype(dtype):
            types.add("integer")
        elif pd.api.types.is_float_dtype(dtype):
            types.add("decimal")
        else:
            types.add("text")

    has_numeric = bool(types & {"integer", "decimal", "currency"})
    purpose = "transaction_list" if ("date" in types and has_numeric) else None
    return types, purpose, len(df)


def get_eligible_templates(
    detected_types: set[str],
    detected_purpose: str | None,
    row_count: int,
    columns: dict[str, list[str]] | None = None,
) -> list[dict]:
    """Return list of eligible templates with eligibility reason.

    `columns` (W1) là tên cột thật của lần chạy, dùng để kèm `params` —
    mô tả form tham số cho giao diện. Không truyền thì `params` rỗng và
    hành vi y như trước (caller cũ + test không phải đổi).
    """
    return [
        {
            "template_id": t.template_id,
            "display_name": t.display_name,
            "description": t.description,
            "eligible": t.is_eligible(detected_types, detected_purpose, row_count),
            "min_rows": t.min_rows,
            "model_hint": t.model_hint,
            "params": params_for_template(t.template_id, columns),
        }
        for t in TEMPLATE_REGISTRY
    ]
