//! Apps in the background (notification area icons) in a small panel of their own. It is anchored to its button
//! on the bar and never joins the centred floating panels of quick settings. Its *Pin icons* button opens a second
//! page of the same panel listing which icons stay on the bar, so the main grid stays compact.
use super::bar::{load_color, load_track, percent};
use super::quick::{toggle_hidden, toggle_pin, tray_icon, tray_label};
use crate::state::*;
use crate::ui::*;
use smooth_core::config::Island;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const W: f32 = 288.0;
const PAD: f32 = 14.0;
const HEAD: f32 = 30.0;
const COLS: usize = 6;
const CELL: f32 = 42.0;
/// The second page ("Show on the bar"): header (back arrow, title) and one row per icon.
const PINS_HEAD: f32 = 48.0;
const PIN_ROW: f32 = 46.0;
const MAX_H: f32 = 500.0;
/// The four device rings at the foot: separator, ring with its value inside, and the name under it.
const FOOT: f32 = 68.0;

fn icons(st: &State) -> Vec<usize> {
    st.tray.iter().enumerate().filter(|(_, i)| i.available()).map(|(i, _)| i).collect()
}
fn grid_height(n: usize) -> f32 {
    n.max(1).div_ceil(COLS) as f32 * CELL
}
fn pins_height(n: usize) -> f32 {
    n.max(1) as f32 * PIN_ROW
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let n = icons(st).len();
    let want = if st.tray_pins_open { PAD * 2.0 + PINS_HEAD + pins_height(n) } else { PAD * 2.0 + HEAD + 4.0 + grid_height(n) + FOOT };
    (W, ctx.fit(want.min(MAX_H), 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let list = icons(st);
    if st.tray_pins_open {
        let mut a = ui.p.area().inset(PAD, PAD);
        let mut h = a.cut_top(36.0);
        a.cut_top(12.0);
        ui.icon_button(h.cut_left(34.0).center(32.0, 32.0), g::BACK, tr("Back"), Act::BackgroundPins(false));
        h.cut_left(8.0);
        ui.text(tr("Show on the bar"), h, 15.0, 600, c.text);
        if list.is_empty() {
            ui.center(tr("No tray icons"), a, 13.0, 400, c.dim);
        } else {
            ui.out.body = Some((a, list.len() as f32 * PIN_ROW));
        }
        return;
    }
    let mut a = ui.p.area().inset(PAD, PAD);
    let pin = tr("Pin icons");
    let bw = (ui.p.measure(pin, 13.0, 600) + 40.0).min(126.0);
    let head = a.cut_top(HEAD);
    let task = rect(head.right() - 30.0, head.y + 1.0, 30.0, 28.0);
    ui.icon_button(task, g::SPEED, tr("Task Manager"), Act::Url(smooth_platform::util::system("taskmgr.exe")));
    let right = rect(task.x - bw - 2.0, head.y - 3.0, bw, head.h + 6.0);
    let label_w = (right.x - head.x - 6.0).max(0.0);
    ui.text(tr("Tray icons"), rect(head.x, head.y, label_w, head.h), 13.0, 600, c.dim);
    ui.button(right, Some(g::PIN), pin, Kind::Quiet, Act::BackgroundPins(true));
    a.cut_top(4.0);
    let foot = a.cut_bottom(FOOT);
    if list.is_empty() {
        ui.center(tr("No tray icons"), a, 12.5, 400, c.dim);
    } else {
        ui.out.body = Some((a, grid_height(list.len())));
    }
    rings(ui, foot);
}

/// CPU, GPU, memory and the C: drive as four small rings, at a glance. Each opens its performance module.
fn rings(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.p.fill(rect(r.x, r.y, r.w, 1.0), 0.0, c.line);
    let (mem, disk) = {
        let s = &st.stats;
        let mem = if s.mem_total > 0 { s.mem_used as f32 / s.mem_total as f32 } else { 0.0 };
        let d = s.disks.iter().find(|d| d.letter == 'C').or_else(|| s.disks.first());
        let disk = d.map_or(0.0, |d| if d.total > 0 { 1.0 - d.free as f32 / d.total as f32 } else { 0.0 });
        (mem, disk)
    };
    let items = [
        (tr("Processor"), "CPU", st.stats.cpu, Island::Cpu),
        (tr("Graphics card"), "GPU", st.stats.gpu, Island::Gpu),
        (tr("Memory"), "RAM", mem, Island::Memory),
        (tr("Disks"), "C:", disk, Island::Disk),
    ];
    for ((name, label, v, island), cell) in items.into_iter().zip(r.inset(0.0, 8.0).columns(4, 0.0)) {
        let v = v.clamp(0.0, 1.0);
        let ring = rect(cell.cx() - 17.0, cell.y, 34.0, 34.0);
        ui.p.ring(ring.cx(), ring.cy(), 15.2, 3.0, v, load_color(&c, v), load_track(&c, v));
        ui.center(&percent(v), ring, 9.0, 600, c.text);
        ui.center(label, rect(cell.x, ring.bottom() + 2.0, cell.w, 14.0), 10.5, 600, c.dim);
        let s = ui.spot(cell, name, 9.0, Act::Module(island));
        s.detail = percent(v);
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let list = icons(st);
    let a = ui.p.area();
    if st.tray_pins_open {
        for (n, i) in list.into_iter().enumerate() {
            let r = rect(a.x, a.y + n as f32 * PIN_ROW, a.w, PIN_ROW).inset(0.0, 2.0);
            let key = st.tray[i].pin_key.clone();
            let label = tray_label(st, i);
            let on = st.cfg.bar.tray_pins.contains(&key);
            let hidden = st.cfg.bar.tray_hidden.contains(&key);
            ui.p.fill(r, 13.0, c.card);
            let mut row = r.inset(12.0, 0.0);
            if hidden {
                let label = tr("Show again");
                let w = ui.p.measure(label, 13.0, 600) + 24.0;
                ui.button(row.cut_right(w).center(w, 28.0), None, label, Kind::Normal, toggle_hidden(key.clone()));
                row.cut_right(8.0);
            } else {
                ui.toggle(r, 12.0, 13.0, on, &label, toggle_pin(key.clone()));
                row.cut_right(50.0);
                ui.icon_button(row.cut_right(28.0).center(28.0, 28.0), g::HIDE, tr("Hide this icon"), toggle_hidden(key)).tip = Some(tr("Hide this icon").into());
                row.cut_right(6.0);
            }
            ui.picture(&IconRef::File(format!("tray:{i}")), row.cut_left(22.0).center(16.0, 16.0));
            row.cut_left(10.0);
            ui.text(&label, row, 13.0, 500, if hidden { c.dim } else { c.text });
        }
        return;
    }
    for (row_i, row) in list.chunks(COLS).enumerate() {
        let cells = rect(a.x, a.y + row_i as f32 * CELL, a.w, CELL).columns(COLS, 0.0);
        for (&i, r) in row.iter().zip(cells) {
            tray_icon(ui, i, r.center(40.0, 40.0));
        }
    }
}

/// The panel's own size leaves room for a small grid, the second pin-list page and the device rings, and stays a
/// small popover beside its button, never a centred sheet; `rect` is only used for tests of the cell geometry.
#[cfg(test)]
mod tests {
    use super::*;

    fn tray_icons(st: &mut State, n: usize) {
        let mut icon = smooth_platform::tray::Icon::default();
        icon.image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        for i in 0..n {
            let mut more = icon.clone();
            more.pin_key = format!("app:bg:{i}");
            st.tray.push(more);
        }
    }

    #[test]
    fn the_background_panel_stays_small_and_opens_pins_on_a_second_page() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0, keyboard: None };
        let empty = size(&st, ctx);
        assert_eq!(empty.0, W);
        let grid = |n: usize| PAD * 2.0 + HEAD + 4.0 + n.max(1).div_ceil(COLS) as f32 * CELL + FOOT;
        assert_eq!(empty.1, grid(0));
        tray_icons(&mut st, 1);
        let one = size(&st, ctx);
        assert_eq!(one.1, grid(1), "one icon takes one small row, not a pin list");
        assert!(one.1 <= 180.0);
        tray_icons(&mut st, 20);
        assert_eq!(size(&st, ctx).1, grid(21), "seven or more icons add grid rows only");
        // The pin list is a second page of the same panel, capped and scrolling for many icons.
        st.tray_pins_open = true;
        assert_eq!(size(&st, ctx).1, MAX_H);
        st.tray.truncate(6);
        assert_eq!(size(&st, ctx).1, PAD * 2.0 + PINS_HEAD + 6.0 * PIN_ROW);
        let tiny = Ctx { h: 120.0, ..ctx };
        assert!((size(&st, tiny).1 - (120.0 - 24.0)).abs() < 0.01);
        // The cell geometry is six small cells across the 260 px interior.
        let cells: Vec<Rect> = rect(0.0, 0.0, W - 2.0 * PAD, CELL).columns(COLS, 0.0).into_iter().collect();
        assert_eq!(cells.len(), 6);
        assert!((cells[0].w - (W - 2.0 * PAD) / 6.0).abs() < 0.01);
    }

    #[test]
    fn rings_open_their_module_and_the_panel_has_task_manager() {
        use crate::ui::tests::Easel;
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.stats = smooth_platform::stats::Stats { cpu: 0.25, gpu: 0.4, mem_used: 4, mem_total: 16, ..Default::default() };
        let easel = Easel::new();
        let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0, keyboard: None };
        let (w, h) = size(&st, ctx);
        let out = easel.draw(&st, ctx, (w, h), |ui| draw(ui));
        for island in [Island::Cpu, Island::Gpu, Island::Memory, Island::Disk] {
            assert!(out.spots.iter().any(|s| matches!(&s.act, Act::Module(i) if *i == island)), "{island:?}");
        }
        assert!(out.spots.iter().any(|s| matches!(&s.act, Act::Url(u) if u.ends_with("taskmgr.exe"))), "Task Manager button");
    }
}
