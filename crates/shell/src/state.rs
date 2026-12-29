//! Everything the interface can show, and everything it can ask for.
use serde::{Deserialize, Serialize};
use smooth_compose::Bitmap;
use smooth_core::agents::{Agent, Phase, Source};
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Agents, AppsOn, Config, Island, Tile};
use smooth_core::date::{minutes, Date};
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Town, Weather};
use smooth_core::ics::Event;
use smooth_core::release::{Release, Version};
use smooth_core::stash::{Sort, Stash};
use smooth_core::store::{OwnEvent, ScreenTime, Todo};
use smooth_core::tasks::Task;
use smooth_core::usage::Plan;
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Something that can be shown in a piece of glass.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Island(Island),
    Home,
    /// The standalone date, time and calendar panel, opened from the date on the bar.
    Calendar,
    Start,
    /// Search on its own: the box, the results and the card next to them. Grows out of the search box on the bar.
    Search,
    /// Apps in the background (notification area icons) in a small panel of their own, anchored to its button on the bar.
    Background,
    Code,
    /// What was copied, to choose from.
    Clips,
    /// The screenshot that was just taken.
    Shot,
    /// A new version, and what is new in it.
    Update,
    Switcher,
    Quick(Quick),
    Widget(Island),
    Weather,
    /// The windows of one app.
    Windows(String),
    /// One of them, taken from there by the pointer.
    Carried(isize),
    Menu(Menu),
    Tip(String),
    Settings(Page),
    Welcome(u8),
    /// What a plug-in module shows: a quote, a hot list. The panel is in `State::module`.
    Plugin,
    /// What one PowerShell command printed. In `State::shell`.
    Shell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    Main,
    Wifi,
    Bluetooth,
    Sound,
    Power,
    /// All installed keyboard layouts and input methods, and the IME mode.
    Input,
    /// The display's colour profiles, to choose its default one.
    Color,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    App(String),
    StartApp(String),
    /// One tile of the quick-launch grid in Start, by its place there.
    Tile(usize),
    /// A folder pinned to Start, as a popup grid of its tiles.
    TileFolder(usize),
    /// Everything that can be done with one row of the search list, by its place there.
    HitMore(usize),
    /// Asks first: many uninstallers do not.
    Uninstall(String),
    File(String),
    Bar,
    Power,
    /// The languages to choose from.
    Language,
    /// Installed keyboard layouts and the IME conversion mode, from the input island.
    Input,
    Stash(u64),
    /// A program that may have nothing but its icon in the notification area.
    Tray(Option<u32>, String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    General,
    Look,
    Bar,
    Home,
    Search,
    Alerts,
    Keys,
    Ai,
    Feeds,
    Privacy,
    About,
}
impl Page {
    pub const ALL: [Page; 11] = [Page::General, Page::Look, Page::Bar, Page::Home, Page::Search, Page::Alerts, Page::Keys, Page::Ai, Page::Feeds, Page::Privacy, Page::About];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Stash,
    Todo,
    Notes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    Search,
    Todo,
    Agenda,
    Timer,
    WifiPassword,
    Town,
    Github,
    Calendar,
    /// A file or address with limits.
    Limits,
    Name,
    Font,
    /// The pattern dates are written in, under Appearance.
    DateFormat,
    Filter,
    /// The search in what was copied.
    Clips,
    /// What is typed into a plug-in module's own line.
    Module,
    /// The alias of a quick-launch tile, while it is being written.
    TileAlias,
    /// The name of a folder pinned in Start, while it is being written.
    TileName,
    /// A web engine of the user's own, while it is being added: its keyword, its name and its address format.
    EngineKey,
    EngineName,
    EngineUrl,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slide {
    Volume,
    Brightness(isize),
    App(String),
    Seek,
    Tint,
    WallTint,
    Shadow,
    IconSize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Lock,
    Sleep,
    SignOut,
    Restart,
    ShutDown,
}

/// A change to the settings.
pub type Change = Rc<dyn Fn(&mut Config)>;

/// Where a dragged Start tile would land: between two tiles (`Gap`, an index among the other tiles), or merged into
/// another tile or folder (`Merge`, its original index).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileDrop {
    Gap(usize),
    Merge(usize),
}
/// A quick-launch tile being dragged, or settling after a drop or a cancel. All positions are in the body's content
/// units: the pointer's place, and where inside the lifted tile it holds it.
#[derive(Clone, Debug)]
pub struct TileDrag {
    pub tiles: Vec<Tile>,
    pub from: usize,
    pub grip: (f32, f32),
    pub pointer: (f32, f32),
    pub over: Option<TileDrop>,
    pub settling: bool,
    pub cancel: bool,
    /// The result once a drop settles, or `None` when it was cancelled.
    pub result: Option<Vec<Tile>>,
}

/// Which page of Start is showing: pinned tiles and recent files, all apps, or every recent file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StartPage {
    #[default]
    Home,
    Apps,
    /// The second-level page listing every recent file, up to 40.
    Recent,
}

/// Where a quick-navigation choice of Start's All apps jumps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StartJump {
    Recent,
    Symbols,
    Hash,
    Letter(char),
    Other,
}

/// Which programs of Claude tell its limits. Claude Code has to be connected; the app is read as well then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Claude {
    Off,
    App,
    Code,
}

/// What happens when something is clicked.
#[derive(Clone)]
pub enum Act {
    None,
    Open(What),
    Toggle(What),
    Close,
    /// Turn the mobile hotspot on or off.
    Hotspot(bool),
    /// Turn HDR on or off on the displays that support it.
    Hdr(bool),
    /// Show the touch keyboard.
    TouchKeyboard,
    /// Switch the background apps panel between its icon grid and the pin-list page.
    BackgroundPins(bool),
    /// Switch the window Velour came from to this keyboard layout / input method (HKL).
    InputLayout(isize),
    /// Turn the IME conversion mode on (native input) or off (plain letters).
    ImeMode(bool),
    /// Turn full-width characters on or off in the IME.
    ImeFullShape(bool),
    /// Turn Chinese/native punctuation on or off in the IME.
    ImeSymbol(bool),
    /// Toggle the IME mode when there is one, otherwise switch to the next keyboard layout.
    InputToggle,
    /// Make this colour profile (a file name in the colour directory) the display's default.
    ColorProfile(String),
    App(String),
    Windows(String),
    Launch(String),
    Admin(String),
    NewWindow(String),
    Pin(String),
    Unpin(String),
    StartPin(String, bool),
    Uninstall(String),
    HideApp(String),
    ChooseIcon(String),
    ResetIcon(String),
    CloseApp(String),
    EndTask(String),
    EndProcess(u32),
    Window(isize),
    ShowDesktop,
    CloseWindow(isize),
    Media(os::media::Cmd),
    Timer(i64),
    Focus,
    TimerPause,
    TimerStop,
    Tab(Tab),
    /// Open the home panel on this tab (to-dos, clipboard, notifications).
    OpenHome(Tab),
    /// Copy it and put it where the user was writing.
    Paste(u64),
    StashCopy(u64),
    StashPin(u64),
    StashDelete(u64),
    StashClear,
    Sort(Sort),
    /// Draw on a picture.
    Edit(String),
    TodoDone(usize),
    TodoDelete(usize),
    NoteOpen(u32),
    /// Show a thread of T3 Code or a session of OpenCode.
    Agent(Source, String),
    NoteDismiss(u32),
    NotesClear,
    /// Open the item that was applied from a past search, or empty the search history.
    SearchHistory(usize),
    SearchHistoryClear,
    CopyCode,
    Day(Date),
    Month,
    EventDelete(usize),
    Field(Field),
    Submit(Field),
    Slide(Slide),
    Result(usize),
    /// Put this example into the search box and search for it.
    SearchExample(String),
    /// Empty the search box of the clipboard list.
    ClipsSearchClear,
    /// Run this command in PowerShell and show what it prints.
    Shell(String),
    /// A tile of the quick-launch grid was clicked: open what it stands for.
    TileOpen(usize),
    /// Move a tile by this many places (`-1`, `1`), or to an index for a drag.
    TileMove(usize, isize),
    /// Take a tile off the grid.
    TileRemove(usize),
    /// Put a folder's tiles back on the grid in its place.
    TileUngroup(usize),
    /// Put this tile on the quick-launch grid, or take it off when it is already there.
    TilePin(Tile),
    /// Write another trigger alias for a tile.
    TileAlias(usize),
    /// Rename a folder pinned to Start.
    TileRename(usize),
    /// Open or close a folder of the Start menu's All apps list, by its path (`Accessories`, `Developer/Tools`).
    StartFolder(String),
    /// Show or hide the letter quick-navigation overlay of Start's All apps page.
    StartNav,
    /// Jump to a part of Start and put the quick-navigation overlay away.
    StartJump(StartJump),
    /// Switch Start between its pinned/recent page and its all-apps page.
    StartPage(StartPage),
    /// Open or copy a row of the module panel, or choose one of its chips.
    ModuleItem(usize),
    ModuleChip(usize),
    /// Ask the module for its content again.
    ModuleRetry,
    Session(Session),
    Wifi(bool),
    RefreshWifi,
    /// Ask the weather source for a fresh answer now.
    RefreshWeather,
    /// Ask the AI limits sources, OpenCode Go included, to answer again now.
    RefreshLimits,
    Bluetooth(bool),
    Connect(String, bool),
    Disconnect,
    Output(String),
    Mixer,
    Mute,
    MuteApp(String, bool),
    Mode(os::power::Mode),
    Plan(u128),
    Tray(usize),
    TrayMenu(usize),
    Wallpaper(String),
    ScreenDay(i64),
    Url(String),
    Reveal(String),
    Copy(String),
    Town(Town),
    Set(Change),
    Autostart(bool),
    Claude(Claude),
    /// Ask for a new version now.
    LookForUpdate,
    Update,
    ColorPicker,
    Quit,
    RestartExplorer,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum IconRef {
    Glyph(char),
    App(String),
    File(String),
    /// A website, showing the favicon of its origin when one was fetched (and kept in the icon cache).
    Site(String),
}

/// What colour a kind of result leans to in the list: its chip, its icon tile and the matched letters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tint {
    #[default]
    Accent,
    /// Plain grey, for the web search row.
    Neutral,
    Cool,
    Warm,
    Pink,
    Mint,
    Violet,
    /// The second family, between warm and mint: folders and files in Start, timers in Home.
    Lime,
}

#[derive(Clone)]
pub struct Hit {
    pub title: String,
    pub sub: String,
    pub icon: IconRef,
    pub act: Act,
    pub kind: &'static str,
    /// Further things to do: glyph, name, action.
    pub more: Vec<(char, &'static str, Act)>,
    pub score: i32,
    pub tint: Tint,
}

#[derive(Clone, Debug)]
pub struct Timer {
    pub total: i64,
    pub ends: Instant,
    pub paused: Option<Duration>,
    pub focus: bool,
}
impl Timer {
    pub fn left(&self) -> Duration {
        self.paused.unwrap_or_else(|| self.ends.saturating_duration_since(Instant::now()))
    }
}

/// Something the pill says for a few seconds.
#[derive(Clone, Debug)]
pub struct Toast {
    pub note: os::notify::Note,
    pub until: Instant,
    /// Where a click leads.
    pub to: To,
}
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// Whoever sent it.
    Sender,
    /// A thread of T3 Code or a session of OpenCode.
    Agent(Source, String),
    Update,
}

/// What is known about new versions.
#[derive(Clone, Debug, Default)]
pub struct Update {
    /// The newest one, which may be the one that is running.
    pub release: Option<Release>,
    pub stage: Stage,
    /// When GitHub answered last, in local time.
    pub looked: Option<i64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Stage {
    #[default]
    Rest,
    Looking,
    Fetching(f32),
    /// In place; this copy is about to end.
    Ready,
    Failed(String),
}
impl Update {
    /// A version newer than this one.
    pub fn newer(&self) -> Option<&Release> {
        self.release.as_ref().filter(|r| r.version > Version::own())
    }
    pub fn busy(&self) -> bool {
        matches!(self.stage, Stage::Fetching(_) | Stage::Ready)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub digits: String,
    pub from: String,
    pub copied: bool,
    pub until: Instant,
}

/// What the PowerShell panel shows.
#[derive(Clone, Debug, PartialEq)]
pub struct ShellOut {
    pub cmd: String,
    /// Which run this is; an answer to an older one is dropped.
    pub token: u64,
    pub state: ShellState,
}
#[derive(Clone, Debug, PartialEq)]
pub enum ShellState {
    Running,
    Done(String),
    Failed(String),
}

/// A screenshot the pill has on offer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub id: u64,
    pub until: Instant,
    /// Its picture is still on the way there.
    pub away: bool,
}

/// What the pill is showing while closed; the first that applies.
#[derive(Clone, Debug, PartialEq)]
pub enum Pill {
    /// Agents that wait or work, when there is nothing else to tell.
    Agents,
    Volume,
    Toast,
    Shot,
    Code,
    Timer,
    Media,
    /// When it starts, and its title.
    Next(i64, String),
    Idle,
}

pub struct State {
    pub cfg: Config,
    pub look: os::util::SystemLook,
    pub pal: Palette,
    /// Taken from the wallpaper.
    pub accent: Color,
    /// Monet's blend of the wallpaper's six colour families, and the six colours themselves.
    pub monet: Color,
    pub monet_palette: [Color; 6],
    /// Local time in seconds.
    pub now: i64,
    pub user: String,

    pub apps: Vec<os::apps::App>,
    pub wins: Vec<os::wins::Win>,
    /// Window → app id.
    pub owner: HashMap<isize, String>,
    pub names: HashMap<String, String>,
    pub active: isize,
    pub attention: HashSet<isize>,
    pub tasks: Vec<Task>,
    pub order: Vec<String>,
    pub taskbar_pins: Vec<String>,
    /// The same pins as Windows keeps them.
    pub shortcuts: Vec<smooth_core::tasks::Shortcut>,
    pub icons: RefCell<HashMap<String, Option<Rc<Bitmap>>>>,
    pub wanted: RefCell<HashSet<String>>,
    /// Icons that came back empty: when they may be asked for again, and how many tries they have had.
    pub icon_retry: RefCell<HashMap<String, (Instant, u8)>>,

    pub track: Option<os::media::Track>,
    pub players: Vec<os::media::Player>,
    pub cover: Option<(Arc<Pixels>, Rc<Bitmap>, Option<Color>)>,
    pub levels: [f32; os::audio::BANDS],
    pub sound: os::audio::Sound,
    pub mixer: bool,
    pub net: os::net::Net,
    /// Mobile hotspot state, HDR state, and the input layouts / IME mode of the window Velour came from.
    pub hotspot: os::hotspot::Status,
    pub hdr: os::display::Hdr,
    pub input: os::ime::Input,
    /// The colour profiles of the display the quick settings panel is on.
    pub profiles: os::profile::Profiles,
    pub battery: Option<os::power::Battery>,
    pub screens: Vec<os::power::Screen>,
    pub mode: Option<os::power::Mode>,
    pub plans: Vec<os::power::Plan>,
    pub in_use: os::privacy::InUse,

    pub stats: os::stats::Stats,
    pub cpu: VecDeque<f32>,
    pub traffic: VecDeque<(f32, f32)>,
    pub top: Vec<os::stats::Process>,

    pub notes: Vec<os::notify::Note>,
    pub notes_denied: bool,
    pub toast: Option<Toast>,
    /// The threads of T3 Code, once they are known.
    pub agents: Option<Vec<Agent>>,
    pub code: Option<Code>,
    pub shot: Option<Shot>,
    pub volume_until: Option<Instant>,
    pub tray: Vec<os::tray::Icon>,

    pub weather: Option<Weather>,
    pub towns: Vec<Town>,
    pub events: Vec<Event>,
    pub own: Vec<OwnEvent>,
    pub todos: Vec<Todo>,
    pub stash: Stash,
    pub screen: ScreenTime,
    pub accounts: Vec<Plan>,
    pub found: crate::jobs::Found,
    /// An AI limits refresh was asked for by hand and its answer has not come back yet.
    pub limits_refreshing: bool,
    /// The background apps panel shows its "Show on the bar" pin list instead of the icon grid.
    pub tray_pins_open: bool,
    pub github: Vec<(Date, u8, u32)>,
    pub update: Update,
    pub wallpaper: Option<Rc<Bitmap>>,
    pub wallpapers: Vec<String>,
    pub recent: Vec<(String, String)>,
    /// The last results applied from Search, newest first (at most `smooth_core::search::HISTORY_MAX`).
    pub search_history: Vec<crate::search::HistoryItem>,
    pub timer: Option<Timer>,
    /// The words `suggest` was last asked for, and what Bing said.
    pub suggest: Option<(String, Vec<String>)>,
    /// The plug-in panel that is open, its highlighted row, and which fetch it waits for.
    pub module: Option<smooth_core::plug::Panel>,
    pub module_sel: usize,
    pub module_token: u64,
    /// What the PowerShell panel shows, and which run it waits for.
    pub shell: Option<ShellOut>,
    pub shell_token: u64,
    /// The tile whose alias is being written, if any.
    pub tile_edit: Option<usize>,
    /// The Start menu folders opened in All apps, by their path (`Accessories`, `Developer/Tools`).
    pub start_open: HashSet<String>,
    /// Which page of Start is showing.
    pub start_page: StartPage,
    /// The sorted All apps tree, built in the background and kept until the app list or language changes.
    pub start_sections: RefCell<Option<(String, crate::views::start::Sections)>>,
    /// A background build of the All apps tree that has not come back yet: its turn and language tag.
    pub start_sections_loading: RefCell<Option<(u64, String)>>,
    /// A scroll wanted after switching pages (`Some(y)`), applied once the new page has been laid out.
    pub start_scroll: Option<f32>,
    /// Whether Start's letter quick-navigation overlay is showing.
    pub start_nav: bool,
    /// The quick-launch tile being dragged or settling, with the order being tried out.
    pub tile_drag: Option<TileDrag>,
    /// The tile chosen with the keyboard, if any.
    pub tile_sel: Option<usize>,
    /// In the Search list: which action pill of the chosen row's drawer has the arrows, if any (`None`: the row).
    pub hit_action: Option<usize>,

    // The interface itself.
    pub tab: Tab,
    pub day: Date,
    pub month: bool,
    pub drafts: BTreeMap<Field, TextBox>,
    pub field: Option<Field>,
    pub results: Vec<Hit>,
    /// What the list of copied things shows, and which part of them.
    pub clips: Vec<u64>,
    pub sort: Sort,
    /// Which of them, in search, in that list and in the switcher.
    pub selected: usize,
    pub screen_day: i64,
    pub wifi_ask: Option<String>,
    pub switch: Vec<isize>,
    pub monitor: isize,
    /// The main one of the screens with a bar.
    pub main: isize,
    pub claude_ready: bool,
    pub autostart: bool,
}

impl State {
    pub fn new(cfg: Config, look: os::util::SystemLook) -> State {
        let accent = smooth_core::color::rgb(0x7aa2f7);
        let monet_palette: [Color; 6] = std::array::from_fn(|i| Color::from_hsl(210.0 + i as f32 * 60.0, 0.35, 0.66));
        let now = os::util::local_now();
        State {
            pal: Palette::new(true, accent, cfg.look.tint).with_wall_tint(accent, cfg.look.wall_tint),
            cfg,
            look,
            accent,
            monet: accent,
            monet_palette,
            now,
            user: String::new(),
            apps: vec![],
            wins: vec![],
            owner: Default::default(),
            names: Default::default(),
            active: 0,
            attention: Default::default(),
            agents: None,
            tasks: vec![],
            order: vec![],
            taskbar_pins: vec![],
            shortcuts: vec![],
            icons: Default::default(),
            wanted: Default::default(),
            icon_retry: Default::default(),
            track: None,
            players: vec![],
            cover: None,
            levels: Default::default(),
            sound: Default::default(),
            mixer: false,
            net: Default::default(),
            hotspot: Default::default(),
            hdr: Default::default(),
            input: Default::default(),
            profiles: Default::default(),
            battery: None,
            screens: vec![],
            mode: None,
            plans: vec![],
            in_use: Default::default(),
            stats: Default::default(),
            cpu: Default::default(),
            traffic: Default::default(),
            top: vec![],
            notes: vec![],
            notes_denied: false,
            toast: None,
            code: None,
            shot: None,
            volume_until: None,
            tray: vec![],
            weather: None,
            towns: vec![],
            events: vec![],
            own: vec![],
            todos: vec![],
            stash: Default::default(),
            screen: Default::default(),
            accounts: vec![],
            found: Default::default(),
            limits_refreshing: false,
            tray_pins_open: false,
            github: vec![],
            update: Update::default(),
            wallpaper: None,
            wallpapers: vec![],
            recent: vec![],
            search_history: vec![],
            timer: None,
            suggest: None,
            module: None,
            module_sel: 0,
            module_token: 0,
            shell: None,
            shell_token: 0,
            tile_edit: None,
            start_open: HashSet::new(),
            start_page: StartPage::Home,
            start_sections: RefCell::new(None),
            start_sections_loading: RefCell::new(None),
            start_scroll: None,
            start_nav: false,
            tile_drag: None,
            tile_sel: None,
            hit_action: None,
            tab: Tab::Stash,
            day: Date::of(now),
            month: false,
            drafts: Default::default(),
            field: None,
            results: vec![],
            clips: vec![],
            sort: Sort::All,
            selected: 0,
            screen_day: 0,
            wifi_ask: None,
            switch: vec![],
            monitor: 0,
            main: 0,
            claude_ready: false,
            autostart: false,
        }
    }
    pub fn today(&self) -> Date {
        Date::of(self.now)
    }
    pub fn h24(&self) -> bool {
        use smooth_core::config::Clock;
        match self.cfg.general.clock {
            Clock::Auto => self.look.h24,
            Clock::H24 => true,
            Clock::H12 => false,
        }
    }
    pub fn clock(&self, minutes: i64) -> String {
        smooth_core::date::clock(minutes, self.h24())
    }
    /// The date in the pattern set under Appearance, or `None` when it follows the interface language.
    pub fn date_pattern(&self, day: Date) -> Option<String> {
        (!self.cfg.look.date_format.is_empty()).then(|| smooth_core::i18n::format_date(day, &self.cfg.look.date_format))
    }
    pub fn draft(&self, f: Field) -> &str {
        self.drafts.get(&f).map_or("", |t| t.text.as_str())
    }
    /// Which of the listed clips to begin with: the one copied last. Those kept for good stand above
    /// it. In a search the best is always the first.
    pub fn newest(&self) -> usize {
        let kept = |id: &u64| self.stash.get(*id).is_some_and(|i| i.pinned);
        self.clips.iter().position(|id| !kept(id)).filter(|_| self.draft(Field::Clips).trim().is_empty()).unwrap_or(0)
    }
    /// The picture for an app or file, or nothing yet; a missing one is asked for. An icon that came back empty is
    /// asked for again a couple of times, each after a longer pause (2 s, then 4 s); after three failures the letter
    /// stands until something asks for it afresh (apps changed, the panel reopened).
    pub fn icon(&self, key: &str) -> Option<Rc<Bitmap>> {
        let icons = self.icons.borrow();
        if let Some(i) = icons.get(key) {
            return i.clone();
        }
        drop(icons);
        // Icons of the notification area come with their messages, never through the loader.
        if key.is_empty() || key.starts_with("tray:") {
            return None;
        }
        const TRIES: u8 = 3;
        let now = Instant::now();
        let mut wait = self.icon_retry.borrow_mut();
        match wait.get_mut(key) {
            Some((at, n)) if *at > now || *n >= TRIES => return None,
            Some((at, n)) => {
                *n += 1;
                *at = now + Duration::from_secs(2 * *n as u64);
            }
            None => {
                wait.insert(key.to_string(), (now + Duration::from_secs(2), 1));
            }
        }
        drop(wait);
        self.wanted.borrow_mut().insert(key.to_string());
        None
    }
    /// The app behind a notification. Some programs send theirs under a name of their own.
    pub fn sender(&self, n: &os::notify::Note) -> String {
        let (id, name) = (&n.aumid, &n.app);
        let under = |a: &str| id.strip_prefix(a).is_some_and(|r| r.starts_with('.'));
        let app = self.apps.iter().find(|a| a.id == *id).or_else(|| self.apps.iter().filter(|a| under(&a.id)).max_by_key(|a| a.id.len()));
        app.or_else(|| self.apps.iter().find(|a| !name.is_empty() && a.name == *name)).map_or(id, |a| &a.id).clone()
    }
    pub fn app_name(&self, id: &str) -> String {
        if let Some(a) = self.app(id) {
            return a.name.clone();
        }
        self.names.get(id).cloned().unwrap_or_else(|| os::util::file_stem(id))
    }
    pub fn app(&self, id: &str) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.id == id)
    }
    pub fn pins(&self) -> &[String] {
        self.cfg.bar.pins.as_deref().unwrap_or(&self.taskbar_pins)
    }
    /// Whether the bar of a screen leaves out what is on the others.
    fn own_only(&self, monitor: isize) -> bool {
        let b = &self.cfg.bar;
        b.all_screens && (b.apps_on == AppsOn::Own || b.apps_on == AppsOn::MainAndOwn && monitor != self.main)
    }
    /// The app buttons of one screen.
    pub fn tasks_on(&self, monitor: isize) -> Vec<Task> {
        if !self.own_only(monitor) {
            return self.tasks.clone();
        }
        smooth_core::tasks::only(&self.tasks, monitor == self.main, |h| self.wins.iter().any(|w| w.hwnd == h && w.monitor == monitor))
    }
    /// The windows an app button of that screen stands for, front to back. If they are all elsewhere, those.
    pub fn windows_on(&self, id: &str, monitor: isize) -> Vec<&os::wins::Win> {
        let all: Vec<_> = self.wins.iter().filter(|w| self.owner.get(&w.hwnd).is_some_and(|o| o == id)).collect();
        let own: Vec<_> = all.iter().copied().filter(|w| w.monitor == monitor).collect();
        if own.is_empty() || !self.own_only(monitor) {
            all
        } else {
            own
        }
    }
    pub fn pill(&self) -> Pill {
        let now = Instant::now();
        let toast = self.toast.as_ref().map(|t| t.until).filter(|t| *t > now);
        let shot = self.shot.map(|s| s.until).filter(|t| *t > now);
        if self.volume_until.is_some_and(|t| t > now) {
            Pill::Volume
        } else if shot.is_some() && shot > toast {
            // Of these two whichever came last.
            Pill::Shot
        } else if toast.is_some() {
            Pill::Toast
        } else if self.code.as_ref().is_some_and(|c| c.until > now) {
            Pill::Code
        } else if self.timer.is_some() {
            Pill::Timer
        } else if self.track.as_ref().is_some_and(|t| t.playing) {
            Pill::Media
        } else if let Some((start, title)) = self.next_event() {
            Pill::Next(start, title.into())
        } else if !self.busy_agents().is_empty() {
            Pill::Agents
        } else if self.track.is_some() {
            Pill::Media
        } else {
            Pill::Idle
        }
    }
    /// T3 Code, if it is installed.
    pub fn t3(&self) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.name.starts_with("T3 Code"))
    }
    /// The OpenCode desktop app, if it is installed.
    pub fn opencode(&self) -> Option<&os::apps::App> {
        let desktop = |a: &&os::apps::App| {
            let name = a.name.to_lowercase();
            let target = a.target.to_lowercase();
            (name.starts_with("opencode") && !name.contains("macos")) || (target.contains("opencode") && !target.contains("wsmlaunch"))
        };
        self.apps.iter().find(desktop)
    }
    /// The app an agent comes from.
    pub fn agent_app(&self, source: Source) -> Option<&os::apps::App> {
        match source {
            Source::T3 => self.t3(),
            Source::OpenCode => self.opencode(),
        }
    }
    /// The agents that wait for the user, or else those at work, if that is of interest.
    pub fn busy_agents(&self) -> Vec<&Agent> {
        let all = || self.agents.iter().flatten();
        let waiting: Vec<_> = all().filter(|a| a.phase.waits()).collect();
        if waiting.is_empty() && self.cfg.alerts.agents == Agents::All {
            all().filter(|a| a.phase == Phase::Working).collect()
        } else {
            waiting
        }
    }
    /// Does a program want the user?
    pub fn alert(&self, t: &Task) -> bool {
        let waits_from = |source: Source| self.agent_app(source).is_some_and(|a| a.id == t.id) && self.agents.iter().flatten().any(|a| a.source == source && a.phase.waits());
        t.windows.iter().any(|w| self.attention.contains(w)) || !t.windows.is_empty() && (waits_from(Source::T3) || waits_from(Source::OpenCode))
    }
    /// The first event starting within the hour, own ones included.
    fn next_event(&self) -> Option<(i64, &str)> {
        let events = self.events.iter().filter(|e| !e.all_day).map(|e| (e.start, e.title.as_str()));
        // Without a time they are kept at midnight.
        let own = self.own.iter().filter(|e| minutes(e.start) != 0).map(|e| (e.start, e.title.as_str()));
        events.chain(own).filter(|e| (self.now - 300..=self.now + 3600).contains(&e.0)).min_by_key(|e| e.0)
    }
    /// Events of one day, own ones included, in order: start, end, title, place, index of an own event.
    pub fn agenda(&self, day: Date) -> Vec<(i64, i64, String, String, Option<usize>)> {
        let (a, b) = (day.at(0), day.add(1).at(0));
        let mut v: Vec<_> = self
            .events
            .iter()
            .filter(|e| e.start < b && e.end.max(e.start + 1) > a)
            .map(|e| (if e.all_day { a } else { e.start }, if e.all_day { b } else { e.end }, e.title.clone(), e.place.clone(), None))
            .collect();
        v.extend(self.own.iter().enumerate().filter(|(_, e)| e.start >= a && e.start < b).map(|(i, e)| (e.start, e.start, e.title.clone(), String::new(), Some(i))));
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
        v
    }
    pub fn unread(&self) -> usize {
        self.notes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_second_screen_shows_what_is_on_it() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.main = 1;
        for (hwnd, id, monitor) in [(10, "a", 1), (11, "a", 2), (12, "b", 1)] {
            st.wins.push(os::wins::Win { hwnd, title: "x".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: false, monitor });
            st.owner.insert(hwnd, id.into());
        }
        let task = |id: &str, windows: &[isize], pinned| Task { id: id.into(), windows: windows.to_vec(), pinned };
        st.tasks = vec![task("pin", &[], true), task("a", &[10, 11], false), task("b", &[12], false)];
        let shown = |st: &State, m| st.tasks_on(m).iter().map(|t| format!("{}{}", t.id, t.windows.len())).collect::<Vec<_>>().join(" ");
        let windows = |st: &State, id, m| st.windows_on(id, m).iter().map(|w| w.hwnd).collect::<Vec<_>>();
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "pin0 a2 b1".into()));
        st.cfg.bar.apps_on = AppsOn::MainAndOwn;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "a1".into()));
        assert_eq!((windows(&st, "a", 1), windows(&st, "a", 2)), (vec![10, 11], vec![11]));
        assert_eq!(windows(&st, "b", 2), [12], "better the one elsewhere than a second one");
        st.cfg.bar.apps_on = AppsOn::Own;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a1 b1".into(), "a1".into()));
        // With a single bar nothing may go missing.
        st.cfg.bar.all_screens = false;
        assert_eq!(shown(&st, 1), "pin0 a2 b1");
    }
    #[test]
    fn a_holiday_lasts_all_day() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        st.events = vec![Event { title: "Holiday".into(), place: String::new(), start: d.at(0), end: d.add(2).at(0), all_day: true }];
        for day in [d, d.add(1)] {
            let v = st.agenda(day);
            assert_eq!((v.len(), v[0].0, v[0].1), (1, day.at(0), day.add(1).at(0)));
        }
        assert!(st.agenda(d.add(2)).is_empty());
    }
    #[test]
    fn the_pill_shows_events_of_your_own() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        let own = |title: &str, start| OwnEvent { title: title.into(), start };
        st.now = d.at(14 * 60 + 30);
        st.own = vec![own("Later", d.at(16 * 60)), own("Dentist", d.at(15 * 60))];
        assert_eq!(st.pill(), Pill::Next(d.at(15 * 60), "Dentist".into()));
        st.events = vec![Event { title: "Call".into(), place: String::new(), start: d.at(14 * 60 + 45), end: d.at(15 * 60), all_day: false }];
        assert_eq!(st.pill(), Pill::Next(d.at(14 * 60 + 45), "Call".into()));
        // One without a time is kept at midnight, and does not start then.
        st.now = d.at(23 * 60 + 30);
        st.own = vec![own("Birthday", d.add(1).at(0))];
        assert_eq!(st.next_event(), None);
    }
}
