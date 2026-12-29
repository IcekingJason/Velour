//! Start: the quick-launch grid of pinned tiles, recent files and all apps. Search lives in its own panel
//! (`views::search`); the box at the top opens it, and so does typing here.
//!
//! The quick-launch grid stays tiles; **All apps** is the catalogue: alphabetical letter sections, and the folders of
//! the Start menu's Programs folder as folder cards in the same six-column grid. A folder card opens in place as a
//! lighter sub-grid under its row — nested folders open the same way — and keeps the sections below it in order.
use super::search::{soft, tint_color};
use crate::state::*;
use crate::ui::*;
use smooth_compose::{Align, Painter, TextStyle};
use smooth_core::color::Palette;
use smooth_core::config::{Tile, TileKind};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;

pub const WIDTH: f32 = 640.0;
const PAD: f32 = 18.0;
pub(crate) const COLS: usize = 6;
pub(crate) const TILE: f32 = 92.0;
/// A letter heading in All apps.
const LETTER: f32 = 30.0;
/// Grid labels: up to two lines at this size, in a box of fixed height so every tile lines up.
const LABEL_SIZE: f32 = 11.5;
const LABEL_H: f32 = 34.0;
/// The label box inside a tile: under the 40 px icon.
fn label_rect(q: Rect) -> Rect {
    rect(q.x + 4.0, q.y + 50.0, q.w - 8.0, LABEL_H)
}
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
/// The card an open folder's sub-grid sits in: inset from the grid, then padded inside.
const EXPAND_INSET: f32 = 6.0;
const EXPAND_TOP: f32 = 4.0;
const EXPAND_PAD: f32 = 10.0;
const EXPAND_GAP: f32 = 6.0;

/// The quick-launch grid: the user's tiles, or the taskbar's pins as plain app tiles before the first change.
/// While a tile is being dragged or settling, the order being tried out (or arrived at).
pub fn tiles(st: &State) -> Vec<Tile> {
    if let Some(d) = &st.tile_drag {
        if d.settling {
            return d.result.clone().unwrap_or_else(|| d.tiles.clone());
        }
        return drag_order(&d.tiles, d.from, d.over);
    }
    match &st.cfg.bar.start_pins {
        Some(p) => p.iter().map(|x| x.tile()).collect(),
        None => st.pins().iter().map(|id| Tile::plain(TileKind::App, id.clone(), "", "")).collect(),
    }
}
/// The order with the dragged tile put at its gap, for things that read the tiles during a drag.
fn drag_order(tiles: &[Tile], from: usize, over: Option<TileDrop>) -> Vec<Tile> {
    let Some(TileDrop::Gap(k)) = over else { return tiles.to_vec() };
    let mut v = tiles.to_vec();
    if from < v.len() {
        let t = v.remove(from);
        v.insert(k.min(v.len()), t);
    }
    v
}
pub fn tile_name(st: &State, t: &Tile) -> String {
    if !t.name.trim().is_empty() {
        return t.name.clone();
    }
    match t.kind {
        TileKind::App => st.app_name(&t.target),
        TileKind::Site | TileKind::Web => smooth_core::sites::host_of(&t.target),
        TileKind::File => std::path::Path::new(&t.target).file_name().map_or_else(|| t.target.clone(), |n| n.to_string_lossy().into_owned()),
        TileKind::Folder => tr("Folder").to_string(),
    }
}
pub fn tile_icon(st: &State, t: &Tile) -> IconRef {
    match t.kind {
        TileKind::App => IconRef::App(st.cfg.bar.icons.get(&t.target).cloned().unwrap_or_else(|| t.target.clone())),
        TileKind::File => IconRef::File(t.target.clone()),
        TileKind::Site | TileKind::Web => IconRef::Site(t.target.clone()),
        TileKind::Folder => IconRef::Glyph(g::GLOBE),
    }
}

/// The favicon keys of every website pinned to Start (inside folders too), for background loading and keeping them
/// in memory while Start is closed.
pub fn favicon_keys(st: &State) -> Vec<String> {
    fn add(t: &Tile, out: &mut Vec<String>) {
        match t.kind {
            TileKind::Site | TileKind::Web => out.push(crate::icons::favicon_key(&t.target)),
            TileKind::Folder => {
                for item in &t.items {
                    add(item, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for t in tiles(st) {
        add(&t, &mut out);
    }
    out.sort();
    out.dedup();
    out
}
/// What opening a tile does. A folder is opened by its place, so it has no action of its own.
pub fn tile_open(t: &Tile) -> Act {
    match t.kind {
        TileKind::App => Act::Launch(t.target.clone()),
        TileKind::Site | TileKind::Web | TileKind::File => Act::Url(t.target.clone()),
        TileKind::Folder => Act::None,
    }
}
/// What opening one tile of a folder popup does.
pub fn tile_action(t: &Tile) -> Act {
    tile_open(t)
}
/// The alias as it is typed and shown: without the `@`, lowercase.
pub fn tidy_alias(s: &str) -> String {
    s.trim().trim_start_matches(['@', '＠']).trim().to_lowercase()
}

/// Where slot `i` of the pinned grid sits in the body's content area of width `w`.
pub fn slot_rect(w: f32, i: usize) -> Rect {
    let cw = w / COLS as f32;
    rect((i % COLS) as f32 * cw, (i / COLS) as f32 * TILE, cw, TILE)
}

/// Where a drag of tile `from` would land for the pointer at `p` (body content units), or `None` when the pointer is
/// outside the grid. Hovering another tile's middle merges into it; elsewhere it finds the gap between the other tiles.
pub fn drop_at(tiles: &[Tile], from: usize, p: (f32, f32), w: f32, grip: (f32, f32)) -> Option<TileDrop> {
    if from >= tiles.len() || w <= 0.0 {
        return None;
    }
    let rows = tiles.len().div_ceil(COLS).max(1) as f32;
    if p.0 < 0.0 || p.0 > w || p.1 < 0.0 || p.1 > rows * TILE {
        return None;
    }
    let cw = w / COLS as f32;
    // Just lifted and barely moved: still its own old slot, no line and no merge, the slot has closed up under it.
    let own = slot_rect(w, from);
    let start = (own.x + grip.0, own.y + grip.1);
    if own.contains(p.0, p.1) && (p.0 - start.0).hypot(p.1 - start.1) < cw * 0.32 {
        return Some(TileDrop::Gap(from));
    }
    let rem: Vec<usize> = (0..tiles.len()).filter(|i| *i != from).collect();
    for (j, &orig) in rem.iter().enumerate() {
        let r = slot_rect(w, j).inset(cw * 0.14, TILE * 0.12);
        if r.contains(p.0, p.1) {
            return Some(TileDrop::Merge(orig));
        }
    }
    // Number of the other tiles whose centre comes before the pointer in reading order.
    let mut k = 0usize;
    for j in 0..rem.len() {
        let r = slot_rect(w, j);
        if p.1 > r.cy() || (p.1 > r.y && p.0 > r.cx()) {
            k = j + 1;
        }
    }
    Some(TileDrop::Gap(k))
}

/// Merging tile `from` into another tile or folder at `target`: a folder holding what both had, in the target's place.
/// Folders are flattened so there are never folders inside folders.
pub fn merge_folder(tiles: &[Tile], from: usize, target: usize) -> Option<Vec<Tile>> {
    if from >= tiles.len() || target >= tiles.len() || from == target {
        return None;
    }
    let dragged = tiles[from].clone();
    let onto = tiles[target].clone();
    let mut items = vec![];
    match onto.kind {
        TileKind::Folder => items.extend(onto.items.iter().cloned()),
        _ => items.push(onto.clone()),
    }
    match dragged.kind {
        TileKind::Folder => items.extend(dragged.items.iter().cloned()),
        _ => items.push(dragged.clone()),
    }
    let folder = Tile::folder("", items);
    // The folder stays where the target was (or where it settles once the dragged tile leaves its old place).
    let mut out = Vec::with_capacity(tiles.len() - 1);
    for (i, t) in tiles.iter().enumerate() {
        if i != from && i != target {
            out.push(t.clone());
        }
    }
    let at = if from < target { target - 1 } else { target };
    out.insert(at.min(out.len()), folder);
    Some(out)
}

/// The model's order after dropping tile `from` at `over` (for a merge, the tiles are already the merged result).
pub fn drop_order(tiles: &[Tile], from: usize, over: TileDrop) -> Vec<Tile> {
    match over {
        TileDrop::Gap(k) => drag_order(tiles, from, Some(TileDrop::Gap(k))),
        TileDrop::Merge(target) => merge_folder(tiles, from, target).unwrap_or_else(|| tiles.to_vec()),
    }
}

/// The drop hint line for gap `k` among the other tiles, in body content units of a grid `w` wide, and whether it is
/// vertical (within a row) rather than horizontal (between two rows). `None` when there are no other tiles.
pub fn gap_line(tiles: &[Tile], _from: usize, k: usize, w: f32) -> Option<(Rect, bool)> {
    let rem = tiles.len().saturating_sub(1);
    if rem == 0 || w <= 0.0 {
        return None;
    }
    let k = k.min(rem);
    let cw = w / COLS as f32;
    let thick = 3.0;
    if k == 0 {
        let s = slot_rect(w, 0);
        return Some((rect(4.0, s.y + 12.0, thick, TILE - 24.0), true));
    }
    if k.is_multiple_of(COLS) {
        let y = (k / COLS) as f32 * TILE;
        return Some((rect(8.0, y - thick / 2.0, (w - 16.0).max(4.0), thick), false));
    }
    let x = (k % COLS) as f32 * cw;
    let y = (k / COLS) as f32 * TILE;
    Some((rect(x - thick / 2.0, y + 12.0, thick, TILE - 24.0), true))
}
/// How far item `j` of the other tiles leans away from gap `k`, and after how long it starts (n × 24 ms).
/// The nearest items move 8 px, each further one 0.7 of the one before; `None` on the item's own gap side when there is
/// no gap to keep clear.
pub fn ripple(j: usize, k: usize, vertical: bool) -> (f32, f32, u64) {
    const A: f32 = 8.0;
    let (n, sign) = if j < k { (k - 1 - j, -1.0) } else { (j - k, 1.0) };
    let d = A * 0.7f32.powi(n as i32);
    let d = if n == 0 { A } else { d };
    let (dx, dy) = if vertical { (sign * d, 0.0) } else { (0.0, sign * d) };
    (dx, dy, 24 * n as u64)
}

// ─── The All apps tree: folders from the Start menu, apps sorted by name ───

/// One line of All apps: an app by its place in `State::apps`, or a folder holding apps and folders.
pub(crate) enum Node {
    App(usize),
    Folder { name: String, path: String, children: Vec<Node> },
}
impl Node {
    fn name<'a>(&'a self, apps: &'a [smooth_platform::apps::App]) -> &'a str {
        match self {
            Node::App(i) => &apps[*i].name,
            Node::Folder { name, .. } => name,
        }
    }
}
/// The All apps tree of a state and language; shared between the header and every strip of the list.
pub type Sections = Rc<Vec<(String, Vec<Node>)>>;
/// A folder being built while apps are put into their paths.
#[derive(Default)]
struct Group {
    name: String,
    /// Places in `State::apps`, not copies of the apps.
    apps: Vec<usize>,
    dirs: Vec<Group>,
}
impl Group {
    fn dir(&mut self, part: &str) -> &mut Group {
        if let Some(i) = self.dirs.iter().position(|g| g.name == part) {
            &mut self.dirs[i]
        } else {
            self.dirs.push(Group { name: part.to_string(), ..Default::default() });
            self.dirs.last_mut().unwrap()
        }
    }
    /// Turns the tree into sorted lines: apps and folders together by their names as a reader compares them.
    fn into_nodes(self, apps: &[smooth_platform::apps::App], prefix: &str) -> Vec<Node> {
        let mut v: Vec<(String, Node)> = self.apps.into_iter().map(|i| (key(&apps[i].name), Node::App(i))).collect();
        for d in self.dirs {
            let path = if prefix.is_empty() { d.name.clone() } else { format!("{prefix}/{}", d.name) };
            let name = d.name.clone();
            let children = d.into_nodes(apps, &path);
            if !children.is_empty() {
                v.push((key(&name), Node::Folder { name, path, children }));
            }
        }
        v.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.name(apps).cmp(b.1.name(apps))));
        v.into_iter().map(|x| x.1).collect()
    }
}
/// Case- and accent-blind key for sorting names, as search compares them.
fn key(s: &str) -> String {
    s.chars().flat_map(|c| smooth_core::search::fold(c).to_lowercase()).collect()
}
/// Which heading a name stands under, by Windows' own collation for the interface language `tag`: `A`–`Z` for Latin
/// letters (accents folded); Chinese by its pinyin initial (`微信` → `W`, from Windows' `拼音W` label); `#` for digits
/// and symbols; and for scripts Windows groups in its own way (Japanese kana, Cyrillic, or Han under an English
/// collation) the label Windows gives, such as `あ`, `Ж` or `漢字`.
fn group_of(name: &str, tag: &str) -> String {
    let first = name.trim().chars().next().unwrap_or('#');
    if first.is_ascii_digit() {
        return "#".into();
    }
    if !first.is_alphanumeric() {
        return "&".into();
    }
    let f = smooth_core::search::fold(first).to_ascii_uppercase();
    if f.is_ascii_uppercase() {
        return f.to_string();
    }
    // Let Windows' CharacterGroupings say which group the character belongs to: the same tables its Start menu uses.
    if let Some(label) = smooth_platform::util::character_group(first, tag) {
        if let Some(letter) = label.chars().rev().find(|c| c.is_ascii_alphabetic()) {
            return letter.to_ascii_uppercase().to_string();
        }
        // "漢字/汉字" (Han under a non-Chinese collation) heads the section as the first part.
        let head = label.split('/').next().unwrap_or(&label).trim();
        if !head.is_empty() && head != "#" {
            return head.to_string();
        }
    }
    "#".into()
}
/// How the headings are ordered: `&` first, then `#`, then A–Z, then any labels of other scripts in Windows' own order
/// for the language (`zh-TW` puts `2筆` before `10筆`); a label Windows does not list follows, sorted by its text.
fn section_rank(key: &str, tag: &str) -> (u8, usize, String) {
    if key == "&" {
        (0, 0, String::new())
    } else if key == "#" {
        (1, 0, String::new())
    } else if key.len() == 1 && key.as_bytes()[0].is_ascii_uppercase() {
        (2, key.as_bytes()[0] as usize, String::new())
    } else {
        (3, smooth_platform::util::character_group_index(tag, key).unwrap_or(usize::MAX), key.to_string())
    }
}
/// How many programs a folder holds in all, sub-folders included.
#[cfg(test)]
fn count_apps(nodes: &[Node]) -> usize {
    nodes
        .iter()
        .map(|n| match n {
            Node::App(_) => 1,
            Node::Folder { children, .. } => count_apps(children),
        })
        .sum()
}
/// All apps grouped under their headings for the interface language `tag`, each heading's lines sorted. Empty when
/// "Show all apps" is off or no apps are known. This is pure and may run on a worker thread.
pub(crate) fn sections_for_apps(apps: &[smooth_platform::apps::App], all: bool, tag: &str) -> Vec<(String, Vec<Node>)> {
    if !all || apps.is_empty() {
        return vec![];
    }
    let mut root = Group::default();
    for (i, app) in apps.iter().enumerate() {
        let mut g = &mut root;
        for part in &app.folder {
            g = g.dir(part);
        }
        g.apps.push(i);
    }
    let mut by_group: BTreeMap<(u8, usize, String), (String, Vec<Node>)> = BTreeMap::new();
    for n in root.into_nodes(apps, "") {
        let key = group_of(n.name(apps), tag);
        by_group.entry(section_rank(&key, tag)).or_insert_with(|| (key, vec![])).1.push(n);
    }
    by_group.into_values().collect()
}
#[cfg(test)]
fn sections_for(st: &State, tag: &str) -> Vec<(String, Vec<Node>)> {
    sections_for_apps(&st.apps, st.cfg.search.all_apps, tag)
}
/// The cached tree when it is ready for the current language; `None` while the worker is still sorting.
pub(crate) fn cached_sections(st: &State) -> Option<Sections> {
    let tag = smooth_core::i18n::tag();
    st.start_sections.borrow().as_ref().filter(|(cached, _)| cached == tag).map(|(_, tree)| tree.clone())
}
fn sections(st: &State) -> Sections {
    cached_sections(st).unwrap_or_else(|| Rc::new(vec![]))
}
/// Previews and tests: build the tree at once and keep it in the cache.
pub(crate) fn warm_sections(st: &State) {
    let tag = smooth_core::i18n::tag();
    let tree = Rc::new(sections_for_apps(&st.apps, st.cfg.search.all_apps, tag));
    *st.start_sections.borrow_mut() = Some((tag.to_string(), tree));
}

fn inner_width(width: f32) -> f32 {
    width - 2.0 * (EXPAND_INSET + EXPAND_PAD)
}
/// The height of a block of lines (and of any open folders' sub-grids below their rows). The same arithmetic as
/// [`draw_nodes`], so what is painted and what the scroller knows always agree.
fn measure_nodes(nodes: &[Node], open: &HashSet<String>, width: f32) -> f32 {
    if nodes.is_empty() {
        return 0.0;
    }
    let mut h = nodes.len().div_ceil(COLS) as f32 * TILE;
    for row in nodes.chunks(COLS) {
        for n in row {
            if let Node::Folder { path, children, .. } = n {
                if open.contains(path) {
                    h += EXPAND_TOP + 2.0 * EXPAND_PAD + measure_nodes(children, open, inner_width(width)) + EXPAND_GAP;
                }
            }
        }
    }
    h
}
/// All apps' height with the letter headings and the open folders.
fn apps_height(st: &State, width: f32) -> f32 {
    sections(st).iter().map(|(_, nodes)| LETTER + measure_nodes(nodes, &st.start_open, width)).sum()
}
/// The pinned and recent page's body: pins, recent files, nothing else.
fn home_height(st: &State, visible: bool) -> f32 {
    let pins = tiles(st);
    let rows = if visible { pins.len().div_ceil(COLS).clamp(1, 3) } else { pins.len().div_ceil(COLS).max(1) } as f32;
    let recent = recent(st);
    let recent_rows = recent.div_ceil(2) as f32;
    rows * TILE + if recent > 0 { 34.0 + recent_rows * 48.0 } else { 0.0 }
}
/// The whole scrolled part of the current Start page.
fn body_height(st: &State, width: f32) -> f32 {
    match st.start_page {
        StartPage::Home => home_height(st, false),
        StartPage::Recent => recent_total(st).div_ceil(2) as f32 * RECENT_ROW,
        StartPage::Apps => {
            if !st.cfg.search.all_apps {
                0.0
            } else if cached_sections(st).is_some_and(|tree| !tree.is_empty()) {
                APPS_TOP + apps_height(st, width).max(1.0)
            } else {
                APPS_VIEW
            }
        }
    }
}

/// Where the body must scroll to bring a quick-navigation choice into view, in interface units.
pub fn jump_y(st: &State, target: StartJump) -> Option<f32> {
    let width = WIDTH - 2.0 * PAD;
    if matches!(target, StartJump::Recent) {
        let pins_h = tiles(st).len().div_ceil(COLS).max(1) as f32 * TILE;
        return Some(if recent(st) > 0 { (pins_h - 4.0).max(0.0) } else { 0.0 });
    }
    let tree = sections(st);
    let find = |pick: &dyn Fn(&str) -> bool| {
        let mut y = APPS_TOP;
        for (label, nodes) in tree.iter() {
            if pick(label) {
                return Some((y - 6.0).max(0.0));
            }
            y += LETTER + measure_nodes(nodes, &st.start_open, width);
        }
        None
    };
    match target {
        StartJump::Recent => unreachable!(),
        StartJump::Symbols => find(&|k| k == "&"),
        StartJump::Hash => find(&|k| k == "#"),
        StartJump::Letter(c) => {
            let want = c.to_ascii_uppercase().to_string();
            find(&|k| k == want)
        }
        StartJump::Other => find(&|k| k != "&" && k != "#" && !(k.len() == 1 && k.as_bytes()[0].is_ascii_uppercase())),
    }
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let chrome = PAD * 2.0 + SEARCH_H + HEAD_GAP + HEAD_H + BELOW_HEAD + FOOT_GAP + FOOT_H;
    let body = match st.start_page {
        StartPage::Home => home_height(st, true),
        StartPage::Apps => APPS_VIEW,
        StartPage::Recent => body_height(st, WIDTH - 2.0 * PAD).min(RECENT_VIEW),
    };
    (WIDTH, ctx.fit(chrome + body, 24.0))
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
    ui.out.body = Some((body, body_height(st, body.w)));

    let me = foot.cut_left(210.0);
    let pic = rect(me.x, me.cy() - 15.0, 30.0, 30.0);
    let avatar_tone = super::search::tint_color(&c, Tint::Violet);
    ui.p.fill(pic, 15.0, avatar_tone);
    let name = if st.user.is_empty() { &st.cfg.general.name } else { &st.user };
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 13.5, 600, smooth_core::color::ink_on(avatar_tone));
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
    let tree = sections(st);
    let has = |pick: &dyn Fn(&str) -> bool| tree.iter().any(|(label, _)| pick(label));
    let mut rows: Vec<(Option<char>, String, StartJump, bool)> = Vec::with_capacity(30);
    rows.push((Some(g::CLOCK), tr("Recent").into(), StartJump::Recent, true));
    rows.push((None, "&".into(), StartJump::Symbols, has(&|k| k == "&")));
    rows.push((None, "#".into(), StartJump::Hash, has(&|k| k == "#")));
    for ch in 'A'..='Z' {
        let s = ch.to_string();
        let on = has(&|k| k == s);
        rows.push((None, s, StartJump::Letter(ch), on));
    }
    let other = has(&|k| k != "&" && k != "#" && !(k.len() == 1 && k.as_bytes()[0].is_ascii_uppercase()));
    rows.push((Some(g::GLOBE), tr("Other scripts").into(), StartJump::Other, other));
    let (want_w, want_h) = (4.0 * 64.0, 8.0 * 48.0);
    let fit = ((area.w - 24.0) / want_w).min((area.h - 16.0) / want_h).clamp(0.35, 1.0);
    let (cw, ch) = (64.0 * fit, 48.0 * fit);
    let (x0, y0) = (area.x + (area.w - want_w * fit) / 2.0, area.y + (area.h - want_h * fit) / 2.0);
    rows.into_iter().enumerate().map(|(i, (glyph, label, jump, on))| NavItem { cell: rect(x0 + (i % 4) as f32 * cw, y0 + (i / 4) as f32 * ch, cw, ch), glyph, label, jump, on }).collect()
}

/// Where the quick navigation can be clicked: anywhere around it closes it, every available mark jumps.
pub(crate) fn nav_spots(ui: &mut Ui, area: Rect, items: &[NavItem]) {
    ui.spot(area, tr("Close"), 0.0, Act::StartNav).glow = None;
    for item in items.iter().filter(|i| i.on) {
        ui.spot(item.cell.inset(4.0, 4.0), &item.label, 14.0, Act::StartJump(item.jump));
    }
}

/// One mark of the quick navigation, centred in `r`. Used by the compositor's per-letter layers and by `--render`.
pub(crate) fn paint_nav_item(p: &Painter, c: &Palette, item: &NavItem, r: Rect) {
    let col = if item.on { c.text } else { c.faint };
    match item.glyph {
        Some(gl) => p.icon(gl, r, 20.0, col),
        None => p.text(&item.label, r, TextStyle { size: 19.0, weight: 400, align: Align::Center, color: col, wrap: false }),
    }
}

/// The static preview of the quick navigation used by `--render`.
pub(crate) fn paint_nav(ui: &Ui, items: &[NavItem]) {
    for item in items {
        paint_nav_item(ui.p, &ui.c, item, item.cell);
    }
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

/// The family tone a quick-launch tile leans to: sites cool, web pink, files lime, apps violet, folders warm.
fn tile_tint(kind: TileKind) -> Tint {
    match kind {
        TileKind::App => Tint::Violet,
        TileKind::Site => Tint::Cool,
        TileKind::Web => Tint::Pink,
        TileKind::File => Tint::Lime,
        TileKind::Folder => Tint::Warm,
    }
}

/// A tile's picture in `icon`: apps and files show their own icon, websites their cached favicon (the globe from the
/// soft badge until one arrives), folders a quiet tonal badge.
pub(crate) fn tile_art(ui: &Ui, t: &Tile, icon: Rect) {
    let c = ui.c;
    let tone = tint_color(&c, tile_tint(t.kind));
    match t.kind {
        TileKind::App => ui.picture(&tile_icon(ui.st, t), icon),
        TileKind::Site | TileKind::Web => {
            ui.p.fill(icon, (icon.w * 0.24).min(11.0), soft(&c, tone, 0.16));
            if let Some(b) = ui.st.icon(&crate::icons::favicon_key(&t.target)) {
                let pad = (icon.w.min(icon.h) * 0.16).max(1.0);
                ui.p.image_fit(&b, icon.inset(pad, pad), 1.0);
            } else {
                ui.p.icon(g::GLOBE, icon, icon.w.min(icon.h) * 0.5, tone);
            }
        }
        TileKind::File => {
            ui.p.fill(icon, 11.0, soft(&c, tone, 0.16));
            ui.picture(&tile_icon(ui.st, t), icon.inset(icon.w * 0.15, icon.h * 0.15));
        }
        TileKind::Folder => {
            ui.p.fill(icon, 11.0, soft(&c, tone, 0.16));
            ui.p.icon(g::FOLDER_FILL, icon, icon.w.min(icon.h) * 0.5, tone);
        }
    }
}

/// A folder's preview: up to four of its tiles as a 2 × 2 grid inside a quiet rounded card.
fn folder_preview(ui: &Ui, b: Rect, items: &[Tile]) {
    let c = ui.c;
    let tone = tint_color(&c, tile_tint(TileKind::Folder));
    ui.p.fill(b, 13.0, soft(&c, tone, 0.10));
    ui.p.stroke(b, 13.0, 1.0, c.line);
    if items.is_empty() {
        ui.p.icon(g::FOLDER_FILL, b, 20.0, tone);
        return;
    }
    let gap = 2.0;
    let mini = ((b.w - gap) / 2.0).round().min((b.h - gap) / 2.0).clamp(8.0, 21.0);
    let grid = mini * 2.0 + gap;
    let x0 = b.cx() - grid / 2.0;
    let y0 = b.cy() - grid / 2.0;
    for (k, t) in items.iter().take(4).enumerate() {
        let m = rect(x0 + (k % 2) as f32 * (mini + gap), y0 + (k / 2) as f32 * (mini + gap), mini, mini);
        match t.kind {
            TileKind::App | TileKind::File => ui.picture(&tile_icon(ui.st, t), m),
            _ => tile_art(ui, t, m),
        }
    }
}

fn tile(ui: &mut Ui, r: Rect, i: usize, t: &Tile) {
    let st = ui.st;
    let name = tile_name(st, t);
    let q = r.inset(4.0, 3.0);
    if st.tile_edit == Some(i) {
        if t.kind == TileKind::Folder {
            // The folder's name is being written: the tile turns into a field under its folder sign.
            ui.p.fill(q, 16.0, ui.c.raised);
            let tone = tint_color(&ui.c, tile_tint(TileKind::Folder));
            let ic = rect(q.cx() - 9.0, q.y + 12.0, 18.0, 18.0);
            ui.p.icon(g::FOLDER_FILL, ic, 16.0, tone);
            let f = rect(q.x + 6.0, q.y + 38.0, q.w - 12.0, 30.0);
            ui.field(f, Field::TileName, tr("Folder name"), None, 11.5);
            return;
        }
        // The alias is being written: the tile turns into the field.
        ui.p.fill(q, 16.0, ui.c.raised);
        let f = rect(q.x + 6.0, q.y + 16.0, q.w - 12.0, 30.0);
        ui.field(f, Field::TileAlias, tr("Alias, e.g. rs"), None, 12.5);
        ui.center(&name, rect(q.x + 4.0, q.bottom() - 26.0, q.w - 8.0, 18.0), 11.0, 400, ui.c.dim);
        return;
    }
    let s = ui.spot(q, &name, 16.0, Act::TileOpen(i));
    s.alt = Act::Open(What::Menu(Menu::Tile(i)));
    s.detail = if t.kind == TileKind::Folder {
        smooth_core::i18n::plural(t.items.len() as u64, "item", "items")
    } else if t.alias.is_empty() {
        String::new()
    } else {
        format!("@{}", tidy_alias(&t.alias))
    };
    if st.tile_sel == Some(i) {
        ui.out.ring = Some((q, 13.0));
    }
    paint_tile_visual(ui, q, t);
}

/// The picture of one tile in `q`: its icon or folder preview, its label and its alias badge, without interactivity.
/// Also used to paint a dragged tile into its own compositor layer.
pub(crate) fn paint_tile_visual(ui: &Ui, q: Rect, t: &Tile) {
    let c = ui.c;
    let name = tile_name(ui.st, t);
    let tone = tint_color(&c, tile_tint(t.kind));
    if t.kind == TileKind::Folder {
        folder_preview(ui, rect(q.cx() - 23.0, q.y + 5.0, 46.0, 46.0), &t.items);
    } else {
        let icon = rect(q.cx() - 20.0, q.y + 8.0, 40.0, 40.0);
        tile_art(ui, t, icon);
    }
    ui.wrap_label(&name, label_rect(q), LABEL_SIZE, 400, c.text);
    if t.kind != TileKind::Folder {
        let alias = tidy_alias(&t.alias);
        if !alias.is_empty() {
            let label = format!("@{alias}");
            let w = ui.p.measure(&label, 9.5, 600) + 12.0;
            let b = rect(q.x + 3.0, q.y + 2.0, w, 15.0);
            ui.p.fill(b, 7.5, tone);
            ui.center(&label, b, 9.5, 600, smooth_core::color::ink_on(tone));
        }
    }
}

/// One app in the All apps grid: icon, name, click to launch, right click for what else can be done.
fn app_tile(ui: &mut Ui, r: Rect, app: &smooth_platform::apps::App) {
    let st = ui.st;
    let q = r.inset(4.0, 3.0);
    let name = st.app_name(&app.id);
    let s = ui.spot(q, &name, 16.0, Act::Launch(app.id.clone()));
    s.alt = Act::Open(What::Menu(Menu::StartApp(app.id.clone())));
    let k = st.cfg.bar.icons.get(&app.id).map_or(app.id.as_str(), |s| s.as_str());
    ui.picture(&IconRef::App(k.into()), rect(q.cx() - 20.0, q.y + 8.0, 40.0, 40.0));
    ui.wrap_label(&name, label_rect(q), LABEL_SIZE, 400, ui.c.text);
}

/// One folder in the All apps grid: a filled folder sign in the accent. Clicking it opens or closes it in place.
fn folder_tile(ui: &mut Ui, r: Rect, name: &str, path: &str, open: bool) {
    let c = ui.c;
    let q = r.inset(4.0, 3.0);
    let s = ui.spot(q, name, 16.0, Act::StartFolder(path.to_string()));
    s.role = Role::Toggle(open);
    if open {
        ui.p.fill(q, 14.0, c.card);
        ui.p.stroke(q, 14.0, 1.0, c.line);
    }
    let ic = rect(q.cx() - 20.0, q.y + 8.0, 40.0, 40.0);
    let tone = super::search::tint_color(&c, Tint::Warm);
    ui.p.fill(ic, 11.0, super::search::soft(&c, tone, 0.16));
    // Fluent's filled folder glyph.
    ui.p.icon(g::FOLDER_FILL, ic, 20.0, tone);
    ui.wrap_label(name, label_rect(q), LABEL_SIZE, 400, c.text);
}

/// Paints one block of lines in the six-column grid. An open folder renders its sub-grid in a lighter card right
/// under its row, before the next row; nested open folders do the same inside it.
fn draw_nodes(ui: &mut Ui, a: Rect, nodes: &[Node], open: &HashSet<String>) {
    let c = ui.c;
    let st = ui.st;
    let mut y = a.y;
    for row in nodes.chunks(COLS) {
        let rects = rect(a.x, y, a.w, TILE).columns(COLS, 0.0);
        for (node, r) in row.iter().zip(rects) {
            match node {
                Node::App(i) => app_tile(ui, r, &st.apps[*i]),
                Node::Folder { name, path, .. } => folder_tile(ui, r, name, path, open.contains(path)),
            }
        }
        y += TILE;
        // Below the row: the sub-grid of every folder in it that is open, one card each.
        let inner_w = inner_width(a.w);
        for node in row {
            if let Node::Folder { path, children, .. } = node {
                if open.contains(path) {
                    let child_h = measure_nodes(children, open, inner_w);
                    let panel = rect(a.x + EXPAND_INSET, y + EXPAND_TOP, a.w - 2.0 * EXPAND_INSET, child_h + 2.0 * EXPAND_PAD);
                    ui.p.fill(panel, 14.0, c.card);
                    ui.p.stroke(panel, 14.0, 1.0, c.line);
                    let inner = rect(panel.x + EXPAND_PAD, panel.y + EXPAND_PAD, inner_w, child_h);
                    draw_nodes(ui, inner, children, open);
                    y += EXPAND_TOP + panel.h + EXPAND_GAP;
                }
            }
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

/// Page one: the pinned quick-launch tiles and the recent files.
fn body_home(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    let pins = tiles(st);
    if st.tile_drag.is_none() {
        if pins.is_empty() {
            ui.text(tr("Right-click an app to pin it here"), a.cut_top(TILE).inset(6.0, 0.0), 13.0, 400, c.faint);
        }
        for (row, chunk) in pins.chunks(COLS).enumerate() {
            let rects = a.cut_top(TILE).columns(COLS, 0.0);
            for (col, t) in chunk.iter().enumerate() {
                tile(ui, rects[col], row * COLS + col, t);
            }
        }
    } else {
        // The dragged grid is painted by its own compositor layers; keep its slot in the scroll area.
        for _ in 0..pins.len().div_ceil(COLS).max(1) {
            a.cut_top(TILE);
        }
    }
    if recent(st) > 0 {
        let head = a.cut_top(34.0);
        let label = tr("Show all");
        let w = ui.p.measure(label, 11.5, 500) + 4.0;
        let br = rect(head.right() - w - 8.0, head.y, w + 4.0, head.h);
        ui.right(label, br, 11.5, 500, c.dim);
        let s = ui.spot(rect(head.x + 6.0, head.y, head.w - 12.0, head.h), label, 8.0, Act::StartPage(StartPage::Recent));
        s.tip = Some(label.into());
        ui.text(tr("Recent"), rect(head.x + 6.0, head.y, head.w - w - 24.0, head.h), 13.0, 600, c.dim);
        let file_tone = super::search::tint_color(&c, Tint::Lime);
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(48.0).columns(2, 6.0)) {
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

/// A folder popup: four columns of tiles inside a rounded card, with its name above.
pub(crate) const FOLDER_COLS: usize = 4;
pub(crate) const FOLDER_COL_W: f32 = 78.0;
pub(crate) const FOLDER_CELL_H: f32 = 92.0;
pub(crate) const FOLDER_PAD: f32 = 14.0;
pub(crate) const FOLDER_HEAD: f32 = 40.0;

/// The folder pinned at `index`, if that tile is a folder.
pub fn folder_at(st: &State, index: usize) -> Option<Tile> {
    tiles(st).into_iter().nth(index).filter(|t| t.kind == TileKind::Folder)
}

pub fn folder_size(st: &State, index: usize) -> (f32, f32) {
    let count = folder_at(st, index).map_or(0, |t| t.items.len());
    let rows = count.div_ceil(FOLDER_COLS).max(1) as f32;
    let body = if count == 0 { 64.0 } else { rows * FOLDER_CELL_H };
    (FOLDER_COLS as f32 * FOLDER_COL_W + 2.0 * FOLDER_PAD, 2.0 * FOLDER_PAD + FOLDER_HEAD + body)
}

/// The header of a folder popup, and where its grid scrolls below it.
pub fn folder_draw(ui: &mut Ui, index: usize) {
    let c = ui.c;
    let Some(folder) = folder_at(ui.st, index) else { return };
    let mut a = ui.p.area().inset(FOLDER_PAD, FOLDER_PAD);
    let head = a.cut_top(FOLDER_HEAD);
    let name = tile_name(ui.st, &folder);
    let tone = tint_color(&c, tile_tint(TileKind::Folder));
    let name = ellipsize(ui, &name, 14.0, 600, (head.w - 34.0).max(20.0));
    let tw = ui.p.measure(&name, 14.0, 600);
    let group = 20.0 + 7.0 + tw;
    let x = head.cx() - group / 2.0;
    ui.p.icon(g::FOLDER_FILL, rect(x, head.cy() - 9.0, 18.0, 18.0), 16.0, tone);
    ui.text(&name, rect(x + 25.0, head.y, tw, head.h), 14.0, 600, c.text);
    let body = if folder.items.is_empty() { 64.0 } else { folder.items.len().div_ceil(FOLDER_COLS) as f32 * FOLDER_CELL_H };
    ui.out.body = Some((a, body));
}

/// The grid of a folder popup: every tile in it, four to a row, each opening what it stands for.
pub fn folder_body(ui: &mut Ui, index: usize) {
    let Some(folder) = folder_at(ui.st, index) else { return };
    let a = ui.p.area();
    if folder.items.is_empty() {
        ui.empty(a, g::FOLDER_FILL, tr("Empty folder"), "");
        return;
    }
    for (i, item) in folder.items.iter().enumerate() {
        let r = rect(a.x + (i % FOLDER_COLS) as f32 * FOLDER_COL_W, a.y + (i / FOLDER_COLS) as f32 * FOLDER_CELL_H, FOLDER_COL_W, FOLDER_CELL_H);
        let q = r.inset(2.0, 2.0);
        let name = tile_name(ui.st, item);
        let s = ui.spot(q, &name, 14.0, tile_action(item));
        if item.kind == TileKind::File {
            s.alt = Act::Open(What::Menu(Menu::File(item.target.clone())));
        }
        let icon = rect(q.cx() - 23.0, q.y + 6.0, 46.0, 46.0);
        if item.kind == TileKind::App || item.kind == TileKind::File {
            ui.picture(&tile_icon(ui.st, item), icon);
        } else {
            tile_art(ui, item, icon);
        }
        ui.wrap_label(&name, rect(q.x + 2.0, q.y + 56.0, q.w - 4.0, 30.0), 11.0, 400, ui.c.text);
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

/// The second-level Recent page: every recent file, up to 40, in two columns with its path under its name.
fn body_recent(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    let n = recent_total(st);
    if n == 0 {
        ui.empty(a, g::CLOCK, tr("No recent files"), "");
        return;
    }
    let file_tone = super::search::tint_color(&c, Tint::Lime);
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

/// Page two: all apps, sorted into letter sections. The tree is built in the background, so this paints a loading
/// line until it arrives; no app icon is asked for while this page has never been opened.
fn body_apps(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    if !st.cfg.search.all_apps {
        return;
    }
    let mut a = ui.p.area();
    let Some(tree) = cached_sections(st) else {
        ui.center(tr("Loading…"), a, 13.0, 400, c.dim);
        return;
    };
    if tree.is_empty() {
        ui.center(tr("Nothing to show"), a, 13.0, 400, c.dim);
        return;
    }
    a.y += APPS_TOP;
    a.h = (a.h - APPS_TOP).max(0.0);
    let open = &st.start_open;
    for (letter, nodes) in tree.iter() {
        let head = a.cut_top(LETTER);
        // A click anywhere on a heading opens the letter quick navigation.
        ui.spot(head.inset(0.0, 1.0), letter, 10.0, Act::StartNav);
        // A single letter sits in a fixed column; a longer label of another script takes the room it needs.
        let lw = ui.p.measure(letter, 13.5, 600).clamp(14.0, 120.0) + 10.0;
        ui.text(letter, rect(head.x + 6.0, head.y, lw, head.h), 13.5, 600, c.dim);
        ui.p.fill(rect(head.x + 6.0 + lw, head.cy(), (head.w - lw - 8.0).max(0.0), 1.0), 0.0, c.line);
        let h = measure_nodes(nodes, open, a.w);
        let block = a.cut_top(h);
        draw_nodes(ui, block, nodes, open);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str, folder: &[&str]) -> smooth_platform::apps::App {
        smooth_platform::apps::App { id: name.to_lowercase(), name: name.into(), folder: folder.iter().map(|s| s.to_string()).collect(), ..Default::default() }
    }

    #[test]
    fn all_apps_are_sorted_into_letter_sections_with_folders_in_their_place() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.apps = vec![
            app("Zoom", &[]),
            app("7-Zip", &[]),
            app("Accessories", &[]), // an app named like a folder stays an app
            app("Notepad", &["Accessories"]),
            app("Calculator", &["Accessories"]),
            app("Paint", &["Accessories"]),
            app("Bash", &["Git"]),
            app("Git GUI", &["Git"]),
            app("Terminal", &["Developer", "Tools"]),
            app("Editor", &["Developer", "Tools"]),
            app("微信", &[]),
            app("élan", &[]),
        ];
        // Under Chinese collation: `#` (digits), then A, D, E, G, W, Z. 微信 goes under W by its pinyin, not under `#`.
        let zh = sections_for(&st, "zh-CN");
        let letters: Vec<&str> = zh.iter().map(|s| s.0.as_str()).collect();
        assert_eq!(letters, ["#", "A", "D", "E", "G", "W", "Z"]);
        let apps = &st.apps;
        let names = |list: &[(String, Vec<Node>)], letter: &str| -> Vec<String> { list.iter().find(|s| s.0 == letter).unwrap().1.iter().map(|n| n.name(apps).to_string()).collect() };
        assert_eq!(names(&zh, "#"), ["7-Zip"]);
        assert_eq!(names(&zh, "W"), ["微信"], "a Chinese name is filed by its pinyin initial");
        assert_eq!(names(&zh, "E"), ["élan"], "an accent is folded into its plain letter");
        // In A: the app called Accessories and the folder Accessories side by side; the folder's contents live inside it.
        assert_eq!(names(&zh, "A"), ["Accessories", "Accessories"]);
        let a = &zh.iter().find(|s| s.0 == "A").unwrap().1;
        let Node::Folder { path, children, .. } = &a[1] else { panic!("second A is the Accessories folder") };
        assert_eq!(path, "Accessories");
        assert_eq!(count_apps(children), 3);
        assert_eq!(children.iter().map(|n| n.name(apps).to_string()).collect::<Vec<_>>(), ["Calculator", "Notepad", "Paint"]);
        // D: Developer is a folder holding a folder; Tools holds two apps.
        let d = &zh.iter().find(|s| s.0 == "D").unwrap().1;
        assert_eq!(d.len(), 1);
        let Node::Folder { path, children, .. } = &d[0] else { panic!("Developer is a folder") };
        assert_eq!(path, "Developer");
        assert_eq!(children.len(), 1);
        let Node::Folder { path: inner, children: tools, .. } = &children[0] else { panic!("Tools is a folder") };
        assert_eq!(inner, "Developer/Tools");
        assert_eq!(tools.iter().map(|n| n.name(apps).to_string()).collect::<Vec<_>>(), ["Editor", "Terminal"]);
        // Under an English collation Windows groups Han names together (漢字/汉字), never under `#`.
        let en = sections_for(&st, "en-US");
        assert!(!names(&en, "#").contains(&"微信".to_string()));
        assert!(en.iter().any(|(k, nodes)| nodes.iter().any(|n| n.name(apps) == "微信") && k != "#"));
        assert_eq!(group_of("7-Zip", "zh-CN"), "#");
    }

    #[test]
    fn start_tile_drops_find_gaps_and_folders_and_ripple_outward() {
        let tiles: Vec<Tile> = (0..7).map(|i| Tile::plain(TileKind::App, format!("a{i}"), "", "")).collect();
        let w = 604.0;
        let cw = w / COLS as f32;
        let grip = (50.0, 46.0);
        // Still over its own slot: the lifted tile gets its own gap (no hint line there).
        assert_eq!(drop_at(&tiles, 0, (50.0, 46.0), w, grip), Some(TileDrop::Gap(0)));
        // Outside the grid cancels.
        assert_eq!(drop_at(&tiles, 0, (cw * 1.5, -4.0), w, grip), None);
        assert_eq!(drop_at(&tiles, 0, (cw * 1.5, TILE * 2.5), w, grip), None);
        // Past the lift dead zone, resting in the middle of a tile merges into it (the second cell shows tile 2).
        let center = slot_rect(w, 1);
        assert_eq!(drop_at(&tiles, 0, (center.cx(), center.cy()), w, grip), Some(TileDrop::Merge(2)));
        // The tile that slid into the dragged tile's old slot can still be merged into after a real move.
        assert_eq!(drop_at(&tiles, 0, (86.0, 46.0), w, grip), Some(TileDrop::Merge(1)));
        // A gap between two cells inserts at that place among the other tiles.
        let between = (slot_rect(w, 1).right(), slot_rect(w, 1).cy());
        assert_eq!(drop_at(&tiles, 0, between, w, grip), Some(TileDrop::Gap(2)));
        // Merging puts a folder where the target was and flattens folders.
        let merged = merge_folder(&tiles, 0, 3).unwrap();
        assert_eq!(merged.len(), tiles.len() - 1);
        assert_eq!(merged[2].kind, TileKind::Folder);
        assert_eq!(merged[2].items.len(), 2);
        assert!(merged[2].name.is_empty());
        let folder = merged[2].clone();
        let again = merge_folder(&merged, 5, 2).unwrap();
        assert_eq!(again[2].kind, TileKind::Folder);
        assert_eq!(again[2].items.len(), 3, "a folder stays one folder");
        assert!(again.iter().filter(|t| t.kind == TileKind::Folder).count() == 1);
        assert_eq!(folder.items.len(), 2);
        // The drop line is vertical inside a row and horizontal between rows.
        let (line, vertical) = gap_line(&tiles, 0, 2, w).unwrap();
        assert!(vertical && (line.cx() - 2.0 * cw).abs() < 0.5 && line.h > 40.0);
        let (line, vertical) = gap_line(&tiles, 0, COLS, w).unwrap();
        assert!(!vertical && line.w > 100.0 && (line.cy() - TILE).abs() < 1.0);
        // The ripple pushes nearest neighbours 8 px, each further one 0.7 of the last, 24 ms later.
        assert_eq!(ripple(1, 2, true), (-8.0, 0.0, 0));
        assert_eq!(ripple(2, 2, true), (8.0, 0.0, 0));
        let (dx, _, delay) = ripple(0, 2, true);
        assert!((dx + 5.6).abs() < 1e-4 && delay == 24);
        let (dx2, _, delay2) = ripple(0, 3, true);
        assert!((dx2 + 8.0 * 0.49).abs() < 1e-4 && delay2 == 48);
    }

    #[test]
    fn the_recent_page_shows_up_to_forty_files() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.recent = (0..60).map(|i| (format!("f{i}.txt"), format!(r"C:\f{i}.txt"))).collect();
        assert_eq!(recent(&st), 6, "the home page keeps a short preview");
        assert_eq!(recent_total(&st), 40, "the second-level page stops at 40");
        assert!(body_height(&st, WIDTH - 2.0 * PAD) > 0.0);
        st.start_page = StartPage::Recent;
        assert_eq!(body_height(&st, WIDTH - 2.0 * PAD), 20.0 * RECENT_ROW);
        st.cfg.search.recent = false;
        assert_eq!(recent_total(&st), 0);
    }

    #[test]
    fn open_folders_add_height_under_their_row_and_never_change_what_is_listed() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.apps = vec![app("Notepad", &["Accessories"]), app("Calculator", &["Accessories"]), app("Paint", &["Accessories"]), app("Zoom", &[]), app("微信", &[]), app("Word", &[]), app("Excel", &[])];
        let width = 604.0;
        let a_nodes = sections_for(&st, "en-US").into_iter().find(|s| s.0 == "A").unwrap().1;
        let closed = measure_nodes(&a_nodes, &st.start_open, width);
        assert_eq!(closed, TILE, "one row of six cells holds folder + Zoom");
        st.start_open.insert("Accessories".into());
        let open = measure_nodes(&a_nodes, &st.start_open, width);
        // Open adds the top gap, the card's padding top and bottom, one row for its three apps and the gap after the card.
        assert_eq!(open - closed, EXPAND_TOP + 2.0 * EXPAND_PAD + TILE + EXPAND_GAP);
        // A smaller nested grid wraps by the same six columns.
        let inner_nodes: Vec<Node> = (0..7).map(Node::App).collect();
        assert_eq!(measure_nodes(&inner_nodes, &st.start_open, inner_width(width)), 2.0 * TILE);
        // Showing all apps off hides the catalogue; the pins stay.
        st.cfg.search.all_apps = false;
        assert!(sections(&st).is_empty());
    }

    #[test]
    fn pinned_folder_names_and_site_favicons_are_kept() {
        use smooth_core::config::StartPin;
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        let folder = Tile::folder("", vec![Tile::plain(TileKind::Site, "https://www.youtube.com/watch?v=1", "", "YouTube")]);
        st.cfg.bar.start_pins = Some(vec![StartPin::Tile(folder), StartPin::Tile(Tile::plain(TileKind::Site, "https://github.com", "", "GitHub"))]);
        let mut pins = tiles(&st);
        assert_eq!(tile_name(&st, &pins[0]), "Folder");
        pins[0].name = "Work".into();
        assert_eq!(tile_name(&st, &pins[0]), "Work");
        // Both the site inside the folder and the plain pinned site ask for the favicon of their origin.
        assert_eq!(favicon_keys(&st), ["favicon:https://github.com", "favicon:https://www.youtube.com"]);
        assert!(matches!(tile_icon(&st, &pins[1]), IconRef::Site(ref u) if u == "https://github.com"));
    }
}
