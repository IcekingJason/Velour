//! The virtual desktops panel: every desktop as a card with its real picture and the apps it holds, the current one
//! marked, plus a card that adds another and buttons for Task View and closing the shown desktop.
use crate::state::*;
use crate::ui::*;
use smooth_core::color::Color;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 16.0;
const HEAD_H: f32 = 28.0;
const HEAD_GAP: f32 = 12.0;
const GAP: f32 = 12.0;
const CARD_W: f32 = 170.0;
const PREVIEW_H: f32 = 96.0;
const LABEL_H: f32 = 20.0;
const META_H: f32 = 18.0;
/// Picture (96) + gap (7) + title (20) + gap (2) + app pictures (18), and 1 px of slack.
const CARD_H: f32 = PREVIEW_H + 7.0 + LABEL_H + 2.0 + META_H + 1.0;
const ROW_GAP: f32 = 12.0;
/// Footer: gap, hairline, padding, buttons.
const FOOT_GAP: f32 = 14.0;
const FOOT_PAD: f32 = 11.0;
const FOOT_H: f32 = 36.0;
const FOOT_TOTAL: f32 = FOOT_GAP + 1.0 + FOOT_PAD + FOOT_H;
/// Tall enough for three rows of cards (at most six visible), then the cards scroll.
const MAX_H: f32 = 600.0;
/// Room inside the scrolled layer for the accent ring that sits 2 px outside the preview and for anti-aliasing.
const BLEED: f32 = 4.0;
const MAX_COLS: usize = 5;

fn panel_w(cols: usize) -> f32 {
    PAD * 2.0 + 2.0 * BLEED + cols as f32 * CARD_W + (cols as f32 - 1.0) * GAP
}

fn rows(total: usize, cols: usize) -> usize {
    total.div_ceil(cols.max(1)).max(1)
}

fn grid_h(rows: usize) -> f32 {
    2.0 * BLEED + rows as f32 * CARD_H + (rows as f32 - 1.0) * ROW_GAP
}

/// Pick the column count that makes the whole panel closest to a square: width and natural height both count,
/// within the screen's width and the number of cards there are (desktops plus the new-desktop card).
fn cols_for(st: &State, ctx: Ctx) -> usize {
    let total = st.desks.all.len() + 1;
    let max_w = (ctx.w - 24.0).max(panel_w(1));
    let mut best = 1;
    let mut best_ratio = f32::MAX;
    for c in 1..=total.min(MAX_COLS) {
        let w = panel_w(c);
        if w > max_w + 0.01 {
            continue;
        }
        let r = rows(total, c);
        let h = PAD * 2.0 + HEAD_H + HEAD_GAP + grid_h(r) + FOOT_TOTAL;
        let ratio = (w / h).max(h / w);
        if ratio < best_ratio - 0.001 {
            best = c;
            best_ratio = ratio;
        }
    }
    best
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let total = st.desks.all.len() + 1;
    let cols = cols_for(st, ctx);
    let r = rows(total, cols);
    let want = PAD * 2.0 + HEAD_H + HEAD_GAP + grid_h(r) + FOOT_TOTAL;
    (panel_w(cols), ctx.fit(want.min(MAX_H), 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let n = st.desks.all.len();
    let shown = st.desks.shown.min(n.saturating_sub(1));

    let head = a.cut_top(HEAD_H);
    ui.text(tr("Virtual desktops"), rect(head.x + 2.0, head.y, head.w - 64.0, head.h), 15.0, 600, c.text);
    if n > 1 {
        let count = format!("{} / {}", shown + 1, n);
        ui.right(&count, rect(head.x, head.y, head.w - 2.0, head.h), 12.5, 500, c.faint);
    }
    a.cut_top(HEAD_GAP);

    // The footer stays put; only the cards between header and footer scroll.
    let mut foot = a.cut_bottom(FOOT_TOTAL);
    foot.cut_top(FOOT_GAP);
    ui.p.fill(rect(foot.x, foot.y, foot.w, 1.0), 0.0, c.line);
    foot.cut_top(1.0 + FOOT_PAD);
    foot = foot.cut_top(FOOT_H);

    let task = tr("Task View");
    let task_w = (ui.p.measure(task, 13.0, 600) + 40.0).min(150.0);
    let task_r = foot.cut_left(task_w).center(task_w, FOOT_H);
    ui.button(task_r, Some(g::TASK_VIEW), task, Kind::Normal, Act::TaskView).tip = Some(task.into());

    let close = tr("Close current desktop");
    let close_w = (ui.p.measure(close, 13.0, 600) + 36.0).min((foot.w - 4.0).max(1.0));
    let close_r = foot.cut_right(close_w);
    if n > 1 {
        ui.button(close_r, Some(g::CLOSE), close, Kind::Quiet, Act::DeskClose).tip = Some(close.into());
    } else {
        // The last desktop stays; the button is there but plainly out of reach.
        let mut row = close_r;
        row.cut_left(8.0);
        ui.p.icon(g::CLOSE, row.cut_left(14.0), 13.0, c.faint);
        row.cut_left(6.0);
        ui.right(close, row, 12.5, 500, c.faint);
    }

    let cols = cols_for(st, ui.ctx);
    ui.out.body = Some((a, grid_h(rows(n + 1, cols))));
}

pub fn body(ui: &mut Ui) {
    let st = ui.st;
    let a = ui.p.area();
    let n = st.desks.all.len();
    let cols = cols_for(st, ui.ctx).max(1);
    for i in 0..=n {
        let col = i % cols;
        let row = i / cols;
        // The bleed keeps the outward accent ring and the rounded corners inside the scrolled layer.
        let r = rect(a.x + BLEED + col as f32 * (CARD_W + GAP), a.y + BLEED + row as f32 * (CARD_H + ROW_GAP), CARD_W, CARD_H);
        if i == n {
            new_card(ui, r);
        } else {
            desk_card(ui, r, i);
        }
    }
}

/// The rounded rectangle in which a desktop's picture sits: its real wallpaper once loaded, the current screen's
/// picture in the meantime, and the plain track only where neither is there yet. No colour gradients stand in for it.
fn picture(ui: &Ui, r: Rect, id: &str) {
    if let Some(wall) = ui.st.desk_walls.get(id) {
        ui.p.image(wall, r, 10.0, 1.0);
    } else if let Some(now) = ui.st.desktops.get(&ui.ctx.monitor).or_else(|| ui.st.desktops.values().next()) {
        ui.p.image(now, r, 10.0, 1.0);
    } else {
        ui.p.fill(r, 10.0, ui.c.track);
    }
}

fn desk_card(ui: &mut Ui, r: Rect, n: usize) {
    let (st, c) = (ui.st, ui.c);
    let d = &st.desks.all[n];
    let on = n == st.desks.shown;
    let pr = rect(r.x, r.y, CARD_W, PREVIEW_H);
    picture(ui, pr, &d.id);

    if on {
        // A two-pixel accent ring a little outside the picture marks the desktop that is showing.
        ui.p.stroke(pr.inset(-2.0, -2.0), 12.0, 2.0, c.accent);
    } else {
        ui.p.stroke(pr, 10.0, 1.0, c.line);
    }

    // The number stays even when the desktop has a name of its own.
    let num = (n + 1).to_string();
    let bw = (ui.p.measure(&num, 11.0, 600) + 12.0).max(20.0);
    let badge = rect(pr.x + 7.0, pr.y + 7.0, bw, 20.0);
    ui.p.fill(badge, 7.0, Color::BLACK.alpha(0.52));
    ui.center(&num, badge, 11.0, 600, Color::WHITE);
    if on {
        let tick = rect(pr.right() - 7.0 - 20.0, pr.y + 7.0, 20.0, 20.0);
        ui.p.circle(tick.cx(), tick.cy(), 10.0, c.accent);
        ui.p.icon(g::CHECK, tick, 10.5, c.on_accent);
    }

    // Title and, on the desktop that is showing, the quiet word that says so as well.
    let title = if d.name.is_empty() { tr("Desktop {}").replace("{}", &(n + 1).to_string()) } else { d.name.clone() };
    let top = pr.bottom() + 7.0;
    let label = rect(r.x + 1.0, top, CARD_W - 2.0, LABEL_H);
    let here = tr("Current");
    let here_w = if on { ui.p.measure(here, 11.5, 600) + 6.0 } else { 0.0 };
    ui.text(&title, rect(label.x, label.y, (label.w - here_w).max(1.0), label.h), 13.5, 600, c.text);
    if on {
        ui.right(here, label, 11.5, 600, c.accent);
    }

    // The distinct apps of the desktop, at most four, and how many windows are left over.
    let meta = rect(r.x + 1.0, top + LABEL_H + 2.0, CARD_W - 2.0, META_H);
    if let Some(apps) = st.desk_apps.get(&d.id) {
        let mut x = meta.x;
        for id in apps.icons.iter().take(4) {
            ui.picture(&IconRef::App(id.clone()), rect(x, meta.y + 1.0, 16.0, 16.0));
            x += 20.0;
        }
        let more = apps.windows.saturating_sub(apps.icons.len().min(4) as u32);
        if more > 0 {
            let more = format!("+{more}");
            let w = ui.p.measure(&more, 11.5, 500) + 2.0;
            ui.text(&more, rect(x + 2.0, meta.y, w + 2.0, meta.h), 11.5, 500, c.dim);
        } else if apps.windows == 0 {
            ui.text(tr("No windows"), meta, 11.5, 400, c.faint);
        }
    }

    let label = if on { format!("{} · {}", super::bar::desk_name(st, n), here) } else { super::bar::desk_name(st, n) };
    let s = ui.spot(r, &label, 12.0, Act::DeskSwitch(n));
    s.role = Role::Radio(on);
}

/// Dash marks along the straight parts of a rounded outline, at least by 20 px.
fn dashed(p: &smooth_compose::Painter, r: Rect, radius: f32, col: Color) {
    let (dash, step, half) = (4.0, 8.0, 0.5);
    let mut x = r.x + radius;
    while x + dash <= r.right() - radius + 0.01 {
        p.line(x, r.y + half, x + dash, r.y + half, 1.0, col);
        p.line(x, r.bottom() - half, x + dash, r.bottom() - half, 1.0, col);
        x += step;
    }
    let mut y = r.y + radius;
    while y + dash <= r.bottom() - radius + 0.01 {
        p.line(r.x + half, y, r.x + half, y + dash, 1.0, col);
        p.line(r.right() - half, y, r.right() - half, y + dash, 1.0, col);
        y += step;
    }
}

fn new_card(ui: &mut Ui, r: Rect) {
    let c = ui.c;
    let pr = rect(r.x, r.y, CARD_W, PREVIEW_H);
    let wash = if c.dark { Color::WHITE.alpha(0.035) } else { Color::BLACK.alpha(0.025) };
    ui.plate(pr, 10.0, wash);
    dashed(ui.p, pr, 10.0, c.line);
    let (cx, cy) = (pr.cx(), pr.cy());
    ui.p.circle(cx, cy, 16.0, c.accent.alpha(0.16));
    ui.p.stroke(rect(cx - 16.0, cy - 16.0, 32.0, 32.0), 16.0, 1.0, c.accent.alpha(0.28));
    ui.p.icon(g::ADD, rect(cx - 8.0, cy - 8.0, 16.0, 16.0), 16.0, c.accent);

    let top = pr.bottom() + 7.0;
    ui.text(tr("New desktop"), rect(r.x + 1.0, top, CARD_W - 2.0, LABEL_H), 13.5, 600, c.text);
    ui.text("Win + Ctrl + D", rect(r.x + 1.0, top + LABEL_H + 2.0, CARD_W - 2.0, META_H), 11.5, 500, c.faint);

    ui.spot(r, tr("New desktop"), 12.0, Act::DeskAdd);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_balances_columns_and_keeps_card_edges_inside_the_scroller() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let ctx = Ctx { apps: 0, monitor: 1, w: 1920.0, h: 1080.0, keyboard: None };
        let mut st = State::new(Default::default(), look);
        let desk = |n: usize| (0..n).map(|i| smooth_platform::desks::Desk { id: i.to_string(), ..Default::default() }).collect::<Vec<_>>();
        st.desks.all = desk(1);
        assert_eq!(cols_for(&st, ctx), 2, "one desktop and the new card make a wide pair");
        st.desks.all = desk(2);
        assert_eq!(cols_for(&st, ctx), 2);
        st.desks.all = desk(4);
        assert_eq!(cols_for(&st, ctx), 3, "five cards prefer a near-square three-column grid");
        st.desks.all = desk(6);
        assert_eq!(cols_for(&st, ctx), 3);
        st.desks.all = desk(15);
        assert_eq!(cols_for(&st, ctx), 4);
        st.desks.all = desk(4);
        let total = st.desks.all.len() + 1;
        let cols = cols_for(&st, ctx);
        let r = rows(total, cols);
        let (w, h) = size(&st, ctx);
        assert_eq!(w, panel_w(cols));
        assert_eq!(h, PAD * 2.0 + HEAD_H + HEAD_GAP + grid_h(r) + FOOT_TOTAL);
        assert!(h <= MAX_H);
        // The scrolled layer is wider than the cards by the bleed on both sides, enough for a 2 px ring.
        let cards = cols as f32 * CARD_W + (cols as f32 - 1.0) * GAP;
        assert!(w - 2.0 * PAD - cards >= 2.0 * BLEED);
        st.desks.all = desk(30);
        assert_eq!(size(&st, ctx).1, MAX_H, "many desktops scroll under the header");
        let low = Ctx { h: 300.0, ..ctx };
        assert!((size(&st, low).1 - (300.0 - 24.0)).abs() < 0.01, "a low screen or the touch keyboard caps the panel");
    }
}
