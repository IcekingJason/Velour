//! Search on its own: one compact column, after the Windows 11 Search of late 2026 — a small rounded box, one list
//! of results, no side pane. Switches sit inline in their rows; everything else about a row is one press of Enter,
//! the ⋯ button or a right click away.
//!
//! `crate::search` decides what goes in the list; this file only paints it: every kind has a colour, the letters that
//! matched are lit, and the footer says what Enter will do to the chosen row.
use crate::state::*;
use crate::ui::*;
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 14.0;
pub const ROWS: usize = 6;
const W: f32 = 620.0;
const FIELD_H: f32 = 46.0;
const ROW: f32 = 46.0;
const FOOT: f32 = 22.0;
/// Halo, two lines, the example cards and the sign hint, before anything is typed.
const EMPTY_H: f32 = 200.0;

fn query(st: &State) -> &str {
    st.draft(Field::Search).trim()
}

/// Which mode a sign in front picks; `Normal` has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Files,
    Web,
    Shell,
}

pub fn mode(st: &State) -> Mode {
    let q = st.draft(Field::Search).trim();
    if smooth_core::search::file_only(q).is_some() {
        Mode::Files
    } else if smooth_core::search::suggestions(q).is_some() {
        Mode::Web
    } else if smooth_core::search::shell_command(q).is_some() {
        Mode::Shell
    } else {
        Mode::Normal
    }
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let w = W.min(ctx.w - 24.0);
    if query(st).is_empty() {
        return (w, PAD + FIELD_H + 10.0 + EMPTY_H + PAD);
    }
    let rows = if st.results.is_empty() { 2.0 } else { st.results.len().min(ROWS) as f32 };
    (w, PAD + FIELD_H + 10.0 + rows * ROW + 8.0 + FOOT + PAD)
}

/// The colour of a kind on this theme: soft pastels on dark glass, deeper shades on white glass.
fn tint_color(c: &Palette, t: Tint) -> Color {
    let pick = |dark: u32, light: u32| if c.dark { rgb(dark) } else { rgb(light) };
    match t {
        Tint::Accent => c.accent,
        Tint::Neutral => c.dim,
        Tint::Cool => pick(0x8cc8ff, 0x1a64c9),
        Tint::Warm => pick(0xffd27a, 0xb45309),
        Tint::Pink => pick(0xff9dc0, 0xc2185b),
        Tint::Mint => pick(0x86e3b9, 0x0b7f57),
        Tint::Violet => pick(0xc7b3ff, 0x6737d6),
    }
}

fn soft(c: &Palette, col: Color, k: f32) -> Color {
    col.alpha(if c.dark { k } else { k * 0.78 })
}

pub fn draw(ui: &mut Ui) {
    let st = ui.st;
    let mut a = ui.p.area().inset(PAD, PAD);
    search_field(ui, a.cut_top(FIELD_H));
    a.cut_top(10.0);
    if query(st).is_empty() {
        examples(ui, a);
    } else {
        results(ui, a);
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
        Mode::Files => (g::FILE, tr("Files only"), Tint::Cool),
        Mode::Web => (g::GLOBE, tr("Web"), Tint::Pink),
        Mode::Shell => (g::CODE, tr("PowerShell"), Tint::Warm),
        Mode::Normal => ('\0', "", Tint::Accent),
    };
    if mode(st) != Mode::Normal {
        let col = tint_color(&c, tint);
        let w = 9.0 + 13.0 + 5.0 + ui.p.measure(label, 11.0, 600) + 9.0;
        let pill = inner.cut_right(w).center(w, 24.0);
        ui.p.fill(pill, 12.0, soft(&c, col, 0.17));
        let mut p = pill.inset(9.0, 0.0);
        ui.p.icon(glyph, p.cut_left(13.0).center(12.0, 12.0), 11.0, col);
        p.cut_left(5.0);
        ui.text(label, p, 11.0, 600, col);
        inner.cut_right(6.0);
    }
    if !st.draft(Field::Search).is_empty() {
        let b = inner.cut_right(28.0).center(24.0, 24.0);
        ui.p.fill(b, 12.0, c.track);
        ui.p.icon(g::CLOSE, b, 9.5, c.dim);
        let clear = tr("Clear");
        ui.spot(b, clear, 12.0, Act::SearchExample(String::new())).tip = Some(clear.into());
        inner.cut_right(6.0);
    }
    ui.edit(inner, Field::Search, placeholder, 15.0);
}

/// Nothing typed yet: what this box finds, in two rows of compact cards. Clicking one searches for it at once.
fn examples(ui: &mut Ui, mut a: Rect) {
    let c = ui.c;
    let halo = rect(a.cx() - 20.0, a.y + 2.0, 40.0, 40.0);
    ui.p.fill(halo, 20.0, soft(&c, c.accent, 0.15));
    ui.p.stroke(halo, 20.0, 1.0, c.accent.alpha(0.22));
    ui.p.icon(g::SEARCH, halo.center(26.0, 26.0), 17.0, c.accent);
    ui.center(tr("Search apps, files and the web"), rect(a.x, a.y + 50.0, a.w, 20.0), 14.5, 600, c.text);
    ui.center(tr("Also finds to-dos, copied things, notifications and controls."), rect(a.x, a.y + 72.0, a.w, 16.0), 11.5, 400, c.dim);
    a.cut_top(100.0);
    let rows: [(char, Tint, &str); 6] = [
        (g::GLOBE, Tint::Cool, "gh"),
        (g::CALC, Tint::Warm, "10 km to mi"),
        (g::CODE, Tint::Warm, "> Get-Date"),
        (g::SEARCH, Tint::Pink, ":rust"),
        (g::WIFI[4], Tint::Cool, "wifi"),
        (g::TEXT, Tint::Pink, "一言"),
    ];
    let gap = 8.0;
    let grid_w = 520.0f32.min(a.w);
    let left = a.cx() - grid_w / 2.0;
    let cell = (grid_w - 2.0 * gap) / 3.0;
    for (k, (glyph, tint, example)) in rows.into_iter().enumerate() {
        let r = rect(left + (k % 3) as f32 * (cell + gap), a.y + (k / 3) as f32 * 38.0, cell, 32.0);
        ui.p.fill(r, 10.0, c.card);
        ui.p.stroke(r, 10.0, 1.0, c.line);
        ui.spot(r, example, 10.0, Act::SearchExample(example.into()));
        let col = tint_color(&c, tint);
        let mut q = r.inset(8.0, 0.0);
        let tile = q.cut_left(22.0).center(22.0, 22.0);
        ui.p.fill(tile, 6.5, soft(&c, col, 0.18));
        ui.p.icon(glyph, tile, 11.0, col);
        q.cut_left(8.0);
        ui.text(example, q, 12.0, 600, c.text);
    }
    a.cut_top(38.0 * 2.0 + 2.0);
    ui.center(tr("Signs: + files · : web · > PowerShell · @alias tile"), rect(a.x, a.y + 2.0, a.w, 16.0), 11.0, 400, c.faint);
}

fn results(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let foot = a.cut_bottom(FOOT);
    a.cut_bottom(8.0);
    if st.results.is_empty() {
        let (title, sub) = if mode(st) == Mode::Files {
            (tr("No files yet"), smooth_core::search::file_only(st.draft(Field::Search)).unwrap_or("").to_string())
        } else if mode(st) == Mode::Web {
            (tr("Type after : to search the web"), st.draft(Field::Search).to_string())
        } else {
            (tr("Nothing found"), st.draft(Field::Search).to_string())
        };
        ui.empty(a, g::SEARCH, title, &sub);
        footer(ui, foot, None);
        return;
    }
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        row(ui, h, a.cut_top(ROW), i, i == st.selected);
    }
    footer(ui, foot, st.results.get(st.selected));
}

/// The key caps for what can be done now; Enter carries the name of what it will do to the chosen row.
fn footer(ui: &mut Ui, mut foot: Rect, selected: Option<&Hit>) {
    let c = ui.c;
    let label = selected.map_or_else(|| tr("Open").to_string(), |h| primary(ui.st, h).1);
    let admin = selected.is_some_and(|h| h.more.iter().any(|m| matches!(m.2, Act::Admin(_))));
    let mut keys: Vec<(&str, String)> = vec![("Enter", label)];
    if admin {
        keys.push(("Ctrl+Enter", tr("As administrator").into()));
    }
    keys.push(("↑↓", tr("Choose").into()));
    keys.push(("Esc", tr("Close").into()));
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
            let col = tint_color(&ui.c, h.tint);
            ui.p.fill(r, radius, soft(&ui.c, col, 0.18));
            ui.p.icon(*gl, r, glyph, col);
        }
        _ => ui.picture(&h.icon, r.center(real, real)),
    }
}

/// A small pill with the kind of a row in it.
fn chip(ui: &Ui, right: f32, cy: f32, kind: &str, tint: Tint) -> f32 {
    let c = ui.c;
    let col = tint_color(&c, tint);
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

/// A title with the letters that matched lit in the colour of the kind. Accents need not be typed to light them.
fn title_matched(ui: &mut Ui, h: &Hit, r: Rect, size: f32, weight: u16) {
    let c = ui.c;
    let tint = tint_color(&c, h.tint);
    let q = query(ui.st);
    let chars: Vec<char> = h.title.chars().collect();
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
        ui.text(&h.title, r, size, weight, c.text);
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

/// One row of the list: sign, title with its matched letters lit, a line under it, and on the right either the kind
/// or, for a control, the switch itself. The chosen row with more to offer shows a `⋯` for them.
fn row(ui: &mut Ui, h: &Hit, r: Rect, i: usize, selected: bool) {
    let c = ui.c;
    let q = r.inset(0.0, 2.0);
    if selected {
        ui.p.fill(q, 12.0, c.raised);
        ui.p.fill(rect(q.x + 1.0, q.cy() - 9.0, 3.0, 18.0), 1.5, tint_color(&c, h.tint));
        ui.out.ring = Some((q, 12.0));
    }
    let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 12.0, Act::Result(i));
    s.role = Role::Radio(selected);
    s.alt = if h.more.is_empty() { Act::None } else { Act::Open(What::Menu(Menu::HitMore(i))) };
    let tile = rect(q.x + 10.0, q.cy() - 15.0, 30.0, 30.0);
    icon_tile(ui, h, tile, 8.5, 13.5, 26.0);
    let text_x = q.x + 50.0;
    let mut edge = q.right() - 12.0;
    let mut more = None;
    if selected && !h.more.is_empty() {
        let b = rect(edge - 24.0, q.cy() - 11.0, 24.0, 22.0);
        ui.p.icon(g::MORE, b.center(14.0, 14.0), 12.0, c.dim);
        more = Some(b);
        edge -= 28.0;
    }
    match switch_state(ui.st, h) {
        Some(on) => switch(ui, edge, q.cy(), on),
        None => {
            edge -= chip(ui, edge, q.cy(), h.kind, h.tint);
        }
    }
    let t = rect(text_x, q.y, (edge - 10.0 - text_x).max(20.0), q.h);
    if h.sub.is_empty() {
        title_matched(ui, h, rect(t.x, t.y + (t.h - 19.0) / 2.0, t.w, 19.0), 13.5, 600);
    } else {
        title_matched(ui, h, rect(t.x, t.y + 4.0, t.w, 19.0), 13.5, 600);
        ui.text(&h.sub, rect(t.x, t.y + 22.0, t.w, 16.0), 11.0, 400, c.dim);
    }
    if let Some(b) = more {
        let label = tr("More actions");
        ui.spot(b, label, 10.0, Act::Open(What::Menu(Menu::HitMore(i)))).tip = Some(label.into());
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
        // A sign in the middle of a sentence is just a character.
        assert_eq!(mode_of(&mut st, "a + b"), Mode::Normal);
        assert_eq!(mode_of(&mut st, "a : b"), Mode::Normal);
    }
}
