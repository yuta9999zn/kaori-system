//! Công thức của module (PLAN-RIVALS mục 5), không chạm cơ sở dữ liệu.
//!
//! Mọi ngưỡng là hằng số có tên ở đầu tệp. Đây là các mốc thống kê đơn giản
//! (tổng, trung vị, cùng thứ trong tuần), đúng nguyên tắc "dumb baseline first":
//! người dùng đọc được vì sao ra con số.
//!
//! Hai điều về dữ liệu quyết định cách tính:
//! - Có dòng với 0 túi là "đã ghi, không nhận đá"; không có dòng là "không
//!   biết". Một tuần chỉ **trọn** khi có đủ 7 dòng.
//! - Quán nhận đá theo đợt (`Delivery::Batch`) có số túi theo ngày không phản
//!   ánh khách của ngày đó (ngày giao 19 túi, các ngày khác 0), nên chỉ được
//!   ước tính và phân tích theo tuần trọn.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::{Datelike, Duration, NaiveDate};
use serde::Serialize;
use uuid::Uuid;

/// RULE-RIVALS-01: số mẫu gần nhất được dùng. Một mẫu là một tuần trọn của một
/// quán mình (cả 7 ngày có số túi và số khách).
pub const CALIBRATION_SAMPLES: usize = 12;
/// RULE-RIVALS-01: cần ít nhất chừng này mẫu.
pub const CALIBRATION_MIN_SAMPLES: usize = 4;
/// RULE-RIVALS-01: khoảng thấp–cao lấy từ tỉ lệ của các cửa sổ trượt chừng này mẫu.
pub const CALIBRATION_WINDOW_SAMPLES: usize = 4;
/// RULE-RIVALS-04: số kỳ (ngày cùng thứ, hoặc tuần) trước đó dùng cho mức thường.
pub const BASELINE_WEEKS: i64 = 8;
/// RULE-RIVALS-04: số kỳ tối thiểu để có mức thường.
pub const BASELINE_MIN_SAMPLES: usize = 3;
/// RULE-RIVALS-05: ngưỡng nhãn thời tiết.
pub const RAIN_MM: f64 = 1.0;
pub const HEAVY_RAIN_MM: f64 = 20.0;
pub const HOT_C: f64 = 35.0;
pub const COLD_C: f64 = 15.0;
/// RULE-RIVALS-05: một tuần mang nhãn thời tiết khi có ít nhất chừng này ngày mang nhãn đó.
pub const WEEK_TAG_MIN_DAYS: usize = 3;
/// RULE-RIVALS-06: số quan sát tối thiểu của mỗi nhóm để báo ảnh hưởng.
pub const EFFECT_MIN_SAMPLES: usize = 3;
/// RULE-RIVALS-07: số quán khác tối thiểu để có độ lệch chung của thị trường.
pub const MARKET_MIN_OTHERS: usize = 2;

/// Trung vị; `None` khi rỗng.
pub fn median(v: &[f64]) -> Option<f64> {
    quantile(v, 0.5)
}

/// Trung vị như [`median`] của dãy `sorted` (đã sắp, hữu hạn) khi bỏ phần tử
/// thứ `skip`, không cần chép hay sắp lại.
fn median_without(sorted: &[f64], skip: Option<usize>) -> Option<f64> {
    let n = sorted.len().checked_sub(usize::from(skip.is_some()))?;
    if n == 0 {
        return None;
    }
    let at = |j: usize| match skip {
        Some(i) if j >= i => sorted[j + 1],
        _ => sorted[j],
    };
    let pos = 0.5 * (n - 1) as f64;
    let (lo, hi) = (pos.floor() as usize, pos.ceil() as usize);
    Some(at(lo) + (at(hi) - at(lo)) * (pos - lo as f64))
}

/// Phân vị nội suy tuyến tính (cách của bảng tính), `q` trong 0..=1.
pub fn quantile(v: &[f64], q: f64) -> Option<f64> {
    let mut s: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    if s.is_empty() {
        return None;
    }
    s.sort_by(f64::total_cmp);
    let pos = q.clamp(0.0, 1.0) * (s.len() - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    Some(s[lo] + (s[hi] - s[lo]) * (pos - lo as f64))
}

/// Cách quán nhận đá.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize, utoipa::ToSchema)]
#[schema(as = RivalsDelivery)]
#[serde(rename_all = "snake_case")]
pub enum Delivery {
    /// Mỗi ngày một lần: ước tính và phân tích theo ngày.
    Daily,
    /// Vài ngày một đợt: chỉ ước tính và phân tích theo tuần trọn.
    Batch,
}

impl Delivery {
    pub fn as_str(self) -> &'static str {
        match self {
            Delivery::Daily => "daily",
            Delivery::Batch => "batch",
        }
    }

    /// Giá trị lạ (không thể có, cơ sở dữ liệu ràng buộc) coi như theo đợt: an toàn hơn.
    pub fn parse(s: &str) -> Delivery {
        if s == "daily" {
            Delivery::Daily
        } else {
            Delivery::Batch
        }
    }
}

/// Đơn vị của một quan sát.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsGranularity)]
#[serde(rename_all = "snake_case")]
pub enum Granularity {
    Day,
    Week,
}

/// Số liệu một quán một ngày, như cơ sở dữ liệu trả về (mỗi quán mỗi ngày tối đa một dòng).
#[derive(Debug, Clone)]
pub struct Entry {
    pub shop: Uuid,
    pub day: NaiveDate,
    pub bags: i32,
    pub customers: Option<i32>,
}

/// Thứ Hai đầu tuần ISO của `day`.
pub fn week_start(day: NaiveDate) -> NaiveDate {
    day - Duration::days(i64::from(day.weekday().num_days_from_monday()))
}

/// Tổng một tuần ISO của một quán.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WeekTotal {
    /// Số ngày có dòng.
    pub days: usize,
    pub bags: i64,
    /// Số ngày có ghi số khách.
    pub customer_days: usize,
    pub customers: i64,
}

impl WeekTotal {
    /// Đủ 7 dòng: tổng túi của tuần là tổng thật.
    pub fn complete(&self) -> bool {
        self.days == 7
    }

    /// Đủ 7 ngày có số khách: dùng được cho hiệu chỉnh.
    pub fn customers_complete(&self) -> bool {
        self.customer_days == 7
    }
}

/// Tổng theo (quán, tuần).
pub fn weekly<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> BTreeMap<(Uuid, NaiveDate), WeekTotal> {
    let mut out: BTreeMap<(Uuid, NaiveDate), WeekTotal> = BTreeMap::new();
    for e in entries {
        let w = out.entry((e.shop, week_start(e.day))).or_default();
        w.days += 1;
        w.bags += i64::from(e.bags);
        if let Some(c) = e.customers {
            w.customer_days += 1;
            w.customers += i64::from(c);
        }
    }
    out
}

/// Kết quả hiệu chỉnh tỉ lệ khách trên túi (RULE-RIVALS-01).
#[derive(Debug, Clone, PartialEq, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsCalibrated)]
pub struct Calibrated {
    /// Số mẫu đã dùng: mỗi mẫu là một tuần trọn của một quán mình (hai quán mình
    /// cùng tuần là hai mẫu); tối đa 12, mới nhất trước.
    pub samples: usize,
    /// Tổng khách / tổng (túi × hệ số); rỗng khi chưa đủ 4 mẫu.
    pub ratio: Option<f64>,
    /// Khoảng thấp–cao: tỉ lệ nhỏ nhất và lớn nhất của các cửa sổ 4 mẫu liên tiếp; cần từ 5 mẫu.
    pub low: Option<f64>,
    pub high: Option<f64>,
    /// Tuần đầu và tuần cuối đã dùng.
    pub from_week: Option<NaiveDate>,
    pub to_week: Option<NaiveDate>,
}

/// RULE-RIVALS-01. `own` chỉ gồm số liệu của quán mình; `multiplier` là hệ số
/// của từng quán (chia ra để tỉ lệ là tỉ lệ chung, nhân lại ở RULE-RIVALS-03).
pub fn calibrate(own: &[Entry], multiplier: &HashMap<Uuid, f64>) -> Calibrated {
    let mut samples: Vec<(NaiveDate, Uuid, i64, f64)> = weekly(own)
        .into_iter()
        .filter(|(_, w)| w.customers_complete())
        .map(|((shop, week), w)| {
            let m = multiplier.get(&shop).copied().unwrap_or(1.0);
            (week, shop, w.customers, w.bags as f64 * m)
        })
        .collect();
    // Mới nhất trước; cùng tuần thì theo mã quán cho kết quả ổn định.
    samples.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    samples.truncate(CALIBRATION_SAMPLES);
    let pooled = |s: &[(NaiveDate, Uuid, i64, f64)]| {
        let bags: f64 = s.iter().map(|x| x.3).sum();
        let customers: i64 = s.iter().map(|x| x.2).sum();
        (bags > 0.0).then(|| customers as f64 / bags)
    };
    let n = samples.len();
    let ratio = if n >= CALIBRATION_MIN_SAMPLES {
        pooled(&samples)
    } else {
        None
    };
    let windows: Vec<f64> = samples.windows(CALIBRATION_WINDOW_SAMPLES).filter_map(pooled).collect();
    let (low, high) = match ratio {
        Some(r) if windows.len() >= 2 => (
            quantile(&windows, 0.0).map(|x| x.min(r)),
            quantile(&windows, 1.0).map(|x| x.max(r)),
        ),
        _ => (None, None),
    };
    Calibrated {
        samples: n,
        ratio,
        low,
        high,
        from_week: samples.last().map(|s| s.0),
        to_week: samples.first().map(|s| s.0),
    }
}

/// Cách tính tỉ lệ người quản lý chọn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize, utoipa::ToSchema)]
#[schema(as = RivalsRatioMode)]
#[serde(rename_all = "snake_case")]
pub enum RatioMode {
    Calibrated,
    Manual,
}

impl RatioMode {
    pub fn as_str(self) -> &'static str {
        match self {
            RatioMode::Calibrated => "calibrated",
            RatioMode::Manual => "manual",
        }
    }

    pub fn parse(s: &str) -> RatioMode {
        if s == "manual" {
            RatioMode::Manual
        } else {
            RatioMode::Calibrated
        }
    }
}

/// Lý do tỉ lệ đang dùng khác cách đã chọn, hoặc không có tỉ lệ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsRatioReason)]
#[serde(rename_all = "snake_case")]
pub enum RatioReason {
    /// Chọn hiệu chỉnh nhưng chưa đủ tuần trọn; đang dùng tỉ lệ tự đặt.
    CalibrationInsufficient,
    /// Không có tỉ lệ nào dùng được: không ước tính số khách.
    NoRatio,
}

/// Tỉ lệ đang dùng (RULE-RIVALS-02).
#[derive(Debug, Clone, PartialEq, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsEffectiveRatio)]
pub struct Effective {
    /// Số khách trên một túi; rỗng khi không ước tính được.
    pub ratio: Option<f64>,
    /// Khoảng thấp–cao, chỉ có khi dùng tỉ lệ hiệu chỉnh.
    pub low: Option<f64>,
    pub high: Option<f64>,
    /// Nguồn của tỉ lệ đang dùng.
    pub source: Option<RatioMode>,
    pub reason: Option<RatioReason>,
}

/// RULE-RIVALS-02.
pub fn effective(mode: RatioMode, manual: Option<f64>, cal: &Calibrated) -> Effective {
    let manual_ratio = |reason| Effective {
        ratio: manual,
        low: None,
        high: None,
        source: manual.map(|_| RatioMode::Manual),
        reason: match (manual, reason) {
            (None, _) => Some(RatioReason::NoRatio),
            (Some(_), r) => r,
        },
    };
    match (mode, cal.ratio) {
        (RatioMode::Calibrated, Some(r)) => Effective {
            ratio: Some(r),
            low: cal.low,
            high: cal.high,
            source: Some(RatioMode::Calibrated),
            reason: None,
        },
        (RatioMode::Calibrated, None) => manual_ratio(Some(RatioReason::CalibrationInsufficient)),
        (RatioMode::Manual, _) => manual_ratio(None),
    }
}

/// Số khách ước tính (RULE-RIVALS-03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsEstimate)]
pub struct Estimate {
    pub customers: i64,
    pub low: Option<i64>,
    pub high: Option<i64>,
}

fn round(x: f64) -> i64 {
    x.round() as i64
}

/// RULE-RIVALS-03: túi × hệ số quán × tỉ lệ; `None` khi không có tỉ lệ.
pub fn estimate(bags: i64, multiplier: f64, r: &Effective) -> Option<Estimate> {
    let ratio = r.ratio?;
    let b = bags as f64 * multiplier;
    Some(Estimate {
        customers: round(b * ratio),
        low: r.low.map(|x| round(b * x)),
        high: r.high.map(|x| round(b * x)),
    })
}

/// Trung vị của các kỳ trước khi có ít nhất `BASELINE_MIN_SAMPLES` kỳ.
fn baseline_of(prev: impl Iterator<Item = Option<f64>>) -> Option<f64> {
    let v: Vec<f64> = prev.flatten().collect();
    if v.len() < BASELINE_MIN_SAMPLES {
        return None;
    }
    median(&v)
}

/// RULE-RIVALS-04, theo ngày: trung vị số túi cùng thứ trong 8 tuần trước.
pub fn day_baseline(bags_by_day: &HashMap<NaiveDate, i32>, day: NaiveDate) -> Option<f64> {
    baseline_of((1..=BASELINE_WEEKS).map(|k| bags_by_day.get(&(day - Duration::weeks(k))).map(|b| f64::from(*b))))
}

/// RULE-RIVALS-04, theo tuần: trung vị tổng túi của các tuần trọn trong 8 tuần trước.
/// `complete_weeks`: tổng túi của các tuần trọn của quán, theo Thứ Hai đầu tuần.
pub fn week_baseline(complete_weeks: &HashMap<NaiveDate, i64>, week: NaiveDate) -> Option<f64> {
    baseline_of((1..=BASELINE_WEEKS).map(|k| complete_weeks.get(&(week - Duration::weeks(k))).map(|b| *b as f64)))
}

/// Độ lệch so với mức thường; `None` khi mức thường bằng 0.
pub fn deviation(value: f64, base: f64) -> Option<f64> {
    (base > 0.0).then(|| (value - base) / base)
}

/// Thời tiết một ngày, đủ cho nhãn.
#[derive(Debug, Clone, Copy, Default)]
pub struct DayWeather {
    pub temp_max: Option<f64>,
    pub precip_mm: Option<f64>,
}

/// Nhãn thời tiết của một ngày (RULE-RIVALS-05).
pub fn weather_tags(w: &DayWeather) -> Vec<&'static str> {
    let mut t = Vec::new();
    if let Some(p) = w.precip_mm {
        if p >= HEAVY_RAIN_MM {
            t.push("heavy_rain");
        } else if p >= RAIN_MM {
            t.push("rain");
        }
    }
    if let Some(x) = w.temp_max {
        if x >= HOT_C {
            t.push("hot");
        } else if x <= COLD_C {
            t.push("cold");
        }
    }
    t
}

/// Nhãn thời tiết của một tuần: nhãn có ở ít nhất `WEEK_TAG_MIN_DAYS` ngày.
/// Một ngày mưa lớn cũng được đếm là một ngày mưa.
pub fn week_weather_tags(days: &[DayWeather]) -> Vec<&'static str> {
    let mut count: BTreeMap<&'static str, usize> = BTreeMap::new();
    for d in days {
        let tags = weather_tags(d);
        for t in &tags {
            *count.entry(t).or_default() += 1;
        }
        if tags.contains(&"heavy_rain") {
            *count.entry("rain").or_default() += 1;
        }
    }
    let mut out: Vec<&'static str> = count
        .into_iter()
        .filter(|(_, n)| *n >= WEEK_TAG_MIN_DAYS)
        .map(|(t, _)| t)
        .collect();
    if out.contains(&"heavy_rain") {
        out.retain(|t| *t != "rain");
    }
    out
}

/// Một quan sát cho phân tích: số túi của một quán trong một kỳ so với mức thường.
#[derive(Debug, Clone)]
pub struct Observation {
    pub shop: Uuid,
    pub granularity: Granularity,
    /// Ngày, hoặc Thứ Hai đầu tuần.
    pub period: NaiveDate,
    pub bags: i64,
    pub baseline: f64,
    pub deviation: f64,
    /// Nhãn thời tiết và loại yếu tố của kỳ.
    pub tags: BTreeSet<&'static str>,
}

/// Ảnh hưởng của một nhãn (RULE-RIVALS-06).
#[derive(Debug, Clone, PartialEq, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsEffect)]
pub struct Effect {
    /// Quan sát theo ngày (quán nhận đá hằng ngày) hay theo tuần (quán nhận theo đợt).
    pub granularity: Granularity,
    /// Nhãn: `rain`, `heavy_rain`, `hot`, `cold` hoặc một loại yếu tố.
    pub tag: String,
    /// Số quan sát có nhãn.
    pub samples: usize,
    /// Số quan sát không có nhãn nào (nhóm so sánh).
    pub control_samples: usize,
    /// Chênh lệch trung vị độ lệch, ví dụ −0,18 là thấp hơn kỳ thường 18 điểm phần trăm.
    /// Rỗng khi một trong hai nhóm dưới `EFFECT_MIN_SAMPLES` quan sát.
    pub effect: Option<f64>,
}

/// RULE-RIVALS-06, tách theo đơn vị: quan sát theo ngày chỉ so với quan sát theo ngày.
pub fn effects(obs: &[Observation]) -> Vec<Effect> {
    let mut out = Vec::new();
    for g in [Granularity::Day, Granularity::Week] {
        let of_g: Vec<&Observation> = obs.iter().filter(|o| o.granularity == g).collect();
        let control: Vec<f64> = of_g.iter().filter(|o| o.tags.is_empty()).map(|o| o.deviation).collect();
        let control_median = median(&control);
        let tags: BTreeSet<&'static str> = of_g.iter().flat_map(|o| o.tags.iter().copied()).collect();
        for tag in tags {
            let with: Vec<f64> = of_g
                .iter()
                .filter(|o| o.tags.contains(tag))
                .map(|o| o.deviation)
                .collect();
            let enough = with.len() >= EFFECT_MIN_SAMPLES && control.len() >= EFFECT_MIN_SAMPLES;
            out.push(Effect {
                granularity: g,
                tag: tag.to_string(),
                samples: with.len(),
                control_samples: control.len(),
                effect: match (enough, median(&with), control_median) {
                    (true, Some(a), Some(b)) => Some(a - b),
                    _ => None,
                },
            });
        }
    }
    out
}

/// RULE-RIVALS-07: độ lệch chung của thị trường cho mỗi quan sát, là trung vị độ
/// lệch của các quán **khác** cùng kỳ, cùng đơn vị; cần ít nhất `MARKET_MIN_OTHERS` quán.
/// Khoá: (đơn vị, kỳ, quán).
pub fn market(obs: &[Observation]) -> HashMap<(Granularity, NaiveDate, Uuid), f64> {
    let mut by: HashMap<(Granularity, NaiveDate), Vec<(Uuid, f64)>> = HashMap::new();
    for o in obs {
        by.entry((o.granularity, o.period))
            .or_default()
            .push((o.shop, o.deviation));
    }
    let mut out = HashMap::new();
    for ((g, period), v) in by {
        // Mỗi quán một quan sát một kỳ. Sắp xếp một lần mỗi kỳ, rồi lấy trung vị
        // khi bỏ chính quán ngay trên dãy đã sắp: O(k log k) thay vì O(k² log k).
        if v.len() <= MARKET_MIN_OTHERS {
            continue;
        }
        let mut sorted: Vec<f64> = v.iter().map(|(_, d)| *d).filter(|d| d.is_finite()).collect();
        sorted.sort_by(f64::total_cmp);
        for (shop, d) in &v {
            let skip = d
                .is_finite()
                .then(|| sorted.partition_point(|x| x.total_cmp(d).is_lt()));
            if let Some(m) = median_without(&sorted, skip) {
                out.insert((g, period, *shop), m);
            }
        }
    }
    out
}

/// RULE-RIVALS-08: thị phần ước tính theo tuần, từ tổng (túi × hệ số) của các
/// quán có tuần trọn (tỉ lệ chung triệt tiêu khi chia, nên thị phần có cả khi
/// chưa có tỉ lệ). Quán có tuần chưa trọn không có thị phần tuần đó.
pub fn shares(
    weeks: &BTreeMap<(Uuid, NaiveDate), WeekTotal>,
    multiplier: &HashMap<Uuid, f64>,
) -> BTreeMap<NaiveDate, BTreeMap<Uuid, f64>> {
    let mut sum: BTreeMap<NaiveDate, BTreeMap<Uuid, f64>> = BTreeMap::new();
    for ((shop, week), w) in weeks {
        if w.complete() {
            let m = multiplier.get(shop).copied().unwrap_or(1.0);
            *sum.entry(*week).or_default().entry(*shop).or_default() += w.bags as f64 * m;
        }
    }
    sum.into_iter()
        .filter_map(|(week, by_shop)| {
            let total: f64 = by_shop.values().sum();
            (total > 0.0).then(|| (week, by_shop.into_iter().map(|(s, v)| (s, v / total)).collect()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap_or_default()
    }

    /// Một tuần của quán mình: 7 ngày có số khách.
    fn week(shop: Uuid, monday: NaiveDate, customers: [i32; 7], bags: [i32; 7]) -> Vec<Entry> {
        (0..7)
            .map(|i| Entry {
                shop,
                day: monday + Duration::days(i),
                bags: bags[i as usize],
                customers: Some(customers[i as usize]),
            })
            .collect()
    }

    fn no_mult() -> HashMap<Uuid, f64> {
        HashMap::new()
    }

    #[test]
    fn two_own_shops_in_the_same_week_are_two_samples_pooled_with_their_multipliers() {
        let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
        let monday = day("2026-06-01");
        let mut own = Vec::new();
        for k in 0..2 {
            // A: 70 khách / 7 túi; B: 70 khách / 14 túi nhưng hệ số 0,5 (túi nhỏ) → cùng tỉ lệ 10.
            own.extend(week(a, monday + Duration::weeks(k), [10; 7], [1; 7]));
            own.extend(week(b, monday + Duration::weeks(k), [10; 7], [2; 7]));
        }
        let mult = HashMap::from([(b, 0.5)]);
        let c = calibrate(&own, &mult);
        assert_eq!((c.samples, c.ratio), (4, Some(10.0)), "hai quán × hai tuần là bốn mẫu");
        assert_eq!(
            (c.from_week, c.to_week),
            (Some(monday), Some(monday + Duration::weeks(1)))
        );
    }

    #[test]
    fn a_week_that_crosses_the_new_year_is_one_iso_week() {
        let shop = Uuid::now_v7();
        // 2026-12-28 là Thứ Hai; tuần ISO kéo tới Chủ Nhật 2027-01-03.
        let days: Vec<Entry> = (0..7)
            .map(|i| Entry {
                shop,
                day: day("2026-12-28") + Duration::days(i),
                bags: 1,
                customers: None,
            })
            .collect();
        assert_eq!(week_start(day("2027-01-03")), day("2026-12-28"));
        let w = weekly(&days);
        assert_eq!(w.len(), 1);
        assert!(w
            .get(&(shop, day("2026-12-28")))
            .is_some_and(|t| t.complete() && t.bags == 7));
    }

    #[test]
    fn calibration_pools_whole_weeks_so_batch_buying_does_not_bias_it() {
        let rj = Uuid::now_v7();
        let monday = day("2026-03-02");
        let mut own = Vec::new();
        // Mỗi tuần 140 khách. Tuần 1 mua 0 túi (dùng đá còn lại), tuần 2 mua 28 túi
        // cho cả hai tuần: tỉ lệ từng tuần là ∞ và 5, gộp lại đúng 140×2/28 = 10.
        own.extend(week(rj, monday, [20; 7], [0; 7]));
        own.extend(week(rj, monday + Duration::weeks(1), [20; 7], [14, 0, 0, 14, 0, 0, 0]));
        own.extend(week(rj, monday + Duration::weeks(2), [20; 7], [7, 0, 0, 7, 0, 0, 0]));
        own.extend(week(rj, monday + Duration::weeks(3), [20; 7], [7, 0, 0, 7, 0, 0, 0]));
        let c = calibrate(&own, &no_mult());
        assert_eq!(c.samples, 4);
        assert_eq!(c.ratio, Some(10.0), "560 khách / 56 túi");
        assert_eq!((c.low, c.high), (None, None), "một cửa sổ 4 tuần: chưa có khoảng");
        assert_eq!(
            (c.from_week, c.to_week),
            (Some(monday), Some(monday + Duration::weeks(3)))
        );
    }

    #[test]
    fn a_week_missing_a_customer_day_is_not_used() {
        let rj = Uuid::now_v7();
        let monday = day("2026-03-02");
        let mut own = Vec::new();
        for k in 0..4 {
            own.extend(week(rj, monday + Duration::weeks(k), [20; 7], [10, 0, 0, 10, 0, 0, 0]));
        }
        own[2].customers = None; // tuần đầu thiếu một ngày số khách
        own.pop(); // tuần cuối thiếu một dòng
        let c = calibrate(&own, &no_mult());
        assert_eq!((c.samples, c.ratio), (2, None));
    }

    #[test]
    fn the_own_shop_multiplier_is_divided_out() {
        let rj = Uuid::now_v7();
        let monday = day("2026-03-02");
        let mut own = Vec::new();
        for k in 0..4 {
            own.extend(week(rj, monday + Duration::weeks(k), [10; 7], [7, 0, 0, 0, 0, 0, 0]));
        }
        let m = HashMap::from([(rj, 2.0)]);
        let c = calibrate(&own, &m);
        assert_eq!(c.ratio, Some(5.0), "70 khách / (7 túi × 2)");
        let e = effective(RatioMode::Calibrated, None, &c);
        assert_eq!(
            estimate(7, 2.0, &e).map(|x| x.customers),
            Some(70),
            "ước tính lại đúng số thật"
        );
    }

    #[test]
    fn the_range_comes_from_sliding_four_week_windows_and_contains_the_ratio() {
        let rj = Uuid::now_v7();
        let monday = day("2026-01-05");
        let mut own = Vec::new();
        for (k, bags) in [10, 10, 10, 10, 20, 20].iter().enumerate() {
            own.extend(week(
                rj,
                monday + Duration::weeks(k as i64),
                [20; 7],
                [*bags, 0, 0, 0, 0, 0, 0],
            ));
        }
        let c = calibrate(&own, &no_mult());
        assert_eq!(c.samples, 6);
        let (lo, hi, r) = (
            c.low.unwrap_or_default(),
            c.high.unwrap_or_default(),
            c.ratio.unwrap_or_default(),
        );
        // Ba cửa sổ (mới nhất trước): 20,20,10,10 → 560/60; 20,10,10,10 → 560/50; 10,10,10,10 → 560/40.
        assert!(
            (lo - 560.0 / 60.0).abs() < 1e-9 && (hi - 14.0).abs() < 1e-9,
            "{lo} {hi}"
        );
        assert!(lo <= r && r <= hi);
    }

    #[test]
    fn calibration_keeps_the_twelve_most_recent_weeks() {
        let rj = Uuid::now_v7();
        let monday = day("2025-09-01");
        let mut own = Vec::new();
        for k in 0..14 {
            // Hai tuần cũ nhất có tỉ lệ khác hẳn.
            let bags = if k < 2 { 100 } else { 14 };
            own.extend(week(rj, monday + Duration::weeks(k), [20; 7], [bags, 0, 0, 0, 0, 0, 0]));
        }
        let c = calibrate(&own, &no_mult());
        assert_eq!((c.samples, c.ratio), (12, Some(10.0)));
        assert_eq!(c.from_week, Some(monday + Duration::weeks(2)));
    }

    #[test]
    fn the_effective_ratio_says_why_it_is_not_the_chosen_one() {
        let empty = calibrate(&[], &no_mult());
        let e = effective(RatioMode::Calibrated, Some(3.0), &empty);
        assert_eq!(
            (e.ratio, e.source, e.reason),
            (
                Some(3.0),
                Some(RatioMode::Manual),
                Some(RatioReason::CalibrationInsufficient)
            )
        );
        let e = effective(RatioMode::Calibrated, None, &empty);
        assert_eq!((e.ratio, e.reason), (None, Some(RatioReason::NoRatio)));
        assert!(estimate(10, 1.0, &e).is_none(), "không có tỉ lệ thì không bịa số khách");
        let e = effective(RatioMode::Manual, Some(3.0), &empty);
        assert_eq!((e.ratio, e.reason, e.low), (Some(3.0), None, None));
    }

    #[test]
    fn an_estimate_applies_the_shop_multiplier_and_the_range() {
        let r = Effective {
            ratio: Some(6.0),
            low: Some(4.0),
            high: Some(10.0),
            source: Some(RatioMode::Calibrated),
            reason: None,
        };
        let e = estimate(5, 1.5, &r);
        assert_eq!(
            e,
            Some(Estimate {
                customers: 45,
                low: Some(30),
                high: Some(75)
            })
        );
    }

    #[test]
    fn the_day_baseline_is_the_median_of_the_same_weekday_and_needs_three_days() {
        let mon = day("2026-06-29");
        let mut by: HashMap<NaiveDate, i32> = HashMap::new();
        by.insert(mon - Duration::weeks(1), 10);
        by.insert(mon - Duration::weeks(2), 12);
        assert_eq!(day_baseline(&by, mon), None);
        by.insert(mon - Duration::weeks(5), 30);
        by.insert(mon - Duration::days(1), 100); // Chủ nhật hôm trước: khác thứ, không tính
        assert_eq!(day_baseline(&by, mon), Some(12.0));
        assert_eq!(deviation(9.0, 12.0), Some(-0.25));
        assert_eq!(deviation(9.0, 0.0), None);
    }

    #[test]
    fn the_week_baseline_uses_only_complete_weeks() {
        let w = day("2026-06-29");
        let mut by: HashMap<NaiveDate, i64> = HashMap::new();
        by.insert(w - Duration::weeks(1), 40);
        by.insert(w - Duration::weeks(3), 30);
        assert_eq!(week_baseline(&by, w), None);
        by.insert(w - Duration::weeks(8), 50);
        by.insert(w - Duration::weeks(9), 1000); // quá 8 tuần
        assert_eq!(week_baseline(&by, w), Some(40.0));
    }

    #[test]
    fn weather_tags_follow_the_thresholds() {
        let tags = |t, p| {
            weather_tags(&DayWeather {
                temp_max: t,
                precip_mm: p,
            })
        };
        assert_eq!(tags(Some(36.0), Some(25.0)), vec!["heavy_rain", "hot"]);
        assert_eq!(tags(Some(14.0), Some(1.0)), vec!["rain", "cold"]);
        assert!(tags(Some(25.0), Some(0.5)).is_empty());
        assert!(tags(None, None).is_empty());
    }

    #[test]
    fn a_week_takes_a_weather_tag_from_three_days() {
        let w = |t, p| DayWeather {
            temp_max: Some(t),
            precip_mm: Some(p),
        };
        // Hai ngày mưa + một ngày mưa lớn = ba ngày mưa; mưa lớn chỉ một ngày.
        let tags = week_weather_tags(&[w(30.0, 5.0), w(30.0, 2.0), w(30.0, 30.0), w(36.0, 0.0), w(36.0, 0.0)]);
        assert_eq!(tags, vec!["rain"]);
        let tags = week_weather_tags(&[w(30.0, 25.0), w(30.0, 21.0), w(30.0, 40.0)]);
        assert_eq!(tags, vec!["heavy_rain"], "đã mưa lớn thì không ghi thêm mưa");
    }

    fn obs(g: Granularity, dev: f64, tags: &[&'static str]) -> Observation {
        Observation {
            shop: Uuid::now_v7(),
            granularity: g,
            period: day("2026-06-01"),
            bags: 0,
            baseline: 1.0,
            deviation: dev,
            tags: tags.iter().copied().collect(),
        }
    }

    #[test]
    fn an_effect_is_reported_only_when_both_groups_have_three_samples() {
        let d = Granularity::Day;
        let mut v = vec![obs(d, 0.0, &[]), obs(d, 0.1, &[]), obs(d, -0.1, &[])];
        v.extend([
            obs(d, -0.3, &["rain"]),
            obs(d, -0.2, &["rain"]),
            obs(d, -0.25, &["rain", "jp_holiday"]),
        ]);
        v.push(obs(d, -0.4, &["jp_holiday"]));
        let e = effects(&v);
        let rain = e.iter().find(|x| x.tag == "rain").cloned();
        assert_eq!(rain.as_ref().map(|r| (r.samples, r.control_samples)), Some((3, 3)));
        let eff = rain.and_then(|r| r.effect).unwrap_or_default();
        assert!((eff - -0.25).abs() < 1e-9, "trung vị −0,25 so với 0: {eff}");
        let hol = e.iter().find(|x| x.tag == "jp_holiday").cloned();
        assert_eq!(
            hol.map(|h| (h.samples, h.effect)),
            Some((2, None)),
            "2 ngày: chưa đủ dữ liệu"
        );
    }

    #[test]
    fn daily_and_weekly_observations_are_never_compared() {
        let mut v = vec![
            obs(Granularity::Day, 0.0, &[]),
            obs(Granularity::Day, 0.0, &[]),
            obs(Granularity::Day, 0.0, &[]),
        ];
        v.extend((0..3).map(|_| obs(Granularity::Week, -0.5, &["rain"])));
        let rain = effects(&v).into_iter().find(|e| e.tag == "rain");
        assert_eq!(
            rain.map(|r| (r.granularity, r.control_samples, r.effect)),
            Some((Granularity::Week, 0, None)),
            "tuần mưa không có tuần thường để so"
        );
    }

    #[test]
    fn the_market_excludes_the_shop_itself_and_needs_two_others() {
        let p = day("2026-06-01");
        let mk = |dev| Observation {
            period: p,
            ..obs(Granularity::Day, dev, &[])
        };
        let (a, b, c) = (mk(-0.5), mk(-0.1), mk(-0.3));
        let m = market(&[a.clone(), b.clone()]);
        assert!(m.is_empty(), "một quán khác: chưa đủ");
        let m = market(&[a.clone(), b.clone(), c.clone()]);
        let ma = m.get(&(Granularity::Day, p, a.shop)).copied().unwrap_or_default();
        assert!(
            (ma - -0.2).abs() < 1e-9,
            "trung vị của −0,1 và −0,3, không tính chính A: {ma}"
        );
    }

    #[test]
    fn the_market_matches_the_median_of_the_other_shops_computed_one_by_one() {
        // Số giả ngẫu nhiên cố định, có giá trị trùng nhau; 3 tới 12 quán mỗi kỳ.
        let mut seed = 7u64;
        let mut next = || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            ((seed >> 33) % 9) as f64 / 4.0 - 1.0
        };
        let start = day("2026-06-01");
        let mut all = Vec::new();
        for k in 0..10 {
            for _ in 0..(3 + k) {
                all.push(Observation {
                    period: start + Duration::days(k as i64),
                    ..obs(Granularity::Day, next(), &[])
                });
            }
        }
        let m = market(&all);
        for o in &all {
            let others: Vec<f64> = all
                .iter()
                .filter(|x| x.period == o.period && x.shop != o.shop)
                .map(|x| x.deviation)
                .collect();
            let want = median(&others);
            let got = m.get(&(Granularity::Day, o.period, o.shop)).copied();
            assert!(
                matches!((want, got), (Some(w), Some(g)) if (w - g).abs() < 1e-12),
                "{want:?} ≠ {got:?}"
            );
        }
    }

    #[test]
    fn shares_use_only_complete_weeks_and_sum_to_one() {
        let (a, b, c) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
        let w = day("2026-06-01");
        let full = |bags| WeekTotal {
            days: 7,
            bags,
            customer_days: 0,
            customers: 0,
        };
        let weeks = BTreeMap::from([
            ((a, w), full(30)),
            ((b, w), full(5)),
            (
                (c, w),
                WeekTotal {
                    days: 3,
                    bags: 50,
                    ..Default::default()
                },
            ),
        ]);
        let m = HashMap::from([(b, 2.0)]);
        let s = shares(&weeks, &m);
        let got = s.get(&w).cloned().unwrap_or_default();
        assert_eq!((got.get(&a).copied(), got.get(&b).copied()), (Some(0.75), Some(0.25)));
        assert!(!got.contains_key(&c), "tuần chưa trọn: không có thị phần");
        let empty = shares(&BTreeMap::from([((a, w), full(0))]), &m);
        assert!(empty.is_empty(), "tuần không có đá: không chia cho 0");
    }

    #[test]
    fn quantiles_interpolate_like_a_spreadsheet() {
        assert_eq!(median(&[4.0, 10.0, 5.0, 7.0]), Some(6.0));
        assert_eq!(quantile(&[1.0, 2.0, 3.0, 4.0, 5.0], 0.25), Some(2.0));
        assert_eq!(median(&[]), None);
    }
}
