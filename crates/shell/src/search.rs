//! What typing in Start finds.
use crate::state::*;
use crate::ui::g;
use serde::{Deserialize, Serialize};
use smooth_core::config::{Tile, TileKind};
use smooth_core::i18n::tr;
use smooth_core::removal::Remove;
use smooth_core::{calc, quickadd, search, sites, units};

/// What can be done again with a result kept in the Search history. Only repeatable actions are kept; a result whose
/// action depends on a moment (opening a notification, ticking one to-do by its place) is not.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HistoryAction {
    #[default]
    None,
    Launch(String),
    App(String),
    Url(String),
    Copy(String),
    Shell(String),
    Paste(u64),
    Timer(i64),
    Wifi(bool),
    Bluetooth(bool),
    Mute,
    Focus,
    Open(String),
}

fn quick_name(q: Quick) -> &'static str {
    match q {
        Quick::Main => "main",
        Quick::Wifi => "wifi",
        Quick::Bluetooth => "bluetooth",
        Quick::Sound => "sound",
        Quick::Power => "power",
        Quick::Input => "input",
        Quick::Color => "color",
    }
}
fn quick_of(s: &str) -> Option<Quick> {
    Some(match s {
        "main" => Quick::Main,
        "wifi" => Quick::Wifi,
        "bluetooth" => Quick::Bluetooth,
        "sound" => Quick::Sound,
        "power" => Quick::Power,
        "input" => Quick::Input,
        "color" => Quick::Color,
        _ => return None,
    })
}
fn page_name(p: Page) -> &'static str {
    match p {
        Page::General => "general",
        Page::Look => "look",
        Page::Bar => "bar",
        Page::Home => "home",
        Page::Search => "search",
        Page::Alerts => "alerts",
        Page::Keys => "keys",
        Page::Ai => "ai",
        Page::Feeds => "feeds",
        Page::Privacy => "privacy",
        Page::About => "about",
    }
}
fn page_of(s: &str) -> Option<Page> {
    Page::ALL.into_iter().find(|p| page_name(*p) == s)
}
fn route_of(w: &What) -> Option<String> {
    Some(match w {
        What::Home => "home".into(),
        What::Calendar => "calendar".into(),
        What::Start => "start".into(),
        What::Search => "search".into(),
        What::Background => "background".into(),
        What::Clips => "clips".into(),
        What::Shot => "shot".into(),
        What::Update => "update".into(),
        What::Switcher => "switcher".into(),
        What::Quick(q) => format!("quick:{}", quick_name(*q)),
        What::Settings(p) => format!("settings:{}", page_name(*p)),
        What::Weather => "weather".into(),
        What::Plugin => "plugin".into(),
        What::Shell => "shell".into(),
        _ => return None,
    })
}
fn what_of(route: &str) -> Option<What> {
    // History from when pinned icons had a page of their own now opens the background apps panel.
    if route == "quick:tray" {
        return Some(What::Background);
    }
    if let Some(q) = route.strip_prefix("quick:") {
        return Some(What::Quick(quick_of(q)?));
    }
    if let Some(p) = route.strip_prefix("settings:") {
        return Some(What::Settings(page_of(p)?));
    }
    Some(match route {
        "home" => What::Home,
        "calendar" => What::Calendar,
        "start" => What::Start,
        "search" => What::Search,
        "background" => What::Background,
        "clips" => What::Clips,
        "shot" => What::Shot,
        "update" => What::Update,
        "switcher" => What::Switcher,
        "weather" => What::Weather,
        "plugin" => What::Plugin,
        "shell" => What::Shell,
        _ => return None,
    })
}
impl HistoryAction {
    fn from_act(act: &Act) -> Self {
        match act {
            Act::Launch(id) => Self::Launch(id.clone()),
            Act::App(id) => Self::App(id.clone()),
            Act::Url(u) => Self::Url(u.clone()),
            Act::Copy(s) => Self::Copy(s.clone()),
            Act::Shell(s) => Self::Shell(s.clone()),
            Act::Paste(id) => Self::Paste(*id),
            Act::Timer(s) => Self::Timer(*s),
            Act::Wifi(b) => Self::Wifi(*b),
            Act::Bluetooth(b) => Self::Bluetooth(*b),
            Act::Mute => Self::Mute,
            Act::Focus => Self::Focus,
            Act::Open(w) => match route_of(w) {
                Some(r) => Self::Open(r),
                None => Self::None,
            },
            _ => Self::None,
        }
    }
    fn to_act(&self) -> Option<Act> {
        Some(match self {
            Self::None => return None,
            Self::Launch(id) => Act::Launch(id.clone()),
            Self::App(id) => Act::App(id.clone()),
            Self::Url(u) => Act::Url(u.clone()),
            Self::Copy(s) => Act::Copy(s.clone()),
            Self::Shell(s) => Act::Shell(s.clone()),
            Self::Paste(id) => Act::Paste(*id),
            Self::Timer(s) => Act::Timer(*s),
            Self::Wifi(b) => Act::Wifi(*b),
            Self::Bluetooth(b) => Act::Bluetooth(*b),
            Self::Mute => Act::Mute,
            Self::Focus => Act::Focus,
            Self::Open(r) => Act::Open(what_of(r)?),
        })
    }
}

/// One result that was applied from Search: what it looked like and how to do it again.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryItem {
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sub: String,
    pub kind: String,
    pub icon: IconRef,
    #[serde(default)]
    pub tint: Tint,
    pub action: HistoryAction,
}
impl HistoryItem {
    pub fn from_hit(h: &Hit) -> Option<HistoryItem> {
        let action = HistoryAction::from_act(&h.act);
        (action != HistoryAction::None).then(|| HistoryItem { title: h.title.clone(), sub: h.sub.clone(), kind: h.kind.to_string(), icon: h.icon.clone(), tint: h.tint, action })
    }
    pub fn act(&self) -> Option<Act> {
        self.action.to_act()
    }
}

/// Puts `item` at the front of the applied-results history, dropping an earlier copy of the same title and kind and
/// keeping at most [`smooth_core::search::HISTORY_MAX`] entries. Returns whether the list changed.
pub fn remember(history: &mut Vec<HistoryItem>, item: HistoryItem) -> bool {
    if item.action == HistoryAction::None || item.title.trim().is_empty() {
        return false;
    }
    let before = history.clone();
    history.retain(|x| !(x.title.eq_ignore_ascii_case(&item.title) && x.kind.eq_ignore_ascii_case(&item.kind)));
    history.insert(0, item);
    history.truncate(smooth_core::search::HISTORY_MAX);
    *history != before
}

/// Cleans the history loaded from disk: drops entries that cannot be applied again or repeat an earlier one, and
/// caps the length.
pub fn tidy_history(history: &mut Vec<HistoryItem>) {
    let mut out = Vec::with_capacity(history.len().min(smooth_core::search::HISTORY_MAX));
    for mut item in history.drain(..) {
        let title = item.title.trim().to_string();
        if item.action == HistoryAction::None || title.is_empty() {
            continue;
        }
        item.title = title;
        if out.iter().any(|x: &HistoryItem| x.title.eq_ignore_ascii_case(&item.title) && x.kind.eq_ignore_ascii_case(&item.kind)) {
            continue;
        }
        out.push(item);
        if out.len() == smooth_core::search::HISTORY_MAX {
            break;
        }
    }
    *history = out;
}

/// Pages of Windows settings people look for, with words they might type.
const PAGES: &[(&str, &str, char)] = &[
    ("Display", "ms-settings:display", g::SCREEN),
    ("Sound", "ms-settings:sound", g::SPEAKER),
    ("Bluetooth and devices", "ms-settings:bluetooth", g::BLUETOOTH),
    ("Wi-Fi", "ms-settings:network-wifi", g::WIFI[4]),
    ("Network and internet", "ms-settings:network", g::NETWORK),
    ("Wallpaper", "ms-settings:personalization-background", g::PICTURE),
    ("Colours", "ms-settings:personalization-colors", g::BRUSH),
    ("Installed apps", "ms-settings:appsfeatures", g::APPS),
    ("Default apps", "ms-settings:defaultapps", g::APPS),
    ("Startup apps", "ms-settings:startupapps", g::APPS),
    ("Windows Update", "ms-settings:windowsupdate", g::RESTART),
    ("Power and sleep", "ms-settings:powersleep", g::POWER),
    ("Storage", "ms-settings:storagesense", g::DISK),
    ("Mouse", "ms-settings:mousetouchpad", g::SETTINGS),
    ("Keyboard", "ms-settings:easeofaccess-keyboard", g::KEYBOARD),
    ("Language and region", "ms-settings:regionlanguage", g::GLOBE),
    ("Date and time", "ms-settings:dateandtime", g::CLOCK),
    ("Printers and scanners", "ms-settings:printers", g::FILE),
    ("Accounts", "ms-settings:yourinfo", g::PERSON),
    ("Privacy and security", "ms-settings:privacy", g::SHIELD),
    ("Windows Security", "windowsdefender:", g::SHIELD),
    ("Night light", "ms-settings:nightlight", g::NIGHT),
    ("Taskbar", "ms-settings:taskbar", g::APPS),
    ("About this PC", "ms-settings:about", g::INFO),
];

/// The colour a kind of row leans to: its chip, the tile behind its sign, the letters that matched.
fn tint_of(kind: &str) -> Tint {
    let is = |s: &'static str| kind == tr(s);
    if is("Site") || is("Settings") || is("Windows settings") || is("Control") {
        Tint::Cool
    } else if is("Convert") || is("Result") || is("PowerShell") {
        Tint::Warm
    } else if is("File") || is("Folder") || is("To do") {
        Tint::Mint
    } else if is("Suggestion") || is("Stash") {
        Tint::Pink
    } else if is("Notifications") {
        Tint::Violet
    } else if is("Web") {
        Tint::Neutral
    } else {
        Tint::Accent
    }
}

fn hit(title: &str, sub: &str, icon: IconRef, kind: &'static str, act: Act, score: i32) -> Hit {
    Hit { title: title.into(), sub: sub.into(), icon, act, kind, more: vec![], score, tint: tint_of(kind) }
}

/// Whether this tile is already on the quick-launch grid.
pub fn pinned_tile(st: &State, t: &Tile) -> bool {
    crate::views::start::tiles(st).iter().any(|x| x.kind == t.kind && x.target == t.target)
}
/// The PixPin/Pin to Start line for something that can become a tile.
pub fn pin_start(st: &State, t: Tile) -> (char, &'static str, Act) {
    if pinned_tile(st, &t) {
        (g::UNPIN, tr("Unpin from Start"), Act::TilePin(t))
    } else {
        (g::PIN, tr("Pin to Start"), Act::TilePin(t))
    }
}

pub fn app_hit(st: &State, id: &str, score: i32) -> Hit {
    let key = st.cfg.bar.icons.get(id).cloned().unwrap_or(id.into());
    let game = id.starts_with("steam:");
    let mut h = hit(&st.app_name(id), "", IconRef::App(key), if game { tr("Game") } else { tr("App") }, Act::Launch(id.into()), score);
    h.more = with_app(st, id).concat();
    h
}
/// Where the program of an app is.
pub fn place(st: &State, id: &str) -> Option<(char, &'static str, Act)> {
    let a = st.app(id);
    let act = match a {
        // A pinned program goes by its path.
        None if id.contains(":\\") => Act::Reveal(id.into()),
        Some(a) if a.target.contains(":\\") => Act::Reveal(a.target.clone()),
        Some(a) if !a.place.is_empty() => Act::Url(a.place.clone()),
        _ => return None,
    };
    Some((g::FOLDER, tr("Open file location"), act))
}
/// What else can be done with an app: to run it, to have it at hand, to be rid of it.
pub fn with_app(st: &State, id: &str) -> [Vec<(char, &'static str, Act)>; 3] {
    let mut run = vec![];
    if !id.starts_with("steam:") {
        run.push((g::SHIELD, tr("Run as administrator"), Act::Admin(id.into())));
    }
    run.extend(place(st, id));
    if let Some((family, _)) = id.split_once('!') {
        run.push((g::SETTINGS, tr("App settings"), Act::Url(format!("ms-settings:appsfeatures-app?{family}"))));
    }
    let mut v = vec![];
    let start = crate::views::start::tiles(st).iter().any(|t| t.kind == TileKind::App && t.target == id);
    v.push(if start { (g::UNPIN, tr("Unpin from Start"), Act::StartPin(id.into(), false)) } else { (g::PIN, tr("Pin to Start"), Act::StartPin(id.into(), true)) });
    let bar = st.pins().iter().any(|p| p == id);
    v.push(if bar { (g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.into())) } else { (g::PIN, tr("Pin to the bar"), Act::Pin(id.into())) });
    let gone = match st.app(id).map_or(&Remove::No, |a| &a.remove) {
        Remove::No => vec![],
        // Steam asks by itself, and the list of Windows has a button of its own.
        Remove::Steam(_) => vec![(g::DELETE, tr("Uninstall…"), Act::Uninstall(id.into()))],
        Remove::List => vec![(g::DELETE, tr("Uninstall…"), Act::Url("ms-settings:appsfeatures".into()))],
        Remove::Package(_) | Remove::Entry(_) => vec![(g::DELETE, tr("Uninstall…"), Act::Open(What::Menu(Menu::Uninstall(id.into()))))],
    };
    [run, v, gone]
}
/// After something was pinned or unpinned, with the results still on the screen.
pub fn pins_changed(st: &mut State) {
    let more: Vec<_> = st
        .results
        .iter()
        .map(|h| match &h.act {
            Act::Launch(id) => Some(with_app(st, id).concat()),
            Act::Url(u) if search::as_url(u).is_some() => {
                let t = Tile { kind: TileKind::Web, target: u.clone(), alias: String::new(), name: String::new(), items: Vec::new() };
                Some(vec![pin_start(st, t)])
            }
            _ => match &h.icon {
                IconRef::File(p) => {
                    let t = Tile { kind: TileKind::File, target: p.clone(), alias: String::new(), name: h.title.clone(), items: Vec::new() };
                    Some(vec![pin_start(st, t)])
                }
                _ => None,
            },
        })
        .collect();
    for (h, more) in st.results.iter_mut().zip(more) {
        h.more = more.unwrap_or(std::mem::take(&mut h.more));
    }
}
pub fn file_hit(st: &State, f: &smooth_platform::files::Hit) -> Hit {
    let dir = std::path::Path::new(&f.path).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let mut h = hit(&f.name, &dir, IconRef::File(f.path.clone()), if f.folder { tr("Folder") } else { tr("File") }, Act::Url(f.path.clone()), 60);
    let tile = Tile { kind: TileKind::File, target: f.path.clone(), alias: String::new(), name: f.name.clone(), items: Vec::new() };
    h.more = vec![(g::FOLDER, tr("Show in folder"), Act::Reveal(f.path.clone())), (g::COPY, tr("Copy the path"), Act::Copy(f.path.clone())), pin_start(st, tile)];
    h
}

/// The score a row of something kept on this computer gets for a match `m`: below the strongest of the built-in
/// rows (an exact app or site), so loose words from a to-do or a copied text never push them off the top.
fn kept_score(m: i32) -> i32 {
    300 + (m as f32 * 0.5) as i32
}

/// What was copied and kept (the stash), found by the same search the clipboard panel uses.
fn stash_hits(st: &State, q: &str) -> Vec<Hit> {
    use smooth_core::stash::{Sort, StashKind};
    let mut v = vec![];
    for (rank, id) in st.stash.find(q, Sort::All).into_iter().take(3).enumerate() {
        let Some(item) = st.stash.get(id) else { continue };
        let title = crate::views::clips::title(item);
        let (what, glyph) = match &item.kind {
            StashKind::Text(_) if item.link().is_some() => (tr("Web"), g::LINK),
            StashKind::Text(_) if item.color().is_some() => ("", g::PICKER),
            StashKind::Text(_) => (tr("Text"), g::TEXT),
            StashKind::Code { .. } => (tr("Code"), g::KEY),
            StashKind::Image(_) if item.shot() => (tr("Screenshot"), g::PICTURE),
            StashKind::Image(_) => (tr("Picture"), g::PICTURE),
            StashKind::Files(_) => (tr("File"), g::FILE),
        };
        let icon = match &item.kind {
            StashKind::Text(_) if item.link().is_some() => IconRef::Glyph(glyph),
            StashKind::Text(_) if item.color().is_some() => IconRef::Glyph(glyph),
            StashKind::Text(_) => IconRef::Glyph(glyph),
            StashKind::Code { .. } => IconRef::Glyph(glyph),
            // Pictures and files show their own face; the clipboard panel loads the same previews.
            StashKind::Image(p) => IconRef::File(format!("preview:{p}")),
            StashKind::Files(f) => IconRef::File(f.first().cloned().unwrap_or_default()),
        };
        let sub = [what.to_string(), crate::views::clips::about(item)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
        // A kept item climbs a little; within itself, a title that matches the words counts for more than a body hit.
        let m = search::score(q, &title).unwrap_or(380);
        let score = kept_score(m) + if item.pinned { 30 } else { 0 } - rank as i32 * 6;
        let mut h = hit(&title, &sub, icon, tr("Stash"), Act::Paste(id), score);
        let mut more = vec![(g::COPY, tr("Only copy"), Act::StashCopy(id))];
        match &item.kind {
            StashKind::Image(p) => more.extend([(g::EDIT, tr("Draw on it"), Act::Edit(p.clone())), (g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone()))]),
            StashKind::Files(f) => more.extend(f.first().map(|f| (g::FOLDER, tr("Show in folder"), Act::Reveal(f.clone())))),
            StashKind::Text(_) => more.extend(item.link().map(|l| (g::GLOBE, tr("Open link"), Act::Url(l.into())))),
            StashKind::Code { .. } => {}
        }
        more.push(if item.pinned { (g::UNPIN, tr("Unpin"), Act::StashPin(id)) } else { (g::PIN, tr("Keep"), Act::StashPin(id)) });
        more.push((g::DELETE, tr("Delete"), Act::StashDelete(id)));
        h.more = more;
        v.push(h);
    }
    v
}

/// The to-do list: typing a few words of a task finds it; Enter ticks it off (or puts the tick back).
fn todo_hits(st: &State, q: &str) -> Vec<Hit> {
    let today = st.today();
    let mut v: Vec<Hit> = vec![];
    for (i, t) in st.todos.iter().enumerate() {
        let Some(m) = search::score(q, &t.text) else { continue };
        let when = if t.day == today {
            tr("Today").to_string()
        } else if t.day == today.add(1) {
            tr("Tomorrow").to_string()
        } else {
            st.date_pattern(t.day).unwrap_or_else(|| smooth_core::i18n::long_date(t.day))
        };
        let sub = if t.done { format!("{} · {}", tr("Done"), when) } else { when };
        let icon = IconRef::Glyph(if t.done { g::CHECK } else { g::TODO });
        let mut h = hit(&t.text, &sub, icon, tr("To do"), Act::TodoDone(i), kept_score(m) - if t.done { 60 } else { 0 });
        h.more = vec![(g::TODO, tr("Open to-do list"), Act::OpenHome(Tab::Todo))];
        v.push(h);
    }
    v.sort_by_key(|h| std::cmp::Reverse(h.score));
    v.truncate(4);
    v
}

/// Notifications Windows is showing: Enter opens what they came from, the line next to it dismisses them.
fn note_hits(st: &State, q: &str) -> Vec<Hit> {
    let mut v = vec![];
    for n in st.notes.iter().take(60) {
        let hay = format!("{} {} {}", n.app, n.title, n.body);
        let Some(m) = search::score(q, &hay) else { continue };
        let sender = if n.app.trim().is_empty() { st.app_name(&st.sender(n)) } else { n.app.clone() };
        let body: String = n.body.replace(['\n', '\r'], " ").split_whitespace().collect::<Vec<_>>().join(" ");
        let body: String = body.chars().take(72).collect();
        let (title, sub) = if n.title.trim().is_empty() {
            (if body.is_empty() { sender.clone() } else { body.clone() }, sender)
        } else if body.is_empty() {
            (n.title.clone(), sender)
        } else {
            (n.title.clone(), format!("{sender} · {body}"))
        };
        let icon = if n.aumid.is_empty() { IconRef::Glyph(g::BELL) } else { IconRef::App(st.sender(n)) };
        let mut h = hit(&title, &sub, icon, tr("Notifications"), Act::NoteOpen(n.id), kept_score(m));
        h.more = vec![(g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id))];
        v.push(h);
    }
    v.sort_by_key(|h| std::cmp::Reverse(h.score));
    v.truncate(3);
    v
}

/// The switches of quick settings, as things one can type: `wifi`, `bluetooth`, `mute`, `dark`, `quiet`, `focus`…
/// A click or Enter flips the switch and the row stays, saying how it is now; pages of Windows open and the panel
/// makes way for them.
fn control_hits(st: &State, q: &str) -> Vec<Hit> {
    use smooth_core::config::Theme;
    let on_off = |b: bool| if b { tr("On").to_string() } else { tr("Off").to_string() };
    let mut rows: Vec<(char, String, String, Act, Vec<String>)> = vec![];
    if let Some(on) = st.net.wifi {
        let sub = if !on {
            tr("Off").to_string()
        } else if st.net.name.is_empty() {
            tr("On").to_string()
        } else {
            st.net.name.clone()
        };
        let glyph = if on { super::views::bar::net_glyph(st) } else { g::WIFI[0] };
        rows.push((glyph, "Wi-Fi".into(), sub, Act::Wifi(!on), vec!["wifi".into(), "wi-fi".into(), "wireless".into(), "wlan".into(), "无线".into(), "无线网络".into()]));
    }
    if let Some(on) = st.net.bluetooth {
        let sub = match st.net.devices.iter().find(|d| d.connected) {
            Some(d) if on => d.name.clone(),
            _ => on_off(on),
        };
        rows.push((g::BLUETOOTH, "Bluetooth".into(), sub, Act::Bluetooth(!on), vec!["bluetooth".into(), "bt".into(), "蓝牙".into()]));
    }
    let quiet = st.cfg.alerts.do_not_disturb;
    rows.push((
        g::BELL,
        tr("Quiet").to_string(),
        on_off(quiet),
        Act::Set(std::rc::Rc::new(|c: &mut smooth_core::config::Config| c.alerts.do_not_disturb ^= true)),
        vec!["quiet".into(), "do not disturb".into(), "dnd".into(), "勿扰".into(), "请勿打扰".into()],
    ));
    let focus = st.timer.as_ref().filter(|t| t.focus);
    let sub = match focus {
        Some(t) => smooth_core::i18n::span(t.left().as_secs() as i64),
        None => tr("Off").to_string(),
    };
    rows.push((g::FOCUS, tr("Focus").to_string(), sub, if focus.is_some() { Act::TimerStop } else { Act::Focus }, vec!["focus".into(), "专注".into(), "专注模式".into()]));
    let muted = st.sound.muted;
    let out = st.sound.devices.iter().find(|d| d.id == st.sound.device).map(|d| d.name.clone()).unwrap_or_else(|| tr("No output").to_string());
    let sub = if muted { format!("{} · {}", tr("Mute"), out) } else { out };
    rows.push((
        if muted { g::MUTE } else { g::SPEAKER },
        tr("Sound").to_string(),
        sub,
        Act::Mute,
        vec!["sound".into(), "mute".into(), "unmute".into(), "audio".into(), "volume".into(), "静音".into(), "声音".into(), "音量".into()],
    ));
    let dark = st.pal.dark;
    rows.push((
        if dark { g::MOON } else { g::SUN },
        tr("Dark mode").to_string(),
        String::new(),
        Act::Set(std::rc::Rc::new(move |c: &mut smooth_core::config::Config| c.look.theme = if dark { Theme::Light } else { Theme::Dark })),
        vec!["dark".into(), "light".into(), "theme".into(), "dark mode".into(), "light mode".into(), "深色".into(), "浅色".into(), "主题".into(), "深色模式".into(), "浅色模式".into()],
    ));
    rows.push((
        g::NIGHT,
        tr("Night light").to_string(),
        tr("Open settings").to_string(),
        Act::Url("ms-settings:nightlight".into()),
        vec!["night light".into(), "nightlight".into(), "night mode".into(), "护眼".into(), "夜间".into(), "夜间模式".into()],
    ));
    let mut v = vec![];
    for (glyph, title, sub, act, words) in rows {
        // The name it shows and the words people type, in any language; the state line is not searched, it changes.
        let mut best: Option<i32> = None;
        for term in std::iter::once(&title).chain(words.iter()) {
            if let Some(m) = search::score(q, term) {
                best = Some(best.map_or(m, |b: i32| b.max(m)));
            }
        }
        // Only a real word for it counts: `gh` is inside `light` and `night`, and that is not a switch for the lights.
        let Some(m) = best.filter(|m| *m >= 500) else { continue };
        let score = 150 + (m as f32 * 0.7) as i32;
        v.push(hit(&title, &sub, IconRef::Glyph(glyph), tr("Control"), act, score));
    }
    v.sort_by_key(|h| std::cmp::Reverse(h.score));
    v.truncate(3);
    v
}

/// The rows of `:words`: what Bing thinks comes next, then the search itself.
fn suggestion_hits(st: &State, rest: &str) -> Vec<Hit> {
    let mut v = vec![];
    if rest.is_empty() {
        return v;
    }
    let e = st.cfg.search.engine;
    let sub = tr("Search with {}").replace("{}", e.name());
    if let Some((q, list)) = &st.suggest {
        if q == rest {
            for (i, s) in list.iter().enumerate() {
                v.push(hit(s, &sub, IconRef::Glyph(g::SEARCH), tr("Suggestion"), Act::Url(e.url(s)), 900 - i as i32));
            }
        }
    }
    v.push(hit(rest, &sub, IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(e.url(rest)), 40));
    sort(&mut v);
    v
}

/// Everything that can be answered at once. Files arrive later, from `file_hit`.
pub fn results(st: &State, query: &str) -> Vec<Hit> {
    let q = query.trim();
    if q.is_empty() {
        return vec![];
    }
    // A sign on its own has nothing to find yet: the panel waits for what comes after it.
    if matches!(q, ">" | "＞" | "=" | "＝") {
        return vec![];
    }
    // A sign in front picks a mode of its own.
    if let Some(cmd) = search::shell_command(q) {
        let mut h = hit(cmd, tr("Run in PowerShell"), IconRef::Glyph(g::CODE), tr("PowerShell"), Act::Shell(cmd.into()), 1000);
        h.more = vec![(g::COPY, tr("Copy the command"), Act::Copy(cmd.into()))];
        return vec![h];
    }
    // Files only: they come from `jobs::files`, and nothing else is offered.
    if search::file_only(q).is_some() {
        return vec![];
    }
    if let Some(rest) = search::suggestions(q) {
        return suggestion_hits(st, rest);
    }
    // `=2+2*3` asks the calculator on purpose, the way SuperDuperUltraLauncher's `=` mode does: one answer, ready to
    // copy. A slip in the expression is not hijacked; the usual search rows answer instead.
    if let Some(expr) = search::calculator(q) {
        if let Some(x) = calc::eval(expr, smooth_platform::util::decimal_comma()) {
            let s = calc::show(x);
            return vec![hit(&s, &format!("= {expr}"), IconRef::Glyph(g::CALC), tr("Result"), Act::Copy(s.replace(' ', "")), 1000)];
        }
    }
    let mut v = vec![];
    if let Some(x) = calc::eval(q, smooth_platform::util::decimal_comma()) {
        let s = calc::show(x);
        v.push(hit(&s, q, IconRef::Glyph(g::CALC), tr("Result"), Act::Copy(s.replace(' ', "")), 1000));
    }
    // `10 km to mi`, `100 c to f`: the answer, ready to copy.
    for (i, u) in units::convert_query(q, smooth_platform::util::decimal_comma()).into_iter().take(3).enumerate() {
        v.push(hit(&u.text, &u.source, IconRef::Glyph(g::CALC), tr("Convert"), Act::Copy(u.text.clone()), 968 - i as i32 * 3));
    }
    let words: Vec<&str> = q.split_whitespace().collect();
    if let Some(s) = quickadd::timer(q) {
        v.push(hit(&format!("{} {}", tr("Timer"), smooth_core::i18n::exact(s)), "", IconRef::Glyph(g::TIMER), tr("Command"), Act::Timer(s), 990));
    }
    // Web searches the user set up: `gh rust`, `哔哩哔哩 原神`. Nothing is built in; the list is in Settings.
    if let Some((name, url)) = search::engine(q, &st.cfg.search.engines) {
        let title = format!("{}: {}", name, words[1..].join(" "));
        let icon = IconRef::Site(url.clone());
        v.push(hit(&title, &sites::host_of(&url), icon, tr("Web"), Act::Url(url), 950));
    }
    // Trigger aliases of the quick-launch tiles: `@rs` (or just `rs`) puts the tile first.
    let qn = q.to_lowercase();
    let explicit = qn.starts_with('@') || qn.starts_with('＠');
    let bare = qn.trim_start_matches(['@', '＠']);
    if !bare.is_empty() {
        for t in crate::views::start::tiles(st) {
            if t.kind == TileKind::Folder {
                continue;
            }
            let alias = crate::views::start::tidy_alias(&t.alias);
            if alias.is_empty() {
                continue;
            }
            let score = if alias == bare {
                1300
            } else if alias.starts_with(bare) && (explicit || bare.chars().count() >= 2) {
                1200 - alias.chars().count().saturating_sub(bare.chars().count()) as i32
            } else {
                continue;
            };
            let name = crate::views::start::tile_name(st, &t);
            let sub = format!("@{} · {}", alias, tr("Quick launch"));
            v.push(hit(&name, &sub, crate::views::start::tile_icon(st, &t), tr("Pinned"), crate::views::start::tile_open(&t), score));
        }
    }
    for a in &st.apps {
        if let Some(s) = search::score(q, &a.name) {
            // Something already open or pinned is more likely to be meant.
            let known = st.tasks.iter().any(|t| t.id == a.id) as i32 * 25;
            v.push(app_hit(st, &a.id, s + known));
        }
    }
    let commands: [(&'static str, char, Act); 14] = [
        ("Settings", g::SETTINGS, Act::Open(What::Settings(Page::General))),
        ("Lock", g::LOCK, Act::Session(Session::Lock)),
        ("Sleep", g::MOON, Act::Session(Session::Sleep)),
        ("Restart", g::RESTART, Act::Session(Session::Restart)),
        ("Shut down", g::POWER, Act::Session(Session::ShutDown)),
        ("Sign out", g::SIGN_OUT, Act::Session(Session::SignOut)),
        ("Focus", g::FOCUS, Act::Focus),
        ("Quick settings", g::SETTINGS, Act::Open(What::Quick(Quick::Main))),
        ("Calendar", g::CALENDAR, Act::Open(What::Calendar)),
        ("Screenshot", g::PICTURE, Act::Url("ms-screenclip:".into())),
        ("Clipboard", g::STASH, Act::Open(What::Clips)),
        ("Colour picker", g::PICKER, Act::ColorPicker),
        ("Task Manager", g::SPEED, Act::Url("taskmgr.exe".into())),
        ("Weather", g::SUN, Act::Open(What::Weather)),
    ];
    for (name, glyph, act) in commands {
        if name == "Weather" && st.weather.is_none() {
            continue;
        }
        if let Some(s) = search::score(q, tr(name)).max(search::score(q, name)) {
            v.push(hit(tr(name), smooth_core::APP, IconRef::Glyph(glyph), tr("Command"), act, s - 30));
        }
    }
    for (name, url, glyph) in PAGES {
        // A word in a page's name, its beginning, or initials; not two letters hidden inside `night`.
        if let Some(s) = search::score(q, tr(name)).max(search::score(q, name)).filter(|s| *s >= 500) {
            v.push(hit(tr(name), tr("Windows settings"), IconRef::Glyph(*glyph), tr("Settings"), Act::Url(url.to_string()), s - 45));
        }
    }
    for w in &st.wins {
        if q.chars().count() >= 3 {
            if let Some(s) = search::score(q, &w.title).filter(|s| *s > 100) {
                let id = st.owner.get(&w.hwnd).cloned().unwrap_or_default();
                v.push(hit(&w.title, &st.app_name(&id), IconRef::App(id), tr("Open window"), Act::Window(w.hwnd), s - 70));
            }
        }
    }
    // What is kept in the app itself: copied things, to-dos, notifications, and the switches of quick settings.
    v.extend(stash_hits(st, q));
    v.extend(todo_hits(st, q));
    v.extend(note_hits(st, q));
    v.extend(control_hits(st, q));
    // Sites from the shelf: `b站`, `gh`, `视频`, a typo away from one.
    let matched = sites::matches(q, 4);
    let url = search::as_url(q);
    let url_host = url.as_deref().map(sites::host_of);
    let same_as_site = matched.iter().any(|(i, _)| url_host.as_deref() == Some(sites::host_of(sites::SITES[*i].url).as_str()));
    for (i, score) in matched {
        let s = &sites::SITES[i];
        let host = sites::host_of(s.url);
        let mut h = hit(s.name, &host, IconRef::Site(s.url.into()), tr("Site"), Act::Url(s.url.into()), score);
        let tile = Tile { kind: TileKind::Site, target: s.url.into(), alias: String::new(), name: s.name.into(), items: Vec::new() };
        h.more = vec![pin_start(st, tile), (g::COPY, tr("Copy the link"), Act::Copy(s.url.into()))];
        v.push(h);
    }
    if let Some(u) = url.filter(|_| !same_as_site) {
        let mut h = hit(q, tr("Open in the browser"), IconRef::Site(u.clone()), tr("Web"), Act::Url(u.clone()), 940);
        h.more = vec![pin_start(st, Tile { kind: TileKind::Web, target: u, alias: String::new(), name: String::new(), items: Vec::new() })];
        v.push(h);
    }
    let e = st.cfg.search.engine;
    let target = e.url(q);
    v.push(hit(q, &tr("Search with {}").replace("{}", e.name()), IconRef::Site(target.clone()), tr("Web"), Act::Url(target), 40));
    sort(&mut v);
    v
}
pub fn sort(v: &mut [Hit]) {
    v.sort_by(|a, b| b.score.cmp(&a.score).then(a.title.len().cmp(&b.title.len())));
}
/// Recompute search results after the app list changed, keeping file hits that arrived earlier.
pub fn refresh(st: &State, query: &str, previous: &[Hit]) -> Vec<Hit> {
    let mut v = results(st, query);
    // Files come on a thread of their own; `+` mode has nothing else, so they are kept even when the rest is empty.
    v.extend(previous.iter().filter(|h| matches!(h.icon, IconRef::File(_))).cloned());
    sort(&mut v);
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.apps = ["Notepad", "Notion", "Steam", "Calculator"].iter().map(|n| smooth_platform::apps::App { id: n.to_lowercase(), name: n.to_string(), ..Default::default() }).collect();
        st
    }
    fn with_tile(st: &mut State, t: Tile) {
        st.cfg.bar.start_pins = Some(vec![smooth_core::config::StartPin::Tile(t)]);
    }
    #[test]
    fn the_obvious_answer_comes_first() {
        let st = state();
        let first = |q: &str| results(&st, q)[0].title.clone();
        assert_eq!(first("notep"), "Notepad");
        assert_eq!(first("2+2*3"), "8");
        assert_eq!(first("timer 10"), "Timer 10m");
        assert_eq!(first("таймер 10"), "Timer 10m");
        assert_eq!(first("таймер 1ч 30м"), "Timer 1h 30m");
        assert_eq!(first("rust-lang.org"), "rust-lang.org");
        assert_eq!(first("shut"), "Shut down");
        assert_eq!(first("how tall is the eiffel tower"), "how tall is the eiffel tower");
        assert!(results(&st, "  ").is_empty());
    }
    #[test]
    fn sites_units_and_signs_have_their_rows() {
        let st = state();
        let first = |q: &str| results(&st, q)[0].clone();
        // Sites: by name, typing a domain shows the site itself rather than a bare address.
        assert_eq!(first("gh").title, "GitHub");
        assert_eq!(first("gh").kind, "Site");
        assert_eq!(first("b站").title, "Bilibili");
        let rows = results(&st, "github.com");
        // The bare address row gives way to the site; the web search row at the bottom is still there.
        assert!(!rows.iter().any(|h| h.kind != "Site" && matches!(&h.act, Act::Url(u) if u == "https://github.com")));
        assert!(rows.iter().any(|h| h.kind == "Site" && h.title == "GitHub"));
        assert_eq!(first("github.com").kind, "Site");
        // Units: one answer when a target is named, a few when not.
        assert_eq!(first("10 km to mi").title, "6.21371 mi");
        assert_eq!(first("10 km to mi").kind, "Convert");
        assert!(results(&st, "10 km").iter().any(|h| h.title == "10000 m"));
        // `>` is PowerShell, `+` is files only, `:` is the web.
        let sh = first("> Get-Date");
        assert!(matches!(sh.act, Act::Shell(ref c) if c == "Get-Date") && sh.kind == "PowerShell");
        assert!(results(&st, "+report").is_empty());
        assert!(results(&st, ":").is_empty());
        let web = results(&st, ":rust");
        assert!(web.iter().any(|h| matches!(&h.act, Act::Url(u) if u.contains("rust")) && h.kind == "Web"));
    }
    #[test]
    fn an_alias_brings_its_tile_first() {
        let mut st = state();
        with_tile(&mut st, Tile { kind: TileKind::Site, target: "https://github.com".into(), alias: "rs".into(), name: "GitHub".into(), items: Vec::new() });
        assert_eq!(results(&st, "@rs")[0].title, "GitHub");
        assert_eq!(results(&st, "@rs")[0].kind, "Pinned");
        assert_eq!(results(&st, "rs")[0].title, "GitHub");
        assert!(matches!(results(&st, "@rs")[0].act, Act::Url(ref u) if u == "https://github.com"));
        assert_eq!(results(&st, "@r")[0].title, "GitHub");
        // Without the `@`, one letter is not enough to take over the list.
        assert!(!results(&st, "r").iter().any(|h| h.kind == "Pinned"));
        // An app tile launches the app.
        with_tile(&mut st, Tile { kind: TileKind::App, target: "notepad".into(), alias: "np".into(), name: String::new(), items: Vec::new() });
        assert!(matches!(results(&st, "@np")[0].act, Act::Launch(ref id) if id == "notepad"));
        assert_eq!(results(&st, "@np")[0].title, "Notepad");
    }
    #[test]
    fn suggestions_go_above_the_search_row() {
        let mut st = state();
        st.suggest = Some(("rust".into(), vec!["rust".into(), "rust book".into()]));
        let v = results(&st, ":rust");
        assert_eq!(v[0].title, "rust");
        assert_eq!(v[0].kind, "Suggestion");
        assert_eq!(v.last().unwrap().kind, "Web");
        // A stale answer for other words is not shown.
        let v = results(&st, ":go");
        assert!(v.iter().all(|h| h.kind != "Suggestion") && v.last().unwrap().title == "go");
    }
    #[test]
    fn pinning_from_the_results_can_be_taken_back() {
        let mut st = state();
        st.results = results(&st, "notep");
        let can = |st: &State, on: bool| st.results[0].more.iter().any(|m| matches!(&m.2, Act::StartPin(id, x) if id == "notepad" && *x == on));
        assert!(can(&st, true) && !can(&st, false));
        st.cfg.bar.start_pins = Some(vec![smooth_core::config::StartPin::Id("notepad".into())]);
        pins_changed(&mut st);
        assert!(can(&st, false) && !can(&st, true));
        // Other rows are left as they were: the web row keeps its offer to pin, an address row would be unpinned.
        assert!(st.results.iter().filter(|h| !matches!(h.act, Act::Launch(_) | Act::Url(_))).all(|h| h.more.is_empty()));
        assert!(st.results.iter().filter(|h| matches!(h.act, Act::Url(_))).all(|h| h.more.iter().all(|m| !matches!(m.2, Act::StartPin(..)))));
    }
    #[test]
    fn files_and_sites_can_be_pinned() {
        let mut st = state();
        let f = smooth_platform::files::Hit { name: "notes.txt".into(), path: r"C:\notes.txt".into(), folder: false };
        let h = file_hit(&st, &f);
        assert!(h.more.iter().any(|m| matches!(&m.2, Act::TilePin(t) if t.kind == TileKind::File && t.target == r"C:\notes.txt")));
        with_tile(&mut st, Tile { kind: TileKind::File, target: r"C:\notes.txt".into(), alias: String::new(), name: "notes.txt".into(), items: Vec::new() });
        let h = file_hit(&st, &f);
        assert!(h.more.iter().any(|m| m.1 == "Unpin from Start"));
        // A site row can be pinned too, and the row of the generic address is not shown beside it.
        let site = results(&st, "gh").into_iter().find(|h| h.kind == "Site").unwrap();
        assert!(site.more.iter().any(|m| matches!(&m.2, Act::TilePin(t) if t.kind == TileKind::Site && t.target == "https://github.com")));
        // Website rows ask for the site's favicon instead of a shared globe glyph.
        assert!(matches!(site.icon, IconRef::Site(ref u) if u == "https://github.com"));
    }
    #[test]
    fn the_calculator_answers_the_equal_sign() {
        let st = state();
        let r = results(&st, "=2+2*3");
        assert_eq!(r.len(), 1, "the calculator has the panel to itself");
        assert_eq!((r[0].title.as_str(), r[0].kind), ("8", "Result"));
        assert!(matches!(r[0].act, Act::Copy(ref t) if t == "8"));
        assert!(r[0].sub.contains("2+2*3"));
        assert_eq!(results(&st, "=sqrt(16)")[0].title, "4");
        assert_eq!(results(&st, "=pi*2")[0].title, "6.2831853072");
        // A slip in the expression is not hijacked: the usual search rows answer instead.
        for bad in ["=nope", "=1/0", "="] {
            let rows = results(&st, bad);
            assert!(rows.iter().all(|h| h.kind != "Result"), "{bad}");
        }
        assert!(results(&st, "=nope").iter().any(|h| matches!(h.act, Act::Url(_))));
        // Without the sign a sum still works as it always did.
        assert_eq!(results(&st, "2+2*3")[0].title, "8");
    }

    #[test]
    fn the_kept_things_and_switches_are_found() {
        use smooth_core::stash::StashKind;
        use smooth_core::store::Todo;
        let mut st = state();
        st.todos.push(Todo { text: "Send the invoice".into(), done: false, day: st.today() });
        st.todos.push(Todo { text: "Book the train".into(), done: true, day: st.today() });
        st.notes.push(smooth_platform::notify::Note {
            id: 7,
            app: "Calendar".into(),
            aumid: String::new(),
            title: "Design review".into(),
            body: "Starts in 15 minutes in the small room".into(),
            at: 0,
            face: None,
            link: None,
        });
        st.stash.push(StashKind::Text("Meet at the north entrance, 13:00".into()), 0, None);
        let sid = st.stash.items.last().unwrap().id;
        st.net.wifi = Some(true);
        st.net.name = "Home-5G".into();

        // To-dos: Enter ticks them off; the card offers the list itself as well.
        let todo = results(&st, "invoice");
        assert_eq!((todo[0].title.as_str(), todo[0].kind, todo[0].score > 0), ("Send the invoice", "To do", true));
        assert!(matches!(todo[0].act, Act::TodoDone(0)) && todo[0].more.iter().any(|m| matches!(m.2, Act::OpenHome(Tab::Todo))));
        // A done to-do still is found, and sits below one that is not.
        let booked = results(&st, "book the train");
        assert!(booked.iter().any(|h| h.title == "Book the train" && matches!(h.act, Act::TodoDone(1))));

        // Notifications: Enter opens what they came from; Dismiss is one line down.
        let note = results(&st, "design review");
        assert_eq!(note[0].title, "Design review");
        assert_eq!(note[0].kind, tr("Notifications"));
        assert!(matches!(note[0].act, Act::NoteOpen(7)) && note[0].more.iter().any(|m| matches!(m.2, Act::NoteDismiss(7))));

        // The stash: found through its words, pasted or copied, kept or deleted from the card.
        let stash = results(&st, "north");
        assert!(stash.iter().any(|h| h.title.contains("north entrance") && h.kind == tr("Stash") && matches!(h.act, Act::Paste(id) if id == sid)));
        let row = stash.iter().find(|h| h.kind == tr("Stash")).unwrap();
        assert!(row.more.iter().any(|m| matches!(m.2, Act::StashCopy(id) if id == sid)));
        assert!(row.more.iter().any(|m| matches!(m.2, Act::StashPin(id) if id == sid)));
        assert!(row.more.iter().any(|m| matches!(m.2, Act::StashDelete(id) if id == sid)));

        // Controls: `wifi` is the switch, and its action turns the Wi-Fi off while it is on.
        let wifi = results(&st, "wifi");
        assert_eq!((wifi[0].title.as_str(), wifi[0].kind, wifi[0].sub.as_str()), ("Wi-Fi", "Control", "Home-5G"));
        assert!(matches!(wifi[0].act, Act::Wifi(false)));
        // A word for another switch works too.
        assert!(results(&st, "night").iter().any(|h| h.kind == "Control" && h.title == "Night light"));
        // Two letters hidden inside `night` or `light` are not a switch, and not a settings page either.
        let gh = results(&st, "gh");
        assert_eq!(gh[0].title, "GitHub");
        assert!(gh.iter().all(|h| h.kind != "Control" && h.kind != "Settings"), "{:?}", gh.iter().map(|h| (h.title.clone(), h.kind)).collect::<Vec<_>>());
        // ... while `light` itself is.
        assert!(results(&st, "light").iter().any(|h| h.title == "Night light" && h.kind == "Control"));
    }

    #[test]
    fn an_app_can_be_found_and_removed() {
        let mut st = state();
        let what = |st: &State, id: &str| with_app(st, id).concat().iter().map(|m| m.1).collect::<Vec<_>>();
        let (at, off) = ("Open file location", "Uninstall…");
        assert!(![at, off].iter().any(|t| what(&st, "notepad").contains(t)));
        (st.apps[0].target, st.apps[0].remove) = (r"C:\Notes\n.exe".into(), Remove::Entry(Default::default()));
        assert!([at, off].iter().all(|t| what(&st, "notepad").contains(t)));
        // Nothing goes without a question.
        assert!(with_app(&st, "notepad")[2].iter().all(|m| matches!(&m.2, Act::Open(What::Menu(Menu::Uninstall(id))) if id == "notepad")));
        (st.apps[1].id, st.apps[1].place) = ("Notion_x!App".into(), r"C:\Apps\Notion".into());
        assert!([at, "App settings"].iter().all(|t| what(&st, "Notion_x!App").contains(t)));
        assert!(what(&st, r"D:\tool.exe").contains(&at));
    }
    /// Reads the sources, so that no text of the interface is forgotten.
    #[test]
    fn everything_has_a_translation() {
        fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
            for f in std::fs::read_dir(dir).unwrap().flatten() {
                if f.path().is_dir() {
                    walk(&f.path(), out);
                } else if f.path().extension().is_some_and(|e| e == "rs") {
                    let s = std::fs::read_to_string(f.path()).unwrap();
                    out.extend(s.split("tr(\"").skip(1).filter_map(|t| Some(t[..t.find("\")")?].to_string())));
                }
            }
        }
        let mut all: Vec<String> = PAGES.iter().map(|p| p.0.to_string()).collect();
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
        all.retain(|t| !t.contains("\").skip"));
        assert!(all.len() > 300);
        let missing: Vec<_> = all.iter().filter(|t| !smooth_core::i18n::known(t)).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
    #[test]
    fn the_web_is_always_an_option() {
        assert!(results(&state(), "zzzz").iter().any(|h| matches!(&h.act, Act::Url(u) if u.contains("zzzz"))));
    }
    #[test]
    fn own_web_engines_come_from_the_settings_and_none_are_built_in() {
        let mut st = state();
        // With nothing set up, `yt lofi` is just words for the default engine, not YouTube.
        let rows = results(&st, "yt lofi beats");
        assert!(rows.iter().all(|h| h.title != "YouTube: lofi beats"), "{:?}", rows.iter().map(|h| &h.title).collect::<Vec<_>>());
        assert!(rows.iter().any(|h| matches!(&h.act, Act::Url(u) if u.contains("yt%20lofi%20beats"))));
        // Engines the user adds in Settings get their row, ahead of the default search row.
        st.cfg.search.engines = vec![
            smooth_core::search::WebEngine::build("gh", "GitHub", "https://github.com/search?q={query}").unwrap(),
            smooth_core::search::WebEngine::build("哔哩哔哩", "", "https://search.bilibili.com/all?keyword=%s").unwrap(),
        ];
        let gh = results(&st, "gh rust");
        let top = gh.iter().find(|h| h.kind == "Web" && h.title.starts_with("GitHub:")).expect("engine row");
        assert_eq!(top.title, "GitHub: rust");
        assert_eq!(top.sub, "github.com");
        assert!(matches!(&top.act, Act::Url(u) if u == "https://github.com/search?q=rust"));
        assert_eq!(gh[0].title, "GitHub: rust");
        let bili = results(&st, "哔哩哔哩 原神 视频");
        assert!(bili.iter().any(|h| h.title == "哔哩哔哩: 原神 视频" && matches!(&h.act, Act::Url(u) if u.starts_with("https://search.bilibili.com/all?keyword=%E5%8E%9F"))));
        // The keyword alone still finds the site shelf, not an empty engine search.
        assert_eq!(results(&st, "gh")[0].title, "GitHub");
        // And a word that is not a keyword searches the default engine.
        assert!(results(&st, "git rust").iter().any(|h| h.kind == "Web" && h.title == "git rust"));
    }
    #[test]
    fn search_history_keeps_the_applied_items_not_the_query() {
        let mut h = Vec::new();
        let app = hit("Notepad", "", IconRef::Glyph(g::FILE), tr("App"), Act::Launch("notepad".into()), 0);
        assert!(remember(&mut h, HistoryItem::from_hit(&app).unwrap()));
        assert_eq!(h[0].title, "Notepad");
        assert!(matches!(h[0].act(), Some(Act::Launch(id)) if id == "notepad"));
        // The same item again is already first; different results get their own entries.
        assert!(!remember(&mut h, HistoryItem::from_hit(&app).unwrap()));
        let web = hit("GitHub: rust", "github.com", IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url("https://github.com/search?q=rust".into()), 0);
        assert!(remember(&mut h, HistoryItem::from_hit(&web).unwrap()));
        assert_eq!(h.iter().map(|x| x.title.as_str()).collect::<Vec<_>>(), ["GitHub: rust", "Notepad"]);
        // Panel opens keep their route; actions without a repeatable meaning are not recorded.
        let quick = hit("Quick settings", "", IconRef::Glyph(g::SETTINGS), tr("Command"), Act::Open(What::Quick(Quick::Main)), 0);
        assert!(matches!(HistoryItem::from_hit(&quick).unwrap().act(), Some(Act::Open(What::Quick(Quick::Main)))));
        let none = hit("Nothing", "", IconRef::Glyph(g::FILE), tr("App"), Act::None, 0);
        assert!(HistoryItem::from_hit(&none).is_none());
        // The list is capped at 50.
        for i in 0..60 {
            let x = hit(&format!("App {i}"), "", IconRef::Glyph(g::FILE), tr("App"), Act::Launch(format!("a{i}")), 0);
            remember(&mut h, HistoryItem::from_hit(&x).unwrap());
        }
        assert_eq!(h.len(), smooth_core::search::HISTORY_MAX);
        assert_eq!(h[0].title, "App 59");
        tidy_history(&mut h);
        assert_eq!(h.len(), 50);
    }
    #[test]
    fn refresh_drops_uninstalled_apps_and_keeps_files() {
        let mut st = state();
        let mut prev = results(&st, "notep");
        prev.push(file_hit(&st, &smooth_platform::files::Hit { name: "notes.txt".into(), path: r"C:\notes.txt".into(), folder: false }));
        st.apps.retain(|a| a.id != "notepad");
        let after = refresh(&st, "notep", &prev);
        assert!(!after.iter().any(|h| matches!(&h.act, Act::Launch(id) if id == "notepad")));
        assert!(after.iter().any(|h| matches!(&h.icon, IconRef::File(p) if p == r"C:\notes.txt")));
        // In `+` mode files are all there is, and they survive a refresh.
        let after = refresh(&st, "+notes", &prev);
        assert!(after.iter().all(|h| matches!(h.icon, IconRef::File(_))) && after.len() == 1);
    }
}
