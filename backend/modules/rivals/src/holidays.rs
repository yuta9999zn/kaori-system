//! Ngày lễ Nhật và kỳ nghỉ dài của người Nhật (RULE-RIVALS-09, D31).
//!
//! Lịch được **sinh thành dữ liệu** của doanh nghiệp (`rivals_factors`, có
//! `rule_key`), sửa và xoá được; nơi dùng chỉ đọc bảng, không đọc hằng số ở đây.
//! Sinh năm Y tạo các ngày lễ của năm Y và hai kỳ nghỉ **bắt đầu** trong năm Y
//! (kỳ nghỉ năm mới 29/12/Y–3/1/Y+1; ngày 1–3/1/Y thuộc kỳ nghỉ của năm Y−1).
//!
//! Luật ngày lễ (国民の祝日に関する法律) theo bản hiện hành:
//! - ngày cố định và "Thứ Hai hạnh phúc" (ハッピーマンデー);
//! - xuân phân, thu phân theo công thức gần đúng của Đài thiên văn quốc gia,
//!   đúng cho 1980–2099;
//! - **nghỉ bù** (振替休日): lễ rơi vào Chủ nhật thì ngày gần nhất sau đó mà
//!   không phải ngày lễ được nghỉ;
//! - **ngày nghỉ quốc dân** (国民の休日): một ngày không phải lễ, không phải
//!   Chủ nhật hay ngày nghỉ bù, nằm giữa hai ngày lễ thì được nghỉ;
//! - ngoại lệ: 2019 (lên ngôi), 2020 và 2021 (dời ngày vì Olympic Tokyo).

use chrono::{Datelike, Duration, NaiveDate, Weekday};

/// Năm sinh được: luật hiện hành có Ngày của Núi từ 2016; công thức phân điểm đúng tới 2099.
pub const FIRST_YEAR: i32 = 2016;
pub const LAST_YEAR: i32 = 2099;

/// Một ngày nghỉ hoặc một kỳ nghỉ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holiday {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub name: &'static str,
    /// Khoá chống trùng khi sinh lại (`rivals_factors.rule_key`): ngày lễ theo
    /// ngày (`jp:2026-05-06`), kỳ nghỉ theo năm bắt đầu (`jp_break:obon:2026`).
    pub key: String,
}

const NEW_YEAR: &str = "Tết dương lịch (元日)";
const COMING_OF_AGE: &str = "Lễ Thành nhân (成人の日)";
const FOUNDATION: &str = "Ngày Kiến quốc (建国記念の日)";
const EMPEROR: &str = "Sinh nhật Thiên hoàng (天皇誕生日)";
const VERNAL: &str = "Xuân phân (春分の日)";
const SHOWA: &str = "Ngày Showa (昭和の日)";
const CONSTITUTION: &str = "Ngày Hiến pháp (憲法記念日)";
const GREENERY: &str = "Ngày Cây xanh (みどりの日)";
const CHILDREN: &str = "Ngày Thiếu nhi (こどもの日)";
const MARINE: &str = "Ngày của Biển (海の日)";
const MOUNTAIN: &str = "Ngày của Núi (山の日)";
const RESPECT_AGED: &str = "Ngày Kính lão (敬老の日)";
const AUTUMNAL: &str = "Thu phân (秋分の日)";
const SPORTS: &str = "Ngày Thể thao (スポーツの日)";
const HEALTH_SPORTS: &str = "Ngày Thể dục (体育の日)";
const CULTURE: &str = "Ngày Văn hoá (文化の日)";
const LABOR_THANKS: &str = "Ngày Cảm tạ lao động (勤労感謝の日)";
const ENTHRONEMENT: &str = "Ngày lên ngôi (即位の日)";
const ENTHRONEMENT_CEREMONY: &str = "Lễ đăng quang (即位礼正殿の儀)";
const SUBSTITUTE: &str = "Nghỉ bù (振替休日)";
const CITIZENS: &str = "Ngày nghỉ quốc dân (国民の休日)";
const OBON: &str = "Obon (お盆)";
const YEAR_END: &str = "Nghỉ năm mới (年末年始)";

/// Ngày `day` tháng `month`; `None` khi không có ngày đó.
fn d(year: i32, month: u32, day: u32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(year, month, day)
}

/// Thứ Hai thứ `n` của tháng.
fn nth_monday(year: i32, month: u32, n: u32) -> Option<NaiveDate> {
    let first = d(year, month, 1)?;
    let offset = (7 + Weekday::Mon.num_days_from_monday() - first.weekday().num_days_from_monday()) % 7;
    first.checked_add_signed(Duration::days(i64::from(offset + 7 * (n - 1))))
}

/// Ngày của xuân phân (tháng 3) hoặc thu phân (tháng 9): công thức 1980–2099.
fn equinox(year: i32, base: f64) -> u32 {
    let y = f64::from(year - 1980);
    let day = base + 0.242194 * y - (y / 4.0).floor();
    // Kết quả luôn nằm trong 19–24 với mọi năm trong khoảng hỗ trợ.
    day.floor().clamp(1.0, 31.0) as u32
}

/// Ngày lễ chính thức (国民の祝日) của năm, chưa có nghỉ bù và ngày nghỉ quốc dân.
fn national(year: i32) -> Vec<(NaiveDate, &'static str)> {
    let mut out: Vec<(Option<NaiveDate>, &'static str)> = vec![
        (d(year, 1, 1), NEW_YEAR),
        (nth_monday(year, 1, 2), COMING_OF_AGE),
        (d(year, 2, 11), FOUNDATION),
        (d(year, 3, equinox(year, 20.8431)), VERNAL),
        (d(year, 4, 29), SHOWA),
        (d(year, 5, 3), CONSTITUTION),
        (d(year, 5, 4), GREENERY),
        (d(year, 5, 5), CHILDREN),
        (nth_monday(year, 9, 3), RESPECT_AGED),
        (d(year, 9, equinox(year, 23.2488)), AUTUMNAL),
        (d(year, 11, 3), CULTURE),
        (d(year, 11, 23), LABOR_THANKS),
    ];
    // Sinh nhật Thiên hoàng: 23/12 tới 2018; năm 2019 không có; 23/2 từ 2020.
    if year <= 2018 {
        out.push((d(year, 12, 23), EMPEROR));
    } else if year >= 2020 {
        out.push((d(year, 2, 23), EMPEROR));
    }
    let (marine, mountain, sports) = match year {
        2020 => (d(year, 7, 23), d(year, 8, 10), d(year, 7, 24)),
        2021 => (d(year, 7, 22), d(year, 8, 8), d(year, 7, 23)),
        _ => (nth_monday(year, 7, 3), d(year, 8, 11), nth_monday(year, 10, 2)),
    };
    out.push((marine, MARINE));
    out.push((mountain, MOUNTAIN));
    out.push((sports, if year >= 2020 { SPORTS } else { HEALTH_SPORTS }));
    if year == 2019 {
        out.push((d(year, 5, 1), ENTHRONEMENT));
        out.push((d(year, 10, 22), ENTHRONEMENT_CEREMONY));
    }
    let mut days: Vec<(NaiveDate, &'static str)> = out.into_iter().filter_map(|(day, n)| day.map(|v| (v, n))).collect();
    days.sort();
    days
}

/// Mọi ngày nghỉ theo luật của năm (lễ, nghỉ bù, ngày nghỉ quốc dân), theo thứ tự ngày.
/// `None` khi năm nằm ngoài [`FIRST_YEAR`]..=[`LAST_YEAR`].
pub fn japan(year: i32) -> Option<Vec<Holiday>> {
    if !(FIRST_YEAR..=LAST_YEAR).contains(&year) {
        return None;
    }
    let base = national(year);
    let is_national = |day: NaiveDate| base.iter().any(|(x, _)| *x == day);
    let mut extra: Vec<(NaiveDate, &'static str)> = Vec::new();

    // Nghỉ bù: lễ rơi vào Chủ nhật → ngày gần nhất sau đó không phải lễ.
    for (day, _) in &base {
        if day.weekday() == Weekday::Sun {
            let mut next = *day + Duration::days(1);
            while is_national(next) {
                next += Duration::days(1);
            }
            if !extra.iter().any(|(x, _)| *x == next) {
                extra.push((next, SUBSTITUTE));
            }
        }
    }
    // Ngày nghỉ quốc dân: nằm giữa hai ngày lễ, không phải lễ, Chủ nhật hay nghỉ bù.
    for (day, _) in &base {
        let middle = *day + Duration::days(1);
        let after = *day + Duration::days(2);
        if is_national(after)
            && !is_national(middle)
            && middle.weekday() != Weekday::Sun
            && !extra.iter().any(|(x, _)| *x == middle)
        {
            extra.push((middle, CITIZENS));
        }
    }

    let mut all: Vec<Holiday> = base
        .into_iter()
        .chain(extra)
        .filter(|(day, _)| day.year() == year)
        .map(|(day, name)| Holiday {
            start: day,
            end: day,
            name,
            key: format!("jp:{day}"),
        })
        .collect();
    all.sort_by_key(|h| h.start);
    Some(all)
}

/// Hai kỳ nghỉ dài người Nhật thường về nước: Obon (13–16/8) và nghỉ năm mới
/// (29/12 năm đó tới 3/1 năm sau). Không phải ngày lễ theo luật; doanh nghiệp
/// sửa khoảng ngày được.
pub fn japanese_breaks(year: i32) -> Option<Vec<Holiday>> {
    if !(FIRST_YEAR..=LAST_YEAR).contains(&year) {
        return None;
    }
    Some(vec![
        Holiday {
            start: d(year, 8, 13)?,
            end: d(year, 8, 16)?,
            name: OBON,
            key: format!("jp_break:obon:{year}"),
        },
        Holiday {
            start: d(year, 12, 29)?,
            end: d(year + 1, 1, 3)?,
            name: YEAR_END,
            key: format!("jp_break:year_end:{year}"),
        },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn days(year: i32) -> Vec<String> {
        japan(year)
            .unwrap_or_default()
            .iter()
            .map(|h| h.start.format("%m-%d").to_string())
            .collect()
    }

    fn list(s: &str) -> Vec<String> {
        s.split_whitespace().map(str::to_string).collect()
    }

    // Danh sách chính thức của Văn phòng Nội các (内閣府「国民の祝日について」), gồm nghỉ bù và ngày nghỉ quốc dân.
    #[test]
    fn the_official_lists_of_recent_years_match() {
        assert_eq!(
            days(2024),
            list("01-01 01-08 02-11 02-12 02-23 03-20 04-29 05-03 05-04 05-05 05-06 07-15 08-11 08-12 09-16 09-22 09-23 10-14 11-03 11-04 11-23")
        );
        assert_eq!(
            days(2025),
            list("01-01 01-13 02-11 02-23 02-24 03-20 04-29 05-03 05-04 05-05 05-06 07-21 08-11 09-15 09-23 10-13 11-03 11-23 11-24")
        );
        assert_eq!(
            days(2026),
            list("01-01 01-12 02-11 02-23 03-20 04-29 05-03 05-04 05-05 05-06 07-20 08-11 09-21 09-22 09-23 10-12 11-03 11-23")
        );
    }

    #[test]
    fn the_emperors_birthday_moved_from_december_to_february() {
        // 2018: 23/12 rơi Chủ nhật → nghỉ bù 24/12; 2019 không có sinh nhật Thiên hoàng.
        assert_eq!(
            days(2018),
            list("01-01 01-08 02-11 02-12 03-21 04-29 04-30 05-03 05-04 05-05 07-16 08-11 09-17 09-23 09-24 10-08 11-03 11-23 12-23 12-24")
        );
        let y2019 = japan(2019).unwrap_or_default();
        assert!(!y2019.iter().any(|h| h.name == EMPEROR));
    }

    #[test]
    fn a_far_year_still_gets_a_citizens_holiday_between_two_holidays() {
        // 2032: Kính lão 20/9 (Thứ Hai thứ ba), thu phân 22/9 → 21/9 là ngày nghỉ quốc dân.
        let y = japan(2032).unwrap_or_default();
        let on = |m: u32, dd: u32| y.iter().find(|h| Some(h.start) == d(2032, m, dd)).map(|h| h.name);
        assert_eq!(
            (on(9, 20), on(9, 21), on(9, 22)),
            (Some(RESPECT_AGED), Some(CITIZENS), Some(AUTUMNAL))
        );
    }

    #[test]
    fn every_generated_row_has_a_unique_rule_key() {
        let mut keys: Vec<String> = (FIRST_YEAR..=LAST_YEAR)
            .flat_map(|y| {
                japan(y)
                    .unwrap_or_default()
                    .into_iter()
                    .chain(japanese_breaks(y).unwrap_or_default())
                    .map(|h| h.key)
            })
            .collect();
        let n = keys.len();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), n);
        assert_eq!(japan(2026).unwrap_or_default()[0].key, "jp:2026-01-01");
    }

    #[test]
    fn the_exception_years_2019_to_2021_match() {
        assert_eq!(
            days(2019),
            list("01-01 01-14 02-11 03-21 04-29 04-30 05-01 05-02 05-03 05-04 05-05 05-06 07-15 08-11 08-12 09-16 09-23 10-14 10-22 11-03 11-04 11-23")
        );
        assert_eq!(
            days(2020),
            list("01-01 01-13 02-11 02-23 02-24 03-20 04-29 05-03 05-04 05-05 05-06 07-23 07-24 08-10 09-21 09-22 11-03 11-23")
        );
        assert_eq!(
            days(2021),
            list(
                "01-01 01-11 02-11 02-23 03-20 04-29 05-03 05-04 05-05 07-22 07-23 08-08 08-09 09-20 09-23 11-03 11-23"
            )
        );
    }

    #[test]
    fn substitute_and_citizens_holidays_carry_their_own_names() {
        let y = japan(2026).unwrap_or_default();
        let name = |m: u32, dd: u32| y.iter().find(|h| Some(h.start) == d(2026, m, dd)).map(|h| h.name);
        assert_eq!(name(5, 6), Some(SUBSTITUTE));
        assert_eq!(name(9, 22), Some(CITIZENS));
        assert_eq!(japan(2018).unwrap_or_default().last().map(|h| h.name), Some(SUBSTITUTE));
    }

    #[test]
    fn years_outside_the_supported_range_are_refused() {
        assert!(japan(2015).is_none());
        assert!(japan(2100).is_none());
        assert!(japanese_breaks(2100).is_none());
    }

    #[test]
    fn the_new_year_break_runs_into_the_next_year() {
        let b = japanese_breaks(2026).unwrap_or_default();
        assert_eq!(b.len(), 2);
        assert_eq!(
            (b[1].start, b[1].end),
            (d(2026, 12, 29).unwrap_or_default(), d(2027, 1, 3).unwrap_or_default())
        );
    }
}
