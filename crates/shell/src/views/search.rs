//! Search on its own: the box, the list of results and the card next to them.
//!
//! It opens from the search box on the bar, from Win+S, from the box at the top of Start, or by typing anything
//! while Start is open. Everything in `crate::search` decides what goes in the list; this file only paints it.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 18.0;
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;
/// Title, the examples and their hint, before anything is typed.
const EMPTY_H: f32 = 272.0;

fn query(st: &State) -> &str {
    st.draft(Field::Search).trim()
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let w = 800.0f32.min(ctx.w - 24.0);
    if query(st).is_empty() {
        return (w, PAD + 48.0 + 12.0 + EMPTY_H + PAD);
    }
    let list = (st.results.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
    // Enough for any of them, so that it stays as it is while going through the list.
    let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
    (w, PAD + 48.0 + 12.0 + list + 12.0 + 20.0 + PAD)
}

pub fn draw(ui: &mut Ui) {
    let st = ui.st;
    let mut a = ui.p.area().inset(PAD, PAD);
    let top = a.cut_top(48.0);
    let placeholder = if smooth_core::search::file_only(st.draft(Field::Search)).is_some() { tr("Search files with Everything: +report") } else { tr("Search apps, files and the web") };
    ui.field(top, Field::Search, placeholder, Some(g::SEARCH), 15.0);
    a.cut_top(12.0);
    if query(st).is_empty() {
        examples(ui, a);
    } else {
        results(ui, a);
    }
}

/// Nothing typed yet: what this box finds, as a handful of things to try. Clicking one searches for it.
fn examples(ui: &mut Ui, mut a: Rect) {
    let c = ui.c;
    ui.p.icon(g::SEARCH, rect(a.cx() - 12.0, a.y + 2.0, 24.0, 28.0), 22.0, c.faint);
    ui.center(tr("Search apps, files and the web"), rect(a.x, a.y + 34.0, a.w, 22.0), 14.0, 600, c.dim);
    a.cut_top(70.0);
    let rows: [(char, &'static str, &'static str); 5] =
        [(g::GLOBE, "gh", tr("Site")), (g::CALC, "10 km to mi", tr("Convert")), (g::CODE, "> Get-Date", tr("PowerShell")), (g::SEARCH, ":rust", tr("Suggestion")), (g::TEXT, "一言", tr("A quote"))];
    let row_w = 380.0f32.min(a.w);
    let left = a.cx() - row_w / 2.0;
    for (glyph, example, what) in rows {
        let r = rect(left, a.y, row_w, 34.0).inset(0.0, 2.0);
        ui.spot(r, &format!("{example}: {what}"), 10.0, Act::SearchExample(example.into()));
        let mut q = r.inset(10.0, 0.0);
        ui.p.icon(glyph, q.cut_left(18.0).center(16.0, 16.0), 13.0, c.dim);
        q.cut_left(10.0);
        ui.right(what, q.cut_right(120.0), 11.5, 400, c.faint);
        ui.text(example, q, 13.0, 600, c.text);
        a.cut_top(34.0);
    }
    ui.center(tr("Signs: “+” finds files only, “:” asks the web, “>” runs a command in PowerShell, “@alias” opens a pinned tile."), rect(a.x, a.y + 8.0, a.w, 18.0), 11.5, 400, c.faint);
}

fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut foot = a.cut_bottom(20.0);
    let file_only = smooth_core::search::file_only(st.draft(Field::Search)).is_some();
    let keys: Vec<(&str, &str)> = if file_only {
        vec![("Enter", tr("Open")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))]
    } else {
        vec![("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))]
    };
    for (key, what) in keys {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    let mut side = a.cut_right(a.w * 0.4);
    a.cut_right(14.0);
    if st.results.is_empty() {
        let (title, sub) = if file_only {
            (tr("No files yet"), smooth_core::search::file_only(st.draft(Field::Search)).unwrap_or("").to_string())
        } else if smooth_core::search::suggestions(st.draft(Field::Search)).is_some() {
            (tr("Type after : to search the web"), st.draft(Field::Search).to_string())
        } else {
            (tr("Nothing found"), st.draft(Field::Search).to_string())
        };
        ui.empty(a, g::SEARCH, title, &sub);
        return;
    }
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        let r = a.cut_top(ROW);
        let q = r.inset(0.0, 1.5);
        if i == st.selected {
            ui.out.ring = Some((q, 13.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = match (&h.act, &h.icon) {
            (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
            (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
            _ => Act::None,
        };
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_left(30.0).center(28.0, 28.0));
        r.cut_left(12.0);
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
        r.cut_right(8.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 5.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 24.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
    let Some(h) = st.results.get(st.selected) else { return };
    ui.card(side);
    side = side.inset(14.0, 16.0);
    let file = matches!(h.icon, IconRef::File(_));
    let pic = side.cut_top(if file { 76.0 } else { 62.0 });
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), pic.center(110.0, 72.0)),
        i => ui.picture(i, pic.center(58.0, 58.0)),
    }
    side.cut_top(10.0);
    ui.center(&h.title, side.cut_top(24.0), 16.0, 600, c.text);
    ui.center(if h.sub.is_empty() { h.kind } else { &h.sub }, side.cut_top(20.0), 12.0, 400, c.dim);
    side.cut_top(12.0);
    ui.button(side.cut_top(36.0), None, tr("Open"), Kind::Primary, Act::Result(st.selected));
    for (gl, l, act) in &h.more {
        if side.h < LINE {
            break;
        }
        side.cut_top(2.0);
        let mut r = side.cut_top(32.0);
        let bad = *gl == g::DELETE;
        ui.spot(r, l, 10.0, act.clone());
        r.cut_left(10.0);
        ui.p.icon(*gl, r.cut_left(18.0), 14.0, if bad { c.bad } else { c.dim });
        r.cut_left(10.0);
        ui.text(l, r, 13.0, 400, if bad { c.bad } else { c.text });
    }
}
