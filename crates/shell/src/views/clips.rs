//! What was copied: a compact single-column list in the manner of the Search panel, with a closer look at what is
//! chosen as a drawer right inside its row, and the card of a screenshot that was just taken.
//!
//! One panel 500 px wide: a rounded search field, quiet sort chips, rows 46 px high with a tinted sign, the title
//! with the letters that matched lit, a line under it and a chip naming its kind (a pin when kept). The chosen row
//! opens in place: a picture shows itself as a small thumbnail, and what can be done with the item sits next to it as
//! pill buttons — whatever does not fit stays behind `⋯` and in the right-click menu. The footer says what the keys do.
use super::home::ago;
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::{pair, plural, tr};
use smooth_core::stash::{Sort, StashItem, StashKind};
use smooth_core::{rect, Rect};

const W: f32 = 500.0;
const PAD: f32 = 14.0;
const FIELD_H: f32 = 46.0;
const ROW: f32 = 46.0;
const DRAWER: f32 = 46.0;
/// A picture's chosen row opens into a large preview with its actions below, like the Search results.
const PREVIEW_H: f32 = 132.0;
const PREVIEW_DRAWER: f32 = 172.0;
/// Words and codes show a short preview of their content above the actions.
const TEXT_PREVIEW_H: f32 = 54.0;
const TEXT_DRAWER: f32 = 94.0;
const FOOT: f32 = 22.0;
const CHIPS_H: f32 = 26.0;
const ROWS: usize = 6;
const HEAD: f32 = 24.0;
/// How many rows Page Up and Page Down go.
pub const PAGE: usize = 6;

/// How many of those in the list are kept for good; they come first.
fn pins(st: &State) -> usize {
    st.clips.iter().take_while(|id| st.stash.get(**id).is_some_and(|i| i.pinned)).count()
}
/// How many small labels divide the list: Kept, Recent, or both.
fn heads(st: &State) -> usize {
    let p = pins(st);
    if p == 0 {
        0
    } else if p < st.clips.len() {
        2
    } else {
        1
    }
}
fn chosen(st: &State) -> Option<&StashItem> {
    st.clips.get(st.selected).and_then(|id| st.stash.get(*id))
}
/// How much taller the chosen row grows: a picture gets a large preview, words and codes a content preview.
fn drawer_h(i: &StashItem) -> f32 {
    if i.face().is_some() {
        PREVIEW_DRAWER
    } else {
        match &i.kind {
            StashKind::Text(_) | StashKind::Code { .. } => TEXT_DRAWER,
            _ => DRAWER,
        }
    }
}
fn body_height(st: &State) -> f32 {
    st.clips.len() as f32 * ROW + heads(st) as f32 * HEAD + chosen(st).map_or(0.0, drawer_h)
}
/// The most of the list shown before it scrolls: six rows and the drawer of the chosen one, with room for the labels.
fn body_most() -> f32 {
    ROWS as f32 * ROW + PREVIEW_DRAWER + 2.0 * HEAD
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let w = W.min(ctx.w - 24.0);
    if st.clips.is_empty() {
        return (w, ctx.fit(PAD + FIELD_H + 10.0 + 132.0 + PAD, 24.0));
    }
    let shown = body_height(st).min(body_most());
    (w, ctx.fit(PAD + FIELD_H + 10.0 + CHIPS_H + 8.0 + shown + 8.0 + FOOT + PAD, 24.0))
}

pub fn draw(ui: &mut Ui) {
    let st = ui.st;
    let mut a = ui.p.area().inset(PAD, PAD);
    search_field(ui, a.cut_top(FIELD_H));
    a.cut_top(10.0);
    if st.clips.is_empty() {
        let q = st.query(Field::Clips);
        if !q.trim().is_empty() {
            ui.empty(a, g::SEARCH, tr("Nothing found"), &q);
        } else if !st.cfg.feeds.clipboard {
            ui.empty(rect(a.x, a.y + 6.0, a.w, a.h - 44.0), g::STASH, tr("What you copy is not remembered"), tr("You decide that in the settings, under Privacy"));
            ui.button(rect(a.cx() - 80.0, a.cy() + 26.0, 160.0, 32.0), None, tr("Open settings"), Kind::Normal, Act::Open(What::Settings(Page::Privacy)));
        } else {
            ui.empty(a, g::STASH, tr("Nothing here yet"), tr("What you copy waits here for you"));
        }
        return;
    }
    sorts(ui, a.cut_top(CHIPS_H));
    a.cut_top(8.0);
    let foot = a.cut_bottom(FOOT);
    a.cut_bottom(8.0);
    footer(ui, foot);
    ui.out.body = Some((a, body_height(st)));
}

fn sort_name(s: Sort) -> &'static str {
    match s {
        Sort::All => tr("All"),
        Sort::Pictures => tr("Pictures"),
        Sort::Texts => tr("Texts"),
        Sort::Files => tr("Files"),
    }
}

/// The rounded search field, shaped like the one in the Search panel: accent ring while the caret is in it, a clear
/// button once something is typed.
fn search_field(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let on = st.field == Some(Field::Clips);
    let radius = r.h / 2.0;
    ui.p.fill(r, radius, if on { c.raised } else { c.well });
    ui.p.stroke(r, radius, 1.0, c.line);
    if on {
        ui.p.stroke(r, radius, 1.5, c.accent.alpha(if c.dark { 0.6 } else { 0.7 }));
    }
    let placeholder = tr("Search what you copied");
    let s = ui.spot(r, placeholder, radius, Act::Field(Field::Clips));
    s.role = Role::Field;
    s.glow = None;
    let mut inner = r.inset(15.0, 0.0);
    ui.p.icon(g::SEARCH, inner.cut_left(19.0).center(17.0, 17.0), 15.0, if on { c.accent } else { c.dim });
    inner.cut_left(9.0);
    if !st.query(Field::Clips).is_empty() {
        let b = inner.cut_right(28.0).center(24.0, 24.0);
        ui.p.fill(b, 12.0, c.track);
        ui.p.icon(g::CLOSE, b, 9.5, c.dim);
        let clear = tr("Clear");
        ui.spot(b, clear, 12.0, Act::ClipsSearchClear).tip = Some(clear.into());
        inner.cut_right(6.0);
    }
    ui.edit(inner, Field::Clips, placeholder, 15.0);
}

/// The sorts as quiet chips on the left, the way the Search panel carries a mode chip; the button that clears what is
/// not kept sits on the right.
fn sorts(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut x = r.x;
    for s in Sort::ALL {
        let label = sort_name(s);
        let on = s == st.sort;
        let w = ui.p.measure(label, 11.5, if on { 600 } else { 500 }) + 22.0;
        let q = rect(x, r.y + 1.0, w, 24.0);
        if on {
            ui.p.fill(q, 12.0, super::search::soft(&c, c.accent, 0.20));
            ui.center(label, q, 11.5, 600, c.accent);
        } else {
            ui.p.fill(q, 12.0, c.well);
            ui.center(label, q, 11.5, 500, c.dim);
        }
        ui.spot(q, label, 12.0, Act::Sort(s)).role = Role::Radio(on);
        x += w + 6.0;
    }
    // What is kept for good stays, so there has to be something else to clear.
    if st.clips.iter().any(|id| st.stash.get(*id).is_some_and(|i| !i.pinned)) {
        let b = rect(r.right() - 24.0, r.y + 1.0, 24.0, 24.0);
        ui.p.fill(b, 12.0, c.track);
        ui.p.icon(g::DELETE, b, 10.5, c.dim);
        let clear = tr("Clear everything");
        ui.spot(b, clear, 12.0, Act::StashClear).tip = Some(clear.into());
    }
}

/// The key caps for what can be done from the keyboard; Enter pastes, the rest are one line away.
fn footer(ui: &mut Ui, mut foot: Rect) {
    let (st, c) = (ui.st, ui.c);
    let keep = match chosen(st) {
        Some(i) if i.pinned => tr("Unpin"),
        _ => tr("Keep"),
    };
    let keys: [(&str, &str); 5] = [("Enter", tr("Paste")), ("Ctrl+Enter", tr("Only copy")), ("Ctrl+P", keep), ("Del", tr("Delete")), ("Esc", tr("Close"))];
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
        let ww = ui.p.measure(what, 11.0, 400) + 14.0;
        ui.text(what, rect(foot.x, foot.y, ww.min(foot.w), foot.h), 11.0, 400, c.faint);
        foot.cut_left(ww.min(foot.w));
    }
}

pub fn body(ui: &mut Ui) {
    let st = ui.st;
    let a = ui.p.area();
    let pins = pins(st);
    let selected = st.selected;
    let query = st.query(Field::Clips).trim().to_string();
    let mut y = a.y;
    for (n, id) in st.clips.iter().enumerate() {
        if pins > 0 && (n == 0 || n == pins) {
            let label = if n == 0 { tr("Kept") } else { tr("Recent") };
            ui.text(label, rect(a.x, y, a.w, HEAD).inset(6.0, 0.0), 11.0, 600, ui.c.faint);
            y += HEAD;
        }
        let Some(item) = st.stash.get(*id) else { continue };
        let on = n == selected;
        let height = ROW + if on { drawer_h(item) } else { 0.0 };
        row(ui, item, rect(a.x, y, a.w, height), on, &query);
        y += height;
    }
}

/// What a copied thing is and the colour of its kind, the same words and colours the Search list uses for the stash.
fn kind_of(i: &StashItem) -> (&'static str, Tint) {
    match &i.kind {
        StashKind::Text(_) if i.link().is_some() => (tr("Web"), Tint::Pink),
        StashKind::Text(_) => (tr("Text"), Tint::Pink),
        StashKind::Code { .. } => (tr("Code"), Tint::Warm),
        StashKind::Image(_) if i.shot() => (tr("Screenshot"), Tint::Violet),
        StashKind::Image(_) => (tr("Picture"), Tint::Violet),
        StashKind::Files(_) => (tr("File"), Tint::Mint),
    }
}

/// What can be done with an item besides pasting it (which Enter does): the drawer pills, in order. Whatever does not
/// fit stays behind `⋯` and in `Menu::Stash`, which has the same actions.
fn actions(i: &StashItem) -> Vec<(char, &'static str, Act)> {
    let mut v = vec![(g::COPY, tr("Only copy"), Act::StashCopy(i.id))];
    match &i.kind {
        StashKind::Image(p) => v.extend([(g::EDIT, tr("Draw on it"), Act::Edit(p.clone())), (g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone()))]),
        StashKind::Files(f) => v.extend(f.first().map(|f| (g::FOLDER, tr("Show in folder"), Act::Reveal(f.clone())))),
        StashKind::Text(_) => v.extend(i.link().map(|l| (g::GLOBE, tr("Open link"), Act::Url(l.into())))),
        StashKind::Code { .. } => {}
    }
    v.push(if i.pinned { (g::UNPIN, tr("Unpin"), Act::StashPin(i.id)) } else { (g::PIN, tr("Keep"), Act::StashPin(i.id)) });
    v.push((g::DELETE, tr("Delete"), Act::StashDelete(i.id)));
    v
}

/// One row of the compact list. At rest: sign, title with its matched letters lit, a line under it, and on the right
/// the kind as a chip (and a pin when kept). The chosen row opens a drawer inside the same card: a thumbnail for a
/// picture and the action pills next to it.
fn row(ui: &mut Ui, i: &StashItem, r: Rect, selected: bool, query: &str) {
    let (st, c) = (ui.st, ui.c);
    let q = r.inset(0.0, 2.0);
    let top = rect(q.x, q.y, q.w, ROW - 4.0);
    let (label, tint) = kind_of(i);
    if selected {
        ui.p.fill(q, 12.0, c.raised);
        ui.p.fill(rect(q.x + 1.0, top.cy() - 9.0, 3.0, 18.0), 1.5, super::search::tint_color(&c, tint));
        ui.out.ring = Some((q, 12.0));
    }
    let actions = actions(i);
    let thumb = i.face().is_some();
    let pills = if selected { super::search::fit_pills(ui.p.shared(), &actions, thumb) } else { vec![] };
    let overflow = selected && pills.len() < actions.len();
    let (title, when) = (super::clips::title(i), ago(st, i.at));
    let sub = [when.as_str(), about(i).as_str()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
    let s = ui.spot(top, &format!("{title}, {when}"), 12.0, Act::Paste(i.id));
    s.role = Role::Radio(selected);
    s.alt = Act::Open(What::Menu(Menu::Stash(i.id)));
    s.take = Some(i.id);
    // Off screen: no need to paint it, but the place belongs to the list all the same.
    if !ui.p.sees(q) {
        return;
    }
    let tile = rect(top.x + 10.0, top.cy() - 15.0, 30.0, 30.0);
    row_tile(ui, i, tile);
    let text_x = top.x + 50.0;
    let mut edge = top.right() - 12.0;
    let mut more = None;
    if overflow {
        let b = rect(edge - 24.0, top.cy() - 11.0, 24.0, 22.0);
        ui.p.icon(g::MORE, b.center(14.0, 14.0), 12.0, c.dim);
        more = Some(b);
        edge -= 28.0;
    }
    if i.pinned {
        let p = rect(edge - 18.0, top.cy() - 7.0, 14.0, 14.0);
        ui.p.icon(g::PIN, p, 12.0, c.accent);
        edge -= 22.0;
    }
    edge -= super::search::chip(ui, edge, top.cy(), label, tint);
    let t = rect(text_x, top.y, (edge - 10.0 - text_x).max(20.0), top.h);
    super::search::title_matched(ui, &title, query, tint, rect(t.x, t.y + 4.0, t.w, 19.0), 13.5, 600);
    let sr = rect(t.x, t.y + 22.0, t.w, 16.0);
    ui.p.clip(sr);
    ui.text(&sub, sr, 11.0, 400, c.dim);
    ui.p.unclip();
    if let Some(b) = more {
        let label = tr("More actions");
        ui.spot(b, label, 10.0, Act::Open(What::Menu(Menu::Stash(i.id)))).tip = Some(label.into());
    }
    if selected {
        // The drawer sits under the words of the row, inside the same card — as on the Search panel.
        let mut d = rect(q.x + 12.0, q.y + ROW - 2.0, q.w - 24.0, drawer_h(i) - 6.0);
        if let Some(face) = i.face() {
            // A picture grows into a large preview, with its actions in a row underneath (as in Search).
            let area = rect(d.x, d.y, d.w, PREVIEW_H);
            ui.p.fill(area, 12.0, c.track);
            let big = format!("{}{}", crate::icons::BIG, face);
            let shown = ui.st.icon(&big).or_else(|| ui.st.icon(&format!("preview:{face}")));
            match shown {
                Some(b) => ui.p.image_fit(&b, area.inset(3.0, 3.0), 1.0),
                None => {
                    ui.p.icon(g::PICTURE, area, 26.0, c.faint);
                }
            }
            ui.p.stroke(area, 12.0, 1.0, c.line);
            d.cut_top(PREVIEW_H + 8.0);
        } else {
            match &i.kind {
                StashKind::Text(_) => {
                    let area = rect(d.x, d.y, d.w, TEXT_PREVIEW_H);
                    ui.p.fill(area, 10.0, c.track);
                    if let Some(col) = i.color() {
                        ui.p.fill(area, 10.0, col);
                        ui.center(&i.line(), area, 15.0, 600, smooth_core::color::ink_on(col));
                    } else {
                        let raw = i.line();
                        let content = if raw.trim().is_empty() { tr("Text").to_string() } else { raw };
                        let inner = area.inset(10.0, 6.0);
                        ui.p.clip(inner);
                        ui.para(&content, inner, 11.5, c.dim);
                        ui.p.unclip();
                    }
                    d.cut_top(TEXT_PREVIEW_H + 8.0);
                }
                StashKind::Code { code, from } => {
                    let area = rect(d.x, d.y, d.w, TEXT_PREVIEW_H);
                    ui.p.fill(area, 10.0, c.track);
                    ui.center(&super::bar::spaced(code), rect(area.x, area.y + 6.0, area.w, 26.0), 20.0, 600, c.text);
                    ui.center(&tr("Code from {}").replace("{}", from), rect(area.x, area.y + 31.0, area.w, 15.0), 10.5, 400, c.dim);
                    d.cut_top(TEXT_PREVIEW_H + 8.0);
                }
                _ => {}
            }
        }
        super::search::draw_pills(ui, &actions, &pills, d, None, tint);
    }
}

/// The sign of a row, in the same manner as the Search list: real pictures show themselves, the rest stand on a soft
/// square in the colour of their kind.
fn row_tile(ui: &Ui, i: &StashItem, r: Rect) {
    let c = ui.c;
    let (_, tint) = kind_of(i);
    let col = super::search::tint_color(&c, tint);
    if let Some(p) = i.face() {
        if let Some(b) = ui.st.icon(&format!("preview:{p}")) {
            ui.p.image(&b, r, 8.5, 1.0);
            ui.p.stroke(r, 8.5, 1.0, c.line);
        } else {
            ui.p.fill(r, 8.5, super::search::soft(&c, col, 0.18));
            ui.p.icon(g::PICTURE, r, 13.5, col);
        }
        return;
    }
    if let StashKind::Files(f) = &i.kind {
        ui.picture(&IconRef::File(f.first().cloned().unwrap_or_default()), r.center(26.0, 26.0));
        return;
    }
    if let StashKind::Text(_) = &i.kind {
        if let Some(color) = i.color() {
            ui.p.fill(r.inset(1.0, 1.0), 8.0, color);
            ui.p.stroke(r.inset(1.0, 1.0), 8.0, 1.0, c.line);
            return;
        }
    }
    let glyph = match &i.kind {
        StashKind::Text(_) if i.link().is_some() => g::LINK,
        StashKind::Text(_) => g::TEXT,
        StashKind::Code { .. } => g::KEY,
        StashKind::Image(_) => g::PICTURE,
        StashKind::Files(_) => g::FILE,
    };
    ui.p.fill(r, 8.5, super::search::soft(&c, col, 0.18));
    ui.p.icon(glyph, r, 13.5, col);
}

fn base(path: &str) -> &str {
    path.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or(path)
}
/// What a copied thing is called.
pub fn title(i: &StashItem) -> String {
    match &i.kind {
        StashKind::Text(_) => match i.link() {
            Some(l) => l.split_once("://").map_or(l, |x| x.1).trim_start_matches("www.").trim_end_matches('/').to_string(),
            None => i.line(),
        },
        StashKind::Files(f) => {
            let first = f.first().map(|f| base(f)).unwrap_or_default();
            if f.len() > 1 {
                format!("{first} +{}", f.len() - 1)
            } else {
                first.to_string()
            }
        }
        StashKind::Image(_) if i.shot() => tr("Screenshot").into(),
        StashKind::Image(_) => tr("Picture").into(),
        StashKind::Code { code, .. } => super::bar::spaced(code),
    }
}
/// A few words more.
pub fn about(i: &StashItem) -> String {
    match &i.kind {
        StashKind::Image(_) => i.picture.map_or(String::new(), |p| smooth_core::i18n::together(format!("{} × {}", p.w, p.h))),
        StashKind::Code { from, .. } => tr("Code from {}").replace("{}", from),
        StashKind::Text(t) => match t.chars().filter(|c| !c.is_whitespace()).count() {
            n if n > 60 && i.link().is_none() => plural(n as u64, "character", "characters"),
            _ => String::new(),
        },
        StashKind::Files(f) => f.first().and_then(|f| f.rsplit_once(['\\', '/'])).map(|(dir, _)| base(dir).to_string()).unwrap_or_default(),
    }
}
/// The small picture of it: itself, its icon, its colour, or a sign.
pub fn tile(ui: &Ui, i: &StashItem, r: Rect, radius: f32) {
    let c = ui.c;
    if !ui.p.sees(r) {
        return;
    }
    let sign = match &i.kind {
        _ if i.face().is_some() => match i.face().and_then(|p| ui.st.icon(&format!("preview:{p}"))) {
            Some(b) => {
                ui.p.image(&b, r, radius, 1.0);
                return ui.p.stroke(r, radius, 1.0, c.line);
            }
            None => g::PICTURE,
        },
        StashKind::Text(_) if i.link().is_some() => g::LINK,
        StashKind::Text(_) => match i.color() {
            Some(col) => {
                ui.p.fill(r, radius, col);
                return ui.p.stroke(r, radius, 1.0, c.line);
            }
            None => g::TEXT,
        },
        StashKind::Code { .. } => g::KEY,
        StashKind::Files(f) => {
            let s = (r.h * 0.74).min(34.0);
            return ui.picture(&IconRef::File(f.first().cloned().unwrap_or_default()), r.center(s, s));
        }
        StashKind::Image(_) => g::PICTURE,
    };
    ui.plate(r, radius, c.track);
    ui.p.icon(sign, r, (r.h * 0.4).min(22.0), c.dim);
}

const SHOT_W: f32 = 380.0;
const SHOT_PAD: f32 = 10.0;
const SHOT_FOOT: f32 = 40.0;

fn shot_item(st: &State) -> Option<&StashItem> {
    st.stash.get(st.shot?.id)
}
pub fn shot_size(st: &State) -> (f32, f32) {
    let shape = shot_item(st).and_then(|i| i.picture).map_or(0.6, |p| p.h as f32 / p.w.max(1) as f32);
    (SHOT_W, SHOT_PAD + ((SHOT_W - 2.0 * SHOT_PAD) * shape).clamp(96.0, 250.0).round() + 8.0 + SHOT_FOOT + SHOT_PAD)
}
/// The screenshot preview, ready to drag away, draw on, keep or delete.
pub fn shot(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let Some(i) = shot_item(st) else { return };
    let Some(p) = i.face() else { return };
    let mut a = ui.p.area().inset(SHOT_PAD, SHOT_PAD);
    let mut foot = a.cut_bottom(SHOT_FOOT);
    a.cut_bottom(8.0);
    ui.p.fill(a, 18.0, c.well);
    if let Some(b) = st.icon(&format!("{}{p}", crate::icons::BIG)) {
        let (w, h) = (b.w as f32, b.h as f32);
        let k = (a.w / w).min(a.h / h).min(2.0);
        let r = a.center(w * k, h * k);
        ui.p.image(&b, r, if r.h > a.h - 2.0 && r.w > a.w - 2.0 { 18.0 } else { 6.0 }, 1.0);
    }
    let s = ui.spot(a, &pair(tr("Screenshot"), tr("Draw on it")), 18.0, Act::Edit(p.into()));
    s.alt = Act::Open(What::Menu(Menu::Stash(i.id)));
    s.take = Some(i.id);
    // Light over it would only dull the picture.
    s.glow = None;
    let keep = if i.pinned { (g::UNPIN, tr("Unpin")) } else { (g::PIN, tr("Keep")) };
    let read = (st.reads == Some(true)).then(|| (g::TEXT, tr("Copy the text in it"), Act::Words(p.into())));
    for (glyph, label, act) in [
        (g::DELETE, tr("Delete"), Act::StashDelete(i.id)),
        (keep.0, keep.1, Act::StashPin(i.id)),
        (g::FOLDER, tr("Show in folder"), Act::Reveal(p.into())),
        (g::EDIT, tr("Draw on it"), Act::Edit(p.into())),
    ]
    .into_iter()
    .chain(read)
    {
        ui.icon_button(foot.cut_right(36.0).center(34.0, 34.0), glyph, label, act);
    }
    foot.cut_left(8.0);
    foot.cut_right(4.0);
    ui.text(tr("Drag it anywhere"), rect(foot.x, foot.y + 3.0, foot.w, 19.0), 13.0, 600, c.text);
    ui.text(&about(i), rect(foot.x, foot.y + 21.0, foot.w, 16.0), 11.5, 400, c.dim);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        State::new(Default::default(), look)
    }
    fn ctx(w: f32, h: f32) -> Ctx {
        Ctx { apps: 0, monitor: 0, w, h, keyboard: None }
    }
    /// Puts these items straight into the stash, newest first; `push` would fold equal kinds together.
    fn fill(st: &mut State, kinds: Vec<StashKind>) {
        let n = kinds.len() as i64;
        st.stash.items = kinds.into_iter().enumerate().map(|(i, kind)| StashItem { id: i as u64 + 1, at: 1_700_000_000 + (n - i as i64) * 60, pinned: false, kind, picture: None }).collect();
        st.clips = st.stash.find("", Sort::All);
        st.selected = st.newest();
    }

    #[test]
    fn the_clipboard_page_is_a_compact_single_column_like_search() {
        let mut st = state();
        // Nothing copied yet: the small empty card, narrower than the desktop.
        let (w0, h0) = size(&st, ctx(1920.0, 1080.0));
        assert_eq!(w0, 500.0);
        assert!(h0 < 240.0);
        // It never grows wider than the screen allows.
        assert_eq!(size(&st, ctx(420.0, 800.0)).0, 396.0);
        // One item, chosen: a row and its inline drawer; more items make it taller, up to six rows and the drawer.
        fill(&mut st, vec![StashKind::Text("hello from the clipboard".into())]);
        let (_, one) = size(&st, ctx(1920.0, 1080.0));
        assert_eq!(body_height(&st), ROW + TEXT_DRAWER);
        assert!(one > h0 && one < 300.0);
        // A chosen picture gets a real preview drawer, not a tiny square.
        fill(&mut st, vec![StashKind::Image("a.png".into())]);
        assert_eq!(body_height(&st), ROW + PREVIEW_DRAWER);
        assert!(size(&st, ctx(1920.0, 1080.0)).1 < 400.0);
        // Back to text for the taller list checks below.
        fill(&mut st, vec![StashKind::Text("hello from the clipboard".into())]);
        fill(&mut st, (0..12).map(|i| if i == 0 { StashKind::Text(format!("https://example.com/{i}")) } else { StashKind::Text(format!("note number {i}")) }).collect());
        assert_eq!(st.clips.len(), 12);
        let (_, many) = size(&st, ctx(1920.0, 1080.0));
        // Twelve rows and a drawer are more than fits at once: the body scrolls and the panel stops growing at six rows.
        assert!(body_height(&st) > body_most());
        assert!(many > one && many < 700.0, "{many}");
        assert_eq!(size(&st, ctx(1920.0, 400.0)).1, 376.0, "never taller than the screen minus the margins");
    }

    #[test]
    fn the_drawer_offers_the_kind_of_thing_and_its_state() {
        let mut st = state();
        fill(
            &mut st,
            vec![
                StashKind::Text("https://www.rust-lang.org/learn".into()),
                StashKind::Files(vec![r"C:\notes.txt".into()]),
                StashKind::Code { code: "482913".into(), from: "Messages".into() },
                StashKind::Text("plain words".into()),
            ],
        );
        fn item<'a>(st: &'a State, txt: &str) -> &'a StashItem {
            st.stash.items.iter().find(|i| title(i).contains(txt)).unwrap()
        }
        // A link: its kind, the link action, and Keep while it is not pinned.
        let link = item(&st, "rust-lang.org");
        assert_eq!(kind_of(link), ("Web", Tint::Pink));
        let labels: Vec<_> = actions(link).into_iter().map(|a| a.1).collect();
        assert!(labels.contains(&"Open link") && labels.contains(&"Only copy") && labels.contains(&"Keep") && labels.contains(&"Delete"));
        // Files offer Show in folder; code has nothing extra; pinned items say Unpin.
        let file = item(&st, "notes.txt");
        assert_eq!(kind_of(file), ("File", Tint::Mint));
        assert!(actions(file).iter().any(|a| a.1 == "Show in folder"));
        let code = item(&st, "482 913");
        assert_eq!(kind_of(code).0, "Code");
        assert!(!actions(code).iter().any(|a| a.1 == "Show in folder" || a.1 == "Open link"));
        let pinned = item(&st, "plain words").clone();
        st.stash.items.iter_mut().find(|i| i.id == pinned.id).unwrap().pinned = true;
        let pinned = st.stash.get(pinned.id).unwrap();
        assert_eq!(pinned.kind, StashKind::Text("plain words".into()));
        assert!(actions(pinned).iter().any(|a| a.1 == "Unpin"));
    }
}
