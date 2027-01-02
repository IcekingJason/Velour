//! Start: pinned apps and recent files on its first page, all apps and recent files on pages of their own.
//! Velour's two-page layout with the search box on top and the shared bottom switcher.
use crate::state::*;
use crate::ui::*;
use smooth_compose::{Align, Painter, TextStyle};
use smooth_core::applist;
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::config::AppsAs;
use smooth_core::i18n::tr;
use smooth_core::start::Tile;
use smooth_core::{rect, Rect};

const PAD: f32 = 18.0;
const WIDTH: f32 = 640.0;
pub(crate) const COLS: usize = 6;
const TILE: f32 = 92.0;
pub const ICON_SIZE: f32 = 40.0;
pub const FOLDER_RADIUS: f32 = 11.5;
/// Grid labels: up to two lines at this size, in a box of fixed height so every tile lines up.
const LABEL_SIZE: f32 = 11.5;
const LABEL_H: f32 = 34.0;
const HEADER: f32 = 30.0;
const FOLDER_COLS: usize = 4;
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;
const HEADING: f32 = 34.0;
const FILE: f32 = 48.0;
/// All apps as a list: a letter, and an app or a folder.
const LETTER: f32 = 30.0;
const APP: f32 = 42.0;
const SEARCH_H: f32 = 48.0;
const HEAD_GAP: f32 = 8.0;
const HEAD_H: f32 = 32.0;
const BELOW_HEAD: f32 = 8.0;
const FOOT_GAP: f32 = 10.0;
const FOOT_H: f32 = 40.0;
/// Space above the first letter heading on the All apps page.
const APPS_TOP: f32 = 4.0;
/// The visible part of the All apps page, from which its list scrolls.
const APPS_VIEW: f32 = 5.5 * TILE + LETTER + 16.0;
/// The visible part of the Recent page, from which its list scrolls.
const RECENT_VIEW: f32 = 8.0 * 48.0;
const RECENT_ROW: f32 = 48.0;
const RECENT_MAX: usize = 40;

/// How many pins are next to each other, in Start itself and in a folder.
pub fn cols(_st: &State, folder: bool) -> usize {
    if folder {
        FOLDER_COLS
    } else {
        COLS
    }
}
/// The apps listed below the pins.
fn listed(st: &State) -> Vec<&smooth_platform::apps::App> {
    let s = &st.cfg.search;
    st.apps.iter().filter(|a| s.all_apps && !s.hidden.contains(&a.id)).collect()
}
/// A heading of All apps, named and ordered by Windows' own Start collation for the interface language.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Heading {
    /// Shown above its section, e.g. `A`, `#`, `W` (even for Chinese pinyin), `あ`, `漢字`.
    label: String,
    /// Windows' grouping label; the part before `/` is shown for aliases such as `漢字/汉字`.
    raw: String,
    /// Position in Windows' character groupings.
    order: usize,
}

/// The ASCII letter a Windows grouping label stands for. Chinese collation labels Chinese apps `拼音W`, and those
/// belong in the same A-Z section as names that begin with W, not in a section of their own.
fn merged_letter(raw: &str) -> Option<char> {
    let label = raw.split('/').next().unwrap_or(raw).trim();
    let mut chars = label.chars();
    let last = chars.next_back()?;
    if !last.is_ascii_alphabetic() {
        return None;
    }
    let prefix = chars.as_str();
    (prefix.is_empty() || !prefix.chars().any(|c| c.is_ascii())).then_some(last.to_ascii_uppercase())
}

fn fallback_order(raw: &str) -> usize {
    match raw.chars().next() {
        Some('#') => 0,
        Some(c) if c.is_ascii_uppercase() && raw.chars().count() == 1 => 1 + (c as usize - 'A' as usize),
        Some(c) => 1000 + c as usize,
        None => usize::MAX,
    }
}

/// Which section an app or folder belongs to, using Windows' grouping for `lang` (`zh-CN`, `en-US`, …).
fn heading_in(name: &str, lang: &str) -> Heading {
    let first = name.trim_start().chars().next();
    let raw = match first {
        None => "#".to_string(),
        Some(c) if c.is_ascii() => {
            if c.is_ascii_alphabetic() {
                c.to_ascii_uppercase().to_string()
            } else {
                "#".into()
            }
        }
        Some(c) => {
            smooth_platform::util::character_group(c, lang).filter(|s| !s.is_empty()).unwrap_or_else(|| if c.is_alphabetic() { c.to_uppercase().next().unwrap_or(c).to_string() } else { "#".into() })
        }
    };
    // Pinyin headings from Windows (`拼音W`) are letters of the same alphabet, not a separate script.
    let raw = merged_letter(&raw).map_or(raw, |letter| letter.to_string());
    let label = raw.split('/').next().unwrap_or(&raw).trim();
    let label = if label.is_empty() { raw.clone() } else { label.to_string() };
    let order = smooth_platform::util::character_group_index(lang, &raw).unwrap_or_else(|| fallback_order(&raw));
    Heading { label, raw, order }
}
fn heading(name: &str) -> Heading {
    heading_in(name, smooth_core::i18n::tag())
}
fn nav_letter(label: &str) -> Option<char> {
    let mut chars = label.chars();
    let c = chars.next()?;
    (chars.next().is_none() && (c == '#' || c.is_ascii_uppercase())).then_some(c)
}

struct TopEntry {
    name: String,
    members: Vec<usize>,
    folder: bool,
    heading: Heading,
}

/// The top-level items of All apps: apps and folders of the Windows Start menu, in Windows' order.
fn top_entries(st: &State, apps: &[&smooth_platform::apps::App]) -> Vec<TopEntry> {
    let mut folders: std::collections::HashMap<String, Vec<usize>> = Default::default();
    if st.cfg.search.folders {
        for (i, a) in apps.iter().enumerate().filter(|(_, a)| !a.folder.is_empty()) {
            folders.entry(applist::folder_key(&a.folder)).or_default().push(i);
        }
    }
    folders.retain(|_, v| v.len() > 1);
    let mut in_folder = vec![false; apps.len()];
    for v in folders.values() {
        for &i in v {
            in_folder[i] = true;
        }
    }
    let mut out: Vec<TopEntry> =
        apps.iter().enumerate().filter(|(i, _)| !in_folder[*i]).map(|(i, a)| TopEntry { name: a.name.clone(), members: vec![i], folder: false, heading: heading(&a.name) }).collect();
    for mut v in folders.into_values() {
        v.sort_by_cached_key(|&i| (applist::folder_key(&apps[i].name), i));
        let name = apps[v[0]].folder.clone();
        out.push(TopEntry { heading: heading(&name), name, members: v, folder: true });
    }
    out.sort_by_cached_key(|e| (e.heading.order, e.heading.raw.to_lowercase(), applist::folder_key(&e.name), e.members[0]));
    out
}

/// A row of the list form of All apps.
#[derive(Clone, Debug, PartialEq)]
enum Row {
    Letter(String),
    Folder { name: String, count: usize, open: bool },
    App { at: usize, inside: bool },
}

/// The same as a list.
fn rows(st: &State) -> Vec<Row> {
    let apps = listed(st);
    let mut out: Vec<Row> = Vec::new();
    let mut last: Option<(usize, String)> = None;
    for entry in top_entries(st, &apps) {
        let key = (entry.heading.order, entry.heading.label.clone());
        if last.as_ref() != Some(&key) {
            last = Some(key);
            out.push(Row::Letter(entry.heading.label.clone()));
        }
        if entry.folder {
            let open = st.open_folders.contains(&entry.name);
            out.push(Row::Folder { name: entry.name.clone(), count: entry.members.len(), open });
            if open {
                out.extend(entry.members.into_iter().map(|at| Row::App { at, inside: true }));
            }
        } else {
            out.push(Row::App { at: entry.members[0], inside: false });
        }
    }
    out
}
fn row_height(r: &Row) -> f32 {
    if matches!(r, Row::Letter(_)) {
        LETTER
    } else {
        APP
    }
}
/// One tile of the All apps grid: an app, or a folder that opens in place.
#[derive(Clone)]
enum GridEntry {
    App(usize),
    Folder { name: String, count: usize, open: bool, members: Vec<usize> },
}
/// All apps split under their letter headings, in the grid's reading order.
fn app_sections(st: &State) -> Vec<(String, Vec<GridEntry>)> {
    let apps = listed(st);
    let mut out: Vec<(String, Vec<GridEntry>)> = Vec::new();
    let mut last: Option<(usize, String)> = None;
    for entry in top_entries(st, &apps) {
        let key = (entry.heading.order, entry.heading.label.clone());
        if last.as_ref() != Some(&key) {
            last = Some(key);
            out.push((entry.heading.label.clone(), Vec::new()));
        }
        let entries = &mut out.last_mut().unwrap().1;
        if entry.folder {
            let open = st.open_folders.contains(&entry.name);
            entries.push(GridEntry::Folder { name: entry.name.clone(), count: entry.members.len(), open, members: entry.members.clone() });
            if open {
                entries.extend(entry.members.into_iter().map(GridEntry::App));
            }
        } else {
            entries.push(GridEntry::App(entry.members[0]));
        }
    }
    out
}
/// Every section heading and how far down the All apps page it is.
pub fn sections(st: &State) -> Vec<(String, f32)> {
    match st.cfg.search.apps_as {
        AppsAs::Grid => {
            let mut y = APPS_TOP;
            let mut out = vec![];
            for (l, entries) in app_sections(st) {
                out.push((l, y));
                y += LETTER + entries.len().div_ceil(COLS) as f32 * TILE;
            }
            out
        }
        AppsAs::List => {
            let mut y = APPS_TOP;
            let mut out = vec![];
            for r in rows(st) {
                if let Row::Letter(l) = &r {
                    out.push((l.clone(), y));
                }
                y += row_height(&r);
            }
            out
        }
    }
}
/// The ASCII letters and `#` that have a section, and how far down each of them is on the All apps page.
pub fn letters(st: &State) -> Vec<(char, f32)> {
    sections(st).into_iter().filter_map(|(l, y)| nav_letter(&l).map(|c| (c, y))).collect()
}
/// The first section whose heading is not `#` or an ASCII letter, such as kana, Hangul or Cyrillic.
pub fn first_other(st: &State) -> Option<String> {
    sections(st).into_iter().find(|(l, _)| nav_letter(l).is_none()).map(|(l, _)| l)
}
fn recent(st: &State) -> usize {
    if st.cfg.search.recent {
        st.recent.len().min(6)
    } else {
        0
    }
}
/// Every recent file the second-level page shows: at most 40, newest first.
fn recent_total(st: &State) -> usize {
    if st.cfg.search.recent {
        st.recent.len().min(RECENT_MAX)
    } else {
        0
    }
}
/// Of the pins with their heading, up to that many rows of them.
fn pins_height(st: &State, most: usize) -> f32 {
    if !st.cfg.search.pinned {
        return 0.0;
    }
    let count = st.start_pins().tiles(None).map_or(0, |t| t.len());
    let rows = count.div_ceil(COLS);
    if rows == 0 {
        0.0
    } else {
        rows.clamp(1, most) as f32 * TILE
    }
}
fn files_height(st: &State) -> f32 {
    match recent(st) {
        0 => 0.0,
        n => HEADING + n.div_ceil(2) as f32 * RECENT_ROW,
    }
}
/// Page one: the pinned apps and the recent files.
fn home_height(st: &State, visible: bool) -> f32 {
    let pins = pins_height(st, if visible { 3 } else { usize::MAX });
    pins + files_height(st)
}
/// The whole scrolled part of the current Start page.
fn body_height(st: &State) -> f32 {
    match st.start_page {
        StartPage::Home => home_height(st, false),
        StartPage::Recent => recent_total(st).div_ceil(2) as f32 * RECENT_ROW,
        StartPage::Apps => {
            if !st.cfg.search.all_apps {
                0.0
            } else if st.cfg.search.apps_as == AppsAs::List {
                APPS_TOP + rows(st).iter().map(row_height).sum::<f32>()
            } else {
                APPS_TOP + app_sections(st).iter().map(|(_, entries)| LETTER + entries.len().div_ceil(COLS) as f32 * TILE).sum::<f32>()
            }
        }
    }
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let chrome = PAD * 2.0 + SEARCH_H + HEAD_GAP + HEAD_H + BELOW_HEAD + FOOT_GAP + FOOT_H;
    let body = match st.start_page {
        StartPage::Home => home_height(st, true),
        StartPage::Apps => APPS_VIEW,
        StartPage::Recent => body_height(st).min(RECENT_VIEW),
    };
    (WIDTH.min(ctx.w - 24.0), ctx.fit(chrome + body, 24.0))
}
/// Where it is in the middle of the screen. The field stays where it is when typing turns Start into search.
pub fn middle(st: &State, ctx: Ctx, s: (f32, f32)) -> Rect {
    let (m, top) = (crate::layout::middle(ctx, s), crate::layout::middle(ctx, size(st, ctx)).y);
    rect(m.x, top.min(ctx.h - s.1 - 12.0).max(12.0), s.0, s.1)
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    // The search box on top is the way into the Search panel; typing here goes there as well.
    let top = a.cut_top(SEARCH_H);
    let placeholder = tr("Search apps, files and the web");
    ui.p.fill(top, 14.0, c.well);
    let mut row = top.inset(14.0, 0.0);
    ui.p.icon(g::SEARCH, row.cut_left(18.0), 15.0, c.dim);
    row.cut_left(8.0);
    ui.text(placeholder, row, 15.0, 400, c.faint);
    ui.spot(top, placeholder, 14.0, Act::Open(What::Search));
    // The page title and the Pinned / All apps icon switcher share one text row.
    a.cut_top(HEAD_GAP);
    let mut head = a.cut_top(HEAD_H);
    let recent_page = st.start_page == StartPage::Recent;
    if recent_page {
        let back = head.cut_left(34.0);
        ui.icon_button(back.center(32.0, 32.0), g::BACK, tr("Back"), Act::StartPage(StartPage::Home)).tip = Some(tr("Back").into());
        head.cut_left(6.0);
    }
    let page_name = match st.start_page {
        StartPage::Home => tr("Pinned"),
        StartPage::Apps => tr("All apps"),
        StartPage::Recent => tr("Recent"),
    };
    let switch_w = if st.cfg.search.all_apps && !recent_page { 104.0f32.min(head.w * 0.45) } else { 0.0 };
    let sw = rect(head.right() - switch_w, head.y, switch_w, head.h);
    let text_w = (head.w - switch_w - if switch_w > 0.0 { 10.0 } else { 0.0 }).max(0.0);
    ui.text(page_name, rect(head.x + 6.0, head.y, text_w, head.h), 13.0, 600, c.dim);
    if st.cfg.search.all_apps && !recent_page {
        let item =
            |icon, on: bool, page: StartPage, name: &'static str, tint: Tint| IconTab { icon, count: 0, on, act: if on { Act::None } else { Act::StartPage(page) }, label: tr(name).into(), tint };
        let pages = [
            item(TabIcon::Art(Art::Pin), st.start_page == StartPage::Home, StartPage::Home, "Pinned", Tint::Warm),
            item(TabIcon::Art(Art::Apps), st.start_page == StartPage::Apps, StartPage::Apps, "All apps", Tint::Violet),
        ];
        ui.icon_tabs(sw, &pages);
    }
    a.cut_top(BELOW_HEAD);
    let mut foot = a.cut_bottom(FOOT_H);
    a.cut_bottom(FOOT_GAP);
    let foot_center = foot;
    let body = a;
    ui.out.body = Some((body, body_height(st)));

    let me = foot.cut_left(210.0);
    let pic = rect(me.x, me.cy() - 15.0, 30.0, 30.0);
    let avatar_tone = super::search::near_color(&c, Tint::Violet);
    ui.p.fill(pic, 15.0, avatar_tone);
    let name = if st.user.is_empty() { &st.cfg.general.name } else { &st.user };
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    match st.user_picture.as_deref().and_then(|p| st.icon(p)) {
        Some(photo) => ui.p.image(&photo, pic, 15.0, 1.0),
        None => ui.center(&initial, pic, 13.5, 600, smooth_core::color::ink_on(avatar_tone)),
    }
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
    ui.nav_tabs(foot_center, &What::Start);
    if st.start_nav && st.start_page == StartPage::Apps {
        let items = nav_items(st, body);
        nav_spots(ui, body, &items);
    }
}

/// One mark of the letter quick navigation: its place on the page, its glyph or letter, and where it jumps.
pub(crate) struct NavItem {
    pub cell: Rect,
    pub glyph: Option<char>,
    pub label: String,
    pub jump: StartJump,
    pub on: bool,
}

/// The quick-navigation marks laid out in a centred four-column grid in `area`: recent, `&`, `#`, A–Z, other scripts.
pub(crate) fn nav_items(st: &State, area: Rect) -> Vec<NavItem> {
    let present: Vec<char> = sections(st).iter().filter_map(|(l, _)| nav_letter(l)).collect();
    let has = |ch: char| present.contains(&ch);
    let mut rows: Vec<(Option<char>, String, StartJump, bool)> = Vec::with_capacity(31);
    rows.push((Some(g::CLOCK), tr("Recent").into(), StartJump::Recent, st.cfg.search.recent && !st.recent.is_empty()));
    rows.push((None, "#".into(), StartJump::Hash, has('#')));
    for ch in 'A'..='Z' {
        rows.push((None, ch.to_string(), StartJump::Letter(ch), has(ch)));
    }
    let other = first_other(st).is_some();
    rows.push((Some(g::GLOBE), tr("Other scripts").into(), StartJump::Other, other));
    let (want_w, want_h) = (4.0 * 64.0, 8.0 * 48.0);
    let fit = ((area.w - 24.0) / want_w).min((area.h - 16.0) / want_h).clamp(0.35, 1.0);
    let (cw, ch) = (64.0 * fit, 48.0 * fit);
    let (x0, y0) = (area.x + (area.w - want_w * fit) / 2.0, area.y + (area.h - want_h * fit) / 2.0);
    rows.into_iter().enumerate().map(|(i, (glyph, label, jump, on))| NavItem { cell: rect(x0 + (i % 4) as f32 * cw, y0 + (i / 4) as f32 * ch, cw, ch), glyph, label, jump, on }).collect()
}

/// Where the quick navigation can be clicked: anywhere around it closes it, every available mark jumps.
fn nav_spots(ui: &mut Ui, area: Rect, items: &[NavItem]) {
    ui.spot(area, tr("Close"), 0.0, Act::StartNav).glow = None;
    for item in items.iter().filter(|i| i.on) {
        ui.spot(item.cell.inset(4.0, 4.0), &item.label, 14.0, Act::StartJump(item.jump));
    }
}

/// One mark of the quick navigation, centred in `r`.
pub(crate) fn paint_nav_item(p: &Painter, c: &Palette, item: &NavItem, r: Rect) {
    let col = if item.on { c.text } else { c.faint };
    match item.glyph {
        Some(gl) => p.icon(gl, r, 20.0, col),
        None => p.text(&item.label, r, TextStyle { size: 19.0, weight: 400, align: Align::Center, color: col, wrap: false }),
    }
}

/// The static preview of the quick navigation.
pub(crate) fn paint_nav(ui: &Ui, items: &[NavItem]) {
    for item in items {
        paint_nav_item(ui.p, &ui.c, item, item.cell);
    }
}

fn app_icon(ui: &Ui, r: Rect, id: &str) {
    ui.picture(&IconRef::App(id.into()), r);
}

/// Centre incomplete rows and let a single row use slightly larger icons.
fn miniature(r: Rect, count: usize, i: usize) -> Rect {
    let size = if count <= 2 { 16.0 } else { 14.0 };
    let x = match (count, i) {
        (1, _) | (3, 2) => 0.0,
        (_, 0 | 2) => -8.0,
        _ => 8.0,
    };
    let y = if count <= 2 {
        0.0
    } else if i < 2 {
        -8.0
    } else {
        8.0
    };
    r.center(size, size).offset(x, y)
}

fn folder_icon<'a>(ui: &Ui, r: Rect, apps: impl Iterator<Item = &'a str> + Clone) {
    if !ui.p.sees(r.inset(-4.0, -4.0)) {
        return;
    }
    if ui.c.edge.is_some() {
        ui.plate(r, FOLDER_RADIUS, ui.c.card);
    }
    let (shadow, top, bottom, rim) = if ui.c.edge.is_some() {
        (0.0, Color::WHITE.alpha(0.0), Color::WHITE.alpha(0.0), 0.0)
    } else if ui.c.dark {
        (0.24, Color::WHITE.alpha(0.33), rgb(0xb9c9ec).alpha(0.18), 0.26)
    } else {
        (0.115, Color::WHITE.alpha(0.90), rgb(0xfafcff).alpha(0.46), 0.84)
    };
    for i in (0..5).rev() {
        let spread = i as f32 * 0.42;
        let shade = rgb(0x02091b).alpha(shadow * (5 - i) as f32 / 15.0);
        ui.p.fill(r.inset(-spread, -spread).offset(0.0, 1.35), FOLDER_RADIUS + spread, shade);
    }
    ui.p.fill_gradient(r, FOLDER_RADIUS, &[(0.0, top), (1.0, bottom)], false);
    ui.p.stroke(r, FOLDER_RADIUS, 0.9, Color::WHITE.alpha(rim));
    ui.p.stroke(r.inset(1.0, 1.0), FOLDER_RADIUS - 1.0, 0.5, Color::WHITE.alpha(0.08));
    let preview = apps.take(4);
    let count = preview.clone().count();
    for (i, id) in preview.enumerate() {
        app_icon(ui, miniature(r, count, i), id);
    }
}

pub fn drag_icon(ui: &Ui, tile: &Tile) {
    let r = ui.p.area().center(ICON_SIZE, ICON_SIZE);
    match tile {
        Tile::App(id) => app_icon(ui, r, id),
        Tile::Folder(id) => {
            if let Some(f) = ui.st.cfg.bar.start_pins.as_ref().and_then(|p| p.folder(*id)) {
                folder_icon(ui, r, f.apps.iter().map(String::as_str));
            }
        }
    }
}

pub fn folder_size(st: &State, ctx: Ctx) -> (f32, f32) {
    let count = st.start_folder().map_or(0, |f| f.apps.len());
    let rows = count.div_ceil(FOLDER_COLS).clamp(1, 3);
    let height = 80.0 + TILE * rows as f32;
    (436.0, height.min(size(st, ctx).1 - 32.0))
}

pub fn folder(ui: &mut Ui) {
    let Some(f) = ui.st.start_folder() else { return };
    let mut a = ui.p.area().inset(PAD, PAD);
    let header = a.cut_top(38.0);
    if ui.st.field == Some(Field::FolderName) {
        ui.field(header.inset(24.0, 0.0), Field::FolderName, tr("Folder name"), None, 16.0);
    } else {
        let width = (ui.p.measure(&f.name, 16.0, 600) + 32.0).clamp(72.0, header.w);
        let title = header.center(width, header.h);
        let s = ui.spot(title, &f.name, 12.0, Act::EditFolder(f.id));
        s.tip = Some(tr("Rename").into());
        ui.center(&f.name, title.inset(8.0, 0.0), 16.0, 600, ui.c.text);
    }
    a.cut_top(6.0);
    ui.out.body = Some((a, TILE * f.apps.len().div_ceil(FOLDER_COLS).max(1) as f32));
}

pub fn folder_body(ui: &mut Ui) {
    let Some(f) = ui.st.start_folder() else { return };
    let mut a = ui.p.area();
    grid(ui, &mut a, Some(f.id));
}

/// The icon inside the shortcut's clickable area, also the origin of a folder opening.
pub fn tile_icon(spot: Rect) -> Rect {
    rect(spot.cx() - ICON_SIZE / 2.0, spot.y + 12.0, ICON_SIZE, ICON_SIZE)
}

/// The label box inside a tile: under the 40 px icon.
fn label_rect(r: Rect) -> Rect {
    rect(r.x + 4.0, r.y + 55.0, r.w - 8.0, LABEL_H)
}

fn tile_name(ui: &Ui, r: Rect, name: &str) {
    ui.wrap_label(name, label_rect(r), LABEL_SIZE, 400, ui.c.text);
}

/// Draw both the static tiles and their individual layers during a drag.
pub fn paint_tile(ui: &Ui, r: Rect, tile: &Tile, group: Option<&str>) {
    let q = r.inset(4.0, 3.0);
    let icon = tile_icon(q);
    let pins = ui.st.cfg.bar.start_pins.as_ref();
    match (tile, group) {
        (Tile::App(id), None) => {
            app_icon(ui, icon, id);
            tile_name(ui, r, &ui.st.app_name(id));
        }
        (Tile::App(id), Some(held)) => {
            folder_icon(ui, icon, [id.as_str(), held].into_iter());
            let base = tr("New folder");
            let name = pins.map_or_else(|| base.to_owned(), |p| p.folder_name(base));
            tile_name(ui, r, &name);
        }
        (Tile::Folder(id), _) => {
            let Some(f) = pins.and_then(|p| p.folder(*id)) else { return };
            folder_icon(ui, icon, f.apps.iter().map(String::as_str).chain(group));
            tile_name(ui, r, &f.name);
        }
    }
    if group.is_some() {
        ui.p.stroke(q.inset(1.0, 1.0), 15.0, 2.0, ui.c.accent);
    }
}

fn grid(ui: &mut Ui, a: &mut Rect, folder: Option<u32>) {
    let st = ui.st;
    let cols = cols(st, folder.is_some());
    let drag = st.pin_drag.as_ref().filter(|d| d.folder == folder);
    let tiles = st.start_pins().tiles(folder).unwrap_or_default();
    if tiles.is_empty() && folder.is_none() {
        ui.text(tr("Right-click an app to pin it here"), a.cut_top(TILE).inset(6.0, 0.0), 13.0, 400, ui.c.faint);
    }
    for row in tiles.chunks(cols) {
        for (i, r) in a.cut_top(TILE).columns(cols, 0.0).into_iter().enumerate() {
            ui.out.pin_cells.push(r);
            let Some(tile) = row.get(i) else { continue };
            if drag.is_some() {
                continue;
            }
            let q = r.inset(4.0, 3.0);
            let act = Act::StartTile(tile.clone());
            match tile {
                Tile::App(id) => {
                    ui.spot(q, &st.app_name(id), 16.0, act).alt = Act::Open(What::Menu(Menu::StartApp(id.clone())));
                }
                Tile::Folder(id) => {
                    let Some(f) = st.cfg.bar.start_pins.as_ref().and_then(|p| p.folder(*id)) else { continue };
                    let s = ui.spot(q, &f.name, 16.0, act);
                    s.alt = Act::Open(What::Menu(Menu::StartFolder(*id)));
                    s.detail = tr("Folder").into();
                    s.tip = Some(f.name.clone());
                }
            }
            paint_tile(ui, r, tile, None);
        }
    }
    if let Some(d) = drag {
        if let Some(r) = ui.out.pin_cells.get(d.gap).filter(|_| d.target == smooth_core::start::Target::Insert) {
            ui.chosen(r.inset(5.0, 4.0), 16.0, 0.13);
        }
    }
}

pub fn body(ui: &mut Ui) {
    match ui.st.start_page {
        StartPage::Apps => body_apps(ui),
        StartPage::Recent => body_recent(ui),
        StartPage::Home => body_home(ui),
    }
}

/// Page one: the pinned apps and the recent files.
fn body_home(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    if st.cfg.search.pinned {
        grid(ui, &mut a, None);
    }
    if recent(st) > 0 {
        let head = a.cut_top(HEADING);
        let label = tr("Show all");
        let w = ui.p.measure(label, 11.5, 500) + 4.0;
        let br = rect(head.right() - w - 8.0, head.y, w + 4.0, head.h);
        ui.right(label, br, 11.5, 500, c.dim);
        let s = ui.spot(rect(head.x + 6.0, head.y, head.w - 12.0, head.h), label, 8.0, Act::StartPage(StartPage::Recent));
        s.tip = Some(label.into());
        ui.text(tr("Recent"), rect(head.x + 6.0, head.y, head.w - w - 24.0, head.h), 13.0, 600, c.dim);
        let file_tone = super::search::near_color(&c, Tint::Lime);
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(FILE).columns(2, 6.0)) {
                r = r.inset(2.0, 2.0);
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(8.0);
                let ic = r.cut_left(30.0).center(28.0, 28.0);
                ui.p.fill(ic, 8.0, super::search::soft(&c, file_tone, 0.14));
                ui.picture(&IconRef::File(path.clone()), ic.inset(4.0, 4.0));
                r.cut_left(10.0);
                let name = ellipsize(ui, name, 12.5, 400, r.w);
                ui.text(&name, r, 12.5, 400, c.text);
            }
        }
    }
}

/// The second-level Recent page: every recent file, up to 40, in two columns with its path under its name.
fn body_recent(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    let n = recent_total(st);
    if n == 0 {
        ui.empty(a, g::CLOCK, tr("No recent files"), "");
        return;
    }
    let file_tone = super::search::near_color(&c, Tint::Lime);
    for row in st.recent[..n].chunks(2) {
        for ((name, path), mut r) in row.iter().zip(a.cut_top(RECENT_ROW).columns(2, 6.0)) {
            r = r.inset(2.0, 2.0);
            let s = ui.spot(r, name, 12.0, Act::Url(path.clone()));
            s.alt = Act::Open(What::Menu(Menu::File(path.clone())));
            s.tip = Some(path.clone());
            r.cut_left(8.0);
            let ic = r.cut_left(30.0).center(28.0, 28.0);
            ui.p.fill(ic, 8.0, super::search::soft(&c, file_tone, 0.14));
            ui.picture(&IconRef::File(path.clone()), ic.inset(4.0, 4.0));
            r.cut_left(10.0);
            let name = ellipsize(ui, name, 12.5, 400, r.w);
            let path = ellipsize(ui, path, 10.5, 400, r.w);
            ui.text(&name, rect(r.x, r.y + 4.0, r.w, 18.0), 12.5, 400, c.text);
            ui.text(&path, rect(r.x, r.y + 22.0, r.w, 15.0), 10.5, 400, c.faint);
        }
    }
}

/// Page two: all apps, sorted under their letter headings.
fn body_apps(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    if !st.cfg.search.all_apps {
        return;
    }
    let mut a = ui.p.area();
    if listed(st).is_empty() {
        ui.center(tr("Nothing to show"), a, 13.0, 400, c.dim);
        return;
    }
    a.y += APPS_TOP;
    a.h = (a.h - APPS_TOP).max(0.0);
    if st.cfg.search.apps_as == AppsAs::List {
        return list(ui, a);
    }
    let apps = listed(st);
    for (letter, entries) in app_sections(st) {
        let head = a.cut_top(LETTER);
        ui.spot(head.inset(0.0, 1.0), &letter, 10.0, Act::StartNav);
        let lw = ui.p.measure(&letter, 13.5, 600).clamp(14.0, 120.0) + 10.0;
        ui.text(&letter, rect(head.x + 6.0, head.y, lw, head.h), 13.5, 600, c.dim);
        ui.p.fill(rect(head.x + 6.0 + lw, head.cy(), (head.w - lw - 8.0).max(0.0), 1.0), 0.0, c.line);
        for row in entries.chunks(COLS) {
            for (entry, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
                let q = r.inset(4.0, 3.0);
                match entry {
                    GridEntry::App(at) => {
                        let Some(app) = apps.get(*at) else { continue };
                        ui.spot(q, &app.name, 16.0, Act::Launch(app.id.clone())).alt = Act::Open(What::Menu(Menu::StartApp(app.id.clone())));
                        app_icon(ui, tile_icon(q), &app.id);
                        tile_name(ui, r, &app.name);
                    }
                    GridEntry::Folder { name, count, open, members } => {
                        let s = ui.spot(q, name, 16.0, Act::AppFolder(name.clone()));
                        s.role = Role::Toggle(*open);
                        s.detail = format!("{} {}", tr("Folder"), count);
                        s.tip = Some(format!("{name} ({count})"));
                        folder_icon(ui, tile_icon(q), members.iter().filter_map(|i| apps.get(*i)).map(|a| a.id.as_str()));
                        tile_name(ui, r, name);
                    }
                }
            }
        }
    }
}

fn list(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let all = listed(st);
    for row in rows(st) {
        let r = a.cut_top(row_height(&row)).inset(2.0, 1.0);
        let (pic, text) = (rect(r.x + 10.0, r.cy() - 13.0, 26.0, 26.0), rect(r.x + 48.0, r.y, r.w - 60.0, r.h));
        match row {
            Row::Letter(l) => {
                ui.spot(rect(r.x + 6.0, r.y, 36.0, r.h), &l, 9.0, Act::Open(What::Menu(Menu::Letters))).detail = tr("Go to a letter").into();
                ui.text(&l, r.inset(18.0, 0.0), 12.5, 600, c.dim);
            }
            Row::Folder { name, count, open } => {
                ui.spot(r, &name, 12.0, Act::AppFolder(name.clone())).role = Role::Toggle(open);
                ui.p.icon(g::FOLDER, pic, 20.0, c.accent);
                ui.p.icon(if open { g::UP } else { g::DOWN }, rect(r.right() - 34.0, r.y, 24.0, r.h), 11.0, c.dim);
                ui.right(&count.to_string(), rect(r.right() - 84.0, r.y, 46.0, r.h), 12.0, 400, c.faint);
                ui.text(&name, rect(text.x, r.y, text.w - 80.0, r.h), 13.0, 400, c.text);
            }
            Row::App { at, inside } => {
                let app = all[at];
                let by = if inside { 32.0 } else { 0.0 };
                let r = rect(r.x + by, r.y, r.w - by, r.h);
                ui.spot(r, &app.name, 12.0, Act::Launch(app.id.clone())).alt = Act::Open(What::Menu(Menu::StartApp(app.id.clone())));
                app_icon(ui, pic.offset(by, 0.0), &app.id);
                ui.text(&app.name, rect(text.x + by, r.y, text.w - by, r.h), 13.0, 400, c.text);
            }
        }
    }
}

/// Cuts `s` with an ellipsis so that it fits in `width` at this size and weight.
fn ellipsize(ui: &Ui, s: &str, size: f32, weight: u16, width: f32) -> String {
    if width <= 0.0 {
        return String::new();
    }
    if ui.p.measure(s, size, weight) <= width {
        return s.to_string();
    }
    let mut out = String::new();
    for ch in s.chars() {
        let mut next = out.clone();
        next.push(ch);
        next.push('…');
        if ui.p.measure(&next, size, weight) > width {
            break;
        }
        out.push(ch);
    }
    out.push('…');
    out
}

fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut foot = a.cut_bottom(20.0);
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))] {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.plate(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    let mut side = a.cut_right(a.w * 0.4);
    a.cut_right(14.0);
    if st.results.is_empty() {
        let q = st.query(Field::Search);
        ui.empty(a, g::SEARCH, tr("Nothing found"), &q);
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

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::config::{Config, StartAt};

    fn state(cfg: Config) -> State {
        State::new(cfg, smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None })
    }

    #[test]
    fn start_in_the_middle_keeps_its_field_in_place_and_off_the_bar() {
        let mut cfg = Config::default();
        cfg.search.start_at = StartAt::Middle;
        let mut st = state(cfg);
        st.taskbar_pins = (0..20).map(|i| i.to_string()).collect();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (960.0, 540.0)] {
            let ctx = Ctx { apps: 0, monitor: 0, w, h, keyboard: None };
            st.drafts.clear();
            let start = middle(&st, ctx, super::size(&st, ctx));
            st.drafts.insert(Field::Search, smooth_core::edit::TextBox::new("notes"));
            let search = middle(&st, ctx, super::size(&st, ctx));
            assert!(start.x >= 0.0 && start.right() <= w && start.bottom() <= h - 12.0, "{start:?} on {w}x{h}");
            assert!(search.bottom() <= h && search.y <= start.y, "{search:?} on {w}x{h}");
            assert!(h < 600.0 || search.y == start.y);
        }
    }
    #[test]
    fn a_letter_leads_to_where_its_apps_are() {
        let mut st = state(Config::default());
        st.start_page = StartPage::Apps;
        st.apps = ["Alpha", "Beta", "Bravo", "Calc", "Delta", "Echo", "Fax", "Golf"].map(|n| smooth_platform::apps::App { id: n.into(), name: n.into(), ..Default::default() }).into();
        let g = letters(&st).into_iter().find(|l| l.0 == 'G').unwrap();
        assert_eq!(g.1, APPS_TOP + 6.0 * (LETTER + TILE));
        st.cfg.search.apps_as = AppsAs::List;
        assert_eq!(letters(&st)[1], ('B', APPS_TOP + LETTER + APP));
        assert_eq!(body_height(&st), APPS_TOP + 7.0 * LETTER + 8.0 * APP);
        st.cfg.search.hidden = vec!["Alpha".into()];
        assert_eq!(letters(&st)[0], ('B', APPS_TOP));
        st.cfg.search.all_apps = false;
        assert_eq!(body_height(&st), 0.0);
    }

    #[test]
    fn grid_all_apps_keeps_folders_together_and_opens_them_in_place() {
        let mut st = state(Config::default());
        st.start_page = StartPage::Apps;
        st.cfg.search.apps_as = AppsAs::Grid;
        st.cfg.search.folders = true;
        let app = |name: &str, folder: &str| smooth_platform::apps::App { id: name.into(), name: name.into(), folder: folder.into(), ..Default::default() };
        st.apps = [app("Alpha", ""), app("Beta", "Suite"), app("Bravo", "Suite"), app("Gamma", "Suite"), app("Charlie", "Suite"), app("Delta", "Suite"), app("Echo", "Suite")].into();
        let closed = app_sections(&st);
        let entries = |secs: &[(String, Vec<GridEntry>)]| -> Vec<usize> { secs.iter().map(|(_, e)| e.len()).collect() };
        assert_eq!(entries(&closed), [1, 1], "one app, and the Suite folder under S");
        assert!(matches!(&closed[1].1[0], GridEntry::Folder { name, count: 6, open: false, members } if name == "Suite" && members.len() == 6));
        let before = body_height(&st);
        st.open_folders.insert("Suite".into());
        let open = app_sections(&st);
        assert_eq!(entries(&open), [1, 7], "the folder tile followed by its six apps");
        assert!(matches!(&open[1].1[0], GridEntry::Folder { open: true, .. }));
        assert_eq!(body_height(&st), before + TILE, "the extra row appears in the grid height");
    }

    #[test]
    fn non_latin_apps_follow_windows_start_collation() {
        let wechat = heading_in("微信", "zh-CN");
        let word = heading_in("Word", "zh-CN");
        assert_eq!(wechat.label, "W", "pinyin belongs in the letter section, not a pinyin section");
        assert_eq!((wechat.order, wechat.label.clone()), (word.order, word.label.clone()));
        assert_eq!(heading_in("淘宝", "zh-CN").label, "T");
        assert_eq!(heading_in("あいう", "ja-JP").label, "あ");
        assert_eq!(heading_in("微信", "en-US").label, "漢字");
        assert_eq!(heading_in("7-Zip", "zh-CN").label, "#");
        assert_ne!(heading_in("Яндекс", "zh-CN").label, "…");
        assert_ne!(heading_in("Яндекс", "zh-CN").label, "#");
        let labels: std::collections::HashSet<_> = ["微信", "淘宝", "支付宝", "百度", "腾讯", "抖音"].into_iter().map(|n| heading_in(n, "zh-CN").label).collect();
        assert!(labels.len() > 1, "different pinyin initials belong in different sections: {labels:?}");
        assert!(heading_in("7-Zip", "zh-CN").order < heading_in("Alpha", "zh-CN").order);
        assert!(heading_in("Alpha", "zh-CN").order < word.order && word.order < heading_in("Zeta", "zh-CN").order);
        // Sorting and grouping use the same key, so `微信` and `Word` share one W section and one letter jump.
        assert_eq!((wechat.order, wechat.raw.to_lowercase()), (word.order, word.raw.to_lowercase()));
        assert_eq!(nav_letter(&wechat.label), Some('W'));
        assert_eq!(merged_letter("拼音W"), Some('W'));
        assert_eq!(merged_letter("漢字"), None);
        assert_eq!(merged_letter("あ"), None);
    }

    #[test]
    fn long_tile_names_fit_two_lines_in_the_label_box() {
        let sh = smooth_compose::Gfx::fonts().unwrap();
        let (_, one) = sh.measure("Visual Studio", LABEL_SIZE, 400, None);
        let (_, two) = sh.measure("Visual Studio Code", LABEL_SIZE, 400, Some(84.0));
        assert!(two > one * 1.5, "it wraps: one line {one}, two lines {two}");
        assert!(two <= LABEL_H, "both lines fit {two} in {LABEL_H}");
    }

    #[test]
    fn folder_previews_centre_each_row_inside_the_tile() {
        let r = rect(31.5, 72.0, ICON_SIZE, ICON_SIZE);
        for count in 1..=4 {
            let icons: Vec<_> = (0..count).map(|i| miniature(r, count, i)).collect();
            for row in icons.chunks(2) {
                assert_eq!((row[0].x + row.last().unwrap().right()) / 2.0, r.cx());
                if row.len() == 2 {
                    assert!(row[0].right() <= row[1].x);
                }
            }
            assert_eq!((icons[0].y + icons.last().unwrap().bottom()) / 2.0, r.cy());
            if count > 2 {
                assert!(icons[0].bottom() < icons[2].y);
            }
        }
    }
}
