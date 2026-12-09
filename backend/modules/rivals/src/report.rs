//! Ráp số liệu đã đọc thành bảng theo ngày, theo tuần (`GET /rivals/board`,
//! tệp xuất) và kết quả phân tích (`GET /rivals/analysis`). Không chạm cơ sở
//! dữ liệu; công thức ở [`crate::calc`].

use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::{Datelike, Duration, NaiveDate};
use serde::Serialize;
use uuid::Uuid;

use crate::calc::{
    self, DayWeather, Delivery, Effect, Effective, Entry, Estimate, Granularity, Observation, WeekTotal,
};
use crate::repo::{DailyRow, Factor, FactorKind, Shop, WeatherRow};

/// Số kỳ (quán × ngày hoặc quán × tuần) lệch nhiều nhất trả về khi phân tích mọi quán.
pub const TOP_NOTES: usize = 50;

/// Khoảng ngày cần đọc cho `from..=to`: trọn các tuần ISO chạm khoảng, cộng
/// `BASELINE_WEEKS` tuần trước đó cho mức thường.
pub fn span(from: NaiveDate, to: NaiveDate) -> (NaiveDate, NaiveDate) {
    (
        calc::week_start(from) - Duration::weeks(calc::BASELINE_WEEKS),
        calc::week_start(to) + Duration::days(6),
    )
}

/// Số liệu đã đọc cho `from..=to`; `daily`, `weather`, `factors` phủ cả [`span`].
pub struct Loaded {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub shops: Vec<Shop>,
    pub daily: Vec<DailyRow>,
    pub weather: Vec<WeatherRow>,
    pub factors: Vec<Factor>,
    pub ratio: Effective,
}

impl Loaded {
    fn multipliers(&self) -> HashMap<Uuid, f64> {
        self.shops.iter().map(|s| (s.id, s.multiplier)).collect()
    }

    fn delivery(&self) -> HashMap<Uuid, Delivery> {
        self.shops
            .iter()
            .map(|s| (s.id, Delivery::parse(&s.delivery)))
            .collect()
    }

    fn entries(&self) -> Vec<Entry> {
        self.daily
            .iter()
            .map(|r| Entry {
                shop: r.shop_id,
                day: r.day,
                bags: r.bags,
                customers: r.customers,
            })
            .collect()
    }

    fn weather_by_day(&self) -> HashMap<NaiveDate, &WeatherRow> {
        self.weather.iter().map(|w| (w.day, w)).collect()
    }

    /// Các tuần (Thứ Hai) chạm `from..=to`.
    fn weeks(&self) -> Vec<NaiveDate> {
        let last = calc::week_start(self.to);
        let mut w = calc::week_start(self.from);
        let mut out = Vec::new();
        while w <= last {
            out.push(w);
            w += Duration::weeks(1);
        }
        out
    }

    /// Quán hiện ra: chưa lưu trữ, hoặc đã lưu trữ nhưng có số liệu trong các tuần đang xem.
    fn visible_shops(&self) -> Vec<Shop> {
        let (a, b) = (
            calc::week_start(self.from),
            calc::week_start(self.to) + Duration::days(6),
        );
        let with_data: BTreeSet<Uuid> = self
            .daily
            .iter()
            .filter(|r| r.day >= a && r.day <= b)
            .map(|r| r.shop_id)
            .collect();
        self.shops
            .iter()
            .filter(|s| !s.archived || with_data.contains(&s.id))
            .cloned()
            .collect()
    }

    /// Ghi nguồn của số liệu thời tiết lấy từ nguồn, theo mã nguồn lưu cùng
    /// từng dòng: vẫn có khi nguồn đã tắt (D29, CC BY 4.0).
    fn weather_source(&self) -> Option<String> {
        let sources: BTreeSet<&'static str> = self
            .weather
            .iter()
            .filter_map(|w| kaori_infra::weather::attribution(&w.origin))
            .collect();
        (!sources.is_empty()).then(|| sources.into_iter().collect::<Vec<_>>().join("; "))
    }
}

fn day_weather(w: &WeatherRow) -> DayWeather {
    DayWeather {
        temp_max: w.temp_max,
        precip_mm: w.precip_mm,
    }
}

/// Yếu tố theo từng ngày của [`span`]. Số yếu tố chồng lên một ngày có trần
/// (`MAX_FACTORS_PER_DAY`, kiểm lúc ghi) nên chỉ mục nhỏ và mỗi lần tra rẻ, dù
/// pháp nhân có hàng nghìn yếu tố.
struct FactorIndex<'a>(HashMap<NaiveDate, Vec<&'a Factor>>);

impl<'a> FactorIndex<'a> {
    fn new(factors: &'a [Factor], from: NaiveDate, to: NaiveDate) -> Self {
        let mut by_day: HashMap<NaiveDate, Vec<&'a Factor>> = HashMap::new();
        for f in factors {
            let (a, b) = (f.start_day.max(from), f.end_day.min(to));
            for d in a.iter_days().take_while(|d| *d <= b) {
                by_day.entry(d).or_default().push(f);
            }
        }
        FactorIndex(by_day)
    }

    fn on(&self, day: NaiveDate) -> &[&'a Factor] {
        self.0.get(&day).map_or(&[], Vec::as_slice)
    }

    /// Loại các yếu tố chạm `a..=b` và áp cho `shop`.
    fn tags(&self, a: NaiveDate, b: NaiveDate, shop: Uuid) -> BTreeSet<&'static str> {
        a.iter_days()
            .take_while(|d| *d <= b)
            .flat_map(|d| self.on(d).iter())
            .filter(|f| f.shop_id.is_none_or(|s| s == shop))
            .filter_map(|f| FactorKind::parse(&f.kind).map(FactorKind::as_str))
            .collect()
    }
}

/// Yếu tố rút gọn gắn vào một ngày.
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsFactorRef)]
pub struct FactorRef {
    pub id: Uuid,
    #[schema(value_type = FactorKind)]
    pub kind: String,
    pub name: String,
    /// Quán áp dụng; rỗng là mọi quán.
    pub shop_id: Option<Uuid>,
}

/// Một ô của bảng: một quán một ngày.
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsCell)]
pub struct Cell {
    pub shop_id: Uuid,
    pub bags: i32,
    /// Số khách thật (chỉ quán mình).
    pub customers: Option<i32>,
    /// Chỉ quán nhận đá hằng ngày; rỗng khi chưa có tỉ lệ (xem `ratio.reason`).
    pub estimate: Option<Estimate>,
    pub note: Option<String>,
}

/// Một dòng của bảng: một ngày.
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsBoardDay)]
pub struct BoardDay {
    pub day: NaiveDate,
    /// 1 = Thứ Hai … 7 = Chủ nhật.
    pub weekday: u32,
    pub weather: Option<WeatherRow>,
    /// Nhãn thời tiết theo RULE-RIVALS-05.
    pub weather_tags: Vec<String>,
    pub factors: Vec<FactorRef>,
    /// Chỉ các quán có số liệu ngày này.
    pub cells: Vec<Cell>,
}

/// Tổng một tuần ISO của một quán (cả tuần, kể cả ngày ngoài khoảng đang xem).
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsWeekCell)]
pub struct WeekCell {
    pub shop_id: Uuid,
    /// Số ngày có số liệu.
    pub days: usize,
    /// Đủ 7 ngày: tổng là tổng thật. Chưa đủ thì tổng thấp hơn thực tế, không
    /// có ước tính, không có thị phần.
    pub complete: bool,
    pub bags: i64,
    /// Tổng khách thật khi cả 7 ngày có số khách (chỉ quán mình).
    pub customers: Option<i64>,
    /// Khách ước tính của tuần; chỉ tuần trọn (RULE-RIVALS-03).
    pub estimate: Option<Estimate>,
    /// Thị phần ước tính trong tuần (RULE-RIVALS-08), 0..1; chỉ tuần trọn.
    pub share: Option<f64>,
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsBoardWeek)]
pub struct BoardWeek {
    /// Thứ Hai đầu tuần ISO.
    pub week_start: NaiveDate,
    pub cells: Vec<WeekCell>,
}

/// Bảng số đá và khách ước tính.
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsBoard)]
pub struct Board {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub ratio: Effective,
    /// Quán hiện trên bảng: quán chưa lưu trữ, và quán đã lưu trữ có số liệu trong các tuần đang xem.
    pub shops: Vec<Shop>,
    /// Mọi ngày trong khoảng, kể cả ngày chưa có số liệu.
    pub days: Vec<BoardDay>,
    /// Mọi tuần chạm khoảng.
    pub weeks: Vec<BoardWeek>,
    /// Dòng ghi nguồn thời tiết khi có số liệu thời tiết từ nguồn.
    pub weather_source: Option<String>,
}

/// Bảng theo ngày và theo tuần cho `from..=to`.
pub fn board(l: &Loaded) -> Board {
    let index = FactorIndex::new(&l.factors, l.from, l.to);
    let mult = l.multipliers();
    let delivery = l.delivery();
    let weather = l.weather_by_day();
    let mut by_day: BTreeMap<NaiveDate, Vec<&DailyRow>> = BTreeMap::new();
    for r in l.daily.iter().filter(|r| r.day >= l.from && r.day <= l.to) {
        by_day.entry(r.day).or_default().push(r);
    }
    let cell = |r: &DailyRow| Cell {
        shop_id: r.shop_id,
        bags: r.bags,
        customers: r.customers,
        estimate: if delivery.get(&r.shop_id) == Some(&Delivery::Daily) {
            calc::estimate(
                i64::from(r.bags),
                mult.get(&r.shop_id).copied().unwrap_or(1.0),
                &l.ratio,
            )
        } else {
            None
        },
        note: r.note.clone(),
    };
    let days = l
        .from
        .iter_days()
        .take_while(|d| *d <= l.to)
        .map(|day| {
            let w = weather.get(&day).copied();
            BoardDay {
                day,
                weekday: day.weekday().number_from_monday(),
                weather: w.cloned(),
                weather_tags: w
                    .map(|w| {
                        calc::weather_tags(&day_weather(w))
                            .into_iter()
                            .map(String::from)
                            .collect()
                    })
                    .unwrap_or_default(),
                factors: index
                    .on(day)
                    .iter()
                    .map(|f| FactorRef {
                        id: f.id,
                        kind: f.kind.clone(),
                        name: f.name.clone(),
                        shop_id: f.shop_id,
                    })
                    .collect(),
                cells: by_day
                    .get(&day)
                    .map(|rows| rows.iter().map(|r| cell(r)).collect())
                    .unwrap_or_default(),
            }
        })
        .collect();

    let entries = l.entries();
    let totals = calc::weekly(&entries);
    let shares = calc::shares(&totals, &mult);
    let weeks = l
        .weeks()
        .into_iter()
        .map(|week_start| BoardWeek {
            week_start,
            cells: totals
                .iter()
                .filter(|((_, w), _)| *w == week_start)
                .map(|((shop, _), t)| WeekCell {
                    shop_id: *shop,
                    days: t.days,
                    complete: t.complete(),
                    bags: t.bags,
                    customers: t.customers_complete().then_some(t.customers),
                    // Chỉ tuần trọn (RULE-RIVALS-03): tuần thiếu ngày cho ước tính thấp giả.
                    estimate: if t.complete() {
                        calc::estimate(t.bags, mult.get(shop).copied().unwrap_or(1.0), &l.ratio)
                    } else {
                        None
                    },
                    share: shares.get(&week_start).and_then(|s| s.get(shop)).copied(),
                })
                .collect(),
        })
        .collect();
    Board {
        from: l.from,
        to: l.to,
        ratio: l.ratio.clone(),
        shops: l.visible_shops(),
        days,
        weeks,
        weather_source: l.weather_source(),
    }
}

/// Giải thích một kỳ của một quán (RULE-RIVALS-07).
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsNote)]
pub struct Note {
    pub granularity: Granularity,
    /// Ngày, hoặc Thứ Hai đầu tuần.
    pub period: NaiveDate,
    pub shop_id: Uuid,
    /// Số túi của kỳ (tổng tuần với quán nhận theo đợt).
    pub bags: i64,
    /// Mức thường (RULE-RIVALS-04).
    pub baseline: f64,
    /// Độ lệch so với mức thường, ví dụ −0,25.
    pub deviation: f64,
    /// Độ lệch chung của các quán khác cùng kỳ; rỗng khi dưới 2 quán khác có số liệu.
    pub market: Option<f64>,
    /// Phần riêng của quán: `deviation − market`.
    pub specific: Option<f64>,
    /// Nhãn thời tiết và loại yếu tố của kỳ.
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsShopShare)]
pub struct ShopShare {
    pub shop_id: Uuid,
    pub share: f64,
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsWeekShare)]
pub struct WeekShare {
    pub week_start: NaiveDate,
    pub shares: Vec<ShopShare>,
}

/// Kết quả phân tích.
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
#[schema(as = RivalsAnalysis)]
pub struct Analysis {
    pub from: NaiveDate,
    pub to: NaiveDate,
    /// Quán đang phân tích; rỗng là mọi quán.
    pub shop_id: Option<Uuid>,
    pub ratio: Effective,
    pub shops: Vec<Shop>,
    /// Ảnh hưởng của từng nhãn (RULE-RIVALS-06), tách theo ngày và theo tuần.
    pub effects: Vec<Effect>,
    /// Mọi kỳ của quán đang phân tích; khi phân tích mọi quán thì 50 kỳ lệch nhiều nhất.
    pub notes: Vec<Note>,
    pub shares: Vec<WeekShare>,
    /// Số quan sát có mức thường (đủ dữ liệu để phân tích).
    pub observations: usize,
    /// Số quan sát mang từ hai nhãn trở lên: ảnh hưởng của chúng tính cho từng nhãn.
    pub multi_tag_observations: usize,
    pub weather_source: Option<String>,
}

/// Quan sát của mọi quán trong `from..=to` (RULE-RIVALS-04, 05).
fn observations(l: &Loaded) -> Vec<Observation> {
    let (a, b) = span(l.from, l.to);
    let index = FactorIndex::new(&l.factors, a, b);
    let delivery = l.delivery();
    let weather = l.weather_by_day();
    let entries = l.entries();
    let mut out = Vec::new();

    // Quán nhận đá hằng ngày: theo ngày, so với cùng thứ.
    let mut by_shop: HashMap<Uuid, HashMap<NaiveDate, i32>> = HashMap::new();
    for e in &entries {
        by_shop.entry(e.shop).or_default().insert(e.day, e.bags);
    }
    for e in entries.iter().filter(|e| e.day >= l.from && e.day <= l.to) {
        if delivery.get(&e.shop) != Some(&Delivery::Daily) {
            continue;
        }
        let Some(base) = by_shop.get(&e.shop).and_then(|b| calc::day_baseline(b, e.day)) else {
            continue;
        };
        let Some(dev) = calc::deviation(f64::from(e.bags), base) else {
            continue;
        };
        let mut tags = index.tags(e.day, e.day, e.shop);
        if let Some(w) = weather.get(&e.day) {
            tags.extend(calc::weather_tags(&day_weather(w)));
        }
        out.push(Observation {
            shop: e.shop,
            granularity: Granularity::Day,
            period: e.day,
            bags: i64::from(e.bags),
            baseline: base,
            deviation: dev,
            tags,
        });
    }

    // Quán nhận đá theo đợt: theo tuần trọn, so với các tuần trọn trước đó.
    let totals = calc::weekly(&entries);
    let mut complete: HashMap<Uuid, HashMap<NaiveDate, i64>> = HashMap::new();
    for ((shop, week), t) in &totals {
        if t.complete() {
            complete.entry(*shop).or_default().insert(*week, t.bags);
        }
    }
    let weeks = l.weeks();
    for ((shop, week), t) in &totals {
        if delivery.get(shop) != Some(&Delivery::Batch) || !t.complete() || !weeks.contains(week) {
            continue;
        }
        let Some(base) = complete.get(shop).and_then(|c| calc::week_baseline(c, *week)) else {
            continue;
        };
        let Some(dev) = calc::deviation(t.bags as f64, base) else {
            continue;
        };
        let mut tags = index.tags(*week, *week + Duration::days(6), *shop);
        let days: Vec<DayWeather> = week
            .iter_days()
            .take(7)
            .filter_map(|d| weather.get(&d).map(|w| day_weather(w)))
            .collect();
        tags.extend(calc::week_weather_tags(&days));
        out.push(Observation {
            shop: *shop,
            granularity: Granularity::Week,
            period: *week,
            bags: t.bags,
            baseline: base,
            deviation: dev,
            tags,
        });
    }
    out
}

/// Phân tích `from..=to`, một quán hoặc mọi quán.
pub fn analysis(l: &Loaded, shop: Option<Uuid>) -> Analysis {
    let all = observations(l);
    let market = calc::market(&all);
    let selected: Vec<Observation> = all.into_iter().filter(|o| shop.is_none_or(|s| s == o.shop)).collect();
    let mut notes: Vec<Note> = selected
        .iter()
        .map(|o| {
            let m = market.get(&(o.granularity, o.period, o.shop)).copied();
            Note {
                granularity: o.granularity,
                period: o.period,
                shop_id: o.shop,
                bags: o.bags,
                baseline: o.baseline,
                deviation: o.deviation,
                market: m,
                specific: m.map(|m| o.deviation - m),
                tags: o.tags.iter().map(|t| t.to_string()).collect(),
            }
        })
        .collect();
    if shop.is_none() {
        notes.sort_by(|a, b| {
            b.deviation
                .abs()
                .total_cmp(&a.deviation.abs())
                .then(a.period.cmp(&b.period))
        });
        notes.truncate(TOP_NOTES);
    }
    notes.sort_by(|a, b| {
        a.period
            .cmp(&b.period)
            .then(a.granularity.cmp(&b.granularity))
            .then(a.shop_id.cmp(&b.shop_id))
    });

    let entries = l.entries();
    let totals: BTreeMap<(Uuid, NaiveDate), WeekTotal> = calc::weekly(&entries);
    let weeks = l.weeks();
    let shares = calc::shares(&totals, &l.multipliers())
        .into_iter()
        .filter(|(w, _)| weeks.contains(w))
        .map(|(week_start, by)| WeekShare {
            week_start,
            shares: by
                .into_iter()
                .map(|(shop_id, share)| ShopShare { shop_id, share })
                .collect(),
        })
        .collect();
    Analysis {
        from: l.from,
        to: l.to,
        shop_id: shop,
        ratio: l.ratio.clone(),
        shops: l.visible_shops(),
        effects: calc::effects(&selected),
        notes,
        shares,
        observations: selected.len(),
        multi_tag_observations: selected.iter().filter(|o| o.tags.len() >= 2).count(),
        weather_source: l.weather_source(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::RatioMode;
    use chrono::Utc;

    fn day(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap_or_default()
    }

    fn shop(name: &str, delivery: Delivery) -> Shop {
        Shop {
            id: Uuid::now_v7(),
            name: name.into(),
            is_own: false,
            multiplier: 1.0,
            delivery: delivery.as_str().into(),
            note: None,
            archived: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    fn row(shop: Uuid, d: NaiveDate, bags: i32) -> DailyRow {
        DailyRow {
            shop_id: shop,
            day: d,
            bags,
            customers: None,
            note: None,
            updated_at: Utc::now(),
        }
    }

    /// Bảy dòng từ Thứ Hai `monday`.
    fn week_rows(shop: Uuid, monday: NaiveDate, bags: [i32; 7]) -> Vec<DailyRow> {
        (0..7)
            .map(|i| row(shop, monday + Duration::days(i), bags[i as usize]))
            .collect()
    }

    fn loaded(from: NaiveDate, to: NaiveDate, shops: Vec<Shop>, daily: Vec<DailyRow>) -> Loaded {
        Loaded {
            from,
            to,
            shops,
            daily,
            weather: vec![],
            factors: vec![],
            ratio: Effective {
                ratio: Some(5.0),
                low: None,
                high: None,
                source: Some(RatioMode::Manual),
                reason: None,
            },
        }
    }

    #[test]
    fn the_board_estimates_daily_only_for_daily_shops_and_weekly_for_all() {
        let (a, b) = (shop("A", Delivery::Daily), shop("B", Delivery::Batch));
        let monday = day("2026-06-01");
        let mut daily = week_rows(a.id, monday, [6, 0, 0, 0, 0, 0, 0]);
        daily.extend(week_rows(b.id, monday, [2, 0, 0, 0, 0, 0, 0]));
        daily.push(row(a.id, monday + Duration::days(8), 4));
        let l = loaded(monday, monday + Duration::days(9), vec![a.clone(), b.clone()], daily);
        let bd = board(&l);
        assert_eq!(bd.days.len(), 10, "mọi ngày, kể cả ngày chưa có số liệu");
        assert_eq!(bd.days[0].weekday, 1);
        let est = |id: Uuid| {
            bd.days[0]
                .cells
                .iter()
                .find(|c| c.shop_id == id)
                .and_then(|c| c.estimate)
        };
        assert_eq!(est(a.id).map(|e| e.customers), Some(30));
        assert_eq!(est(b.id), None, "quán nhận theo đợt: không ước tính theo ngày");
        assert_eq!(bd.weeks.len(), 2);
        let cell = |w: usize, id: Uuid| bd.weeks[w].cells.iter().find(|c| c.shop_id == id).cloned();
        let b1 = cell(0, b.id);
        assert_eq!(
            b1.map(|c| (c.complete, c.estimate.map(|e| e.customers))),
            Some((true, Some(10)))
        );
        assert_eq!(cell(0, a.id).and_then(|c| c.share), Some(0.75));
        let a2 = cell(1, a.id);
        assert_eq!(
            a2.map(|c| (c.days, c.complete, c.share, c.estimate.is_some())),
            Some((1, false, None, false)),
            "tuần chưa trọn: không tỉ phần, không ước tính tuần"
        );
        assert_eq!(
            bd.weather_source, None,
            "chưa có thời tiết từ nguồn thì không ghi nguồn"
        );
    }

    #[test]
    fn analysis_explains_a_day_against_the_other_shops() {
        let shops: Vec<Shop> = ["A", "B", "C"].iter().map(|n| shop(n, Delivery::Daily)).collect();
        let target = day("2026-06-29"); // Thứ Hai
        let mut daily = Vec::new();
        for k in 1..=4 {
            let d = target - Duration::weeks(k);
            daily.extend([
                row(shops[0].id, d, 10),
                row(shops[1].id, d, 20),
                row(shops[2].id, d, 40),
            ]);
        }
        daily.extend([
            row(shops[0].id, target, 5),  // −50%
            row(shops[1].id, target, 18), // −10%
            row(shops[2].id, target, 28), // −30%
        ]);
        let mut l = loaded(target, target, shops.clone(), daily);
        l.weather = vec![WeatherRow {
            day: target,
            temp_max: Some(30.0),
            temp_min: None,
            precip_mm: Some(25.0),
            weather_code: None,
            origin: kaori_infra::weather::OPEN_METEO.into(),
            provisional: false,
        }];
        // Khuyến mãi của riêng quán B không phải nhãn của quán A.
        l.factors = vec![Factor {
            id: Uuid::now_v7(),
            kind: "promotion".into(),
            name: "Giảm giá của B".into(),
            start_day: target,
            end_day: target,
            shop_id: Some(shops[1].id),
            origin: "manual".into(),
            rule_key: None,
            note: None,
            updated_at: Utc::now(),
        }];
        let an = analysis(&l, Some(shops[0].id));
        assert_eq!(an.notes.len(), 1);
        let n = &an.notes[0];
        assert_eq!((n.granularity, n.baseline, n.deviation), (Granularity::Day, 10.0, -0.5));
        assert!(
            (n.market.unwrap_or_default() - -0.2).abs() < 1e-9,
            "trung vị −0,1 và −0,3, không tính A"
        );
        assert!((n.specific.unwrap_or_default() - -0.3).abs() < 1e-9);
        assert_eq!(n.tags, vec!["heavy_rain".to_string()]);
        assert_eq!(
            an.weather_source.as_deref(),
            kaori_infra::weather::attribution(kaori_infra::weather::OPEN_METEO),
            "ghi nguồn theo mã nguồn đã lưu"
        );
    }

    #[test]
    fn a_batch_shop_is_analysed_by_whole_weeks() {
        let b = shop("B", Delivery::Batch);
        let target = day("2026-06-29");
        let mut daily = Vec::new();
        for k in 1..=4 {
            daily.extend(week_rows(b.id, target - Duration::weeks(k), [10, 0, 0, 10, 0, 0, 0]));
        }
        daily.extend(week_rows(b.id, target, [0, 0, 10, 0, 0, 0, 0]));
        let mut l = loaded(target, target + Duration::days(6), vec![b.clone()], daily);
        l.factors = vec![Factor {
            id: Uuid::now_v7(),
            kind: "jp_holiday".into(),
            name: "Lễ".into(),
            start_day: target + Duration::days(2),
            end_day: target + Duration::days(2),
            shop_id: None,
            origin: "generated".into(),
            rule_key: Some("jp:2026-07-01".into()),
            note: None,
            updated_at: Utc::now(),
        }];
        let an = analysis(&l, None);
        assert_eq!(an.notes.len(), 1, "không có quan sát theo ngày cho quán nhận theo đợt");
        let n = &an.notes[0];
        assert_eq!(
            (n.granularity, n.period, n.bags, n.baseline),
            (Granularity::Week, target, 10, 20.0)
        );
        assert_eq!(n.deviation, -0.5);
        assert_eq!(n.tags, vec!["jp_holiday".to_string()]);
        assert_eq!(n.market, None, "không có quán khác để so");
    }

    #[test]
    fn an_incomplete_week_of_a_batch_shop_is_not_analysed() {
        let b = shop("B", Delivery::Batch);
        let target = day("2026-06-29");
        let mut daily = Vec::new();
        for k in 1..=4 {
            daily.extend(week_rows(b.id, target - Duration::weeks(k), [10, 0, 0, 10, 0, 0, 0]));
        }
        daily.extend(week_rows(b.id, target, [0, 0, 10, 0, 0, 0, 0]).into_iter().take(6));
        let l = loaded(target, target + Duration::days(6), vec![b], daily);
        assert!(
            analysis(&l, None).notes.is_empty(),
            "thiếu một ngày: không biết tổng thật"
        );
    }
}
