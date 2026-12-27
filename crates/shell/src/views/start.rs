//! Start: the quick-launch grid of pinned tiles, recent files and all apps. Search lives in its own panel
//! (`views::search`); the box at the top opens it, and so does typing here.
//!
//! The quick-launch grid stays tiles; **All apps** is the catalogue: alphabetical letter sections, and the folders of
//! the Start menu's Programs folder as folder cards in the same six-column grid. A folder card opens in place as a
//! lighter sub-grid under its row — nested folders open the same way — and keeps the sections below it in order.
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{Tile, TileKind};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;

const PAD: f32 = 18.0;
const COLS: usize = 6;
const TILE: f32 = 92.0;
/// A letter heading in All apps.
const LETTER: f32 = 30.0;
/// The card an open folder's sub-grid sits in: inset from the grid, then padded inside.
const EXPAND_INSET: f32 = 6.0;
const EXPAND_TOP: f32 = 4.0;
const EXPAND_PAD: f32 = 10.0;
const EXPAND_GAP: f32 = 6.0;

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
/// How the headings are ordered: `#` first, then A–Z, then any labels of other scripts in Windows' own order for the
/// language (`zh-TW` puts `2筆` before `10筆`); a label Windows does not list follows, sorted by its text.
fn section_rank(key: &str, tag: &str) -> (u8, usize, String) {
    if key == "#" {
        (0, 0, String::new())
    } else if key.len() == 1 && key.as_bytes()[0].is_ascii_uppercase() {
        (1, key.as_bytes()[0] as usize, String::new())
    } else {
        (2, smooth_platform::util::character_group_index(tag, key).unwrap_or(usize::MAX), key.to_string())
    }
}
/// How many programs a folder holds in all, sub-folders included.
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
/// "Show all apps" is off or no apps are known.
fn sections_for(st: &State, tag: &str) -> Vec<(String, Vec<Node>)> {
    if listed(st).is_empty() {
        return vec![];
    }
    let mut root = Group::default();
    for (i, app) in st.apps.iter().enumerate() {
        let mut g = &mut root;
        for part in &app.folder {
            g = g.dir(part);
        }
        g.apps.push(i);
    }
    let mut by_group: BTreeMap<(u8, usize, String), (String, Vec<Node>)> = BTreeMap::new();
    for n in root.into_nodes(&st.apps, "") {
        let key = group_of(n.name(&st.apps), tag);
        by_group.entry(section_rank(&key, tag)).or_insert_with(|| (key, vec![])).1.push(n);
    }
    by_group.into_values().collect()
}
fn sections(st: &State) -> Sections {
    let tag = smooth_core::i18n::tag();
    {
        let cache = st.start_sections.borrow();
        if let Some((cached_tag, tree)) = cache.as_ref() {
            if cached_tag == tag {
                return tree.clone();
            }
        }
    }
    // Built once, not once per strip or per arriving icon.
    let tree = Rc::new(sections_for(st, tag));
    *st.start_sections.borrow_mut() = Some((tag.to_string(), tree.clone()));
    tree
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
/// The whole scrolled part of Start, pins and recent files included.
fn body_height(st: &State, width: f32) -> f32 {
    let pins = tiles(st);
    let recent = if st.cfg.search.recent { st.recent.len().min(6) } else { 0 };
    30.0 + pins.len().div_ceil(COLS).max(1) as f32 * TILE
        + if recent > 0 { 34.0 + recent.div_ceil(2) as f32 * 48.0 } else { 0.0 }
        + if listed(st).is_empty() { 0.0 } else { 34.0 + apps_height(st, width) }
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let pins = tiles(st).len().div_ceil(COLS).clamp(1, 3) as f32;
    let recent = if st.cfg.search.recent { st.recent.len().min(6).div_ceil(2) as f32 } else { 0.0 };
    // Pins, recent files and the beginning of all apps, so that it is clear there is more below.
    let apps = if listed(st).is_empty() { 0.0 } else { 34.0 + 2.4 * TILE };
    let list = 30.0 + pins * TILE + if recent > 0.0 { 34.0 + recent * 48.0 } else { 0.0 } + apps;
    (640.0, ctx.fit(PAD + 48.0 + 12.0 + list + 10.0 + 40.0 + PAD, 24.0))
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
    ui.out.body = Some((a, body_height(st, a.w)));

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

/// One app in the All apps grid: icon, name, click to launch, right click for what else can be done.
fn app_tile(ui: &mut Ui, r: Rect, app: &smooth_platform::apps::App) {
    let st = ui.st;
    let q = r.inset(4.0, 3.0);
    let name = st.app_name(&app.id);
    let s = ui.spot(q, &name, 16.0, Act::Launch(app.id.clone()));
    s.alt = Act::Open(What::Menu(Menu::StartApp(app.id.clone())));
    let k = st.cfg.bar.icons.get(&app.id).map_or(app.id.as_str(), |s| s.as_str());
    ui.picture(&IconRef::App(k.into()), rect(q.cx() - 20.0, q.y + 12.0, 40.0, 40.0));
    ui.center(&name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, 400, ui.c.text);
}

/// One folder in the All apps grid: a folder sign in the accent, a small chevron that says it opens, and how many
/// programs are inside. Clicking it opens or closes it in place.
fn folder_tile(ui: &mut Ui, r: Rect, name: &str, path: &str, count: usize, open: bool) {
    let c = ui.c;
    let q = r.inset(4.0, 3.0);
    let s = ui.spot(q, &format!("{name} ({count})"), 16.0, Act::StartFolder(path.to_string()));
    s.role = Role::Toggle(open);
    if open {
        ui.p.fill(q, 14.0, c.card);
        ui.p.stroke(q, 14.0, 1.0, c.line);
    }
    let ic = rect(q.cx() - 20.0, q.y + 12.0, 40.0, 40.0);
    ui.p.fill(ic, 11.0, super::search::soft(&c, c.accent, 0.16));
    ui.p.icon(g::FOLDER, ic, 19.0, c.accent);
    // A small chevron on the corner of the sign says that it opens, and which way it is now.
    let badge = rect(ic.right() - 13.0, ic.bottom() - 13.0, 16.0, 16.0);
    ui.p.circle(badge.cx(), badge.cy(), 8.0, c.raised);
    ui.p.icon(if open { g::UP } else { g::DOWN }, badge, 8.0, c.dim);
    // The count of programs inside, small in the other corner.
    let count_label = count.to_string();
    let cw = ui.p.measure(&count_label, 9.0, 600) + 10.0;
    let pill = rect(ic.x - 2.0, ic.y - 3.0, cw, 15.0);
    ui.p.fill(pill, 7.5, c.track);
    ui.center(&count_label, pill, 9.0, 600, c.dim);
    ui.center(name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, 400, c.text);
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
                Node::Folder { name, path, children } => folder_tile(ui, r, name, path, count_apps(children), open.contains(path)),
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
        let open = &st.start_open;
        let tree = sections(st);
        for (letter, nodes) in tree.iter() {
            let head = a.cut_top(LETTER);
            // A single letter sits in a fixed column; a longer label of another script takes the room it needs.
            let lw = ui.p.measure(&letter, 13.5, 600).max(14.0).min(120.0) + 10.0;
            ui.text(&letter, rect(head.x + 6.0, head.y, lw, head.h), 13.5, 600, c.dim);
            ui.p.fill(rect(head.x + 6.0 + lw, head.cy(), (head.w - lw - 8.0).max(0.0), 1.0), 0.0, c.line);
            let h = measure_nodes(nodes, open, a.w);
            let block = a.cut_top(h);
            draw_nodes(ui, block, nodes, open);
        }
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
    fn open_folders_add_height_under_their_row_and_never_change_what_is_listed() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.apps = vec![
            app("Notepad", &["Accessories"]),
            app("Calculator", &["Accessories"]),
            app("Paint", &["Accessories"]),
            app("Zoom", &[]),
            app("微信", &[]),
            app("Word", &[]),
            app("Excel", &[]),
        ];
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
}
