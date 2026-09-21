"""
W9 — chẩn đoán học thiếu / học vẹt, và nói ra bằng tiếng người.

Trước W9 chỉ ``churn_ml`` có kiểm chứng tử tế (backtest theo thời gian,
so với baseline RFM, ngưỡng tin cậy AUC). Hai mô hình còn lại báo đúng
MỘT con số trên tập kiểm tra:

  * hồi quy  → ``r2`` + ``mae`` trên test, không có r² trên train
  * phân nhóm → silhouette tại đúng một giá trị k

Một con số thì không phân biệt được **học vẹt** (overfit: thuộc lòng tập
huấn luyện, gặp dữ liệu mới là hỏng) với **học thiếu** (underfit: mô
hình quá đơn giản so với dữ liệu). Cả hai đều ra "r² thấp trên test",
nhưng cách chữa ngược nhau hoàn toàn: học vẹt thì phải giảm độ phức tạp
/ thêm dữ liệu, học thiếu thì phải tăng độ phức tạp / thêm biến. Nói sai
thì khách đi sửa ngược hướng.

Phải có r² trên CẢ train lẫn test mới tách được:

    r²(train) cao,  r²(test) thấp  → học vẹt
    r²(train) thấp, r²(test) thấp  → học thiếu
    hai số gần nhau và đủ cao      → dùng được

Tinh thần giống K-3 và ``churn_ml.trust_note``: đo được thì phải nói ra,
thà nhận "chưa đủ tín hiệu" còn hơn để khách hành động theo con số vô
nghĩa.

Knob env::

    KAORI_FIT_MIN_R2         (0.30) r² tối thiểu để dám nói "dùng được"
    KAORI_FIT_MIN_SILHOUETTE (0.50) độ tách nhóm tối thiểu để tin là nhóm thật

Cả hai đều trả lời cùng một câu hỏi nghiệp vụ: "đến mức nào thì Kaori
dám bảo khách hàng tin con số này". Khách khác nhau chịu rủi ro khác
nhau nên đó là knob thật. Chênh r² train-test (0,20) thì không — nó là
định nghĩa của học vẹt, không phải khẩu vị rủi ro.

Ngưỡng silhouette 0.50 lấy theo thang diễn giải Kaufman–Rousseeuw:
≤0.25 không có cấu trúc · 0.26-0.50 cấu trúc yếu, có thể do thuật toán
tự vẽ ra · 0.51-0.70 cấu trúc hợp lý · >0.70 tách rất rõ. Con số này
quan trọng: K-Means LUÔN trả về đủ k nhóm, kể cả khi dữ liệu chỉ là một
đám mây tròn. Đo thật trên một đám mây chuẩn 2 chiều cho silhouette
~0,33 — nếu lấy ngưỡng 0,15 thì hệ thống sẽ trịnh trọng báo "đã chia
được 2 nhóm khách hàng" từ dữ liệu vốn không có nhóm nào.
"""
from __future__ import annotations

import os
from typing import Optional


def _envf(name: str, default: float) -> float:
    try:
        return float(os.getenv(name, default))
    except (TypeError, ValueError):
        return default


# Chênh r² giữa train và test quá ngần này là học vẹt — đây là định
# nghĩa, không phải lựa chọn, nên không làm knob.
_MAX_GAP = 0.20

VERDICT_OK = "dung_duoc"
VERDICT_OVERFIT = "hoc_vet"
VERDICT_UNDERFIT = "hoc_thieu"


def diagnose_regression(
    *,
    r2_train: float,
    r2_test: float,
    n_train: int,
    n_features: int,
    model_name: str,
) -> dict:
    """Phán quyết cho một mô hình hồi quy + câu giải thích cho người đọc."""
    min_r2 = _envf("KAORI_FIT_MIN_R2", 0.30)
    max_gap = _MAX_GAP
    gap = r2_train - r2_test

    # Số dòng trên mỗi biến — dưới 10 là vùng mô hình dễ thuộc lòng dữ
    # liệu, cảnh báo ngay cả khi r² đang đẹp.
    rows_per_feature = (n_train / n_features) if n_features else float(n_train)

    if gap > max_gap and r2_train > r2_test:
        verdict = VERDICT_OVERFIT
        note = (
            f"Mô hình giải thích được {r2_train:.0%} biến động trên dữ liệu đã "
            f"học nhưng chỉ {r2_test:.0%} trên dữ liệu chưa từng thấy — chênh "
            f"{gap:.0%}. Đây là HỌC VẸT: mô hình đang thuộc lòng dữ liệu cũ "
            f"chứ chưa nắm quy luật. Cần thêm dữ liệu lịch sử hoặc bớt số biến "
            f"đưa vào, đừng dùng dự báo này cho quyết định lớn."
        )
    elif r2_test < min_r2 and r2_train < min_r2 + max_gap:
        verdict = VERDICT_UNDERFIT
        note = (
            f"Mô hình chỉ giải thích được {r2_test:.0%} biến động, và ngay trên "
            f"dữ liệu đã học cũng chỉ {r2_train:.0%} — HỌC THIẾU: các biến hiện "
            f"có chưa đủ để giải thích chỉ tiêu này. Cần bổ sung yếu tố ảnh "
            f"hưởng (mùa vụ, khuyến mãi, kênh bán…) chứ không phải đổi mô hình."
        )
    elif r2_test < min_r2:
        verdict = VERDICT_UNDERFIT
        note = (
            f"Độ chính xác trên dữ liệu mới chỉ {r2_test:.0%} — dưới mức đủ tin "
            f"({min_r2:.0%}). Hãy xem kết quả như tham khảo."
        )
    else:
        verdict = VERDICT_OK
        note = (
            f"Mô hình giải thích {r2_test:.0%} biến động trên dữ liệu chưa từng "
            f"thấy, sát với {r2_train:.0%} trên dữ liệu đã học — không có dấu "
            f"hiệu học vẹt, dùng được."
        )

    warnings: list[str] = []
    if rows_per_feature < 10:
        warnings.append(
            f"Chỉ {rows_per_feature:.1f} dòng cho mỗi biến ({n_train} dòng / "
            f"{n_features} biến). Dưới 10 dòng/biến thì con số đẹp cũng dễ là "
            f"ngẫu nhiên — nên gom thêm dữ liệu trước khi tin."
        )

    return {
        "verdict": verdict,
        "trustworthy": verdict == VERDICT_OK,
        "r2_train": round(float(r2_train), 4),
        "r2_test": round(float(r2_test), 4),
        "r2_gap": round(float(gap), 4),
        "rows_per_feature": round(float(rows_per_feature), 1),
        "model": model_name,
        "trust_note": note,
        "warnings": warnings,
    }


def diagnose_clustering(
    *,
    best_k: int,
    best_silhouette: float,
    sweep: list[dict],
) -> dict:
    """Phán quyết cho phân nhóm.

    ``sweep`` là [{k, silhouette}] đã quét — có nó mới biết k đang chọn là
    đỉnh thật hay chỉ là giá trị mặc định. Silhouette ~0 nghĩa các nhóm
    chồng lấn: chia bao nhiêu nhóm cũng vậy, dữ liệu vốn không có ranh.
    """
    min_sil = _envf("KAORI_FIT_MIN_SILHOUETTE", 0.50)
    trustworthy = best_silhouette >= min_sil

    if trustworthy:
        note = (
            f"Chia {best_k} nhóm cho độ tách nhóm {best_silhouette:.2f} — đã quét "
            f"{len(sweep)} phương án và đây là phương án tách rõ nhất. Các nhóm "
            f"khác biệt đủ rõ để đặt tên và áp chính sách riêng."
        )
    else:
        note = (
            f"Độ tách nhóm cao nhất chỉ đạt {best_silhouette:.2f} (cần ≥ "
            f"{min_sil:.2f}) qua {len(sweep)} phương án — các nhóm CHỒNG LẤN "
            f"nhau, dữ liệu hiện tại chưa có ranh giới tự nhiên. Hãy xem cách "
            f"chia này như một cách xếp loại tạm, đừng dựa vào nó để tách chính "
            f"sách chăm sóc; bổ sung thêm chiều dữ liệu (tần suất, kênh, ngành "
            f"hàng) sẽ giúp nhóm rõ hơn."
        )

    return {
        "k": best_k,
        "silhouette_score": round(float(best_silhouette), 3),
        "silhouette_sweep": sweep,
        "trustworthy": trustworthy,
        "trust_note": note,
    }


def time_aware_split_index(n: int, test_size: float = 0.2) -> Optional[int]:
    """Vị trí cắt train/test theo THỜI GIAN (train = phần cũ hơn).

    Với dữ liệu có cột ngày, cắt ngẫu nhiên là rò rỉ tương lai: mô hình
    được học vài dòng tháng 12 rồi đi "dự báo" tháng 6 — r² đẹp giả mà
    không tái lập được khi chạy thật. Trả None khi quá ít dòng để cắt.
    """
    cut = int(n * (1 - test_size))
    if cut < 2 or n - cut < 2:
        return None
    return cut
