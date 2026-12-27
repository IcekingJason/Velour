//! Apps in the background (notification area icons) in a small panel of their own. It is anchored to its button
//! on the bar and never joins the centred floating panels of quick settings.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;

const W: f32 = 288.0;
const PAD: f32 = 14.0;
const HEAD: f32 = 30.0;
const COLS: usize = 6;
const CELL: f32 = 42.0;

fn icons(st: &State) -> Vec<usize> {
    st.tray.iter().enumerate().filter(|(_, i)| i.available()).map(|(i, _)| i).collect()
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let rows = icons(st).len().div_ceil(COLS).max(1) as f32;
    (W, ctx.fit(PAD * 2.0 + HEAD + 4.0 + rows * CELL, 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let pin = tr("Pin icons");
    let bw = (ui.p.measure(pin, 13.0, 600) + 40.0).min(126.0);
    let mut head = a.cut_top(HEAD);
    let label = tr("In the background");
    ui.text(label, head.cut_left((head.w - bw - 6.0).max(0.0)), 13.0, 600, c.dim);
    ui.button(head.cut_right(bw), Some(g::PIN), pin, Kind::Quiet, Act::Open(What::Quick(Quick::Tray)));
    a.cut_top(4.0);
    let list = icons(st);
    if list.is_empty() {
        ui.center(tr("No tray icons"), a, 12.5, 400, c.dim);
        return;
    }
    let total = list.len().div_ceil(COLS) as f32 * CELL;
    ui.out.body = Some((a, total));
}

pub fn body(ui: &mut Ui) {
    let st = ui.st;
    let list = icons(st);
    let mut a = ui.p.area();
    for row in list.chunks(COLS) {
        let cells = a.cut_top(CELL).columns(COLS, 0.0);
        for (&i, r) in row.iter().zip(cells) {
            super::quick::tray_icon(ui, i, r.center(40.0, 40.0));
        }
    }
}

/// The panel's own size leaves room for a small grid and stays a small popover beside its button, never a centred
/// sheet; `rect` is only used for tests of the cell geometry.
#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::{rect, Rect};

    #[test]
    fn the_background_panel_stays_small_and_grows_by_rows_only() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0, keyboard: None };
        let empty = size(&st, ctx);
        assert_eq!(empty.0, W);
        let expected = |n: usize| PAD * 2.0 + HEAD + 4.0 + n.max(1).div_ceil(COLS) as f32 * CELL;
        assert_eq!(empty.1, expected(0));
        let mut icon = smooth_platform::tray::Icon::default();
        icon.image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.tray.push(icon.clone());
        let one = size(&st, ctx);
        assert_eq!(one.1, expected(1), "one icon takes one small row");
        assert!(one.1 <= 140.0);
        for i in 0..5 {
            let mut more = icon.clone();
            more.pin_key = format!("app:bg:{i}");
            st.tray.push(more);
        }
        // Seven icons: the sixth starts the second row.
        let mut seventh = icon.clone();
        seventh.pin_key = "app:bg:6".into();
        st.tray.push(seventh);
        assert_eq!(size(&st, ctx).1, expected(7));
        assert_eq!(size(&st, ctx).1 - one.1, CELL);
        let tiny = Ctx { h: 120.0, ..ctx };
        assert!((size(&st, tiny).1 - (120.0 - 24.0)).abs() < 0.01);
        // The cell geometry is six small cells across the 260 px interior.
        let cells: Vec<Rect> = rect(0.0, 0.0, W - 2.0 * PAD, CELL).columns(COLS, 0.0).into_iter().collect();
        assert_eq!(cells.len(), 6);
        assert!((cells[0].w - (W - 2.0 * PAD) / 6.0).abs() < 0.01);
    }
}
