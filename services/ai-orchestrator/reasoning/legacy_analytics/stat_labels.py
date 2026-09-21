"""
W6 — nhãn tiếng Việt cho các chỉ số trên thẻ kết quả.

Thẻ `stats_card` ra FE dưới dạng ``{khoá: giá trị}`` và giao diện in
khoá y nguyên, viết hoa lên: người dùng nhìn thấy ``METHOD → mad``,
``TARGET COL SOURCE → heuristic``, ``OUTLIER PCT → 0.0568``. Chạy thật
trên dữ liệu Đồng Xanh thì một thẻ có tới chín ô kiểu đó — tiếng Anh,
viết tắt, và là ngôn ngữ của người viết thuật toán chứ không phải của
người đọc báo cáo (tenet 7: tránh "ETL", "dtype", "inference").

Nhãn đặt ở BACKEND chứ không phải bảng tra trong giao diện, vì chính
backend mới biết mỗi khoá nghĩa là gì và sinh ra nó ở đâu; giao diện chỉ
hiển thị. Khoá lạ vẫn hiện được — FE tự làm đẹp tên khoá — nên thêm chỉ
số mới không làm vỡ màn hình, chỉ là chưa có nhãn đẹp.

``value_labels`` lo mấy khoá mà GIÁ TRỊ cũng là mã nội bộ (`mad`,
`heuristic`, `hoc_vet`).
"""
from __future__ import annotations

from typing import Any, Optional

# Tên hiển thị của từng chỉ số. Nhóm theo nơi sinh ra để dễ soát.
_LABELS: dict[str, str] = {
    # — chọn cột (W1/W8) —
    "target_col": "Chỉ tiêu đang đo",
    "target": "Chỉ tiêu đang đo",
    "target_col_source": "Cột này do đâu mà có",
    "features": "Các biến giải thích",
    "columns_used": "Cột đã dùng",
    "columns_analysed": "Số cột đã xét",

    # — ngoại lai (W7) —
    "method": "Cách phát hiện",
    "outlier_method": "Cách phát hiện",
    "reason": "Diễn giải",
    "outlier_count": "Số giá trị cực đoan",
    "outlier_pct": "Tỉ lệ cực đoan",
    "outlier_periods": "Số kỳ bất thường",

    # — xu hướng —
    "trend": "Xu hướng",
    "trend_reliable": "Xu hướng đáng tin",
    "trend_warning": "Cảnh báo về xu hướng",
    "slope_per_period": "Mức thay đổi mỗi kỳ",
    "robust_slope_per_period": "Mức thay đổi mỗi kỳ (bỏ ảnh hưởng kỳ cực đoan)",
    "periods_analysed": "Số kỳ đã xét",
    "forecast_horizon_days": "Tầm dự báo (ngày)",

    # — phân phối / thống kê mô tả —
    "q1": "Tứ phân vị dưới",
    "q3": "Tứ phân vị trên",
    "median": "Trung vị",
    "total_rows": "Tổng số dòng",
    "numeric_columns": "Số cột số",
    "null_rate": "Tỉ lệ ô trống",

    # — hình dạng phân phối (W13) —
    "skew": "Độ lệch phân phối",
    "do_lech": "Độ lệch phân phối",
    "mean_is_representative": "Trung bình có đại diện được không",
    "share_above_mean": "Tỉ lệ dòng ở trên mức trung bình",
    "shape_note": "Về hình dạng phân phối",
    "skewed_columns": "Cột lệch mạnh",

    # — tương quan —
    "top_pair": "Cặp liên hệ mạnh nhất",
    "top_spearman_r": "Mức liên hệ theo thứ hạng (Spearman)",
    "top_pearson_r": "Mức liên hệ tuyến tính (Pearson)",
    "outlier_driven_pairs": "Số cặp nghi do điểm cực đoan dựng lên",
    "note": "Ghi chú",

    # — phân nhóm (W9/W10) —
    "k": "Số nhóm",
    "silhouette_score": "Độ tách nhóm",
    "silhouette_sweep": "Các phương án đã thử",
    "silhouette_sampled_rows": "Số dòng dùng để chấm độ tách nhóm",
    "rows_clustered": "Số dòng đã phân nhóm",
    "scaler": "Cách chuẩn hoá thang đo",
    "log_transformed_columns": "Cột đã lấy log trước khi chuẩn hoá",

    # — hồi quy (W9) —
    "verdict": "Kết luận về mô hình",
    "r2_score": "Độ chính xác trên dữ liệu mới",
    "r2_test": "Độ chính xác trên dữ liệu mới",
    "r2_train": "Độ chính xác trên dữ liệu đã học",
    "r2_gap": "Chênh lệch giữa hai con số trên",
    "rows_per_feature": "Số dòng cho mỗi biến",
    "mae": "Sai số trung bình",
    "model": "Mô hình",
    "model_detail": "Cấu hình mô hình",
    "train_size": "Số dòng để học",
    "test_size": "Số dòng để kiểm chứng",
    "split_basis": "Cách chia dữ liệu học / kiểm chứng",
    "warnings": "Lưu ý",
    "collinear_note": "Về biến trùng lặp",

    # — dữ liệu thiếu (W12) —
    "rows_input": "Số dòng đưa vào",
    "rows_used": "Số dòng thực sự dùng được",
    "rows_dropped_missing": "Số dòng bỏ vì thiếu dữ liệu",
    "rows_dropped_pct": "Tỉ lệ dòng bị bỏ",
    "missing_note": "Về dữ liệu thiếu",
    "missing_by_column": "Cột gây mất nhiều dòng nhất",
    "columns_dropped_missing": "Cột đã bỏ vì thiếu quá nhiều",

    # — churn —
    "high_risk": "Khách nguy cơ cao",
    "medium_risk": "Khách nguy cơ vừa",
    "low_risk": "Khách nguy cơ thấp",
    "as_of_date": "Tính đến ngày",
}

_OUTLIER_METHOD_LABELS: dict[Any, str] = {
    "mad": "Độ lệch tuyệt đối trung vị (bền với giá trị cực đoan)",
    "iqr": "Hàng rào tứ phân vị",
    "constant": "Cột gần như một giá trị — bắt phần khác biệt",
    "none": "Chưa đủ dữ liệu để kết luận",
}

# Khoá mà GIÁ TRỊ cũng là mã nội bộ.
_VALUE_LABELS: dict[str, dict[Any, str]] = {
    "target_col_source": {
        "user": "Bạn tự chọn trên giao diện",
        "heuristic": "Kaori đoán theo tên cột",
        "fallback": "Không đoán được — lấy cột đầu tiên",
    },
    # `method` và `outlier_method` là hai tên cho cùng một thứ (thẻ xu
    # hướng dùng tên thứ hai để khỏi đụng `method` của chính nó). Chạy
    # thật mới thấy thẻ xu hướng còn hiện "mad" trần.
    "method": _OUTLIER_METHOD_LABELS,
    "outlier_method": _OUTLIER_METHOD_LABELS,
    "verdict": {
        "dung_duoc": "Dùng được",
        "hoc_vet": "Học vẹt — thuộc lòng dữ liệu cũ",
        "hoc_thieu": "Học thiếu — biến hiện có chưa đủ giải thích",
    },
    "trend_reliable": {True: "Có", False: "Không — xem cảnh báo"},
    "mean_is_representative": {
        True: "Có — phân phối cân đối",
        False: "Không — dùng trung vị làm mức điển hình",
    },
}

# Đơn vị hiển thị, để giao diện format cho đúng thay vì in số trần.
_UNITS: dict[str, str] = {
    "outlier_pct": "ratio",
    "null_rate": "ratio",
    "top_spearman_r": "ratio",
    "top_pearson_r": "ratio",
    "r2_score": "ratio", "r2_test": "ratio", "r2_train": "ratio", "r2_gap": "ratio",
    "silhouette_score": "plain",
    "share_above_mean": "ratio",
    "rows_dropped_pct": "ratio",
    "rows_input": "count", "rows_used": "count", "rows_dropped_missing": "count",
    "silhouette_sampled_rows": "count",
    "outlier_count": "count", "total_rows": "count",
    "rows_clustered": "count", "train_size": "count", "test_size": "count",
    "columns_analysed": "count", "numeric_columns": "count",
    "high_risk": "count", "medium_risk": "count", "low_risk": "count",
}


def decorate(data: dict, *, measure_unit: Optional[str] = None) -> dict:
    """``{labels, value_labels, units}`` cho một thẻ số liệu.

    ``measure_unit`` là đơn vị của chỉ tiêu đang đo (vnd / count / …) —
    dùng cho các ngưỡng và mức thay đổi vốn cùng đơn vị với chỉ tiêu.
    Khoá nào không biết thì bỏ qua, giao diện tự xoay xở.
    """
    keys = [k for k in data if k not in ("trustworthy", "trust_note")]
    labels = {k: _LABELS[k] for k in keys if k in _LABELS}

    value_labels: dict[str, dict] = {}
    for k in keys:
        if k in _VALUE_LABELS:
            v = data[k]
            if v in _VALUE_LABELS[k]:
                value_labels[k] = {str(v): _VALUE_LABELS[k][v]}

    units = {k: _UNITS[k] for k in keys if k in _UNITS}
    if measure_unit:
        for k in ("slope_per_period", "robust_slope_per_period",
                  "median", "q1", "q3", "mae"):
            if k in data:
                units[k] = measure_unit

    out: dict = {}
    if labels:
        out["labels"] = labels
    if value_labels:
        out["value_labels"] = value_labels
    if units:
        out["units"] = units
    return out


def decorate_blocks(blocks: list[dict]) -> list[dict]:
    """Gắn nhãn cho MỌI thẻ số liệu trong một danh sách khối.

    Đặt ở một chỗ (runner) thay vì rải vào từng template: thêm chỉ số mới
    ở engine là có nhãn ngay, không phải nhớ sửa hai nơi.

    Đơn vị suy từ chính khối: thẻ nào khai `target_col` thì các ngưỡng và
    mức thay đổi của nó cùng đơn vị với chỉ tiêu đó.
    """
    from .column_picker import measure_unit

    for b in blocks:
        if b.get("type") != "stats_card":
            continue
        data = b.get("data")
        if not isinstance(data, dict):
            continue
        tcol = data.get("target_col") or data.get("target")
        unit = measure_unit(str(tcol)) if tcol else None
        b.update(decorate(data, measure_unit=unit))
    return blocks
