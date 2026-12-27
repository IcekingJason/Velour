//! Search on its own: the box, the rows of results and the card next to them.
//!
//! It opens from the search box on the bar, from Win+S, from the box at the top of Start, or by typing anything
//! while Start is open. `crate::search` decides what goes in the list; this file only paints it: every kind of row
//! has a colour, the letters that matched are lit, and the card says what Enter will do.
use crate::state::*;
use crate::ui::*;
use smooth_compose::{Align, TextStyle};
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 20.0;
pub const ROWS: usize = 8;
const W: f32 = 840.0;
const FIELD_H: f32 = 54.0;
const ROW: f32 = 56.0;
const FOOT: f32 = 26.0;
const CARD_W: f32 = 300.0;
/// The card with a one-line title and a one-line description, its button and nothing else.
const CARD_BASE: f32 = 294.0;
/// Each further thing that can be done with the chosen row.
const EXTRA: f32 = 34.0;
/// Title, the examples and their hint, before anything is typed.
const EMPTY_H: f32 = 322.0;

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
    let strip = if mode(st) == Mode::Normal { 0.0 } else { 36.0 };
    let rows = st.results.len().clamp(1, ROWS) as f32;
    let side = st.results.get(st.selected).map_or(CARD_BASE, |h| CARD_BASE + h.more.len().min(4) as f32 * EXTRA);
    let list = (rows * ROW).max(side);
    (w, PAD + FIELD_H + 10.0 + strip + list + 12.0 + FOOT + PAD)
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
        return;
    }
    if mode(st) != Mode::Normal {
        mode_strip(ui, a.cut_top(26.0));
        a.cut_top(10.0);
    }
    results(ui, a);
}

/// The pill at the top: the magnifier, the words and, when there are any, a button to empty it.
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
    let mut inner = r.inset(18.0, 0.0);
    let ic = inner.cut_left(20.0).center(18.0, 18.0);
    ui.p.icon(g::SEARCH, ic, 16.0, if on { c.accent } else { c.dim });
    inner.cut_left(10.0);
    if !st.draft(Field::Search).is_empty() {
        let b = inner.cut_right(30.0).center(26.0, 26.0);
        ui.p.fill(b, 13.0, c.track);
        ui.p.icon(g::CLOSE, b, 10.0, c.dim);
        let clear = tr("Clear");
        ui.spot(b, clear, 13.0, Act::SearchExample(String::new())).tip = Some(clear.into());
        inner.cut_right(8.0);
    }
    ui.edit(inner, Field::Search, placeholder, 15.5);
}

/// A sign in front picks a mode; this little pill says which one, in its own colour.
fn mode_strip(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let (glyph, label, tint, sub) = match mode(st) {
        Mode::Files => (g::FILE, tr("Files only"), Tint::Cool, if st.cfg.search.everything { "Everything".to_string() } else { String::new() }),
        Mode::Web => (g::GLOBE, tr("Web"), Tint::Pink, st.cfg.search.engine.name().to_string()),
        Mode::Shell => (g::CODE, tr("PowerShell"), Tint::Warm, tr("Run in PowerShell").to_string()),
        Mode::Normal => return,
    };
    let col = tint_color(&c, tint);
    let w = 12.0 + 16.0 + 7.0 + ui.p.measure(label, 12.0, 600) + 12.0;
    let pill = rect(r.x, r.cy() - 13.0, w, 26.0);
    ui.p.fill(pill, 13.0, soft(&c, col, 0.17));
    let mut p = pill.inset(11.0, 0.0);
    ui.p.icon(glyph, p.cut_left(16.0).center(15.0, 15.0), 13.0, col);
    p.cut_left(7.0);
    ui.text(label, p, 12.0, 600, col);
    if !sub.is_empty() {
        let mut rest = r;
        rest.cut_left(w + 10.0);
        ui.text(&sub, rest, 11.5, 400, c.faint);
    }
}

/// Nothing typed yet: what this box finds, as a handful of cards. Clicking one searches for it at once.
fn examples(ui: &mut Ui, mut a: Rect) {
    let c = ui.c;
    let halo = rect(a.cx() - 34.0, a.y + 2.0, 68.0, 68.0);
    ui.p.fill(halo, 34.0, soft(&c, c.accent, 0.15));
    ui.p.stroke(halo, 34.0, 1.0, c.accent.alpha(0.22));
    ui.p.icon(g::SEARCH, halo.center(44.0, 44.0), 26.0, c.accent);
    ui.center(tr("Search apps, files and the web"), rect(a.x, a.y + 82.0, a.w, 24.0), 16.5, 600, c.text);
    ui.center(tr("Also finds to-dos, copied things, notifications and controls."), rect(a.x, a.y + 110.0, a.w, 18.0), 12.0, 400, c.dim);
    a.cut_top(142.0);
    let rows: [(char, Tint, &str, &str); 6] = [
        (g::GLOBE, Tint::Cool, "gh", tr("Site")),
        (g::CALC, Tint::Warm, "10 km to mi", tr("Convert")),
        (g::CODE, Tint::Warm, "> Get-Date", tr("PowerShell")),
        (g::SEARCH, Tint::Pink, ":rust", tr("Suggestion")),
        (g::WIFI[4], Tint::Cool, "wifi", tr("Control")),
        (g::TEXT, Tint::Pink, "一言", tr("A quote")),
    ];
    let grid_w = 580.0f32.min(a.w);
    let left = a.cx() - grid_w / 2.0;
    let cell = (grid_w - 10.0) / 2.0;
    for (k, (glyph, tint, example, what)) in rows.into_iter().enumerate() {
        let r = rect(left + (k % 2) as f32 * (cell + 10.0), a.y + (k / 2) as f32 * 46.0, cell, 38.0);
        ui.p.fill(r, 12.0, c.card);
        ui.p.stroke(r, 12.0, 1.0, c.line);
        ui.spot(r, &format!("{example}: {what}"), 12.0, Act::SearchExample(example.into()));
        let col = tint_color(&c, tint);
        let mut q = r.inset(10.0, 0.0);
        let tile = q.cut_left(24.0).center(24.0, 24.0);
        ui.p.fill(tile, 7.0, soft(&c, col, 0.18));
        ui.p.icon(glyph, tile, 12.0, col);
        q.cut_left(9.0);
        let ww = ui.p.measure(what, 10.5, 600) + 2.0;
        ui.right(what, q.cut_right(ww), 10.5, 600, col);
        q.cut_right(6.0);
        ui.text(example, q, 12.5, 600, c.text);
    }
    a.cut_top(46.0 * 3.0 + 14.0);
    ui.center(tr("Signs: “+” finds files only, “:” asks the web, “>” runs a command in PowerShell, “@alias” opens a pinned tile."), rect(a.x, a.y, a.w, 18.0), 11.5, 400, c.faint);
}

fn results(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let foot = a.cut_bottom(FOOT);
    a.cut_bottom(12.0);
    let side = a.cut_right(CARD_W.min(a.w * 0.4));
    a.cut_right(16.0);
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
    if let Some(h) = st.results.get(st.selected) {
        closer(ui, h, side);
    }
}

/// A variable-width text on a thin strip: the key caps for what can be done now, and the chosen row's first action.
fn footer(ui: &mut Ui, mut foot: Rect, selected: Option<&Hit>) {
    let c = ui.c;
    let label = selected.map_or_else(|| tr("Open").to_string(), |h| primary(ui.st, h).1);
    let admin = selected.is_some_and(|h| h.more.iter().any(|m| matches!(m.2, Act::Admin(_))));
    let mut keys: Vec<(&str, String)> = vec![("Enter", label)];
    if admin {
        keys.push(("Ctrl + Enter", tr("As administrator").into()));
    }
    keys.push(("↑ ↓", tr("Choose").into()));
    keys.push(("Esc", tr("Close").into()));
    for (key, what) in keys {
        let kw = ui.p.measure(key, 10.5, 600) + 14.0;
        if foot.w < kw + 30.0 {
            break;
        }
        let kr = rect(foot.x, foot.cy() - 11.0, kw, 22.0);
        ui.p.fill(kr, 7.0, c.raised);
        ui.p.stroke(kr, 7.0, 1.0, c.line);
        ui.center(key, kr, 10.5, 600, c.dim);
        foot.cut_left(kw + 7.0);
        let ww = ui.p.measure(&what, 11.5, 400) + 16.0;
        ui.text(&what, rect(foot.x, foot.y, ww.min(foot.w), foot.h), 11.5, 400, c.faint);
        foot.cut_left(ww.min(foot.w));
    }
}

/// The words on the main button of the card: what Enter does to the chosen row.
fn primary(st: &State, h: &Hit) -> (Option<char>, String) {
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
        Act::Set(_) if is_control && h.title == tr("Quiet") => (None, if st.cfg.alerts.do_not_disturb { tr("Turn off") } else { tr("Turn on") }.into()),
        Act::Set(_) if is_control => (None, tr("Switch").into()),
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
    let w = ui.p.measure(kind, 10.5, 600) + 16.0;
    let r = rect(right - w, cy - 10.5, w, 21.0);
    ui.p.fill(r, 10.5, soft(&c, col, 0.17));
    ui.center(kind, r, 10.5, 600, col);
    w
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
            let better = mark.is_none_or(|(old, _)| at < old);
            if better {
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

/// Centred text that may wrap, at most `lines` lines. Returns the height it took.
fn centered(ui: &mut Ui, text: &str, r: Rect, size: f32, weight: u16, color: Color, lines: usize) -> f32 {
    let lh = size * 1.32;
    let h = ui.p.shared().measure(text, size, weight, Some(r.w)).1.min(lh * lines as f32) + 1.0;
    ui.p.clip(rect(r.x, r.y, r.w, h));
    ui.p.text(text, rect(r.x, r.y, r.w, h + 1.0), TextStyle { size, weight, align: Align::Center, color, wrap: true });
    ui.p.unclip();
    h
}

/// One row of the list: sign, title with its matched letters lit, a line under it, and the kind at the right.
fn row(ui: &mut Ui, h: &Hit, r: Rect, i: usize, selected: bool) {
    let c = ui.c;
    let q = r.inset(0.0, 3.0);
    if selected {
        ui.p.fill(q, 14.0, c.raised);
        ui.p.fill(rect(q.x + 1.0, q.cy() - 10.0, 3.0, 20.0), 1.5, tint_color(&c, h.tint));
    }
    if selected {
        ui.out.ring = Some((q, 14.0));
    }
    let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
    s.role = Role::Radio(selected);
    s.alt = match (&h.act, &h.icon) {
        (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
        (_, IconRef::File(p)) if !p.starts_with("preview:") => Act::Open(What::Menu(Menu::File(p.clone()))),
        _ => Act::None,
    };
    let tile = rect(q.x + 11.0, q.cy() - 18.0, 36.0, 36.0);
    icon_tile(ui, h, tile, 10.0, 16.0, 32.0);
    let mut t = rect(q.x + 59.0, q.y, q.w - 59.0 - 12.0, q.h);
    let cw = ui.p.measure(h.kind, 10.5, 600) + 16.0;
    chip(ui, t.right(), q.cy(), h.kind, h.tint);
    t.cut_right(cw + 10.0);
    if h.sub.is_empty() {
        title_matched(ui, h, rect(t.x, t.y + (t.h - 22.0) / 2.0, t.w, 22.0), 14.0, 600);
    } else {
        title_matched(ui, h, rect(t.x, t.y + 7.0, t.w, 21.0), 14.0, 600);
        ui.text(&h.sub, rect(t.x, t.y + 28.0, t.w, 17.0), 11.5, 400, c.dim);
    }
}

/// The card next to the list: the chosen row in full, what Enter does and everything else that can be done.
fn closer(ui: &mut Ui, h: &Hit, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let tint = tint_color(&c, h.tint);
    ui.p.fill(r, 18.0, c.card);
    ui.p.stroke(r, 18.0, 1.0, c.line);
    let mut s = r.inset(16.0, 16.0);
    // The sign, large, on a soft tile of its colour.
    let top = s.cut_top(76.0);
    let tile = rect(top.cx() - 36.0, top.y + 2.0, 72.0, 72.0);
    match &h.icon {
        IconRef::Glyph(gl) => {
            ui.p.fill(rect(tile.x - 6.0, tile.y - 6.0, 84.0, 84.0), 26.0, soft(&c, tint, 0.09));
            ui.p.fill(tile, 21.0, soft(&c, tint, 0.20));
            ui.p.icon(*gl, tile, 30.0, tint);
        }
        _ => ui.picture(&h.icon, tile.center(68.0, 68.0)),
    }
    s.cut_top(14.0);
    let th = centered(ui, &h.title, rect(s.x, s.y, s.w, 24.0 * 2.0), 16.0, 600, c.text, 2);
    s.cut_top(th + 8.0);
    let kw = ui.p.measure(h.kind, 10.5, 600) + 16.0;
    chip(ui, s.cx() + kw / 2.0, s.y + 10.5, h.kind, h.tint);
    s.cut_top(25.0);
    if !h.sub.is_empty() {
        s.cut_top(4.0);
        let sh = centered(ui, &h.sub, rect(s.x, s.y, s.w, 17.0 * 2.0), 12.0, 400, c.dim, 2);
        s.cut_top(sh);
    }
    s.cut_top(12.0);
    let (glyph, label) = primary(st, h);
    ui.button(s.cut_top(38.0), glyph, &label, Kind::Primary, Act::Result(st.selected));
    s.cut_top(6.0);
    for (gl, l, act) in &h.more {
        if s.h < EXTRA {
            break;
        }
        let line = s.cut_top(EXTRA - 2.0).inset(0.0, 1.0);
        let bad = *gl == g::DELETE;
        ui.spot(line, l, 10.0, act.clone());
        let mut q = line.inset(8.0, 0.0);
        ui.p.icon(*gl, q.cut_left(18.0).center(16.0, 16.0), 13.0, if bad { c.bad } else { c.dim });
        q.cut_left(8.0);
        ui.text(l, q, 12.5, 400, if bad { c.bad } else { c.text });
        s.cut_top(2.0);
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
