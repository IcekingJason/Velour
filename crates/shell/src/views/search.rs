//! Search on its own: one compact column, after the Windows 11 Search of late 2026 — a small rounded box, one list
//! of results, no side pane. Switches sit inline in their rows; everything else about a row is one press of Enter,
//! the ⋯ button or a right click away.
//!
//! Before anything is typed it is a grid of tiles, in the manner of SuperDuperUltraLauncher's trigger page: one tile
//! per thing search can do, each with its name, the keys that lead there and its sign in its own colour. Arrows move
//! through them, Enter takes one.
//!
//! `crate::search` decides what goes in the list; this file only paints it: every kind has a colour, the letters that
//! matched are lit, and the footer says what Enter will do to the chosen row.
use crate::state::*;
use crate::ui::*;
use smooth_core::color::{Color, Palette};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 14.0;
pub const ROWS: usize = 6;
const W: f32 = 500.0;
const FIELD_H: f32 = 46.0;
const ROW: f32 = 46.0;
const FOOT: f32 = 22.0;
/// The tile grid before anything is typed: three columns of four.
pub const TILE_COLS: usize = 3;
const TILE_H: f32 = 96.0;
const TILE_GAP: f32 = 8.0;
const HIST_GAP: f32 = 14.0;
const HIST_HEAD: f32 = 24.0;
const HIST_ROW: f32 = 34.0;
const HIST_SEP: f32 = 6.0;
const HIST_COLS: usize = 2;
/// How much taller the chosen row grows when it has more to offer: its actions inline.
const DRAWER: f32 = 46.0;
/// The chosen row of a previewable picture: a large preview inside its card, with its actions below.
const PREVIEW_H: f32 = 132.0;
const PREVIEW_DRAWER: f32 = 174.0;
/// A thin line above the results when the chosen file indexer needed a fallback.
const NOTICE_H: f32 = 26.0;
const NOTICE_GAP: f32 = 6.0;

fn query(st: &State) -> String {
    st.query(Field::Search).trim().to_string()
}

/// Which mode a sign in front picks; `Normal` has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Calculator,
    Files,
    Web,
    Shell,
}

pub fn mode(st: &State) -> Mode {
    let q = st.query(Field::Search);
    let q = q.trim();
    let bare = |a: &str, b: &str| q == a || q == b;
    // A sign on its own already picks the mode: the user has chosen the tool and is about to say what to do with it.
    if bare("=", "＝") || smooth_core::search::calculator(q).is_some_and(|e| smooth_core::calc::eval(e, smooth_platform::util::decimal_comma(), smooth_platform::util::thousand_points()).is_some()) {
        Mode::Calculator
    } else if smooth_core::search::file_only(q).is_some() {
        Mode::Files
    } else if smooth_core::search::suggestions(q).is_some() {
        Mode::Web
    } else if bare(">", "＞") || smooth_core::search::shell_command(q).is_some() {
        Mode::Shell
    } else {
        Mode::Normal
    }
}

/// Whether a path names a picture whose contents can stand as a preview.
fn image_file(path: &str) -> bool {
    std::path::Path::new(path).extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" | "ico" | "tif" | "tiff"))
}
/// The key of a large preview for a row that stands for a picture: a copied picture (`preview:`) or a picture file.
pub(crate) fn preview_key(h: &Hit) -> Option<String> {
    let IconRef::File(p) = &h.icon else { return None };
    if let Some(real) = p.strip_prefix("preview:") {
        return Some(format!("{}{real}", crate::icons::BIG));
    }
    image_file(p).then(|| format!("{}{p}", crate::icons::BIG))
}
/// How much taller the chosen row grows: a large preview and actions for a picture, only actions otherwise.
fn drawer_for(h: &Hit) -> f32 {
    if preview_key(h).is_some() {
        PREVIEW_DRAWER
    } else if !h.more.is_empty() {
        DRAWER
    } else {
        0.0
    }
}
/// How much taller the chosen row is than the others.
fn drawer(st: &State) -> f32 {
    if !query(st).is_empty() {
        st.results.get(st.selected).map_or(0.0, drawer_for)
    } else {
        0.0
    }
}

/// The rows the result list wants: two lines when nothing matched, otherwise the hits that fit, up to six.
fn rows(st: &State) -> f32 {
    if st.results.is_empty() {
        2.0
    } else {
        st.results.len().min(ROWS) as f32
    }
}

fn grid_height() -> f32 {
    let rows = features().len().div_ceil(TILE_COLS).max(1) as f32;
    rows * TILE_H + (rows - 1.0) * TILE_GAP
}

fn history_height(st: &State) -> f32 {
    if !st.cfg.search.history || st.search_history.is_empty() {
        return 0.0;
    }
    let rows = st.search_history.len().min(smooth_core::search::HISTORY_SHOWN).div_ceil(HIST_COLS) as f32;
    HIST_GAP + HIST_HEAD + rows * HIST_ROW + (rows - 1.0).max(0.0) * HIST_SEP
}

/// What the search should know about the file service right now, if anything is wrong.
fn notice_text(st: &State) -> Option<String> {
    if query(st).is_empty() {
        return None;
    }
    if !st.cfg.search.files {
        return mode(st).eq(&Mode::Files).then(|| tr("File search is off in Settings").to_string());
    }
    match st.file_notice.as_ref()? {
        FileNotice::Fallback { chosen, missing } => {
            Some(if *missing { tr("{} was not found; using Windows Search").replace("{}", chosen) } else { tr("{} is not running; using Windows Search").replace("{}", chosen) })
        }
        FileNotice::Local { chosen, missing } => Some(if chosen.eq_ignore_ascii_case("Windows Search") {
            tr("Windows Search is not running; searching folders directly").to_string()
        } else if *missing {
            tr("{} was not found; searching folders directly").replace("{}", chosen)
        } else {
            tr("{} is not running; searching folders directly").replace("{}", chosen)
        }),
    }
}

fn notice_height(st: &State) -> f32 {
    if notice_text(st).is_some() {
        NOTICE_H + NOTICE_GAP
    } else {
        0.0
    }
}

/// The height of the list under the box, whether it shows results or the trigger grid.
fn body_height(st: &State) -> f32 {
    if query(st).is_empty() {
        grid_height() + history_height(st)
    } else {
        rows(st) * ROW + drawer(st) + notice_height(st)
    }
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let w = W.min(ctx.w - 24.0);
    let nav = NAV_GAP + NAV_H;
    let want = if query(st).is_empty() { PAD + FIELD_H + 10.0 + body_height(st) + nav + PAD } else { PAD + FIELD_H + 10.0 + body_height(st) + 8.0 + FOOT + nav + PAD };
    // With the touch keyboard up the list may have less room than it asks for; it scrolls instead.
    (w, ctx.fit(want, 24.0))
}

/// The colour of a kind on this theme. The kinds draw on the theme's six tones: quiet semantic pastels normally,
/// or the wallpaper's Monet families when that accent is chosen, so different kinds and the primary accent that
/// leads them stay distinct. The tones are already made readable on this theme.
pub(crate) fn tint_color(c: &Palette, t: Tint) -> Color {
    match t {
        Tint::Accent => c.accent,
        Tint::Neutral => c.dim,
        Tint::Warm => c.families[0],
        Tint::Lime => c.families[1],
        Tint::Mint => c.families[2],
        Tint::Cool => c.families[3],
        Tint::Violet => c.families[4],
        Tint::Pink => c.families[5],
    }
}

/// The tones for Search and Start: with Monet they stay in the neighbourhood of the wallpaper's main hue.
pub(crate) fn near_color(c: &Palette, t: Tint) -> Color {
    match t {
        Tint::Accent => c.accent,
        Tint::Neutral => c.dim,
        Tint::Warm => c.near(0),
        Tint::Lime => c.near(1),
        Tint::Mint => c.near(2),
        Tint::Cool => c.near(3),
        Tint::Violet => c.near(4),
        Tint::Pink => c.near(5),
    }
}

pub(crate) fn soft(c: &Palette, col: Color, k: f32) -> Color {
    col.alpha(if c.dark { k } else { k * 0.78 })
}

pub fn draw(ui: &mut Ui) {
    let st = ui.st;
    let mut a = ui.p.area().inset(PAD, PAD);
    let nav = a.cut_bottom(NAV_H);
    a.cut_bottom(NAV_GAP);
    search_field(ui, a.cut_top(FIELD_H));
    a.cut_top(10.0);
    if !query(st).is_empty() {
        let foot = a.cut_bottom(FOOT);
        a.cut_bottom(8.0);
        footer(ui, foot, st.results.get(st.selected));
    }
    ui.out.body = Some((a, body_height(st)));
    ui.nav_tabs(nav, &What::Search);
}

/// The scrolled part under the box: the trigger grid and recent searches, or the results.
pub fn body(ui: &mut Ui) {
    let mut a = ui.p.area();
    if query(ui.st).is_empty() {
        let gh = grid_height();
        tiles(ui, rect(a.x, a.y, a.w, gh));
        history(ui, rect(a.x, a.y + gh, a.w, (a.h - gh).max(0.0)));
    } else {
        if let Some(text) = notice_text(ui.st) {
            notice(ui, a.cut_top(NOTICE_H), &text);
            a.cut_top(NOTICE_GAP);
        }
        results(ui, a);
    }
}

/// A quiet warning line above the results: the chosen service was unavailable and another path answered.
fn notice(ui: &mut Ui, r: Rect, text: &str) {
    let c = ui.c;
    ui.p.fill(r, 8.0, soft(&c, c.warn, 0.13));
    let mut q = r.inset(9.0, 0.0);
    ui.p.icon(g::INFO, q.cut_left(14.0).center(12.0, 12.0), 10.5, c.warn);
    q.cut_left(6.0);
    ui.p.clip(q);
    ui.text(text, q, 11.0, 500, c.warn);
    ui.p.unclip();
}

/// The latest searches under the trigger grid. Each opens the search again; the latest six only.
fn history(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    if !st.cfg.search.history || st.search_history.is_empty() {
        return;
    }
    a.y += HIST_GAP;
    let mut head = a.cut_top(HIST_HEAD);
    let clear = tr("Clear history");
    let cw = ui.p.measure(clear, 11.5, 500) + 18.0;
    let cr = head.cut_right(cw);
    ui.right(clear, cr, 11.5, 500, c.dim);
    ui.spot(cr, clear, 8.0, Act::SearchHistoryClear).tip = Some(clear.into());
    ui.text(tr("Recent"), head, 12.5, 600, c.dim);
    let gap = 8.0;
    let cell = (a.w - gap) / HIST_COLS as f32;
    for (i, item) in st.search_history.iter().take(smooth_core::search::HISTORY_SHOWN).enumerate() {
        let r = rect(a.x + (i % HIST_COLS) as f32 * (cell + gap), a.y + (i / HIST_COLS) as f32 * (HIST_ROW + HIST_SEP), cell, HIST_ROW);
        ui.p.fill(r, 10.0, c.card);
        let ic = rect(r.x + 8.0, r.cy() - 11.0, 22.0, 22.0);
        match &item.icon {
            IconRef::Glyph(gl) => {
                let col = near_color(&c, item.tint);
                ui.p.fill(ic, 6.5, soft(&c, col, 0.18));
                ui.p.icon(*gl, ic, 11.5, col);
            }
            IconRef::Site(u) => {
                let col = near_color(&c, item.tint);
                ui.p.fill(ic, 6.5, soft(&c, col, 0.18));
                match st.icon(&crate::icons::favicon_key(u)) {
                    Some(b) => ui.p.image_fit(&b, ic.center(18.0, 18.0), 1.0),
                    None => ui.p.icon(g::GLOBE, ic, 11.5, col),
                }
            }
            _ => ui.picture(&item.icon, ic.center(20.0, 20.0)),
        }
        let qr = rect(ic.right() + 8.0, r.y, r.right() - ic.right() - 16.0, r.h);
        ui.text(&item.title, qr, 12.5, 400, c.text);
        let tip = if item.sub.is_empty() { item.title.clone() } else { format!("{} · {}", item.title, item.sub) };
        ui.spot(r, &tip, 10.0, Act::SearchHistory(i)).tip = Some(tip.clone());
    }
}

/// The pill at the top: the magnifier, the words, what a sign picked and, when there are any, a button to empty it.
fn search_field(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let on = st.field == Some(Field::Search);
    let radius = r.h / 2.0;
    ui.p.fill(r, radius, if on { c.raised } else { c.well });
    ui.p.stroke(r, radius, 1.0, c.line);
    if on {
        ui.p.stroke(r, radius, 1.5, c.accent.alpha(if c.dark { 0.6 } else { 0.7 }));
    }
    let placeholder = tr("Search apps, files and the web");
    let s = ui.spot(r, placeholder, radius, Act::Field(Field::Search));
    s.role = Role::Field;
    s.glow = None;
    let mut inner = r.inset(15.0, 0.0);
    let ic = inner.cut_left(19.0).center(17.0, 17.0);
    ui.p.icon(g::SEARCH, ic, 15.0, if on { c.accent } else { c.dim });
    inner.cut_left(9.0);
    // What the sign in front picked, in its colour, inside the box where there is room for it.
    let (glyph, label, tint) = match mode(st) {
        Mode::Calculator => (g::CALC, tr("Calculator"), Tint::Warm),
        Mode::Files => (g::FILE, tr("Files only"), Tint::Cool),
        Mode::Web => (g::GLOBE, tr("Web"), Tint::Pink),
        Mode::Shell => (g::CODE, tr("PowerShell"), Tint::Warm),
        Mode::Normal => ('\0', "", Tint::Accent),
    };
    if mode(st) != Mode::Normal {
        let col = near_color(&c, tint);
        let w = 9.0 + 13.0 + 5.0 + ui.p.measure(label, 11.0, 600) + 9.0;
        let pill = inner.cut_right(w).center(w, 24.0);
        ui.p.fill(pill, 12.0, soft(&c, col, 0.17));
        let mut p = pill.inset(9.0, 0.0);
        ui.p.icon(glyph, p.cut_left(13.0).center(12.0, 12.0), 11.0, col);
        p.cut_left(5.0);
        ui.text(label, p, 11.0, 600, col);
        inner.cut_right(6.0);
    }
    if !st.query(Field::Search).is_empty() {
        let b = inner.cut_right(28.0).center(24.0, 24.0);
        ui.p.fill(b, 12.0, c.track);
        ui.p.icon(g::CLOSE, b, 9.5, c.dim);
        let clear = tr("Clear");
        ui.spot(b, clear, 12.0, Act::SearchExample(String::new())).tip = Some(clear.into());
        inner.cut_right(6.0);
    }
    ui.edit(inner, Field::Search, placeholder, 15.0);
}

/// One tile of the trigger page: a thing search can do, in its colour.
pub struct Feature {
    /// The two-tone sign on its tile, drawn from the Fluent icon of its glyph.
    pub art: Art,
    pub tint: Tint,
    /// English key of its name.
    pub name: &'static str,
    /// Keys or words that lead there, shown as small key caps.
    pub keys: &'static [&'static str],
    pub act: Act,
}

impl Feature {
    /// The example it puts into the box, when it is a tile that types rather than one that opens a panel.
    #[cfg(test)]
    fn act_matches_example(&self) -> Option<&str> {
        match &self.act {
            Act::SearchExample(s) => Some(s.as_str()),
            _ => None,
        }
    }
}

/// The nine tiles of the empty Search panel, row by row. A tile never fills in a worked example: the four sign
/// tiles put their sign alone into the box (`+`, `:`, `>`, `=`) and leave the words to the user; the others go
/// straight to the panel or action they stand for. Only a name, a sign and the keys that lead there: no blurbs.
pub fn features() -> Vec<Feature> {
    vec![
        Feature { art: Art::File, tint: Tint::Cool, name: "Files", keys: &["+"], act: Act::SearchExample("+".into()) },
        Feature { art: Art::Globe, tint: Tint::Pink, name: "Web", keys: &[":"], act: Act::SearchExample(":".into()) },
        Feature { art: Art::Code, tint: Tint::Warm, name: "PowerShell", keys: &[">"], act: Act::SearchExample(">".into()) },
        Feature { art: Art::Calculator, tint: Tint::Warm, name: "Calculator", keys: &["="], act: Act::SearchExample("=".into()) },
        Feature { art: Art::TaskList, tint: Tint::Mint, name: "To do", keys: &[], act: Act::OpenHome(Tab::Todo) },
        Feature { art: Art::ClipboardList, tint: Tint::Pink, name: "Clipboard", keys: &["Win+V"], act: Act::Open(What::Clips) },
        Feature { art: Art::Ringer, tint: Tint::Violet, name: "Notifications", keys: &["Win+N"], act: Act::OpenHome(Tab::Notes) },
        Feature { art: Art::Wifi, tint: Tint::Cool, name: "Quick settings", keys: &["Win+A"], act: Act::Open(What::Quick(Quick::Main)) },
        Feature { art: Art::Settings, tint: Tint::Neutral, name: "Settings", keys: &[], act: Act::Open(What::Settings(Page::General)) },
    ]
}

/// Nothing typed yet: the trigger page. Three by three quiet, frosted cards — one calm material for all of them, no
/// washes of colour. Colour lives in each card's sign, the way an app icon carries it on a home screen. The chosen
/// card lifts a little, takes a breath of its own colour and wears the ring (arrows move it, Enter takes it, a
/// click takes any).
fn tiles(ui: &mut Ui, a: Rect) {
    let c = ui.c;
    let list = features();
    let sel = ui.st.selected.min(list.len().saturating_sub(1));
    let cell = (a.w - (TILE_COLS as f32 - 1.0) * TILE_GAP) / TILE_COLS as f32;
    for (i, f) in list.iter().enumerate() {
        let r = rect(a.x + (i % TILE_COLS) as f32 * (cell + TILE_GAP), a.y + (i / TILE_COLS) as f32 * (TILE_H + TILE_GAP), cell, TILE_H);
        let col = near_color(&c, f.tint);
        let chosen = i == sel;
        ui.p.fill(r, 14.0, if chosen { c.raised } else { c.card });
        if chosen {
            ui.p.fill(r, 14.0, soft(&c, col, 0.10));
        }
        ui.p.stroke(r, 14.0, 1.0, if chosen { c.accent.alpha(if c.dark { 0.5 } else { 0.65 }) } else { c.line });
        if chosen {
            ui.out.ring = Some((r, 14.0));
        }
        let name = tr(f.name);
        ui.spot(r, name, 14.0, f.act.clone());
        // The sign wears the colour: its Fluent icon drawn in two tones on a quiet tonal tile.
        let ic = rect(r.cx() - 18.0, r.y + 9.0, 36.0, 36.0);
        ui.p.fill(ic, 10.5, soft(&c, col, 0.16));
        let second = col.mix(c.text, if c.dark { 0.58 } else { 0.45 });
        draw_art(ui.p, ic.center(25.0, 25.0), f.art, col, second);
        ui.center(name, rect(r.x + 5.0, r.y + 49.0, r.w - 10.0, 17.0), 12.5, 600, c.text);
        // The keys that lead there, as quiet caps under the name.
        if !f.keys.is_empty() {
            let kh = 16.0;
            let gap = 4.0;
            let widths: Vec<f32> = f.keys.iter().map(|k| ui.p.measure(k, 9.5, 600) + 11.0).collect();
            let total = widths.iter().sum::<f32>() + gap * (f.keys.len() as f32 - 1.0);
            let mut x = r.cx() - total / 2.0;
            for (k, w) in f.keys.iter().zip(widths) {
                let kr = rect(x, r.bottom() - 8.0 - kh, w, kh);
                ui.p.fill(kr, 5.0, c.track);
                ui.center(k, kr, 9.5, 600, c.dim);
                x += w + gap;
            }
        }
    }
}

fn results(ui: &mut Ui, a: Rect) {
    let st = ui.st;
    if st.results.is_empty() {
        // A bare sign has picked its mode and waits for the words that go after it; anything else simply found
        // nothing. The mode pill and the box already say which sign and what was typed: one short line is enough.
        let title = match mode(st) {
            Mode::Files if smooth_core::search::file_only(&st.query(Field::Search)).is_some_and(|r| r.is_empty()) => tr("Type a file name"),
            Mode::Files => tr("No files found"),
            Mode::Web => tr("Type what to search for"),
            Mode::Shell => tr("Type a PowerShell command"),
            Mode::Calculator => tr("Type a sum"),
            Mode::Normal => tr("Nothing found"),
        };
        ui.empty(a, g::SEARCH, title, "");
        return;
    }
    let mut y = a.y;
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        let selected = i == st.selected;
        // The chosen row opens a drawer: room for its preview and what can be done with it, in place.
        let tall = ROW + if selected { drawer_for(h) } else { 0.0 };
        row(ui, h, rect(a.x, y, a.w, tall), i, selected);
        y += tall;
    }
}

/// The key caps for what can be done now; Enter carries the name of what it will do to the chosen row.
fn footer(ui: &mut Ui, mut foot: Rect, selected: Option<&Hit>) {
    let c = ui.c;
    let mut keys: Vec<(&str, String)> = vec![];
    if let Some((_, label, _)) = selected.and_then(|h| ui.st.hit_action.and_then(|i| h.more.get(i))) {
        // The arrows are inside the drawer: Enter does what the focused pill says, ← → walk the pills, Esc goes back.
        keys.push(("Enter", (*label).to_string()));
        keys.push(("← →", tr("Choose").into()));
        keys.push(("Esc", tr("Back").into()));
    } else {
        if let Some(h) = selected {
            keys.push(("Enter", primary(ui.st, h).1));
            if h.more.iter().any(|m| matches!(m.2, Act::Admin(_))) {
                keys.push(("Ctrl+Enter", tr("As administrator").into()));
            }
            // A chosen row with a drawer: the right arrow walks its pills.
            if !h.more.is_empty() {
                keys.push(("→", tr("More actions").into()));
            }
            keys.push(("↑↓", tr("Choose").into()));
        }
        keys.push(("Esc", tr("Close").into()));
    }
    for (key, what) in keys {
        let kw = ui.p.measure(key, 10.0, 600) + 12.0;
        if foot.w < kw + 26.0 {
            break;
        }
        let kr = rect(foot.x, foot.y + 2.0, kw, 18.0);
        ui.p.fill(kr, 6.0, c.raised);
        ui.p.stroke(kr, 6.0, 1.0, c.line);
        ui.center(key, kr, 10.0, 600, c.dim);
        foot.cut_left(kw + 6.0);
        let ww = ui.p.measure(&what, 11.0, 400) + 14.0;
        ui.text(&what, rect(foot.x, foot.y, ww.min(foot.w), foot.h), 11.0, 400, c.faint);
        foot.cut_left(ww.min(foot.w));
    }
}

/// What a switch row is set to now; `None` for rows that are not switches (pages that open, plain actions).
fn switch_state(st: &State, h: &Hit) -> Option<bool> {
    if h.kind != tr("Control") {
        return None;
    }
    match &h.act {
        // The action carries the state it will set, so how it is now is the other way round.
        Act::Wifi(to) | Act::Bluetooth(to) => Some(!*to),
        Act::Mute => Some(st.sound.muted),
        Act::Focus => Some(false),
        Act::TimerStop => Some(true),
        // Quiet and the dark theme: two switches set by a setting rather than an action of their own.
        Act::Set(_) => {
            if h.title == tr("Quiet") {
                Some(st.cfg.alerts.do_not_disturb)
            } else {
                Some(st.pal.dark)
            }
        }
        _ => None,
    }
}

/// The words on Enter, in the footer and on the first line of the ⋯ menu: what Enter does to the chosen row.
pub(crate) fn primary(st: &State, h: &Hit) -> (Option<char>, String) {
    let is_control = h.kind == tr("Control");
    match &h.act {
        Act::Copy(_) | Act::StashCopy(_) => (Some(g::COPY), tr("Copy").into()),
        Act::Paste(_) => (Some(g::PASTE), tr("Paste").into()),
        Act::Shell(_) => (Some(g::CODE), tr("Run in PowerShell").into()),
        Act::TodoDone(i) => (Some(g::CHECK), if st.todos.get(*i).is_some_and(|t| t.done) { tr("Mark as not done") } else { tr("Mark as done") }.into()),
        // The action carries the state it sets: turning it on, or turning it off.
        Act::Wifi(to) | Act::Bluetooth(to) => (None, if *to { tr("Turn on") } else { tr("Turn off") }.into()),
        Act::Mute => (Some(if st.sound.muted { g::SPEAKER } else { g::MUTE }), if st.sound.muted { tr("Unmute") } else { tr("Mute") }.into()),
        Act::Focus => (Some(g::FOCUS), tr("Focus").into()),
        Act::TimerStop => (Some(g::STOP), tr("Stop").into()),
        Act::Set(_) if is_control => (None, if switch_state(st, h) == Some(true) { tr("Turn off") } else { tr("Turn on") }.into()),
        _ => (None, tr("Open").into()),
    }
}

/// The soft square behind a sign, in the colour of its kind; real icons (apps, files, pictures) stand on their own.
fn icon_tile(ui: &Ui, h: &Hit, r: Rect, radius: f32, glyph: f32, real: f32) {
    match &h.icon {
        IconRef::Glyph(gl) => {
            let col = near_color(&ui.c, h.tint);
            ui.p.fill(r, radius, soft(&ui.c, col, 0.18));
            ui.p.icon(*gl, r, glyph, col);
        }
        IconRef::Site(u) => {
            let col = near_color(&ui.c, h.tint);
            ui.p.fill(r, radius, soft(&ui.c, col, 0.18));
            match ui.st.icon(&crate::icons::favicon_key(u)) {
                Some(b) => ui.p.image_fit(&b, r.center(real, real), 1.0),
                None => ui.p.icon(g::GLOBE, r, glyph, col),
            }
        }
        _ => ui.picture(&h.icon, r.center(real, real)),
    }
}

/// A small pill with the kind of a row in it.
pub(crate) fn chip(ui: &Ui, right: f32, cy: f32, kind: &str, tint: Tint) -> f32 {
    let c = ui.c;
    let col = near_color(&c, tint);
    let w = ui.p.measure(kind, 10.0, 600) + 14.0;
    let r = rect(right - w, cy - 9.5, w, 19.0);
    ui.p.fill(r, 9.5, soft(&c, col, 0.17));
    ui.center(kind, r, 10.0, 600, col);
    w
}

/// The switch of a control row, drawn at the right end of the row like the ones in Quick settings.
fn switch(ui: &Ui, right: f32, cy: f32, on: bool) {
    let c = ui.c;
    let t = rect(right - 38.0, cy - 10.0, 38.0, 20.0);
    ui.p.fill(t, 10.0, if on { c.accent } else { c.track });
    if !on {
        ui.p.stroke(t, 10.0, 1.0, c.line);
    }
    let x = if on { t.right() - 10.0 } else { t.x + 10.0 };
    ui.p.circle(x, t.cy(), 7.0, if on { c.on_accent } else { c.dim });
}

/// A title with the letters that matched `q` lit in the colour of the kind. Accents need not be typed to light them.
pub(crate) fn title_matched(ui: &mut Ui, title: &str, q: &str, tint: Tint, r: Rect, size: f32, weight: u16) {
    let c = ui.c;
    let tint = near_color(&c, tint);
    let chars: Vec<char> = title.chars().collect();
    let low: Vec<char> = chars.iter().map(|&ch| smooth_core::search::fold(ch)).collect();
    let mut mark: Option<(usize, usize)> = None;
    // The whole query first, then its words; a hit at the very start wins over one further in.
    for needle in std::iter::once(q).chain(q.split_whitespace()) {
        let n: Vec<char> = needle.chars().map(smooth_core::search::fold).collect();
        if n.is_empty() || n.len() > low.len() {
            continue;
        }
        if let Some(at) = low.windows(n.len()).position(|w| w == &n[..]) {
            if mark.is_none_or(|(old, _)| at < old) {
                mark = Some((at, n.len()));
            }
            if at == 0 {
                break;
            }
        }
    }
    let Some((at, len)) = mark else {
        ui.text(title, r, size, weight, c.text);
        return;
    };
    let pre: String = chars[..at].iter().collect();
    let lit: String = chars[at..at + len].iter().collect();
    let post: String = chars[at + len..].iter().collect();
    let w_pre = ui.p.measure(&pre, size, weight);
    ui.p.clip(r);
    let mut x = r.x;
    if !pre.is_empty() {
        ui.text(&pre, rect(x, r.y, r.w, r.h), size, weight, c.text);
        x += w_pre;
    }
    let lit_color = if c.dark { tint } else { tint.mix(c.text, 0.15) };
    ui.text(&lit, rect(x, r.y, r.w, r.h), size, weight + 100, lit_color);
    if !post.is_empty() {
        x += ui.p.measure(&lit, size, weight + 100);
        ui.text(&post, rect(x, r.y, r.w, r.h), size, weight, c.text);
    }
    ui.p.unclip();
}

const PILL_GAP: f32 = 6.0;
/// Whether the row's sign is a picture that the drawer shows as a large preview.
fn thumb_of(h: &Hit) -> bool {
    preview_key(h).is_some()
}
/// Widths of the action pills that fit in the drawer, left to right. The panel is W wide; inside it the row card loses
/// its padding, then the drawer its own. A picture's preview sits above the pills, so it no longer takes room beside them.
pub(crate) fn fit_pills(sh: &smooth_compose::painter::Shared, actions: &[(char, &'static str, Act)], _thumb: bool) -> Vec<f32> {
    let avail = W - 2.0 * PAD - 24.0;
    let mut v: Vec<f32> = vec![];
    let mut used = 0.0;
    for (_, l, _) in actions {
        // Padding, sign, gap, words, padding.
        let w = 9.0 + 12.0 + 5.0 + sh.measure(l, 11.0, 500, None).0 + 10.0;
        let add = if v.is_empty() { w } else { w + PILL_GAP };
        if used + add > avail + 0.5 {
            break;
        }
        used += add;
        v.push(w);
    }
    v
}
/// Widths of the action pills that fit in the drawer of `h`, left to right.
fn pill_widths(sh: &smooth_compose::painter::Shared, h: &Hit) -> Vec<f32> {
    fit_pills(sh, &h.more, thumb_of(h))
}
/// The pills of a drawer, from `d.x` rightwards, centred on its height. A resting pill wears a quiet tonal container
/// in the colour of its row's kind; the one the arrows are on lights in the primary accent; a destructive one is red.
pub(crate) fn draw_pills(ui: &mut Ui, actions: &[(char, &'static str, Act)], pills: &[f32], d: Rect, focused: Option<usize>, tint: Tint) {
    let c = ui.c;
    let tone = near_color(&c, tint);
    let mut x = d.x;
    for (k, ((gl, l, act), w)) in actions.iter().zip(pills).enumerate() {
        let pr = rect(x, d.cy() - 13.0, *w, 26.0);
        let bad = *gl == g::DELETE;
        let on = focused == Some(k);
        let ink = if bad {
            c.bad
        } else if on {
            c.accent
        } else {
            tone
        };
        let (fill, edge) = if bad {
            (soft(&c, c.bad, if on { 0.26 } else { 0.13 }), c.bad)
        } else if on {
            (soft(&c, c.accent, 0.30), c.accent)
        } else {
            (soft(&c, tone, 0.15), soft(&c, tone, 0.26))
        };
        ui.p.fill(pr, 13.0, fill);
        ui.p.stroke(pr, 13.0, if on { 1.4 } else { 1.0 }, edge);
        ui.p.icon(*gl, rect(pr.x + 9.0, pr.cy() - 6.0, 12.0, 12.0), 11.0, ink);
        ui.text(l, rect(pr.x + 26.0, pr.y, pr.w - 34.0, pr.h), 11.0, if on { 600 } else { 500 }, if bad { c.bad } else { c.text });
        ui.spot(pr, l, 13.0, act.clone());
        x += *w + PILL_GAP;
    }
}
/// How many of a row's actions show as pills in its drawer when it is chosen.
pub fn pill_count(sh: &smooth_compose::painter::Shared, h: &Hit) -> usize {
    if h.more.is_empty() {
        0
    } else {
        pill_widths(sh, h).len()
    }
}
/// Where the focus goes when ← or → is pressed in the drawer. `Some(next)` moves it (`None` = the row again);
/// `None` means the key was not for the pills and belongs to the caret in the box.
pub fn step_pill(current: Option<usize>, count: usize, right: bool) -> Option<Option<usize>> {
    match (right, current) {
        (true, None) if count > 0 => Some(Some(0)),
        (true, Some(i)) if i + 1 < count => Some(Some(i + 1)),
        (true, Some(_)) => Some(current),
        (false, Some(0)) => Some(None),
        (false, Some(i)) => Some(Some(i - 1)),
        (false, None) | (true, None) => None,
    }
}

/// One row of the list. At rest: sign, title with its matched letters lit, a line under it, and on the right either
/// the kind or, for a control, the switch itself. The chosen row opens a drawer under its words: a preview for a
/// copied picture and the things that can be done with the row as pills, right where the eye already is; whatever
/// does not fit stays behind `⋯` and in the right-click menu.
fn row(ui: &mut Ui, h: &Hit, r: Rect, i: usize, selected: bool) {
    let c = ui.c;
    let q = r.inset(0.0, 2.0);
    let opened = selected && drawer_for(h) > 0.0;
    let top = rect(q.x, q.y, q.w, ROW - 4.0);
    if selected {
        ui.p.fill(q, 12.0, c.raised);
        ui.p.fill(rect(q.x + 1.0, top.cy() - 9.0, 3.0, 18.0), 1.5, near_color(&c, h.tint));
        ui.out.ring = Some((q, 12.0));
    }
    // How many of the row's actions fit in the drawer as pills, left to right.
    let pills = if opened { pill_widths(ui.p.shared(), h) } else { vec![] };
    let overflow = opened && pills.len() < h.more.len();
    let s = ui.spot(top, &format!("{}. {}", h.title, h.kind), 12.0, Act::Result(i));
    s.role = Role::Radio(selected);
    s.alt = if h.more.is_empty() { Act::None } else { Act::Open(What::Menu(Menu::HitMore(i))) };
    let tile = rect(top.x + 10.0, top.cy() - 15.0, 30.0, 30.0);
    icon_tile(ui, h, tile, 8.5, 13.5, 26.0);
    let text_x = top.x + 50.0;
    let mut edge = top.right() - 12.0;
    let mut more = None;
    if overflow {
        let b = rect(edge - 24.0, top.cy() - 11.0, 24.0, 22.0);
        ui.p.icon(g::MORE, b.center(14.0, 14.0), 12.0, c.dim);
        more = Some(b);
        edge -= 28.0;
    }
    match switch_state(ui.st, h) {
        Some(on) => switch(ui, edge, top.cy(), on),
        None => {
            edge -= chip(ui, edge, top.cy(), h.kind, h.tint);
        }
    }
    let t = rect(text_x, top.y, (edge - 10.0 - text_x).max(20.0), top.h);
    if h.sub.is_empty() {
        title_matched(ui, &h.title, &query(ui.st), h.tint, rect(t.x, t.y + (t.h - 19.0) / 2.0, t.w, 19.0), 13.5, 600);
    } else {
        title_matched(ui, &h.title, &query(ui.st), h.tint, rect(t.x, t.y + 4.0, t.w, 19.0), 13.5, 600);
        let sr = rect(t.x, t.y + 22.0, t.w, 16.0);
        ui.p.clip(sr);
        ui.text(&h.sub, sr, 11.0, 400, c.dim);
        ui.p.unclip();
    }
    if let Some(b) = more {
        let label = tr("More actions");
        ui.spot(b, label, 10.0, Act::Open(What::Menu(Menu::HitMore(i)))).tip = Some(label.into());
    }
    if opened {
        // The drawer sits under the words of the row, inside the same card.
        let mut d = rect(q.x + 12.0, q.y + ROW - 2.0, q.w - 24.0, drawer_for(h) - 6.0);
        if let Some(key) = preview_key(h) {
            // A picture grows into a large preview in the chosen card; its actions sit underneath.
            let area = rect(d.x, d.y, d.w, PREVIEW_H);
            ui.p.fill(area, 12.0, c.track);
            match ui.st.icon(&key) {
                Some(b) => ui.p.image_fit(&b, area.inset(3.0, 3.0), 1.0),
                None => {
                    ui.p.icon(g::PICTURE, area, 24.0, c.faint);
                }
            }
            ui.p.stroke(area, 12.0, 1.0, c.line);
            d.cut_top(PREVIEW_H + 8.0);
        }
        let focused = selected.then_some(ui.st.hit_action).flatten();
        draw_pills(ui, &h.more, &pills, d, focused, h.tint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::store::Todo;

    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        State::new(Default::default(), look)
    }
    fn bare(act: Act) -> Hit {
        Hit { title: String::new(), sub: String::new(), icon: IconRef::Glyph(g::SEARCH), act, kind: tr("Control"), more: vec![], score: 0, tint: Tint::Accent }
    }

    #[test]
    fn the_button_says_what_enter_will_do() {
        let mut st = state();
        // Wi-Fi is on, so the row turns it off; its action sets it to `false`.
        st.net.wifi = Some(true);
        assert_eq!((primary(&st, &bare(Act::Wifi(false))).1), tr("Turn off"));
        assert_eq!((primary(&st, &bare(Act::Wifi(true))).1), tr("Turn on"));
        assert_eq!((primary(&st, &bare(Act::Bluetooth(false))).1), tr("Turn off"));
        // A to-do that is not done is marked done, and one that is done is put back.
        st.todos.push(Todo { text: "Send the invoice".into(), done: false, day: st.today() });
        st.todos.push(Todo { text: "Book tickets".into(), done: true, day: st.today() });
        assert_eq!(primary(&st, &bare(Act::TodoDone(0))).1, tr("Mark as done"));
        assert_eq!(primary(&st, &bare(Act::TodoDone(1))).1, tr("Mark as not done"));
        // Sound reads the state it has right now.
        assert_eq!(primary(&st, &bare(Act::Mute)).1, tr("Mute"));
        st.sound.muted = true;
        assert_eq!(primary(&st, &bare(Act::Mute)).1, tr("Unmute"));
        assert_eq!(primary(&st, &bare(Act::Copy("1".into()))).1, tr("Copy"));
        assert_eq!(primary(&st, &bare(Act::Paste(1))).1, tr("Paste"));
        assert_eq!(primary(&st, &bare(Act::Shell("date".into()))).1, tr("Run in PowerShell"));
    }

    #[test]
    fn switches_follow_the_state_they_show() {
        let mut st = state();
        // Wi-Fi is on; the row's action sets it off; the switch reads on.
        st.net.wifi = Some(true);
        assert_eq!(switch_state(&st, &bare(Act::Wifi(false))), Some(true));
        assert_eq!(switch_state(&st, &bare(Act::Wifi(true))), Some(false));
        assert_eq!(switch_state(&st, &bare(Act::Mute)), Some(false));
        st.sound.muted = true;
        assert_eq!(switch_state(&st, &bare(Act::Mute)), Some(true));
        assert_eq!(switch_state(&st, &bare(Act::Focus)), Some(false));
        assert_eq!(switch_state(&st, &bare(Act::TimerStop)), Some(true));
        // Quiet reads its setting.
        let mut quiet = bare(Act::Set(std::rc::Rc::new(|c: &mut smooth_core::config::Config| c.alerts.do_not_disturb ^= true)));
        quiet.title = tr("Quiet").into();
        assert_eq!(switch_state(&st, &quiet), Some(false));
        st.cfg.alerts.do_not_disturb = true;
        assert_eq!(switch_state(&st, &quiet), Some(true));
        assert_eq!(primary(&st, &quiet).1, tr("Turn off"));
        // A control that opens a page has no switch; neither has a row of any other kind.
        assert_eq!(switch_state(&st, &bare(Act::Url("ms-settings:nightlight".into()))), None);
        let mut other = bare(Act::Mute);
        other.kind = tr("App");
        assert_eq!(switch_state(&st, &other), None);
    }

    #[test]
    fn search_scrolls_when_the_keyboard_takes_the_bottom() {
        let mut st = state();
        let ctx = Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0, keyboard: Some(rect(0.0, 250.0, 1920.0, 830.0)) };
        // With nothing typed the trigger grid is taller than the room above the keyboard, so it is cut to fit.
        let (w, h) = size(&st, ctx);
        assert_eq!(w, W);
        assert!((h - (250.0 - 24.0)).abs() < 0.01);
        assert!(body_height(&st) + PAD * 2.0 + FIELD_H + 10.0 > h);
        // Results too, with the footer and the drawer.
        st.drafts.insert(Field::Search, smooth_core::edit::TextBox::new("gh"));
        st.results = crate::search::results(&st, "gh");
        st.selected = 0;
        let (_, h) = size(&st, ctx);
        assert!(h <= 250.0 - 24.0 + 0.01);
        let room = h - PAD * 2.0 - FIELD_H - 10.0 - 8.0 - FOOT - NAV_GAP - NAV_H;
        assert!(body_height(&st) > room);
        // Without a keyboard the panel is as tall as its contents want.
        let plain = Ctx { keyboard: None, ..ctx };
        let want = PAD * 2.0 + FIELD_H + 10.0 + body_height(&st) + 8.0 + FOOT + NAV_GAP + NAV_H;
        assert!((size(&st, plain).1 - want).abs() < 0.01);
        assert!(size(&st, plain).1 > h);
    }

    #[test]
    fn the_trigger_grid_has_a_tile_for_every_way_in() {
        let f = features();
        assert_eq!(f.len(), 9);
        // Three columns of three.
        assert_eq!(f.len(), TILE_COLS * 3);
        assert!(f.iter().all(|x| !matches!(x.name, "Home" | "Focus" | "Start")), "weak entries are gone");
        // A tile never fills in a worked example: the four sign tiles put their sign alone into the box and leave
        // the words to the user, so nothing is a template to puzzle over.
        let examples = f.iter().filter_map(|x| x.act_matches_example()).collect::<Vec<_>>();
        assert_eq!(examples, ["+", ":", ">", "="]);
        assert!(examples.iter().all(|e| e.chars().count() == 1), "{examples:?}");
        // The others go straight to the panel or action they stand for.
        assert!(matches!(f[4].act, Act::OpenHome(Tab::Todo)));
        assert!(matches!(f[5].act, Act::Open(What::Clips)));
        assert!(matches!(f[6].act, Act::OpenHome(Tab::Notes)));
        assert!(matches!(f[7].act, Act::Open(What::Quick(Quick::Main))));
        assert!(matches!(f[8].act, Act::Open(What::Settings(Page::General))));
        // Every tile says what it is in one word, and the ones led to by keys show them.
        assert!(f.iter().all(|x| smooth_core::i18n::known(x.name)));
        assert!(f.iter().any(|x| x.keys.is_empty()) && f.iter().any(|x| x.keys.contains(&"Win+V")));
    }

    #[test]
    fn a_fallback_says_why_files_are_still_found() {
        let mut st = state();
        st.drafts.insert(Field::Search, smooth_core::edit::TextBox::new("+report"));
        st.file_notice = Some(FileNotice::Fallback { chosen: "Everything".into(), missing: false });
        assert_eq!(notice_text(&st).as_deref(), Some("Everything is not running; using Windows Search"));
        st.file_notice = Some(FileNotice::Fallback { chosen: "Arke".into(), missing: true });
        assert_eq!(notice_text(&st).as_deref(), Some("Arke was not found; using Windows Search"));
        st.file_notice = Some(FileNotice::Local { chosen: "Windows Search".into(), missing: false });
        assert_eq!(notice_text(&st).as_deref(), Some("Windows Search is not running; searching folders directly"));
        st.file_notice = None;
        st.cfg.search.files = false;
        assert_eq!(notice_text(&st).as_deref(), Some("File search is off in Settings"));
        // Normal queries that are not in file mode do not warn about a missing service unless a fallback happened.
        st.drafts.insert(Field::Search, smooth_core::edit::TextBox::new("notepad"));
        assert_eq!(notice_text(&st), None);
    }

    #[test]
    fn the_arrows_walk_the_pills_of_the_drawer() {
        // From the row: → enters the first pill; ← belongs to the caret in the box.
        assert_eq!(step_pill(None, 3, true), Some(Some(0)));
        assert_eq!(step_pill(None, 3, false), None);
        // A row with nothing in its drawer leaves both arrows to the caret.
        assert_eq!(step_pill(None, 0, true), None);
        assert_eq!(step_pill(Some(0), 3, true), Some(Some(1)));
        assert_eq!(step_pill(Some(1), 3, true), Some(Some(2)));
        // At the last pill → stays there rather than jumping into the text.
        assert_eq!(step_pill(Some(2), 3, true), Some(Some(2)));
        assert_eq!(step_pill(Some(2), 3, false), Some(Some(1)));
        // ← on the first pill goes back to the row.
        assert_eq!(step_pill(Some(0), 3, false), Some(None));
        // What fits in the drawer: none for a row without actions, otherwise at least one and never more than there are.
        let sh = smooth_compose::Gfx::fonts().unwrap();
        let mut h = bare(Act::Copy("1".into()));
        assert_eq!(pill_count(&sh, &h), 0);
        h.more = vec![(g::COPY, "Only copy", Act::None), (g::PIN, "Keep", Act::None), (g::EDIT, "Draw on it", Act::None)];
        assert_eq!(pill_count(&sh, &h), 3);
        h.more.push((g::FOLDER, "Show in folder", Act::None));
        let n = pill_count(&sh, &h);
        assert!((1..=4).contains(&n), "{n}");
        // No thumbnail beside the pills: a picture's preview sits above them.
        h.icon = IconRef::File(r"preview:C:\x.png".into());
        assert!(pill_count(&sh, &h) == n);
        // Pictures become a large preview when chosen; other rows keep the compact drawer.
        assert_eq!(preview_key(&h).as_deref(), Some(r"big:C:\x.png"));
        let mut pic = bare(Act::Paste(1));
        pic.icon = IconRef::File(r"C:\Users\me\Pictures\shot.png".into());
        pic.more = vec![(g::COPY, "Only copy", Act::None), (g::DELETE, "Delete", Act::None)];
        assert_eq!(preview_key(&pic).as_deref(), Some(r"big:C:\Users\me\Pictures\shot.png"));
        assert_eq!(drawer_for(&pic), PREVIEW_DRAWER);
        let mut doc = pic.clone();
        doc.icon = IconRef::File(r"C:\Users\me\Documents\notes.txt".into());
        assert!(preview_key(&doc).is_none());
        assert_eq!(drawer_for(&doc), DRAWER);
    }

    #[test]
    fn signs_pick_their_mode() {
        let mut st = state();
        let mode_of = |st: &mut State, q: &str| {
            st.drafts.insert(Field::Search, smooth_core::edit::TextBox::new(q));
            mode(st)
        };
        assert_eq!(mode_of(&mut st, "gh"), Mode::Normal);
        assert_eq!(mode_of(&mut st, "+report"), Mode::Files);
        assert_eq!(mode_of(&mut st, ":rust"), Mode::Web);
        assert_eq!(mode_of(&mut st, "> Get-Date"), Mode::Shell);
        // `=` is the calculator only when there is a sum behind it that works; a slip falls back to plain search.
        assert_eq!(mode_of(&mut st, "=2+2*3"), Mode::Calculator);
        assert_eq!(mode_of(&mut st, "=sqrt(16)"), Mode::Calculator);
        assert_eq!(mode_of(&mut st, "=oops"), Mode::Normal);
        assert_eq!(mode_of(&mut st, "=1/0"), Mode::Normal);
        // A sign on its own already picks its mode: the tile put it there, and the words are still to come.
        assert_eq!(mode_of(&mut st, "+"), Mode::Files);
        assert_eq!(mode_of(&mut st, ":"), Mode::Web);
        assert_eq!(mode_of(&mut st, ">"), Mode::Shell);
        assert_eq!(mode_of(&mut st, "="), Mode::Calculator);
        assert_eq!(mode_of(&mut st, "＝"), Mode::Calculator);
        // ... and with it nothing is found yet: the panel waits.
        assert!(crate::search::results(&st, ">").is_empty() && crate::search::results(&st, "=").is_empty());
        assert!(crate::search::results(&st, "+").is_empty() && crate::search::results(&st, ":").is_empty());
        // A sign in the middle of a sentence is just a character.
        assert_eq!(mode_of(&mut st, "a + b"), Mode::Normal);
        assert_eq!(mode_of(&mut st, "a : b"), Mode::Normal);
    }

    #[test]
    fn only_the_chosen_row_grows_a_drawer() {
        let mut st = state();
        let ctx = Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0, keyboard: None };
        // With nothing in the box there is no list and no drawer.
        assert_eq!(drawer(&st), 0.0);
        st.drafts.insert(Field::Search, smooth_core::edit::TextBox::new("gh"));
        st.results = crate::search::results(&st, "gh");
        // The first row of `gh` is a site with actions to offer, so it opens a drawer.
        st.selected = 0;
        assert!(st.results[0].more.iter().any(|m| m.1 == tr("Copy the link")));
        assert_eq!(drawer(&st), DRAWER);
        let (_, tall) = size(&st, ctx);
        // A row with nothing more to offer does not grow: the web search row at the bottom.
        let web = st.results.iter().position(|h| h.kind == tr("Web")).unwrap();
        assert!(st.results[web].more.is_empty());
        st.selected = web;
        assert_eq!(drawer(&st), 0.0);
        let (_, short) = size(&st, ctx);
        assert_eq!(tall - short, DRAWER);
    }
}
