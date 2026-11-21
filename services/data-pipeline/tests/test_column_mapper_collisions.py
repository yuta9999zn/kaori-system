"""
Bước 2 (nhận diện lược đồ) — hai lỗi thấy khi thử bộ M&A tiếng Anh 13/11/2026:

1. Khớp "tập con" tự tin giả: ``fuzz.token_set_ratio`` cho 100 điểm khi từ
   của tên đồng nghĩa nằm trọn trong tên cột. "target_city" ⊃ "target"
   (alias của sla_target) → 0.95, dù nghĩa khác hẳn.
2. Nhiều cột cùng một tên chuẩn: target_city / target_state / target_domain
   cùng ra sla_target; deal_value_usd + amount_status cùng ra amount. Lúc làm
   sạch, khoá JSONB đè nhau → mất dữ liệu một cột mà không ai biết.
"""
from __future__ import annotations

import pytest

from data_pipeline.data_plane.bronze import column_mapper as cm

MA_HEADERS = [
    "deal_id", "announced_date", "year", "acquirer_name", "acquirer_domain",
    "acquirer_country", "target_name", "target_domain", "target_country",
    "target_state", "target_city", "sector", "deal_type", "stake_pct",
    "deal_status", "deal_value_usd", "amount_status", "cross_border",
    "news_mentions", "news_source", "news_url", "news_excerpt",
]


def _by_source(mappings):
    return {m["source_column"]: m for m in mappings}


@pytest.fixture(autouse=True)
def _need_dictionary():
    if not cm._LANGUAGE_DICT:
        pytest.skip("language_dictionary.json không nạp được trong môi trường test")


class TestSubsetMatchIsNeverConfident:

    def test_target_city_is_not_a_confident_sla_target(self):
        m = _by_source(cm.map_columns(["target_city"]))["target_city"]
        if m["canonical_name"] == "sla_target":
            assert m["confidence"] < 0.8
            assert cm.FLAG_LOW_CONFIDENCE in m["uncertainty_flags"]

    @pytest.mark.parametrize("header", [
        "target city", "target state", "amount status", "deal id", "acquirer country",
    ])
    def test_extra_or_lookalike_words_cap_confidence(self, header):
        r = cm._fuzzy_match(header, "unknown")
        assert r is None or r["confidence"] < 0.8, r

    def test_every_word_covered_can_still_be_confident(self):
        # cùng từ, khác thứ tự / dấu nối → vẫn tự tin
        r = cm._fuzzy_match("amount total", "unknown")
        assert r is not None and r["confidence"] >= 0.8, r

    def test_exact_aliases_still_win_outright(self):
        ms = _by_source(cm.map_columns(["amount", "date", "country"]))
        assert ms["amount"]["method"] == "exact_match"
        assert ms["amount"]["confidence"] == 1.0
        assert ms["date"]["canonical_name"] == "date"


class TestOneColumnPerCanonical:

    def test_ma_headers_never_share_a_canonical_name(self):
        ms = cm.resolve_canonical_collisions(cm.map_columns(MA_HEADERS))
        names = [m["canonical_name"] for m in ms]
        assert len(names) == len(set(names)), sorted(names)

    def test_loser_keeps_own_name_and_offers_old_guess(self):
        ms = cm.resolve_canonical_collisions([
            {"source_column": "Doanh thu", "canonical_name": "amount", "confidence": 1.0,
             "method": "exact_match", "uncertainty_flags": [], "alternatives": []},
            {"source_column": "amount_status", "canonical_name": "amount", "confidence": 0.75,
             "method": "fuzzy_match", "uncertainty_flags": ["LOW_CONFIDENCE"], "alternatives": []},
        ])
        win, lose = ms
        assert win["canonical_name"] == "amount" and win["confidence"] == 1.0
        assert lose["canonical_name"] == "amount_status"
        assert lose["confidence"] == 0.0 and lose["method"] == "no_match"
        assert cm.FLAG_DUPLICATE_CANONICAL in lose["uncertainty_flags"]
        assert lose["alternatives"][0] == {"canonical_name": "amount", "confidence": 0.75}

    def test_tie_at_the_top_keeps_nobody(self):
        # deal_value_usd và amount_status cùng 0.75 → máy không có căn cứ
        # chọn; cả hai giữ tên gốc, gợi ý "amount" nằm trong alternatives.
        ms = cm.resolve_canonical_collisions([
            {"source_column": "deal_value_usd", "canonical_name": "amount", "confidence": 0.75,
             "method": "fuzzy_match"},
            {"source_column": "amount_status", "canonical_name": "amount", "confidence": 0.75,
             "method": "fuzzy_match"},
        ])
        assert [m["canonical_name"] for m in ms] == ["deal_value_usd", "amount_status"]
        assert all(m["alternatives"][0]["canonical_name"] == "amount" for m in ms)

    def test_passthrough_name_never_collides_with_a_kept_name(self):
        # cột thua tên "amount" (viết hoa khác) không được quay lại đè "amount"
        ms = cm.resolve_canonical_collisions([
            {"source_column": "Amount", "canonical_name": "amount", "confidence": 1.0,
             "method": "exact_match"},
            {"source_column": "amount", "canonical_name": "amount", "confidence": 0.9,
             "method": "fuzzy_match"},
        ])
        assert {m["canonical_name"] for m in ms} == {"amount", "amount_2"}

    def test_no_collision_is_a_no_op(self):
        ms = [{"source_column": "a", "canonical_name": "x", "confidence": 1.0,
               "method": "exact_match", "uncertainty_flags": [], "alternatives": []}]
        before = [dict(m) for m in ms]
        assert cm.resolve_canonical_collisions(ms) == before
