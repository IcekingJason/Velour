//! Start: the quick-launch grid of pinned tiles, recent files and all apps. Search lives in its own panel
//! (`views::search`); the box at the top opens it, and so does typing here.
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{Tile, TileKind};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 18.0;
const COLS: usize = 6;
const TILE: f32 = 92.0;

/// The quick-launch grid: the user's tiles, or the taskbar's pins as plain app tiles before the first change.
/// While a tile is being dragged, the order being tried out.
pub fn tiles(st: &State) -> Vec<Tile> {
    if let Some(v) = &st.tile_drag {
        return v.clone();
    }
    match &st.cfg.bar.start_pins {
        Some(p) => p.iter().map(|x| x.tile()).collect(),
        None => st.pins().iter().map(|id| Tile { kind: TileKind::App, target: id.clone(), alias: String::new(), name: String::new() }).collect(),
    }
}
pub fn tile_name(st: &State, t: &Tile) -> String {
    if !t.name.trim().is_empty() {
        return t.name.clone();
    }
    match t.kind {
        TileKind::App => st.app_name(&t.target),
        TileKind::Site | TileKind::Web => smooth_core::sites::host_of(&t.target),
        TileKind::File => std::path::Path::new(&t.target).file_name().map_or_else(|| t.target.clone(), |n| n.to_string_lossy().into_owned()),
    }
}
pub fn tile_icon(st: &State, t: &Tile) -> IconRef {
    match t.kind {
        TileKind::App => IconRef::App(st.cfg.bar.icons.get(&t.target).cloned().unwrap_or_else(|| t.target.clone())),
        TileKind::File => IconRef::File(t.target.clone()),
        TileKind::Site | TileKind::Web => IconRef::Glyph(g::GLOBE),
    }
}
/// What opening a tile does.
pub fn tile_open(t: &Tile) -> Act {
    match t.kind {
        TileKind::App => Act::Launch(t.target.clone()),
        _ => Act::Url(t.target.clone()),
    }
}
/// The alias as it is typed and shown: without the `@`, lowercase.
pub fn tidy_alias(s: &str) -> String {
    s.trim().trim_start_matches(['@', '＠']).trim().to_lowercase()
}

/// The apps listed below the pins.
fn listed(st: &State) -> &[smooth_platform::apps::App] {
    if st.cfg.search.all_apps {
        &st.apps
    } else {
        &[]
    }
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let pins = tiles(st).len().div_ceil(COLS).clamp(1, 3) as f32;
    let recent = if st.cfg.search.recent { st.recent.len().min(6).div_ceil(2) as f32 } else { 0.0 };
    // Pins, recent files and the beginning of all apps, so that it is clear there is more below.
    let apps = if listed(st).is_empty() { 0.0 } else { 34.0 + 2.4 * TILE };
    let list = 30.0 + pins * TILE + if recent > 0.0 { 34.0 + recent * 48.0 } else { 0.0 } + apps;
    (640.0, (PAD + 48.0 + 12.0 + list + 10.0 + 40.0 + PAD).min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    // The search box on top is the way into the Search panel; typing here goes there as well.
    let top = a.cut_top(48.0);
    let placeholder = tr("Search apps, files and the web");
    ui.p.fill(top, 14.0, c.well);
    let mut row = top.inset(14.0, 0.0);
    ui.p.icon(g::SEARCH, row.cut_left(18.0), 15.0, c.dim);
    row.cut_left(8.0);
    ui.text(placeholder, row, 15.0, 400, c.faint);
    ui.spot(top, placeholder, 14.0, Act::Open(What::Search));
    a.cut_top(12.0);
    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    let list = 30.0
        + tiles(st).len().div_ceil(COLS).max(1) as f32 * TILE
        + if recent(st) > 0 { 34.0 + recent(st).div_ceil(2) as f32 * 48.0 } else { 0.0 }
        + if listed(st).is_empty() { 0.0 } else { 34.0 + listed(st).len().div_ceil(COLS) as f32 * TILE };
    ui.out.body = Some((a, list));

    let me = foot.cut_left(260.0);
    let pic = rect(me.x, me.cy() - 15.0, 30.0, 30.0);
    ui.p.fill(pic, 15.0, c.accent);
    let name = if st.user.is_empty() { &st.cfg.general.name } else { &st.user };
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 13.5, 600, c.on_accent);
    ui.text(name, rect(pic.right() + 10.0, me.y, me.w - 40.0, me.h), 13.0, 600, c.text);
    ui.spot(me.inset(-4.0, 1.0), tr("Account settings"), 16.0, Act::Url("ms-settings:yourinfo".into()));
    for (gl, l, act) in [
        // Behind a menu, so that no single click turns the computer off.
        (g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
    ] {
        let b = foot.cut_right(40.0);
        ui.icon_button(b.center(36.0, 36.0), gl, l, act).tip = Some(l.into());
    }
}
fn recent(st: &State) -> usize {
    if st.cfg.search.recent {
        st.recent.len().min(6)
    } else {
        0
    }
}

fn tile(ui: &mut Ui, r: Rect, i: usize, t: &Tile) {
    let st = ui.st;
    let name = tile_name(st, t);
    let q = r.inset(4.0, 3.0);
    if st.tile_edit == Some(i) {
        // The alias is being written: the tile turns into the field.
        ui.p.fill(q, 16.0, ui.c.raised);
        let f = rect(q.x + 6.0, q.y + 16.0, q.w - 12.0, 30.0);
        ui.field(f, Field::TileAlias, tr("Alias, e.g. rs"), None, 12.5);
        ui.center(&name, rect(q.x + 4.0, q.bottom() - 26.0, q.w - 8.0, 18.0), 11.0, 400, ui.c.dim);
        return;
    }
    let s = ui.spot(q, &name, 16.0, Act::TileOpen(i));
    s.alt = Act::Open(What::Menu(Menu::Tile(i)));
    s.detail = if t.alias.is_empty() { String::new() } else { format!("@{}", tidy_alias(&t.alias)) };
    if st.tile_sel == Some(i) {
        ui.out.ring = Some((q, 13.0));
    }
    ui.picture(&tile_icon(st, t), rect(q.cx() - 20.0, q.y + 12.0, 40.0, 40.0));
    ui.center(&name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, 400, ui.c.text);
    let alias = tidy_alias(&t.alias);
    if !alias.is_empty() {
        let label = format!("@{alias}");
        let w = ui.p.measure(&label, 9.5, 600) + 12.0;
        let b = rect(q.x + 3.0, q.y + 2.0, w, 15.0);
        ui.p.fill(b, 7.5, ui.c.accent);
        ui.center(&label, b, 9.5, 600, ui.c.on_accent);
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    ui.text(tr("Pinned"), a.cut_top(30.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    let pins = tiles(st);
    if pins.is_empty() {
        ui.text(tr("Right-click an app to pin it here"), a.cut_top(TILE).inset(6.0, 0.0), 13.0, 400, c.faint);
    }
    for (row, chunk) in pins.chunks(COLS).enumerate() {
        let rects = a.cut_top(TILE).columns(COLS, 0.0);
        for (col, t) in chunk.iter().enumerate() {
            tile(ui, rects[col], row * COLS + col, t);
        }
    }
    if recent(st) > 0 {
        ui.text(tr("Recent"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(48.0).columns(2, 6.0)) {
                r = r.inset(2.0, 2.0);
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(8.0);
                ui.picture(&IconRef::File(path.clone()), r.cut_left(28.0).center(26.0, 26.0));
                r.cut_left(10.0);
                ui.text(name, r, 12.5, 400, c.text);
            }
        }
    }
    // The list takes a moment after the start.
    if !listed(st).is_empty() {
        ui.text(tr("All apps"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    }
    for row in listed(st).chunks(COLS) {
        for (app, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
            let q = r.inset(4.0, 3.0);
            let name = st.app_name(&app.id);
            let s = ui.spot(q, &name, 16.0, Act::Launch(app.id.clone()));
            s.alt = Act::Open(What::Menu(Menu::StartApp(app.id.clone())));
            let key = st.cfg.bar.icons.get(&app.id).map_or(app.id.as_str(), |s| s.as_str());
            ui.picture(&IconRef::App(key.into()), rect(q.cx() - 20.0, q.y + 12.0, 40.0, 40.0));
            ui.center(&name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, 400, c.text);
        }
    }
}
