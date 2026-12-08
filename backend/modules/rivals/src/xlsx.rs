//! Tệp Excel của `GET /rivals/export` (D30): bốn trang "Theo ngày", "Theo tuần",
//! "Phân tích", "Ghi chú".
//!
//! Chữ (tên quán, tên yếu tố, ghi chú) luôn ghi bằng `write_string`: ô là chữ,
//! không bao giờ là công thức, kể cả khi bắt đầu bằng `=`, `+`, `-`, `@`. Tệp
//! không có công thức nào; số ghi bằng `write_number`.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use kaori_core::Problem;
use rust_xlsxwriter::{Format, Workbook, Worksheet, XlsxError};
use uuid::Uuid;

use crate::calc::{Delivery, Granularity, RatioMode, RatioReason};
use crate::repo::Shop;
use crate::report::{Analysis, Board};

/// Nhãn tiếng Việt của nhãn phân tích (thời tiết và loại yếu tố).
pub fn tag_label(tag: &str) -> &str {
    match tag {
        "rain" => "Mưa",
        "heavy_rain" => "Mưa lớn",
        "hot" => "Nóng",
        "cold" => "Lạnh",
        "jp_holiday" => "Ngày lễ Nhật",
        "jp_break" => "Kỳ nghỉ của người Nhật",
        "vn_holiday" => "Ngày lễ Việt Nam",
        "promotion" => "Khuyến mãi",
        "event" => "Sự kiện",
        "other" => "Yếu tố khác",
        other => other,
    }
}

const WEEKDAYS: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];

fn xerr(e: XlsxError) -> Problem {
    Problem::internal(e)
}

struct Formats {
    head: Format,
    pct: Format,
    num: Format,
    wrap: Format,
}

fn formats() -> Formats {
    Formats {
        head: Format::new().set_bold().set_text_wrap(),
        pct: Format::new().set_num_format("0%"),
        num: Format::new().set_num_format("0.0"),
        wrap: Format::new().set_text_wrap(),
    }
}

/// Một ô Excel chứa tối đa 32767 ký tự; cắt bớt thay vì làm hỏng cả tệp.
fn fit(s: String) -> String {
    const MAX: usize = 32_767;
    if s.chars().count() <= MAX {
        s
    } else {
        s.chars().take(MAX - 1).chain(std::iter::once('…')).collect()
    }
}

/// Ghi số khi có.
fn opt_num(ws: &mut Worksheet, row: u32, col: u16, v: Option<f64>, f: Option<&Format>) -> Result<(), XlsxError> {
    if let Some(v) = v {
        match f {
            Some(f) => ws.write_number_with_format(row, col, v, f)?,
            None => ws.write_number(row, col, v)?,
        };
    }
    Ok(())
}

fn range_text(e: Option<crate::calc::Estimate>) -> String {
    match e.and_then(|e| e.low.zip(e.high)) {
        Some((lo, hi)) => format!("{lo}–{hi}"),
        None => String::new(),
    }
}

/// Dựng tệp. `generated_at`: thời điểm xuất (tỉ lệ đổi theo số liệu mới).
pub fn build(board: &Board, analysis: &Analysis, generated_at: DateTime<Utc>) -> Result<Vec<u8>, Problem> {
    let f = formats();
    let mut wb = Workbook::new();
    let names: HashMap<Uuid, &str> = board.shops.iter().map(|s| (s.id, s.name.as_str())).collect();
    daily_sheet(wb.add_worksheet(), board, &f).map_err(xerr)?;
    weekly_sheet(wb.add_worksheet(), board, &f).map_err(xerr)?;
    analysis_sheet(wb.add_worksheet(), analysis, &names, &f).map_err(xerr)?;
    notes_sheet(wb.add_worksheet(), board, generated_at, &f).map_err(xerr)?;
    wb.save_to_buffer().map_err(xerr)
}

/// Cột "khách" của một quán trên trang theo ngày: số thật (quán mình), ước tính
/// (quán nhận đá hằng ngày) hoặc không có (quán nhận theo đợt).
fn customer_header(s: &Shop) -> Option<String> {
    if s.is_own {
        Some(format!("{}: khách thật", s.name))
    } else if Delivery::parse(&s.delivery) == Delivery::Daily {
        Some(format!("{}: khách ước tính", s.name))
    } else {
        None
    }
}

fn daily_sheet(ws: &mut Worksheet, b: &Board, f: &Formats) -> Result<(), XlsxError> {
    ws.set_name("Theo ngày")?;
    let fixed = ["Ngày", "Thứ", "Nhiệt độ cao (°C)", "Mưa (mm)", "Yếu tố"];
    for (i, h) in fixed.iter().enumerate() {
        ws.write_string_with_format(0, i as u16, *h, &f.head)?;
    }
    // (quán, cột túi, cột khách)
    let mut cols: Vec<(&Shop, u16, Option<u16>)> = Vec::new();
    let mut c = fixed.len() as u16;
    for s in &b.shops {
        ws.write_string_with_format(0, c, format!("{}: túi", s.name), &f.head)?;
        let cust = customer_header(s);
        if let Some(h) = &cust {
            ws.write_string_with_format(0, c + 1, h, &f.head)?;
        }
        cols.push((s, c, cust.map(|_| c + 1)));
        c += if cols.last().is_some_and(|x| x.2.is_some()) {
            2
        } else {
            1
        };
    }
    for (i, d) in b.days.iter().enumerate() {
        let r = i as u32 + 1;
        ws.write_string(r, 0, d.day.to_string())?;
        ws.write_string(r, 1, WEEKDAYS[(d.weekday as usize).saturating_sub(1) % 7])?;
        opt_num(ws, r, 2, d.weather.as_ref().and_then(|w| w.temp_max), Some(&f.num))?;
        opt_num(ws, r, 3, d.weather.as_ref().and_then(|w| w.precip_mm), Some(&f.num))?;
        let factors: Vec<&str> = d.factors.iter().map(|x| x.name.as_str()).collect();
        if !factors.is_empty() {
            ws.write_string(r, 4, fit(factors.join("; ")))?;
        }
        for (s, bc, cc) in &cols {
            let Some(cell) = d.cells.iter().find(|x| x.shop_id == s.id) else {
                continue;
            };
            ws.write_number(r, *bc, f64::from(cell.bags))?;
            if let Some(cc) = cc {
                let v = if s.is_own {
                    cell.customers.map(f64::from)
                } else {
                    cell.estimate.map(|e| e.customers as f64)
                };
                opt_num(ws, r, *cc, v, None)?;
            }
        }
    }
    ws.set_column_width(0, 11)?;
    ws.set_column_width(4, 28)?;
    ws.set_freeze_panes(1, 2)?;
    Ok(())
}

fn weekly_sheet(ws: &mut Worksheet, b: &Board, f: &Formats) -> Result<(), XlsxError> {
    ws.set_name("Theo tuần")?;
    ws.write_string_with_format(0, 0, "Tuần (Thứ Hai)", &f.head)?;
    // Quán mình: số khách thật của tuần (khi đủ 7 ngày có số khách), không ước tính.
    let per = |own: bool| {
        [
            "túi",
            "số ngày có số liệu",
            if own { "khách thật" } else { "khách ước tính" },
            if own { "" } else { "khoảng" },
            "thị phần",
        ]
    };
    const PER: usize = 5;
    for (k, s) in b.shops.iter().enumerate() {
        for (j, p) in per(s.is_own).iter().enumerate().filter(|(_, p)| !p.is_empty()) {
            let col = 1 + (k * PER + j) as u16;
            ws.write_string_with_format(0, col, format!("{}: {p}", s.name), &f.head)?;
        }
    }
    for (i, w) in b.weeks.iter().enumerate() {
        let r = i as u32 + 1;
        ws.write_string(r, 0, w.week_start.to_string())?;
        for (k, s) in b.shops.iter().enumerate() {
            let Some(cell) = w.cells.iter().find(|x| x.shop_id == s.id) else {
                continue;
            };
            let col = 1 + (k * PER) as u16;
            ws.write_number(r, col, cell.bags as f64)?;
            ws.write_number(r, col + 1, cell.days as f64)?;
            if s.is_own {
                opt_num(ws, r, col + 2, cell.customers.map(|c| c as f64), None)?;
            } else {
                opt_num(ws, r, col + 2, cell.estimate.map(|e| e.customers as f64), None)?;
                let range = range_text(cell.estimate);
                if !range.is_empty() {
                    ws.write_string(r, col + 3, range)?;
                }
            }
            opt_num(ws, r, col + 4, cell.share, Some(&f.pct))?;
        }
    }
    ws.set_column_width(0, 14)?;
    ws.set_freeze_panes(1, 1)?;
    Ok(())
}

fn granularity_label(g: Granularity) -> &'static str {
    match g {
        Granularity::Day => "Theo ngày",
        Granularity::Week => "Theo tuần",
    }
}

fn analysis_sheet(ws: &mut Worksheet, a: &Analysis, names: &HashMap<Uuid, &str>, f: &Formats) -> Result<(), XlsxError> {
    ws.set_name("Phân tích")?;
    let heads = [
        "Đơn vị",
        "Yếu tố",
        "Số kỳ có yếu tố",
        "Số kỳ không có yếu tố nào",
        "Ảnh hưởng",
    ];
    for (i, h) in heads.iter().enumerate() {
        ws.write_string_with_format(0, i as u16, *h, &f.head)?;
    }
    let mut r = 1u32;
    for e in &a.effects {
        ws.write_string(r, 0, granularity_label(e.granularity))?;
        ws.write_string(r, 1, tag_label(&e.tag))?;
        ws.write_number(r, 2, e.samples as f64)?;
        ws.write_number(r, 3, e.control_samples as f64)?;
        match e.effect {
            Some(x) => ws.write_number_with_format(r, 4, x, &f.pct)?,
            None => ws.write_string(r, 4, "Chưa đủ dữ liệu")?,
        };
        r += 1;
    }
    r += 1;
    let heads = [
        "Kỳ",
        "Đơn vị",
        "Quán",
        "Số túi",
        "Mức thường",
        "Độ lệch",
        "Các quán khác",
        "Riêng của quán",
        "Yếu tố",
    ];
    for (i, h) in heads.iter().enumerate() {
        ws.write_string_with_format(r, i as u16, *h, &f.head)?;
    }
    for n in &a.notes {
        r += 1;
        ws.write_string(r, 0, n.period.to_string())?;
        ws.write_string(r, 1, granularity_label(n.granularity))?;
        ws.write_string(r, 2, names.get(&n.shop_id).copied().unwrap_or(""))?;
        ws.write_number(r, 3, n.bags as f64)?;
        ws.write_number_with_format(r, 4, n.baseline, &f.num)?;
        ws.write_number_with_format(r, 5, n.deviation, &f.pct)?;
        opt_num(ws, r, 6, n.market, Some(&f.pct))?;
        opt_num(ws, r, 7, n.specific, Some(&f.pct))?;
        let tags: Vec<&str> = n.tags.iter().map(|t| tag_label(t)).collect();
        if !tags.is_empty() {
            ws.write_string(r, 8, tags.join(", "))?;
        }
    }
    ws.set_column_width(0, 12)?;
    ws.set_column_width(1, 22)?;
    ws.set_column_width(2, 22)?;
    ws.set_column_width(8, 28)?;
    Ok(())
}

fn notes_sheet(ws: &mut Worksheet, b: &Board, at: DateTime<Utc>, f: &Formats) -> Result<(), XlsxError> {
    ws.set_name("Ghi chú")?;
    let ratio = &b.ratio;
    let source = match (ratio.source, ratio.reason) {
        (Some(RatioMode::Calibrated), _) => "Hiệu chỉnh từ số khách thật của quán mình",
        (Some(RatioMode::Manual), Some(RatioReason::CalibrationInsufficient)) => {
            "Tỉ lệ tự đặt (chưa đủ 4 tuần trọn có số khách để hiệu chỉnh)"
        }
        (Some(RatioMode::Manual), _) => "Tỉ lệ tự đặt",
        (None, _) => "Chưa có tỉ lệ: không ước tính số khách",
    };
    let fmt = |x: Option<f64>| x.map(|x| format!("{x:.2}")).unwrap_or_default();
    let rows: Vec<(&str, String)> = vec![
        ("Khoảng ngày", format!("{} – {}", b.from, b.to)),
        ("Xuất lúc (UTC)", at.format("%Y-%m-%d %H:%M").to_string()),
        ("Số khách trên một túi", fmt(ratio.ratio)),
        (
            "Khoảng thấp – cao",
            match (ratio.low, ratio.high) {
                (Some(l), Some(h)) => format!("{l:.2} – {h:.2}"),
                _ => String::new(),
            },
        ),
        ("Nguồn tỉ lệ", source.to_string()),
        (
            "Lưu ý",
            "Tỉ lệ và số khách ước tính là của thời điểm xuất; tỉ lệ hiệu chỉnh đổi khi có số liệu mới.".into(),
        ),
        (
            "Ước tính theo tuần",
            "Chỉ cho tuần đủ 7 ngày có số liệu: tuần thiếu ngày cho số khách thấp giả. Quán nhận đá theo đợt không có              ước tính theo ngày: số túi một ngày của các quán này không phản ánh khách của ngày đó."
                .into(),
        ),
        (
            "Ảnh hưởng",
            "Chênh lệch trung vị độ lệch so với mức thường, giữa các kỳ có yếu tố và các kỳ không có yếu tố nào. Cần ít nhất 3 kỳ mỗi nhóm."
                .into(),
        ),
        ("Nguồn thời tiết", b.weather_source.clone().unwrap_or_default()),
    ];
    for (i, (k, v)) in rows.iter().enumerate() {
        ws.write_string_with_format(i as u32, 0, *k, &f.head)?;
        if !v.is_empty() {
            ws.write_string_with_format(i as u32, 1, v, &f.wrap)?;
        }
    }
    ws.set_column_width(0, 26)?;
    ws.set_column_width(1, 90)?;
    Ok(())
}
