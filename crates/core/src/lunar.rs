//! Chinese lunar dates for the calendar panel's month view, 1900–2100.
//!
//! A year's entry packs its months: the low four bits are the leap month (0 for none), bit 16 says
//! whether the leap month has 30 days, and bits 4–15 say the same for the twelve ordinary months.
use crate::date::Date;

const INFO: [u32; 201] = [
    0x04bd8, 0x04ae0, 0x0a570, 0x054d5, 0x0d260, 0x0d950, 0x16554, 0x056a0, 0x09ad0, 0x055d2, 0x04ae0, 0x0a5b6, 0x0a4d0, 0x0d250, 0x1d255, 0x0b540, 0x0d6a0, 0x0ada2, 0x095b0, 0x14977, 0x04970,
    0x0a4b0, 0x0b4b5, 0x06a50, 0x06d40, 0x1ab54, 0x02b60, 0x09570, 0x052f2, 0x04970, 0x06566, 0x0d4a0, 0x0ea50, 0x06e95, 0x05ad0, 0x02b60, 0x186e3, 0x092e0, 0x1c8d7, 0x0c950, 0x0d4a0, 0x1d8a6,
    0x0b550, 0x056a0, 0x1a5b4, 0x025d0, 0x092d0, 0x0d2b2, 0x0a950, 0x0b557, 0x06ca0, 0x0b550, 0x15355, 0x04da0, 0x0a5b0, 0x14573, 0x052b0, 0x0a9a8, 0x0e950, 0x06aa0, 0x0aea6, 0x0ab50, 0x04b60,
    0x0aae4, 0x0a570, 0x05260, 0x0f263, 0x0d950, 0x05b57, 0x056a0, 0x096d0, 0x04dd5, 0x04ad0, 0x0a4d0, 0x0d4d4, 0x0d250, 0x0d558, 0x0b540, 0x0b6a0, 0x195a6, 0x095b0, 0x049b0, 0x0a974, 0x0a4b0,
    0x0b27a, 0x06a50, 0x06d40, 0x0af46, 0x0ab60, 0x09570, 0x04af5, 0x04970, 0x064b0, 0x074a3, 0x0ea50, 0x06b58, 0x05ac0, 0x0ab60, 0x096d5, 0x092e0, 0x0c960, 0x0d954, 0x0d4a0, 0x0da50, 0x07552,
    0x056a0, 0x0abb7, 0x025d0, 0x092d0, 0x0cab5, 0x0a950, 0x0b4a0, 0x0baa4, 0x0ad50, 0x055d9, 0x04ba0, 0x0a5b0, 0x15176, 0x052b0, 0x0a930, 0x07954, 0x06aa0, 0x0ad50, 0x05b52, 0x04b60, 0x0a6e6,
    0x0a4e0, 0x0d260, 0x0ea65, 0x0d530, 0x05aa0, 0x076a3, 0x096d0, 0x04afb, 0x04ad0, 0x0a4d0, 0x1d0b6, 0x0d250, 0x0d520, 0x0dd45, 0x0b5a0, 0x056d0, 0x055b2, 0x049b0, 0x0a577, 0x0a4b0, 0x0aa50,
    0x1b255, 0x06d20, 0x0ada0, 0x14b63, 0x09370, 0x049f8, 0x04970, 0x064b0, 0x168a6, 0x0ea50, 0x06b20, 0x1a6c4, 0x0aae0, 0x0a2e0, 0x0d2e3, 0x0c960, 0x0d557, 0x0d4a0, 0x0da50, 0x05d55, 0x056a0,
    0x0a6d0, 0x055d4, 0x052d0, 0x0a9b8, 0x0a950, 0x0b4a0, 0x0b6a6, 0x0ad50, 0x055a0, 0x0aba4, 0x0a5b0, 0x052b0, 0x0b273, 0x06930, 0x07337, 0x06aa0, 0x0ad50, 0x14b55, 0x04b60, 0x0a570, 0x054e4,
    0x0d160, 0x0e968, 0x0d520, 0x0daa0, 0x16aa6, 0x056d0, 0x04ae0, 0x0a9d4, 0x0a2d0, 0x0d150, 0x0f252, 0x0d520,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LunarDate {
    pub year: i32,
    /// 1–12.
    pub month: u8,
    pub day: u8,
    pub leap: bool,
}

fn info(y: i32) -> Option<u32> {
    (1900..=2100).contains(&y).then(|| INFO[(y - 1900) as usize])
}
fn leap_month(y: i32) -> u8 {
    info(y).map_or(0, |v| (v & 0xf) as u8)
}
fn leap_days(y: i32) -> u32 {
    match info(y) {
        Some(v) if leap_month(y) > 0 => {
            if v & 0x1_0000 != 0 {
                30
            } else {
                29
            }
        }
        _ => 0,
    }
}
fn month_days(y: i32, m: u8) -> u32 {
    match info(y) {
        Some(v) if (1..=12).contains(&m) => {
            if v & (0x1_0000 >> m) != 0 {
                30
            } else {
                29
            }
        }
        _ => 0,
    }
}
fn year_days(y: i32) -> i64 {
    348 + ((info(y).unwrap_or(0) >> 4) & 0xfff).count_ones() as i64 + leap_days(y) as i64
}

/// The lunar date of a civil date, or `None` outside 1900–2100.
pub fn of(date: Date) -> Option<LunarDate> {
    let start = Date::new(1900, 1, 31);
    if !(1900..=2100).contains(&date.y) || date < start {
        return None;
    }
    let mut offset = date.days() - start.days();
    let mut y = 1900;
    while y <= 2100 {
        let days = year_days(y);
        if offset < days {
            break;
        }
        offset -= days;
        y += 1;
    }
    if y > 2100 {
        return None;
    }
    let leap = leap_month(y);
    for m in 1..=12u8 {
        let days = month_days(y, m);
        if offset < days as i64 {
            return Some(LunarDate { year: y, month: m, day: (offset + 1) as u8, leap: false });
        }
        offset -= days as i64;
        if leap == m {
            let days = leap_days(y);
            if offset < days as i64 {
                return Some(LunarDate { year: y, month: m, day: (offset + 1) as u8, leap: true });
            }
            offset -= days as i64;
        }
    }
    None
}

fn month_name(m: u8, traditional: bool) -> &'static str {
    const SIMPLIFIED: [&str; 12] = ["正月", "二月", "三月", "四月", "五月", "六月", "七月", "八月", "九月", "十月", "冬月", "腊月"];
    const TRADITIONAL: [&str; 12] = ["正月", "二月", "三月", "四月", "五月", "六月", "七月", "八月", "九月", "十月", "冬月", "臘月"];
    let names = if traditional { &TRADITIONAL } else { &SIMPLIFIED };
    names.get(m.saturating_sub(1) as usize).copied().unwrap_or("")
}

fn day_name(d: u8) -> String {
    const DIGITS: [&str; 11] = ["", "一", "二", "三", "四", "五", "六", "七", "八", "九", "十"];
    match d {
        1..=10 => format!("初{}", DIGITS[d as usize]),
        11..=19 => format!("十{}", DIGITS[(d - 10) as usize]),
        20 => "二十".into(),
        21..=29 => format!("廿{}", DIGITS[(d - 20) as usize]),
        30 => "三十".into(),
        _ => String::new(),
    }
}

impl LunarDate {
    /// The month and day the way a Chinese calendar writes them beside the solar date: `冬月二十`.
    pub fn label(&self, traditional: bool) -> String {
        let leap = match (self.leap, traditional) {
            (true, true) => "閏",
            (true, false) => "闰",
            _ => "",
        };
        format!("{leap}{}{}", month_name(self.month, traditional), day_name(self.day))
    }
}

/// The lunar month and day of a civil date, when it is within the table.
pub fn label(date: Date, traditional: bool) -> Option<String> {
    Some(of(date)?.label(traditional))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_reference_day_and_new_years() {
        let d = Date::new(2026, 12, 28);
        assert_eq!(of(d), Some(LunarDate { year: 2026, month: 11, day: 20, leap: false }));
        assert_eq!(label(d, false).as_deref(), Some("冬月二十"));
        assert_eq!(label(d, true).as_deref(), Some("冬月二十"));
        for (y, m, day) in [(2024, 2, 10), (2025, 1, 29), (2026, 2, 17)] {
            let l = of(Date::new(y, m, day)).unwrap();
            assert_eq!((l.year, l.month, l.day, l.leap), (y, 1, 1, false), "{y}");
            assert_eq!(l.label(false), "正月初一");
        }
    }

    #[test]
    fn knows_leap_months_and_the_edges() {
        let leap = of(Date::new(2023, 3, 22)).unwrap();
        assert_eq!((leap.month, leap.day, leap.leap), (2, 1, true));
        assert_eq!(leap.label(false), "闰二月初一");
        assert_eq!(leap.label(true), "閏二月初一");
        assert_eq!(label(Date::new(2025, 7, 25), false).as_deref(), Some("闰六月初一"));
        assert_eq!(label(Date::new(2025, 8, 25), false).as_deref(), Some("七月初三"));
        assert!(of(Date::new(1900, 1, 30)).is_none());
        assert!(of(Date::new(1900, 1, 31)).is_some());
        assert!(of(Date::new(2101, 1, 1)).is_none());
        for y in 1900..=2100 {
            let sum: i64 = (y..=2100).map(year_days).sum();
            assert!(sum > 0);
        }
        // Every lunar year fits inside the solar span the table promises (31 Jan 1900 to 31 Dec 2100).
        let span = Date::new(2100, 12, 31).days() - Date::new(1900, 1, 31).days() + 1;
        let total: i64 = (1900..=2100).map(year_days).sum();
        assert!(total >= span && total - span < 400, "{total} vs {span}");
    }
}
