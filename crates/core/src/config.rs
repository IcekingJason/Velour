//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them. `Trio` shows the rolling, week and month windows together as
    /// three concentric rings.
    Number { Fullest, Session, Week, Trio }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Size { Normal, Small, Large, Larger });
// The look of the status island (control center button) on the bar.
choice!(ControlCenterStyle { Default, Circular });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    /// The search box on the bar: opens the Search panel.
    Search,
    /// The Start button, an island of its own so it can stand wherever the user drags it.
    Start,
    /// The button for apps in the background (notification area icons), with a small panel of its own.
    Background,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    /// Optional island showing the weather and temperature, separate from the status island.
    Weather,
    Tray,
    ShowDesktop,
    /// Optional button that toggles Windows' touch keyboard.
    TouchKeyboard,
    /// Optional button that toggles the IME and switches input layouts.
    Input,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Background,
        Island::Pill,
        Island::Search,
        Island::Start,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Weather,
        Island::Tray,
        Island::ShowDesktop,
        Island::TouchKeyboard,
        Island::Input,
    ];
    /// The pill and the status island are the bar itself; the apps take what the rest leave. `Start`, `Search` and
    /// `Background` can be switched off in the settings, but are not the ones given up when the bar is crowded.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
    /// Kept when the bar is short (if the user has it switched on): the Start, Search and background apps buttons
    /// are as important as the fixed islands.
    pub fn kept(self) -> bool {
        self.fixed() || matches!(self, Island::Start | Island::Search | Island::Background)
    }
}

/// What a tile pinned to Start opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TileKind {
    /// An app id from the app list.
    App,
    /// A site from the built-in shelf, by its address.
    Site,
    /// A file or a folder.
    File,
    /// Any other address.
    Web,
    /// A folder of tiles, shown as a grid of its previews and opened as a popup.
    Folder,
}

/// One tile of the quick-launch grid in Start.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tile {
    pub kind: TileKind,
    /// App id, site address, file path or web address.
    pub target: String,
    /// Typed in search (`@rs` or `rs`) to put the tile first. Empty for none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alias: String,
    /// What the tile says. Empty for apps, which know their own names.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The tiles inside a folder (`TileKind::Folder`), in their order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<Tile>,
}

impl Tile {
    /// A plain tile without a folder's contents.
    pub fn plain(kind: TileKind, target: impl Into<String>, alias: impl Into<String>, name: impl Into<String>) -> Tile {
        Tile { kind, target: target.into(), alias: alias.into(), name: name.into(), items: vec![] }
    }
    /// A folder tile holding these tiles.
    pub fn folder(name: impl Into<String>, items: Vec<Tile>) -> Tile {
        Tile { kind: TileKind::Folder, target: String::new(), alias: String::new(), name: name.into(), items }
    }
}

/// A pin in the Start grid: a tile, or a bare app id as versions before tiles wrote them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StartPin {
    Id(String),
    Tile(Tile),
}

impl StartPin {
    /// The tile it stands for. A bare id is an app.
    pub fn tile(&self) -> Tile {
        match self {
            StartPin::Id(id) => Tile::plain(TileKind::App, id.clone(), "", ""),
            StartPin::Tile(t) => t.clone(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
    pub uapi: Uapi,
}

/// Keys for services that ask for one. Empty means what a guest gets.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Uapi {
    pub key: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) — 0.95 (nearly solid).
    pub tint: f32,
    /// 0..1: how strongly live and wallpaper glass takes on colours sampled from the wallpaper (Monet). 0 keeps
    /// the accent-only tint, 1 lets the wallpaper colour most of it.
    pub wall_tint: f32,
    /// 0..1: multiplier on the theme's shadow under the bar islands and panels.
    pub shadow: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
    /// How dates are written in the bar and the panels, in the tokens of `i18n::format_date` (`yyyy-MM-dd`, `ddd d MMM`).
    /// Empty follows the interface language.
    pub date_format: String,
    /// How the status island on the bar is drawn: the classic weather, status and clock with words, or three round
    /// icon-only buttons with tooltips.
    pub control_center: ControlCenterStyle,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub order: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    /// Only with floating panels: Start, Home, search and the others open over the middle of the bar instead of over
    /// the island that was clicked.
    pub floating_center: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    /// The quick-launch grid of Start. `None` until the first change: then the taskbar's own pins are used.
    pub start_pins: Option<Vec<StartPin>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
    /// Layout version for islands that used to be fixed and are now switches (Start, Search, Background). Old
    /// configs have no such key: the three are put back once, then a later switch-off stays off.
    #[serde(default = "legacy_islands")]
    pub islands_version: Option<u8>,
}

fn legacy_islands() -> Option<u8> {
    None
}

impl Bar {
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
    /// Ask Bing for what people type after `:`.
    pub suggest: bool,
    /// Remember the last searches and show the latest six on the empty Search page.
    pub history: bool,
    /// Id of the file indexer asked first: `windows` (the built-in index), or a registered one such as
    /// `everything` or `arke`. Unknown ids and indexers that cannot answer fall back to Windows.
    pub indexer: String,
    /// Web searches of the user's own (`gh rust`, `哔哩哔哩 原神`): keyword and address format. Empty by default.
    pub engines: Vec<crate::search::WebEngine>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    /// Read what the Claude app and Claude Code tell.
    pub claude: bool,
    pub codex: bool,
    /// Ask OpenCode Go for the limits of the key or sign-in OpenCode keeps on this PC.
    pub opencode_go: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: true,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            wall_tint: 0.5,
            shadow: 1.0,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
            date_format: String::new(),
            control_center: ControlCenterStyle::Default,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            // The fork's default desktop layout: the Home panel's bottom switcher is the way into Start and
            // Search, so those two islands begin switched off.
            order: vec![Apps, Pill, Tray, Weather, Status, Background, ShowDesktop, Ai],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            floating_center: false,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
            islands_version: Some(3),
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true, suggest: true, history: true, indexer: "windows".into(), engines: vec![] }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, claude: true, codex: true, opencode_go: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        /// `[search]`, plus the switch older versions wrote: `everything = true` chose Everything as the indexer.
        fn section_search(t: &toml::Table) -> SearchCfg {
            let raw = t.get("search").and_then(|v| v.as_table());
            let mut search: SearchCfg = section(t, "search");
            if let Some(table) = raw {
                if table.get("indexer").is_none() {
                    if let Some(true) = table.get("everything").and_then(|v| v.as_bool()) {
                        search.indexer = "everything".into();
                    }
                }
            }
            search
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section_search(&t),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
            uapi: section(&t, "uapi"),
        };
        c.repair();
        c
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        // Settings from before the Start, Search and background apps buttons could be switched off have no place
        // for whichever of them was missing: they were always on then, so put each back once. A config that has
        // seen this version keeps whatever the user chose.
        if self.bar.islands_version.is_none() {
            if !self.bar.order.contains(&Island::Search) {
                let at = self.bar.order.iter().position(|i| *i == Island::Pill).map_or(self.bar.order.len() / 2, |p| p + 1);
                self.bar.order.insert(at, Island::Search);
            }
            // Start goes right before the apps, where it used to stand, and may then be dragged anywhere.
            if !self.bar.order.contains(&Island::Start) {
                let at = self.bar.order.iter().position(|i| *i == Island::Apps).unwrap_or(self.bar.order.len());
                self.bar.order.insert(at, Island::Start);
            }
            // The background apps button sits right after the clock and status, where Windows keeps the tray.
            if !self.bar.order.contains(&Island::Background) {
                let at = self.bar.order.iter().position(|i| *i == Island::Status).map_or(self.bar.order.len(), |p| p + 1);
                self.bar.order.insert(at, Island::Background);
            }
            self.bar.islands_version = Some(2);
        }
        // The weather moved out of the status island into an island of its own. Existing layouts get it once, right
        // before the status island; after this version a user can switch it off and it stays off.
        if self.bar.islands_version.is_some_and(|v| v < 3) {
            if !self.bar.order.contains(&Island::Weather) {
                let at = self.bar.order.iter().position(|i| *i == Island::Status).unwrap_or(self.bar.order.len());
                self.bar.order.insert(at, Island::Weather);
            }
            self.bar.islands_version = Some(3);
        }
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.look.wall_tint = if self.look.wall_tint.is_finite() { self.look.wall_tint.clamp(0.0, 1.0) } else { 0.5 };
        self.look.shadow = if self.look.shadow.is_finite() { self.look.shadow.clamp(0.0, 1.0) } else { 1.0 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows" | "monet") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        // A date pattern is one short line: control characters have no place in it, and it is not a paragraph.
        self.look.date_format = self.look.date_format.chars().filter(|c| !c.is_control()).take(64).collect::<String>().trim().to_string();
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
        if self.search.indexer.trim().is_empty() {
            self.search.indexer = "windows".into();
        }
        self.search.engines.retain(|e| !e.keyword.trim().is_empty() && !e.url.trim().is_empty());
        for e in &mut self.search.engines {
            e.keyword = e.keyword.trim().to_string();
            e.url = e.url.trim().to_string();
            e.name = e.name.trim().to_string();
        }
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(!c.bar.order.contains(&Island::Wallpaper));
        c.bar.order.push(Island::Wallpaper);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn start_tiles_read_old_pins_and_keep_their_own_fields() {
        // Versions before tiles wrote plain app ids.
        let old = Config::parse("[bar]\nstart_pins = [\"notepad\", \"steam:10\"]\n");
        let pins = old.bar.start_pins.unwrap();
        assert_eq!(pins, vec![StartPin::Id("notepad".into()), StartPin::Id("steam:10".into())]);
        assert_eq!(pins[0].tile(), Tile::plain(TileKind::App, "notepad", "", ""));
        // Tiles come back as tables with just the fields that are set.
        let mut c = Config::default();
        let folder = Tile::folder("Tools", vec![Tile::plain(TileKind::App, "notepad", "", ""), Tile::plain(TileKind::Site, "https://github.com", "gh", "GitHub")]);
        c.bar.start_pins = Some(vec![StartPin::Tile(folder.clone()), StartPin::Id("notepad".into())]);
        let text = toml::to_string_pretty(&c).unwrap();
        // Tiles are written as tables, not as bare strings; only a tile without an alias is still a plain id.
        assert!(text.contains("kind = \"site\"") && text.contains("alias = \"gh\""), "{text}");
        assert!(text.contains("kind = \"folder\"") && text.contains("items = ["), "{text}");
        assert!(text.contains("\"notepad\""), "{text}");
        assert_eq!(Config::parse(&text).bar.start_pins, c.bar.start_pins);
        assert_eq!(c.bar.start_pins.as_ref().unwrap()[0].tile().items, folder.items);
        assert_eq!(Config::parse("[uapi]\nkey = \"k\"\n").uapi.key, "k");
        assert!(Config::default().search.suggest);
    }

    #[test]
    fn the_indexer_is_windows_unless_chosen_and_old_switches_still_count() {
        let d = Config::default();
        assert_eq!(d.search.indexer, "windows");
        assert!(d.search.engines.is_empty(), "no web engine is built in");
        // Settings saved before indexers wrote `everything = true/false`.
        assert_eq!(Config::parse("[search]\neverything = true\n").search.indexer, "everything");
        assert_eq!(Config::parse("[search]\neverything = false\n").search.indexer, "windows");
        // A newer choice is never overridden by the old key left in a hand-edited file.
        assert_eq!(Config::parse("[search]\neverything = true\nindexer = \"arke\"\n").search.indexer, "arke");
        assert_eq!(Config::parse("[search]\nindexer = \"anything\"\n").search.indexer, "anything");
        assert_eq!(Config::parse("[search]\nindexer = \"  \"\n").search.indexer, "windows");
        // Own web engines round-trip, and broken halves are dropped.
        let mut c = Config::default();
        c.search.engines.push(crate::search::WebEngine { keyword: "gh".into(), name: "GitHub".into(), url: "https://github.com/search?q={query}".into() });
        c.search.engines.push(crate::search::WebEngine { keyword: "哔哩哔哩".into(), name: String::new(), url: "https://search.bilibili.com/all?keyword=%s".into() });
        let text = toml::to_string_pretty(&c).unwrap();
        assert!(text.contains("[[search.engines]]") && text.contains("keyword = \"gh\""), "{text}");
        assert_eq!(Config::parse(&text).search, c.search);
        let broken = Config::parse("[search]\nengines = [{ keyword = \" \", url = \"https://x\" }, { keyword = \"gh\", url = \"https://x/?q={query}\" }]\n");
        assert_eq!(broken.search.engines.len(), 1);
        assert_eq!(broken.search.engines[0].keyword, "gh");
    }

    #[test]
    fn default_bar_is_the_fork_desktop_layout() {
        let c = Config::default();
        assert_eq!(c.bar.order, [Island::Apps, Island::Pill, Island::Tray, Island::Weather, Island::Status, Island::Background, Island::ShowDesktop, Island::Ai]);
        assert!(Island::Search.kept() && Island::Start.kept() && Island::Background.kept());
        assert!(!Island::Search.fixed() && !Island::Start.fixed() && !Island::Background.fixed(), "all three can be switched off in Settings");
        // Settings written before the optional islands existed get each of them once: Search next to the pill, Start
        // before the apps, Background right after the status.
        let old = Config::parse("[bar]\norder = [\"cpu\", \"pill\", \"apps\", \"status\"]");
        assert_eq!(old.bar.order, [Island::Cpu, Island::Pill, Island::Search, Island::Start, Island::Apps, Island::Weather, Island::Status, Island::Background]);
        let again = Config::parse(&toml::to_string_pretty(&old).unwrap());
        assert_eq!(again.bar.order.iter().filter(|i| **i == Island::Search).count(), 1);
        assert_eq!(Config::parse("[bar]\norder = [\"pill\"]").bar.order, [Island::Weather, Island::Status, Island::Background, Island::Pill, Island::Search, Island::Start, Island::Apps]);
        // A button the user has dragged somewhere else stays there, and is not added twice.
        let moved = Config::parse("[bar]\norder = [\"start\", \"pill\", \"search\", \"apps\", \"status\"]");
        assert_eq!(moved.bar.order, [Island::Start, Island::Pill, Island::Search, Island::Apps, Island::Weather, Island::Status, Island::Background]);
        assert_eq!(Config::parse(&toml::to_string_pretty(&moved).unwrap()).bar.order, moved.bar.order);
        // Once the layout has seen this version, switching Start, Search or the background button off keeps it
        // off through repair and reload; the weather island is added once before the status island.
        let mut off = Config::parse("[bar]\nislands_version = 2\norder = [\"pill\", \"apps\", \"status\"]");
        off.repair();
        assert_eq!(off.bar.order.iter().filter(|i| matches!(i, Island::Start | Island::Search | Island::Background)).count(), 0);
        assert!(off.bar.order.contains(&Island::Weather));
        let text = toml::to_string_pretty(&off).unwrap();
        assert!(text.contains("islands_version = 3"), "{text}");
        let mut saved = Config::parse(&text);
        saved.repair();
        assert_eq!(Config::parse(&toml::to_string_pretty(&saved).unwrap()).bar.order, off.bar.order);
        // After that version, switching the weather island off keeps it off.
        let mut no_weather = Config::parse("[bar]\nislands_version = 3\norder = [\"pill\", \"apps\", \"status\"]");
        no_weather.repair();
        assert!(!no_weather.bar.order.contains(&Island::Weather));
    }

    #[test]
    fn control_center_style_round_trips() {
        assert_eq!(Config::default().look.control_center, ControlCenterStyle::Default);
        let c = Config::parse("[look]\ncontrol_center = \"circular\"\n");
        assert_eq!(c.look.control_center, ControlCenterStyle::Circular);
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!(saved.look.control_center, ControlCenterStyle::Circular);
        assert_eq!(Config::parse("[look]\ncontrol_center = \"round\"\n").look.control_center, ControlCenterStyle::Default);
    }

    #[test]
    fn the_ai_limit_choice_includes_three_concentric_rings() {
        assert_eq!(Config::default().ai.number, Number::Fullest);
        let c = Config::parse("[ai]\nnumber = \"trio\"\n");
        assert_eq!(c.ai.number, Number::Trio);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()).ai.number, Number::Trio);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        let at = c.bar.order.iter().position(|i| *i == Island::Tray).unwrap();
        assert_eq!(c.bar.order.get(at + 1), Some(&Island::Status), "the tray goes back right before the status island");
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
    #[test]
    fn date_format_monet_and_centred_floating_panels_are_settings() {
        let d = Config::default();
        assert_eq!(d.look.date_format, "");
        assert!(!d.bar.floating_center);
        let c = Config::parse("[look]\ndate_format = \"yyyy-MM-dd\"\naccent = \"monet\"\n[bar]\nfloating_panels = true\nfloating_center = true\n");
        assert_eq!((c.look.date_format.as_str(), c.look.accent.as_str(), c.bar.floating_center), ("yyyy-MM-dd", "monet", true));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        // A pasted paragraph or line breaks do not become a date pattern; 64 characters is the most kept.
        let long = "y".repeat(100);
        let c = Config::parse(&format!("[look]\ndate_format = \"{long}\\n\\t d\"\n"));
        assert_eq!(c.look.date_format.chars().count(), 64);
        let c = Config::parse("[look]\ndate_format = \"  d MMM  \"\n");
        assert_eq!(c.look.date_format, "d MMM");
    }
    #[test]
    fn wallpaper_tint_and_shadow_are_clamped_settings() {
        let c = Config::parse("[look]\nwall_tint = 9.0\nshadow = -2.0\ntint = 0.5\n");
        assert_eq!((c.look.wall_tint, c.look.shadow, c.look.tint), (1.0, 0.0, 0.5));
        let c = Config::parse("[look]\nwall_tint = \"lots\"\nshadow = \"deep\"\n");
        assert_eq!((c.look.wall_tint, c.look.shadow), (0.5, 1.0));
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!((saved.look.wall_tint, saved.look.shadow), (0.5, 1.0));
    }
}
