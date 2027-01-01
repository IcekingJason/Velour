//! What typing in Start finds.
use crate::state::*;
use crate::ui::g;
use serde::{Deserialize, Serialize};
use smooth_core::i18n::{pair, tr};
use smooth_core::removal::Remove;
use smooth_core::{calc, quickadd, search, sites, units};
use smooth_platform::apps::App;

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
        Quick::Tray => "tray",
        Quick::Wifi => "wifi",
        Quick::Bluetooth => "bluetooth",
        Quick::Vpn => "vpn",
        Quick::Sound => "sound",
        Quick::Power => "power",
        Quick::Input => "input",
        Quick::Color => "color",
    }
}
fn quick_of(s: &str) -> Option<Quick> {
    Some(match s {
        "main" => Quick::Main,
        "tray" => Quick::Tray,
        "wifi" => Quick::Wifi,
        "bluetooth" => Quick::Bluetooth,
        "vpn" => Quick::Vpn,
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
        Page::Islands => "islands",
        Page::Apps => "apps",
        Page::Home => "home",
        Page::Quick => "quick",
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
    } else if is("Bookmark") {
        Tint::Cool
    } else {
        Tint::Accent
    }
}

/// Pages of Windows settings and tools people look for: the name, what they might type instead, separated by commas, and
/// what to open. Without a colon in it that is a file in the folder of the system.
const PAGES: &[(&str, &str, &str, char)] = &[
    ("Display", "screen resolution, scaling, refresh rate", "ms-settings:display", g::SCREEN),
    ("Sound", "speakers, microphone, headphones", "ms-settings:sound", g::SPEAKER),
    ("Volume mixer", "", "ms-settings:apps-volume", g::SPEAKER),
    ("Bluetooth and devices", "", "ms-settings:bluetooth", g::BLUETOOTH),
    ("Wi-Fi", "", "ms-settings:network-wifi", g::WIFI[4]),
    ("Network and internet", "Ethernet, proxy, IP address", "ms-settings:network", g::NETWORK),
    ("VPN", "", "ms-settings:network-vpn", g::SHIELD),
    ("Wallpaper", "desktop background", "ms-settings:personalization-background", g::PICTURE),
    ("Colours", "dark mode, light mode, accent color", "ms-settings:personalization-colors", g::BRUSH),
    ("Lock screen", "", "ms-settings:lockscreen", g::LOCK),
    ("Fonts", "", "ms-settings:fonts", g::TEXT),
    ("Installed apps", "uninstall a program, add or remove programs", "ms-settings:appsfeatures", g::APPS),
    ("Default apps", "default browser, file types", "ms-settings:defaultapps", g::APPS),
    ("Startup apps", "", "ms-settings:startupapps", g::APPS),
    ("Optional features", "", "ms-settings:optionalfeatures", g::ADD),
    ("Windows Update", "check for updates", "ms-settings:windowsupdate", g::RESTART),
    ("Recovery", "reset this PC, advanced startup", "ms-settings:recovery", g::RESTART),
    ("Power and sleep", "battery, screen timeout", "ms-settings:powersleep", g::POWER),
    ("Storage", "free up space, temporary files", "ms-settings:storagesense", g::DISK),
    ("Mouse", "", "ms-settings:mousetouchpad", g::SETTINGS),
    ("Touchpad", "", "ms-settings:devices-touchpad", g::SETTINGS),
    ("Keyboard", "on-screen keyboard, sticky keys", "ms-settings:easeofaccess-keyboard", g::KEYBOARD),
    ("Language and region", "add a language, keyboard layout", "ms-settings:regionlanguage", g::GLOBE),
    ("Date and time", "time zone", "ms-settings:dateandtime", g::CLOCK),
    ("Printers and scanners", "", "ms-settings:printers", g::FILE),
    ("Accounts", "", "ms-settings:yourinfo", g::PERSON),
    ("Sign-in options", "password, PIN, fingerprint", "ms-settings:signinoptions", g::KEY),
    ("Privacy and security", "camera, location, permissions", "ms-settings:privacy", g::SHIELD),
    ("Windows Security", "antivirus, firewall, virus scan", "windowsdefender:", g::SHIELD),
    ("Device encryption", "BitLocker", "ms-settings:deviceencryption", g::LOCK),
    ("Notifications", "do not disturb", "ms-settings:notifications", g::BELL),
    ("Accessibility", "text size, magnifier, animation effects, contrast", "ms-settings:easeofaccess", g::ACCESS),
    ("Night light", "", "ms-settings:nightlight", g::NIGHT),
    ("Taskbar", "", "ms-settings:taskbar", g::APPS),
    ("About this PC", "computer name, Windows version, system information", "ms-settings:about", g::INFO),
    ("Device Manager", "drivers", "devmgmt.msc", g::CPU),
    ("Computer Management", "", "compmgmt.msc", g::SCREEN),
    ("Disk Management", "partitions, drive letters", "diskmgmt.msc", g::DISK),
    ("Services", "", "services.msc", g::SETTINGS),
    ("Windows features", "turn Windows features on or off", "OptionalFeatures.exe", g::ADD),
    ("Event Viewer", "", "eventvwr.msc", g::TODO),
    ("Task Scheduler", "", "taskschd.msc", g::TIMER),
    ("Advanced system settings", "environment variables, virtual memory", "SystemPropertiesAdvanced.exe", g::SETTINGS),
    ("Create a restore point", "System Restore", "SystemPropertiesProtection.exe", g::RESTART),
    ("Control Panel", "", "control.exe", g::SETTINGS),
    ("Network connections", "", "shell:::{7007ACC7-3202-11D1-AAD2-00805FC1270E}", g::NETWORK),
    ("Power options", "power plan", "shell:::{025A5937-A6BE-4686-A844-36FE4BEC8B6D}", g::BOLT),
    ("Credential Manager", "saved passwords", "shell:::{1206F5F1-0569-412C-8FEC-3204630DFB70}", g::KEY),
];

/// One of them by its name, if this Windows has it.
pub fn tool(name: &str) -> Option<(char, &'static str, Act)> {
    let (name, _, to, glyph) = PAGES.iter().find(|p| p.0 == name)?;
    let to = if to.contains(':') { to.to_string() } else { Some(smooth_platform::util::system(to)).filter(|p| std::path::Path::new(p).exists())? };
    Some((*glyph, tr(name), Act::Url(to)))
}

fn hit(title: &str, sub: &str, icon: IconRef, kind: &'static str, act: Act, score: i32) -> Hit {
    Hit { title: title.into(), sub: sub.into(), icon, act, kind, more: vec![], score, tint: tint_of(kind) }
}

fn app_hit(st: &State, app: &App, score: i32) -> Hit {
    let id = app.id.as_str();
    let game = id.starts_with("steam:");
    let mut h = hit(&app.name, "", IconRef::App(id.into()), if game { tr("Game") } else { tr("App") }, Act::Launch(id.into()), score);
    h.more = app_actions(st, id, Some(app)).concat();
    h
}
/// Where the program of an app is.
pub fn place(st: &State, id: &str) -> Option<(char, &'static str, Act)> {
    app_place(id, st.app(st.profile(id).map_or(id, |p| &p.app)))
}
fn app_place(id: &str, a: Option<&App>) -> Option<(char, &'static str, Act)> {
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
    app_actions(st, id, st.app(id))
}
fn app_actions(st: &State, id: &str, app: Option<&App>) -> [Vec<(char, &'static str, Act)>; 3] {
    let mut run = vec![];
    if !id.starts_with("steam:") {
        run.push((g::SHIELD, tr("Run as administrator"), Act::Admin(id.into())));
    }
    run.extend(app_place(id, app));
    if let Some((family, _)) = id.split_once('!') {
        run.push((g::SETTINGS, tr("App settings"), Act::Url(format!("ms-settings:appsfeatures-app?{family}"))));
    }
    let mut v = vec![];
    let pinned = st.pins().iter().any(|p| p == id);
    let start = st.cfg.bar.start_pins.as_ref().map_or(pinned, |pins| pins.contains(id));
    // One that is hidden from the bar is not there, pinned or not.
    let bar = pinned && !st.cfg.bar.hidden_apps.iter().any(|h| h == id);
    v.push(if start { (g::UNPIN, tr("Unpin from Start"), Act::StartPin(id.into(), false)) } else { (g::PIN, tr("Pin to Start"), Act::StartPin(id.into(), true)) });
    v.push(if bar { (g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.into())) } else { (g::PIN, tr("Pin to the bar"), Act::Pin(id.into())) });
    let gone = match app.map_or(&Remove::No, |a| &a.remove) {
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
    let more: Vec<_> = st.results.iter().map(|h| if let Act::Launch(id) = &h.act { Some(with_app(st, id).concat()) } else { None }).collect();
    for (h, more) in st.results.iter_mut().zip(more) {
        h.more = more.unwrap_or(std::mem::take(&mut h.more));
    }
}
pub fn file_hit(f: &smooth_platform::files::Hit) -> Hit {
    let dir = std::path::Path::new(&f.path).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let mut h = hit(&f.name, &dir, IconRef::File(f.path.clone()), if f.folder { tr("Folder") } else { tr("File") }, Act::Url(f.path.clone()), 60);
    h.more = vec![(g::FOLDER, tr("Show in folder"), Act::Reveal(f.path.clone())), (g::COPY, tr("Copy the path"), Act::Copy(f.path.clone()))];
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
    let (name, _) = st.cfg.search.web("");
    let sub = tr("Search with {}").replace("{}", name);
    if let Some((q, list)) = &st.suggest {
        if q == rest {
            for (i, s) in list.iter().enumerate() {
                let (_, url) = st.cfg.search.web(s);
                v.push(hit(s, &sub, IconRef::Glyph(g::SEARCH), tr("Suggestion"), Act::Url(url), 900 - i as i32));
            }
        }
    }
    let (_, url) = st.cfg.search.web(rest);
    v.push(hit(rest, &sub, IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(url), 40));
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
        let comma = smooth_platform::util::decimal_comma();
        if let Some(x) = calc::eval(expr, comma, smooth_platform::util::thousand_points()) {
            let s = calc::show(x, comma);
            return vec![hit(&s, &format!("= {expr}"), IconRef::Glyph(g::CALC), tr("Result"), Act::Copy(s.replace(' ', "")), 1000)];
        }
    }
    let mut v = vec![];
    let comma = smooth_platform::util::decimal_comma();
    // `2027-02-01 - 2026-12-24` would also be a calculation.
    let days = quickadd::sum(q, smooth_core::date::Date::of(st.now));
    if let Some(sum) = days {
        let (title, sub, copy) = match sum {
            quickadd::Sum::Day(d) => (smooth_core::i18n::capital(&st.long_date(d)), d.key(), d.key()),
            quickadd::Sum::Days(n) => (smooth_core::i18n::plural(n, "day", "days"), q.to_string(), n.to_string()),
        };
        v.push(hit(&title, &sub, IconRef::Glyph(g::CALENDAR), tr("Result"), Act::Copy(copy), 1000));
    } else if let Some(x) = calc::eval(q, comma, smooth_platform::util::thousand_points()) {
        let s = calc::show(x, comma);
        v.push(hit(&s, q, IconRef::Glyph(g::CALC), tr("Result"), Act::Copy(s.replace(' ', "")), 1000));
    }
    // `10 km to mi`, `100 c to f`: the answer, ready to copy.
    for (i, u) in units::convert_query(q, comma).into_iter().take(3).enumerate() {
        v.push(hit(&u.text, &u.source, IconRef::Glyph(g::CALC), tr("Convert"), Act::Copy(u.text.clone()), 968 - i as i32 * 3));
    }
    let words: Vec<&str> = q.split_whitespace().collect();
    if let Some(s) = quickadd::timer(q) {
        v.push(hit(&format!("{} {}", tr("Timer"), smooth_core::i18n::exact(s)), "", IconRef::Glyph(g::TIMER), tr("Command"), Act::Timer(s), 990));
    }
    // Web searches the user set up: `gh rust`, `哔哩哔哩 原神`.
    if let Some((name, url)) = search::engine(q, &st.cfg.search.engines) {
        let title = format!("{}: {}", name, words[1..].join(" "));
        let icon = IconRef::Site(url.clone());
        v.push(hit(&title, &sites::host_of(&url), icon, tr("Web"), Act::Url(url), 960));
    }
    if let Some((name, url)) = search::shortcut(q) {
        v.push(hit(&pair(name, words[1..].join(" ")), "", IconRef::Site(url.clone()), tr("Web"), Act::Url(url), 950));
    }
    let other = search::other_layout(q);
    // Typed in the other layout by mistake. What was typed right comes first.
    let mistaken = |name: &str| other.as_deref().filter(|o| o.is_ascii() || !name.is_ascii()).and_then(|o| search::score_exact(o, name)).map(|s| s - 90);
    let score = |name: &str| search::score(q, name).max(mistaken(name));
    let habits = st.habits.lifts(q);
    let habit = |what: &str| habits.get(what).copied().unwrap_or(0);
    for a in &st.apps {
        if let Some(s) = score(&a.name).max(search::program_score(q, &a.target)) {
            // Something already open or pinned is more likely to be meant.
            let known = st.tasks.iter().any(|t| t.id == a.id) as i32 * 25;
            v.push(app_hit(st, a, s + known + habit(&a.id)));
        }
    }
    let commands: [(&'static str, char, Act); 18] = [
        ("Settings", g::SETTINGS, Act::Open(What::Settings(Page::General))),
        ("Lock", g::LOCK, Act::Session(Session::Lock)),
        ("Sleep", g::MOON, Act::Session(Session::Sleep)),
        ("Hibernate", g::HIBERNATE, Act::Session(Session::Hibernate)),
        ("Restart", g::RESTART, Act::Session(Session::Restart)),
        ("Shut down", g::POWER, Act::Session(Session::ShutDown)),
        ("Sign out", g::SIGN_OUT, Act::Session(Session::SignOut)),
        ("Focus", g::FOCUS, Act::Focus),
        ("Stopwatch", g::TIMER, Act::Stopwatch),
        ("Quick settings", g::SETTINGS, Act::Open(What::Quick(Quick::Main))),
        ("Screenshot", g::PICTURE, Act::Url("ms-screenclip:".into())),
        ("Clipboard", g::STASH, Act::Open(What::Clips)),
        ("Colour picker", g::PICKER, Act::ColorPicker),
        ("Task Manager", g::SPEED, Act::Url(smooth_platform::util::system("taskmgr.exe"))),
        ("Run", g::WINDOW, Act::RunDialog),
        ("Show desktop", g::HIDE, Act::ShowDesktop),
        ("Calendar", g::CALENDAR, Act::Open(What::Calendar)),
        ("Weather", g::SUN, Act::Open(What::Weather)),
    ];
    for (name, glyph, act) in commands {
        if name == "Weather" && st.weather.is_none() || name == "Hibernate" && !st.can_hibernate {
            continue;
        }
        // Nobody wants the computer to restart because of a slip in "reset".
        let found = |name: &str| if matches!(act, Act::Session(_)) { search::score_exact(q, name) } else { score(name) };
        if let Some(s) = found(tr(name)).max(found(name)) {
            v.push(hit(tr(name), smooth_core::APP, IconRef::Glyph(glyph), tr("Command"), act, s - 30));
        }
    }
    // "Windows recovery" is the page "Recovery", while "Windows Update" has it in its name.
    let bare = q.get(..8).filter(|w| w.eq_ignore_ascii_case("windows ")).map(|w| q[w.len()..].trim_start());
    for (name, also, url, glyph) in PAGES {
        let tool = !url.contains(':');
        let found = |q: &str| {
            // Exactly, and more than letters here and there: there are many of them.
            let enough = 230 * q.split_whitespace().count() as i32;
            let called = [*also, tr(also)].into_iter().flat_map(|w| w.split(", ")).filter_map(|w| search::score_exact(q, w)).max().filter(|s| *s > enough);
            let file = tool.then(|| search::program_score(q, url)).flatten();
            search::score(q, tr(name)).max(search::score(q, name)).max(called.map(|s| s - 25)).max(file)
        };
        let Some(s) = found(q).max(bare.and_then(found)).max(mistaken(tr(name))).max(mistaken(name)) else { continue };
        // Windows has some of its tools among its apps.
        if tool && st.apps.iter().any(|a| a.target.rsplit('\\').next().is_some_and(|f| f.eq_ignore_ascii_case(url))) {
            continue;
        }
        let (sub, kind, to) = if tool { (*url, tr("App"), smooth_platform::util::system(url)) } else { (tr("Windows settings"), tr("Settings"), url.to_string()) };
        v.push(hit(tr(name), sub, IconRef::Glyph(*glyph), kind, Act::Url(to), s - 45 + habit(url)));
    }
    for w in &st.wins {
        if q.chars().count() >= 3 {
            if let Some(s) = search::score_exact(q, &w.title).max(mistaken(&w.title)).filter(|s| *s > 100) {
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
    let mut site_urls: Vec<String> = vec![];
    for (i, score) in matched {
        let s = &sites::SITES[i];
        let host = sites::host_of(s.url);
        let mut h = hit(s.name, &host, IconRef::Site(s.url.into()), tr("Site"), Act::Url(s.url.into()), score);
        h.more = vec![(g::COPY, tr("Copy the link"), Act::Copy(s.url.into()))];
        push_site(&mut v, &mut site_urls, h);
    }
    // Websites the user added in Settings, and favorites synced from browsers when that option is on.
    for (i, score) in sites::matches_links(q, &st.cfg.search.sites, 4) {
        let s = &st.cfg.search.sites[i];
        let mut h = hit(&s.name, &sites::host_of(&s.url), IconRef::Site(s.url.clone()), tr("Site"), Act::Url(s.url.clone()), score);
        h.more = vec![(g::COPY, tr("Copy the link"), Act::Copy(s.url.clone()))];
        push_site(&mut v, &mut site_urls, h);
    }
    if !st.cfg.search.bookmark_browsers.is_empty() {
        for (i, score) in sites::matches_links(q, &st.bookmarks, 4) {
            let s = &st.bookmarks[i];
            let mut h = hit(&s.name, &sites::host_of(&s.url), IconRef::Site(s.url.clone()), tr("Bookmark"), Act::Url(s.url.clone()), score - 15);
            h.more = vec![(g::COPY, tr("Copy the link"), Act::Copy(s.url.clone()))];
            push_site(&mut v, &mut site_urls, h);
        }
    }
    let same_as_site = url_host.as_deref().is_some_and(|host| site_urls.iter().any(|u| sites::host_of(u) == host));
    if let Some(u) = url.filter(|_| !same_as_site) {
        let mut h = hit(q, tr("Open in the browser"), IconRef::Site(u.clone()), tr("Web"), Act::Url(u.clone()), 940);
        h.more = vec![];
        v.push(h);
    }
    let (name, url) = st.cfg.search.web(q);
    v.push(hit(q, &tr("Search with {}").replace("{}", name), IconRef::Site(url.clone()), tr("Web"), Act::Url(url), 40));
    sort(&mut v);
    v
}
/// The name a result is remembered by when it is chosen: apps, tools and pages of the settings. What is typed to find
/// anything else, the web above all, is nobody's business and is not written down.
pub fn habit(h: &Hit) -> Option<&str> {
    match &h.act {
        Act::Launch(id) => Some(id),
        Act::Url(u) => PAGES.iter().map(|p| p.2).find(|p| u == p || !p.contains(':') && u.ends_with(p)),
        _ => None,
    }
}
pub fn sort(v: &mut [Hit]) {
    v.sort_by(|a, b| b.score.cmp(&a.score).then(a.title.len().cmp(&b.title.len())));
}
/// Puts a site into the list once per address, so a bookmark of a site already on the shelf does not repeat it.
fn push_site(v: &mut Vec<Hit>, seen: &mut Vec<String>, h: Hit) {
    if let Act::Url(u) = &h.act {
        let key = u.to_ascii_lowercase();
        if seen.contains(&key) {
            return;
        }
        seen.push(key);
    }
    v.push(h);
}
/// Recompute search results after the app list changed, keeping file hits that arrived earlier.
pub fn refresh(st: &State, query: &str, previous: &[Hit]) -> Vec<Hit> {
    let mut v = results(st, query);
    let files_only = search::file_only(query).is_some();
    if !v.is_empty() || files_only {
        v.extend(previous.iter().filter(|h| matches!(h.icon, IconRef::File(_))).cloned());
        sort(&mut v);
    }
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
    #[test]
    fn the_obvious_answer_comes_first() {
        let st = state();
        let first = |q: &str| results(&st, q)[0].title.clone();
        assert_eq!(first("notep"), "Notepad");
        assert_eq!(first("2+2*3"), "8");
        assert_eq!(first("timer 10"), "Timer 10m");
        assert_eq!(first("таймер 10"), "Timer 10m");
        assert_eq!(first("таймер 1ч 30м"), "Timer 1h 30m");
        assert_eq!(first("yt lofi beats"), "YouTube: lofi beats");
        assert_eq!(first("rust-lang.org"), "rust-lang.org");
        assert_eq!(first("shut"), "Shut down");
        assert_eq!(first("how tall is the eiffel tower"), "how tall is the eiffel tower");
        assert!(results(&st, "  ").is_empty());
    }
    #[test]
    fn an_app_hidden_from_the_bar_can_be_pinned_there_again() {
        let mut st = state();
        st.cfg.bar.pins = Some(vec!["notion".into()]);
        let bar = |st: &State| with_app(st, "notion")[1].last().map(|a| a.1);
        assert_eq!(bar(&st), Some("Unpin from the bar"));
        st.cfg.bar.hidden_apps.push("notion".into());
        assert_eq!(bar(&st), Some("Pin to the bar"));
        assert_eq!(with_app(&st, "notion")[1][0].1, "Unpin from Start", "there it still is");
    }
    #[test]
    fn a_slip_finds_an_app_but_ends_no_session() {
        let st = state();
        assert_eq!(results(&st, "claculator")[0].title, "Calculator");
        for q in ["reset", "shot down", "sleap"] {
            assert!(!results(&st, q).iter().any(|h| matches!(h.act, Act::Session(_))), "{q}");
        }
        assert!(matches!(results(&st, "restart")[0].act, Act::Session(Session::Restart)));
    }
    #[test]
    fn the_wrong_layout_finds_the_same() {
        let mut st = state();
        (st.apps[0].name, st.apps[1].name) = ("Discord".into(), "Блокнот".into());
        for (typed, found) in [("вшысщкв", "Discord"), (",kjryjn", "Блокнот"), ("ыщгтв", "Sound")] {
            assert_eq!(results(&st, typed)[0].title, found);
        }
        assert!(!results(&st, "куыефке").iter().any(|h| matches!(h.act, Act::Session(_))), "that is restart");
        st.apps[2].name = "вшысщкв".into();
        assert_eq!(results(&st, "вшысщкв")[0].title, "вшысщкв");
    }
    #[test]
    fn a_hit_uses_the_matched_app_for_its_name_and_actions() {
        let st = state();
        let app = App { id: "notes".into(), name: "Notes".into(), target: r"C:\Notes\notes.exe".into(), remove: Remove::Entry(Default::default()), ..Default::default() };
        let h = app_hit(&st, &app, 100);
        assert_eq!(h.title, app.name);
        assert!(h.more.iter().any(|m| matches!(&m.2, Act::Reveal(path) if path == &app.target)));
        assert!(h.more.iter().any(|m| matches!(&m.2, Act::Open(What::Menu(Menu::Uninstall(id))) if id == &app.id)));
    }
    #[test]
    fn what_was_chosen_before_comes_first() {
        let mut st = state();
        let first = |st: &State, q: &str| results(st, q)[0].title.clone();
        assert_eq!(first(&st, "not"), "Notion");
        let chosen = results(&st, "not").into_iter().find(|h| h.title == "Notepad").unwrap();
        st.habits.learn("not", habit(&chosen).unwrap(), 1);
        assert_eq!((first(&st, "not"), first(&st, "no"), first(&st, "noti")), ("Notepad".into(), "Notepad".into(), "Notion".into()));
        assert!(results(&st, "zzzz").iter().all(|h| habit(h).is_none()), "the web is not remembered");
    }
    #[test]
    fn settings_answer_to_what_people_call_them() {
        let st = state();
        for (q, name) in [
            ("dark mode", "Colours"),
            ("resolution", "Display"),
            ("add or remove", "Installed apps"),
            ("bitlocker", "Device encryption"),
            ("environment var", "Advanced system settings"),
            ("restore point", "Create a restore point"),
            ("time zone", "Date and time"),
        ] {
            let found: Vec<_> = results(&st, q).into_iter().filter(|h| h.title == name).collect();
            assert!(found.len() == 1 && results(&st, q)[0].title == name, "{q}");
        }
        assert!(!results(&st, "rkm").iter().any(|h| h.title == "Colours"), "letters here and there are not enough");
    }
    #[test]
    fn a_page_is_found_with_windows_in_front() {
        let st = state();
        let first = |q: &str| results(&st, q)[0].title.clone();
        for (typed, page) in [
            ("windows recovery", "Recovery"),
            ("Windows restore point", "Create a restore point"),
            ("windows bluetooth", "Bluetooth and devices"),
            ("windows sound", "Sound"),
            ("windows update", "Windows Update"),
        ] {
            assert_eq!(first(typed), page, "{typed}");
        }
        assert!(!results(&st, "windows notepad").iter().any(|h| h.title == "Notepad"), "only what belongs to Windows");
    }
    #[test]
    fn a_program_is_found_by_its_file() {
        let mut st = state();
        for (id, name, target) in [("git", "Git CMD", r"C:\Git\git-cmd.exe"), ("cmd", "Eingabeaufforderung", r"C:\Windows\System32\cmd.exe"), ("chat", "Chat", r"C:\Chat\Update.exe")] {
            st.apps.push(App { id: id.into(), name: name.into(), target: target.into(), ..Default::default() });
        }
        for (q, name) in [("cmd", "Eingabeaufforderung"), ("CMD.exe", "Eingabeaufforderung"), ("git cmd", "Git CMD"), ("devmgmt.msc", "Device Manager"), ("diskmgmt", "Disk Management")] {
            assert_eq!(results(&st, q)[0].title, name, "{q}");
        }
        assert!(!results(&st, "update").iter().any(|h| h.title == "Chat"));
    }
    #[test]
    fn tools_of_windows_are_found_once() {
        let mut st = state();
        let hits = |st: &State| results(st, "device man").into_iter().filter(|h| h.title.starts_with("Device")).collect::<Vec<_>>();
        let found = hits(&st);
        assert!(matches!(&found[..], [Hit { act: Act::Url(u), .. }] if u.to_lowercase().ends_with(r"\system32\devmgmt.msc")), "by its full path");
        assert_eq!(habit(&found[0]), Some("devmgmt.msc"));
        // Some have it in their Start menu.
        (st.apps[0].name, st.apps[0].target) = ("Device Manager".into(), r"C:\Windows\system32\devmgmt.msc".into());
        assert!(matches!(&hits(&st)[..], [Hit { act: Act::Launch(_), .. }]));
    }
    #[test]
    fn what_win_x_offers_is_found_by_its_name() {
        let st = state();
        for name in [
            "Installed apps",
            "Power options",
            "Event Viewer",
            "About this PC",
            "Device Manager",
            "Network connections",
            "Disk Management",
            "Computer Management",
            "Services",
            "Task Manager",
            "Run",
            "Show desktop",
        ] {
            assert_eq!(results(&st, name)[0].title, name);
        }
    }
    #[test]
    fn hibernate_is_found_only_while_windows_has_it() {
        let mut st = state();
        let found = |st: &State| results(st, "hiber").iter().any(|h| matches!(h.act, Act::Session(Session::Hibernate)));
        assert!(!found(&st));
        st.can_hibernate = true;
        assert!(found(&st));
    }
    #[test]
    fn pinning_from_the_results_can_be_taken_back() {
        let mut st = state();
        st.results = results(&st, "notep");
        let can = |st: &State, on: bool| st.results[0].more.iter().any(|m| matches!(&m.2, Act::StartPin(id, x) if id == "notepad" && *x == on));
        assert!(can(&st, true) && !can(&st, false));
        st.cfg.bar.start_pins = Some(smooth_core::start::StartPins::from_bar(&["notepad".into()]));
        pins_changed(&mut st);
        assert!(can(&st, false) && !can(&st, true));
        let pins = st.cfg.bar.start_pins.as_mut().unwrap();
        use smooth_core::start::Tile;
        pins.set_pin("notion", true);
        pins.group(&Tile::App("notepad".into()), &Tile::App("notion".into()), "Tools");
        pins_changed(&mut st);
        assert!(can(&st, false) && !can(&st, true));
        st.cfg.bar.start_pins.as_mut().unwrap().set_pin("notepad", false);
        pins_changed(&mut st);
        assert!(can(&st, true) && !can(&st, false));
        assert!(st.results.iter().filter(|h| !matches!(h.act, Act::Launch(_))).all(|h| h.more.is_empty()));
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
        let mut all: Vec<String> = PAGES.iter().flat_map(|p| [p.0, p.1]).filter(|t| !t.is_empty()).map(String::from).collect();
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
        all.retain(|t| !t.contains("\").skip"));
        assert!(all.len() > 300);
        let missing: Vec<_> = all.iter().filter(|t| !smooth_core::i18n::known(t)).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
    #[test]
    fn own_sites_and_bookmarks_are_found() {
        let mut st = state();
        st.cfg.search.sites.push(smooth_core::sites::SiteLink::build("Rust Docs", "docs.rs", "rs").unwrap());
        assert_eq!(results(&st, "rs")[0].title, "Rust Docs");
        // Bookmarks only count after the user turned syncing on.
        st.bookmarks.push(smooth_core::sites::SiteLink { name: "My Board".into(), url: "https://trello.com/b/x".into(), aliases: vec![], tags: vec![] });
        assert!(!results(&st, "my board").iter().any(|h| h.kind == tr("Bookmark")));
        st.cfg.search.bookmark_browsers = vec!["firefox".into()];
        let hit = results(&st, "my board").into_iter().find(|h| h.title == "My Board").unwrap();
        assert_eq!(hit.kind, tr("Bookmark"));
        assert!(matches!(&hit.act, Act::Url(u) if u == "https://trello.com/b/x"));
    }
    #[test]
    fn refresh_in_file_mode_keeps_the_files() {
        let st = state();
        let mut prev = vec![file_hit(&smooth_platform::files::Hit { name: "notes.txt".into(), path: r"C:\notes.txt".into(), folder: false })];
        prev.extend(results(&st, "+notes"));
        let after = refresh(&st, "+notes", &prev);
        assert!(after.iter().any(|h| matches!(&h.icon, IconRef::File(p) if p == r"C:\notes.txt")));
    }
    #[test]
    fn the_web_is_always_an_option() {
        assert!(results(&state(), "zzzz").iter().any(|h| matches!(&h.act, Act::Url(u) if u.contains("zzzz"))));
    }
    #[test]
    fn refresh_drops_uninstalled_apps_and_keeps_files() {
        let mut st = state();
        let mut prev = results(&st, "notep");
        prev.push(file_hit(&smooth_platform::files::Hit { name: "notes.txt".into(), path: r"C:\notes.txt".into(), folder: false }));
        st.apps.retain(|a| a.id != "notepad");
        let after = refresh(&st, "notep", &prev);
        assert!(!after.iter().any(|h| matches!(&h.act, Act::Launch(id) if id == "notepad")));
        assert!(after.iter().any(|h| matches!(&h.icon, IconRef::File(p) if p == r"C:\notes.txt")));
    }
}
