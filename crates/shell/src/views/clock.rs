//! The standalone date and time panel: an analog clock beside the month calendar, with the day's agenda.
use crate::state::*;
use crate::ui::*;
use smooth_core::date::{clock, minutes, Date};
use smooth_core::i18n::{tr, weekday_short};
use smooth_core::{rect, Rect};

const W: f32 = 440.0;
const PAD: f32 = 18.0;
const HEAD_H: f32 = 28.0;
const LEFT: f32 = 160.0;
const GAP: f32 = 12.0;
const WEEKDAY_H: f32 = 22.0;
const ROW_H: f32 = 30.0;
/// Keep the clock and the month grid the same height when a month needs only four rows.
const MAIN_MIN: f32 = 174.0;
const EVENT_H: f32 = 38.0;
const EMPTY_H: f32 = 34.0;
const FIELD_H: f32 = 38.0;
const AGENDA_TOP: f32 = 12.0;
const AGENDA_HEAD: f32 = 22.0;

fn weeks(st: &State) -> usize {
    let (first, len) = st.month_of(st.day);
    let start = first.week_start(st.first_day());
    ((first.days() - start.days() + len) as usize).div_ceil(7)
}
fn main_height(st: &State) -> f32 {
    (WEEKDAY_H + weeks(st) as f32 * ROW_H).max(MAIN_MIN)
}
fn list_height(st: &State) -> f32 {
    let n = st.agenda(st.day).len();
    if n == 0 {
        EMPTY_H
    } else {
        n.min(4) as f32 * EVENT_H
    }
}
fn agenda_height(st: &State) -> f32 {
    AGENDA_TOP + AGENDA_HEAD + list_height(st) + 8.0 + FIELD_H
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let want = PAD * 2.0 + HEAD_H + 8.0 + main_height(st) + agenda_height(st);
    (W, ctx.fit(want, 24.0))
}

/// The month grid's first day: the first of the shown month.
fn first_day(st: &State) -> Date {
    st.month_of(st.day).0.week_start(st.first_day())
}

/// An analog clock face like the reference: a ring, minute and hour ticks, numbers 1–12, and hour,
/// minute and second hands. The hands are drawn from `st.now`; the panel ticks every second.
fn analog_clock(ui: &Ui, area: Rect) {
    let (st, c) = (ui.st, ui.c);
    let r = (area.w.min(area.h) / 2.0 - 7.0).min(76.0);
    let (cx, cy) = (area.cx(), area.cy());
    for i in 0..60 {
        let ang = i as f32 / 60.0 * std::f32::consts::TAU;
        let (sin, cos) = ang.sin_cos();
        let major = i % 5 == 0;
        let (inner, width, col) = if major { (r - 8.5, 1.7, c.text.alpha(0.92)) } else { (r - 4.5, 0.9, c.dim.alpha(0.55)) };
        ui.p.line(cx + sin * inner, cy - cos * inner, cx + sin * (r - 2.2), cy - cos * (r - 2.2), width, col);
    }

    let nr = r - 23.0;
    for h in 1..=12u8 {
        let ang = h as f32 / 12.0 * std::f32::consts::TAU;
        let (sin, cos) = ang.sin_cos();
        let (x, y) = (cx + sin * nr, cy - cos * nr);
        ui.center(&h.to_string(), rect(x - 15.0, y - 10.0, 30.0, 20.0), 15.5, 600, c.text);
    }

    let secs = st.now.rem_euclid(86400) as f32;
    let (h, m, s) = (secs / 43200.0, secs / 3600.0, secs / 60.0);
    let hand = |ang: f32, from: f32, to: f32, width: f32, col| {
        let (sin, cos) = ang.sin_cos();
        ui.p.line(cx - sin * from, cy + cos * from, cx + sin * to, cy - cos * to, width, col);
    };
    hand(h.rem_euclid(1.0) * std::f32::consts::TAU, 4.5, 33.0, 4.2, c.text);
    hand(m.rem_euclid(1.0) * std::f32::consts::TAU, 6.5, 49.0, 2.8, c.text);
    hand(s.rem_euclid(1.0) * std::f32::consts::TAU, 11.0, 56.0, 1.5, c.accent);
    ui.p.circle(cx, cy, 4.2, c.text);
    ui.p.circle(cx, cy, 2.0, c.accent);
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let today = st.today();
    let mut a = ui.p.area().inset(PAD, PAD);

    // Time, month navigation and a way back to today.
    let mut head = a.cut_top(HEAD_H);
    a.cut_top(8.0);
    let clock_text = st.clock(minutes(st.now));
    let cw = ui.p.measure(&clock_text, 20.0, 600) + 4.0;
    ui.text(&clock_text, head.cut_left(cw), 20.0, 600, c.text);

    let step = |n: i64| Act::Day(st.day.add_months(n as i32));
    ui.icon_button(head.cut_right(28.0).center(28.0, 28.0), g::RIGHT, tr("Later"), step(1));
    let month_text = st.month_year(Date::new(st.day.y, st.day.m, 1));
    let mw = ui.p.measure(&month_text, 13.0, 600) + 20.0;
    let title = head.cut_right(mw);
    ui.center(&month_text, title, 13.0, 600, c.text);
    ui.icon_button(head.cut_right(28.0).center(28.0, 28.0), g::LEFT, tr("Earlier"), step(-1));
    if st.day != today {
        ui.button(head.cut_right(62.0).inset(0.0, 2.0), None, tr("Today"), Kind::Normal, Act::Day(today));
    }

    // Left: the analog clock, directly on the glass without a frame. Right: the month (or week) grid.
    let main_h = main_height(st);
    let main = a.cut_top(main_h);
    let clock_area = rect(main.x, main.y, LEFT, main_h);
    analog_clock(ui, clock_area);
    let mut grid = rect(main.x + LEFT + GAP, main.y, main.w - LEFT - GAP, main_h);

    let first = first_day(st);
    let names = grid.cut_top(WEEKDAY_H).columns(7, 2.0);
    for (i, r) in names.into_iter().enumerate() {
        ui.center(weekday_short(first.add(i as i64).weekday()).trim_end_matches('.'), r, 11.5, 500, c.dim);
    }
    for week in 0..weeks(st) {
        let row = grid.cut_top(ROW_H);
        for (i, cell) in row.columns(7, 2.0).into_iter().enumerate() {
            let d = first.add((week * 7 + i) as i64);
            if d.m != st.day.m {
                continue;
            }
            let on = d == st.day;
            let is_today = d == today;
            let q = cell.center(28.0, 28.0);
            if on {
                ui.p.circle(q.cx(), q.cy(), 14.0, c.accent);
            } else if is_today {
                ui.p.stroke(q, 14.0, 1.4, c.accent);
            }
            let col = if on {
                c.on_accent
            } else if d.m != st.day.m {
                c.faint
            } else if is_today {
                c.accent
            } else {
                c.text
            };
            let mut number = rect(q.x, q.y - 1.5, q.w, q.h - 2.0);
            let second = st.second(d);
            if second.is_some() {
                number.y -= 4.0;
                number.h -= 2.0;
            }
            ui.center(&st.day_number(d), number, 13.5, if on || is_today { 600 } else { 500 }, col);
            if let Some(o) = &second {
                ui.center(&o.number, rect(cell.x, q.y + 14.0, cell.w, 12.0), 9.0, 400, if on { c.on_accent } else { c.dim });
            }
            let count = st.agenda(d).len().min(3) as f32;
            for k in 0..count as usize {
                ui.p.circle(q.cx() + (k as f32 - (count - 1.0) / 2.0) * 5.0, q.bottom() - 5.0, 1.5, if on { c.on_accent.alpha(0.85) } else { c.accent });
            }
            let label = st.date_pattern(d).unwrap_or_else(|| st.long_date(d));
            let spot = ui.spot(cell, &label, 14.0, Act::Day(d));
            spot.role = Role::Radio(on);
            if let Some(o) = second {
                spot.detail = o.full.clone();
            }
        }
    }

    // Below: the chosen day's events and a line to add one.
    a.cut_top(AGENDA_TOP);
    let list = st.agenda(st.day);
    let mut title = st.date_pattern(st.day).unwrap_or_else(|| st.long_date(st.day));
    if let Some(o) = st.second(st.day) {
        title += &format!(" · {}", o.full);
    }
    ui.text(&title, a.cut_top(AGENDA_HEAD), 13.0, 600, c.text);
    if list.is_empty() {
        ui.text(tr("Nothing planned"), a.cut_top(EMPTY_H).inset(2.0, 0.0), 12.5, 400, c.dim);
    }
    for (i, (start, end, title, place, own, _link)) in list.iter().take(4).enumerate() {
        let mut r = a.cut_top(EVENT_H).inset(0.0, 2.0);
        ui.p.fill(r, 11.0, c.card);
        let all_day = end - start >= 86400 || minutes(*start) == 0 && (own.is_some() || end > start && minutes(*end) == 0);
        let past = if all_day { st.day < today } else { *end.max(start) < st.now };
        ui.p.fill(rect(r.x + 7.0, r.y + 8.0, 3.0, r.h - 16.0), 1.5, if past { c.faint } else { c.accent });
        r.cut_left(18.0);
        let when = if all_day { tr("All day").to_string() } else { clock(minutes(*start), st.h24()) };
        ui.text(&when, r.cut_left(62.0), 12.5, 600, c.dim);
        if let Some(k) = own {
            ui.icon_button(r.cut_right(32.0).center(26.0, 26.0), g::CLOSE, tr("Delete"), Act::EventDelete(*k));
        }
        if i == 3 && list.len() > 4 {
            ui.right(&format!("+{}", list.len() - 4), r.cut_right(34.0).inset(6.0, 0.0), 12.0, 600, c.dim);
        }
        let w = ui.p.measure(title, 13.0, 400).min(r.w);
        ui.text(title, r, 13.0, 400, if past { c.dim } else { c.text });
        if !place.is_empty() && r.w - w > 60.0 {
            ui.text(place, rect(r.x + w + 10.0, r.y, r.w - w - 18.0, r.h), 12.0, 400, c.faint);
        }
    }
    a.cut_top(8.0);
    let hint = if st.day == today { tr("Add to today: lunch 13:00") } else { tr("Add to this day: lunch 13:00") };
    ui.field(a.cut_top(FIELD_H), Field::Agenda, hint, Some(g::ADD), 13.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_platform::util::SystemLook;

    fn state(day: Date) -> State {
        let look = SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.now = day.at(15 * 60);
        st.day = day;
        st
    }
    fn ctx() -> Ctx {
        Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0, keyboard: None }
    }

    #[test]
    fn a_month_view_has_four_to_six_rows() {
        let mut st = state(Date::new(2026, 12, 28));
        use smooth_core::config::Week;
        st.cfg.general.week = Week::Sunday;
        assert_eq!((weeks(&st), first_day(&st)), (5, Date::new(2026, 11, 29)));
        st.day = Date::new(2026, 2, 1);
        st.cfg.general.week = Week::Monday;
        assert_eq!(weeks(&st), 5, "February 2026 starts on Sunday and has 28 days under Monday first");
        let mut st = state(Date::new(2026, 6, 1));
        st.cfg.general.week = Week::Monday;
        assert_eq!(weeks(&st), 5, "June 2026 begins on Monday");
        let mut st = state(Date::new(2026, 8, 1));
        st.cfg.general.week = Week::Monday;
        assert_eq!(weeks(&st), 6, "August 2026 begins on Saturday");
        // The standalone panel always shows the whole month, whatever Home's small calendar was showing.
        st.month = false;
        assert_eq!((weeks(&st), first_day(&st)), (6, Date::new(2026, 7, 27)));
    }

    #[test]
    fn the_panel_grows_with_events_and_stays_within_the_screen() {
        let mut st = state(Date::new(2026, 12, 28));
        st.month = true;
        let empty = size(&st, ctx());
        st.own.push(smooth_core::store::OwnEvent { title: "Call".into(), start: st.day.at(600) });
        let one = size(&st, ctx());
        assert_eq!(one.0, W);
        assert_eq!(one.1, empty.1 + EVENT_H - EMPTY_H);
        for i in 0..6 {
            st.own.push(smooth_core::store::OwnEvent { title: format!("Event {i}"), start: st.day.at(700 + i) });
        }
        let many = size(&st, ctx());
        assert_eq!(many.1, one.1 + 3.0 * EVENT_H, "only four rows are listed");
        let mut small = ctx();
        small.h = 300.0;
        assert!(size(&st, small).1 <= 276.0);
    }
}
