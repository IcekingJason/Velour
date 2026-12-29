//! Draws any view into a file, without touching the screen: `velour --render home out.png`.
//! Used to look at the interface while working on it, and for the pictures in the docs.
use crate::state::*;
use crate::ui::*;
use crate::{layout, views};
use smooth_compose::{Bitmap, Gfx, Painter};
use smooth_core::agents::{Agent, Phase};
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::config::{Agents, Config, Detail, Island, Number};
use smooth_core::date::Date;
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Sky, Town, Weather};
use smooth_core::i18n::tr;
use smooth_core::ics::Event;
use smooth_core::release::{Note, Release, Version};
use smooth_core::removal::{Entry, Remove};
use smooth_core::stash::{Picture, Sort, StashKind};
use smooth_core::store::{OwnEvent, Todo};
use smooth_core::tasks::Task;
use smooth_core::usage::{Plan, Window};
use smooth_core::{rect, Rect};
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::Result;
use windows::Win32::System::WinRT::*;

/// `what out.png [light] [en|pl|ru|…] [scale=1.5] [wall=picture.jpg] [accent=#rrggbb]`
/// With an accent the picture is used as it is, so that several views can be put back into one scene.
pub fn run(args: &[String]) -> Result<()> {
    unsafe {
        RoInitialize(RO_INIT_SINGLETHREADED)?;
        let _queue = CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })?;
        let has = |f: &str| args.iter().any(|a| a == f);
        let val = |f: &str| args.iter().find_map(|a| a.strip_prefix(f)?.strip_prefix('='));
        smooth_core::i18n::set_language(args.iter().find(|a| smooth_core::i18n::find(a).is_some()).map_or("en", |a| a.as_str()));
        let gfx = Gfx::new()?;
        gfx.shared.set_locale(smooth_core::i18n::tag());
        let scale: f32 = val("scale").and_then(|s| s.parse().ok()).unwrap_or(1.0);
        let kb: Option<f32> = val("kb").and_then(|s| s.parse().ok());
        let mut st = demo(!has("light"), val("wall"), val("accent").and_then(Color::parse));
        // Views made with a setting tried out: `accent=monet`, `date=yyyy-MM-dd`.
        if val("accent") == Some("monet") {
            st.cfg.look.accent = "monet".into();
            st.pal = Palette::new(st.pal.dark, st.monet, st.cfg.look.tint).with_families(st.monet_palette).with_wall_tint(st.monet, st.cfg.look.wall_tint);
        }
        if let Some(v) = val("walltint").and_then(|s| s.parse::<f32>().ok()) {
            st.cfg.look.wall_tint = v.clamp(0.0, 1.0);
            let accent = if st.cfg.look.accent == "monet" { st.monet } else { st.accent };
            let pal = Palette::new(st.pal.dark, accent, st.cfg.look.tint);
            st.pal = (if st.cfg.look.accent == "monet" { pal.with_families(st.monet_palette) } else { pal }).with_wall_tint(st.monet, st.cfg.look.wall_tint);
        }
        if let Some(v) = val("shadow").and_then(|s| s.parse::<f32>().ok()) {
            st.cfg.look.shadow = v.clamp(0.0, 1.0);
        }
        if val("opencode") == Some("stale") {
            if let Some(p) = st.accounts.iter_mut().find(|p| p.id.starts_with("opencode-go")) {
                p.seen -= 3600;
                st.found.opencode_stale.push(p.id.clone());
            }
        }
        if let Some(fmt) = val("date") {
            st.cfg.look.date_format = fmt.into();
            st.drafts.insert(Field::DateFormat, TextBox::new(fmt));
        }
        if has("floating") {
            st.cfg.bar.floating_panels = true;
            st.cfg.bar.floating_center = true;
        }
        if val("ai") == Some("trio") {
            st.cfg.ai.number = Number::Trio;
        }
        if let Some(d) = val("aidetail") {
            st.cfg.ai.detail = match d {
                "numbers" => Detail::Numbers,
                "names" => Detail::Names,
                _ => Detail::Rings,
            };
        }
        let name = args.first().map_or("bar", |s| s.as_str());
        if name == "layers" {
            let dir = std::path::PathBuf::from(args.get(1).map_or(".", |s| s.as_str()));
            let names: Vec<_> = args[2.min(args.len())..].iter().filter(|a| *a != "light" && smooth_core::i18n::find(a).is_none() && !a.contains('=')).collect();
            // Sharp enough to be seen from up close.
            crate::icons::SIZE.store(256, std::sync::atomic::Ordering::Relaxed);
            let picture = |f: &str| val(f).and_then(|p| os::image::load(p, 512).ok()).map(|p| Bitmap::new(p.w, p.h, p.bgra));
            let mut icons = std::collections::HashMap::from([("Notes".to_string(), picture("icon"))]);
            icons.insert(format!("{}{}", crate::icons::FACE, val("face").unwrap_or("")), picture("face"));
            let staged = || {
                let mut st = demo(!has("light"), None, val("accent").and_then(Color::parse));
                st.notes[0].face = val("face").map(|f| smooth_core::toast::Face { path: f.into(), round: true });
                if let Some(p) = val("cover").and_then(|p| os::image::load(p, 640).ok()) {
                    let tint = smooth_core::color::accent(&p.rgba());
                    st.cover = Some((Arc::new(p.clone()), Bitmap::new(p.w, p.h, p.bgra), tint));
                }
                st
            };
            return layers(&gfx, staged, icons, &dir, &names, scale);
        }
        let Some(list) = pick(&mut st, name) else {
            eprintln!("unknown view: {name}");
            std::process::exit(2);
        };
        crate::views::start::warm_sections(&st);
        let out = args.get(1).cloned().unwrap_or("out.png".into());
        // The first pass finds out which pictures are needed.
        for _ in 0..2 {
            gfx.shared.cut();
            let (w, h, px) = paint(&gfx, &st, &list, scale, kb)?;
            let wanted: Vec<String> = st.wanted.borrow_mut().drain().collect();
            for k in wanted {
                let i = crate::icons::load(&k, None).map(|p| Bitmap::new(p.w, p.h, p.bgra));
                st.icons.borrow_mut().insert(k, i);
            }
            os::image::save_png(std::path::Path::new(&out), &Pixels { w, h, bgra: px })?;
        }
        for s in gfx.shared.cut() {
            eprintln!("does not fit: {s}");
        }
        Ok(())
    }
}

fn pick(st: &mut State, name: &str) -> Option<Vec<What>> {
    if name.starts_with("search") {
        // Every Search view starts with the first row chosen, as it does after typing.
        st.selected = 0;
    }
    let page = |s: &str| Page::ALL.into_iter().find(|p| format!("{p:?}").to_lowercase() == s);
    let island = |s: &str| Island::ALL.iter().copied().find(|i| format!("{i:?}").to_lowercase() == s);
    Some(vec![match name {
        "bar" => return Some(vec![]),
        "bar-circular" => {
            st.cfg.look.control_center = smooth_core::config::ControlCenterStyle::Circular;
            return Some(vec![]);
        }
        "status-circular" => {
            st.cfg.look.control_center = smooth_core::config::ControlCenterStyle::Circular;
            What::Island(Island::Status)
        }
        "status-default" => What::Island(Island::Status),
        "home" => What::Home,
        "clock" | "calendar" => {
            // The date and time panel: clock on the left, month grid on the right, 10:53:20.
            let day = Date::new(2026, 12, 28);
            st.now = day.at(10 * 60 + 53) + 20;
            st.day = day;
            st.month = true;
            st.cfg.general.week_starts_monday = false;
            What::Calendar
        }
        "month" => {
            st.month = true;
            st.tab = Tab::Todo;
            What::Home
        }
        "notes" => {
            st.tab = Tab::Notes;
            What::Home
        }
        "start" => What::Start,
        "start-recent" => {
            // The second-level Recent page, with forty entries so its list scrolls.
            st.recent = (0..40)
                .map(|i| {
                    let name = format!("report-2026-{:02}.docx", i + 1);
                    let path = format!(r"C:\Users\me\Documents\reports\{name}");
                    (name, path)
                })
                .collect();
            st.start_page = StartPage::Recent;
            What::Start
        }
        "start-folder" | "start-folder-popup" | "start-folder-rename" => {
            use smooth_core::config::{StartPin, Tile, TileKind};
            let folder = Tile::folder(
                "Tools",
                vec![
                    Tile::plain(TileKind::App, "notepad", "", ""),
                    Tile::plain(TileKind::App, "calculator", "", ""),
                    Tile::plain(TileKind::App, "paint", "", ""),
                    Tile::plain(TileKind::App, "settings", "", ""),
                    Tile::plain(TileKind::App, "explorer", "", ""),
                    Tile::plain(TileKind::App, "terminal", "", ""),
                ],
            );
            st.cfg.bar.start_pins = Some(vec![StartPin::Tile(Tile::plain(TileKind::App, "notepad", "", "")), StartPin::Tile(folder), StartPin::Tile(Tile::plain(TileKind::App, "calculator", "", ""))]);
            if name == "start-folder-popup" {
                What::Menu(Menu::TileFolder(1))
            } else {
                if name == "start-folder-rename" {
                    st.tile_edit = Some(1);
                    st.drafts.insert(Field::TileName, TextBox::new("Work"));
                    st.field = Some(Field::TileName);
                }
                What::Start
            }
        }
        "start-nav" => {
            st.start_page = StartPage::Apps;
            st.start_nav = true;
            What::Start
        }
        "start-folders" => {
            // All apps with letter headings, folder cards and nested folders open, as Windows' Start menu arranges them.
            st.start_page = StartPage::Apps;
            for a in &mut st.apps {
                match a.name.as_str() {
                    "Notepad" | "Calculator" | "Paint" => a.folder = vec!["Accessories".into()],
                    "Settings" | "Explorer" => a.folder = vec!["System Tools".into()],
                    "Terminal" | "Notes" => a.folder = vec!["Developer".into(), "Tools".into()],
                    _ => {}
                }
            }
            st.start_open.extend(["Accessories".to_string(), "Developer".to_string()]);
            What::Start
        }
        "start-long" => {
            st.start_page = StartPage::Apps;
            for (a, extra) in st.apps.iter_mut().zip([" — Extra Long Application Name", " for Windows 11 Professional Edition", "SupercalifragilisticexpialidociousApplication"]) {
                a.name.push_str(extra);
            }
            What::Start
        }
        "tiles" => {
            use smooth_core::config::{StartPin, Tile, TileKind};
            st.cfg.bar.start_pins = Some(vec![
                StartPin::Tile(Tile { kind: TileKind::Site, target: "https://github.com".into(), alias: "gh".into(), name: "GitHub".into(), items: Vec::new() }),
                StartPin::Tile(Tile { kind: TileKind::App, target: "notepad".into(), alias: "np".into(), name: String::new(), items: Vec::new() }),
                StartPin::Tile(Tile { kind: TileKind::File, target: r"C:\Windows\win.ini".into(), alias: "ini".into(), name: "win.ini".into(), items: Vec::new() }),
                StartPin::Tile(Tile { kind: TileKind::Web, target: "https://www.rust-lang.org".into(), alias: "rs".into(), name: String::new(), items: Vec::new() }),
                StartPin::Tile(Tile { kind: TileKind::Site, target: "https://www.bilibili.com".into(), alias: "b站".into(), name: "Bilibili".into(), items: Vec::new() }),
            ]);
            st.tile_sel = Some(1);
            What::Start
        }
        "tiles-edit" => {
            use smooth_core::config::{StartPin, Tile, TileKind};
            st.cfg.bar.start_pins = Some(vec![StartPin::Tile(Tile { kind: TileKind::Site, target: "https://github.com".into(), alias: "gh".into(), name: "GitHub".into(), items: Vec::new() })]);
            st.tile_edit = Some(0);
            st.drafts.insert(Field::TileAlias, TextBox::new("gh"));
            st.field = Some(Field::TileAlias);
            What::Start
        }
        "search" => {
            st.drafts.insert(Field::Search, TextBox::new("no"));
            st.field = Some(Field::Search);
            st.results = crate::search::results(st, "no");
            What::Search
        }
        "search-empty" => {
            // The Search panel before anything is typed: the examples that lead into each mode.
            st.drafts.insert(Field::Search, TextBox::default());
            st.field = Some(Field::Search);
            What::Search
        }
        "search-tiles" => {
            // A tile alias, a site, a conversion and the web row in one list.
            use smooth_core::config::{StartPin, Tile, TileKind};
            st.cfg.bar.start_pins = Some(vec![StartPin::Tile(Tile { kind: TileKind::Site, target: "https://www.rust-lang.org".into(), alias: "rs".into(), name: "Rust".into(), items: Vec::new() })]);
            st.drafts.insert(Field::Search, TextBox::new("@rs"));
            st.field = Some(Field::Search);
            st.results = crate::search::results(st, "@rs");
            What::Search
        }
        "search-convert" => {
            st.drafts.insert(Field::Search, TextBox::new("10 km to mi"));
            st.field = Some(Field::Search);
            st.results = crate::search::results(st, "10 km to mi");
            What::Search
        }
        "search-sites" => {
            st.drafts.insert(Field::Search, TextBox::new("gh"));
            st.field = Some(Field::Search);
            st.results = crate::search::results(st, "gh");
            What::Search
        }
        "search-files" => {
            st.drafts.insert(Field::Search, TextBox::new("+report"));
            st.field = Some(Field::Search);
            st.results = vec![
                crate::search::file_hit(st, &os::files::Hit { name: "report-2026.docx".into(), path: r"C:\Users\me\Documents\report-2026.docx".into(), folder: false }),
                crate::search::file_hit(st, &os::files::Hit { name: "reports".into(), path: r"C:\Users\me\Documents\reports".into(), folder: true }),
            ];
            What::Search
        }
        "search-suggest" => {
            st.suggest = Some(("rust".into(), vec!["rust".into(), "rust book".into(), "rustdesk".into(), "rust game".into()]));
            st.drafts.insert(Field::Search, TextBox::new(":rust"));
            st.field = Some(Field::Search);
            st.results = crate::search::results(st, ":rust");
            What::Search
        }
        "search-shell" => {
            st.drafts.insert(Field::Search, TextBox::new("> Get-Date"));
            st.field = Some(Field::Search);
            st.results = crate::search::results(st, "> Get-Date");
            What::Search
        }
        "search-calc" => {
            st.drafts.insert(Field::Search, TextBox::new("=2+2*3"));
            st.field = Some(Field::Search);
            st.results = crate::search::results(st, "=2+2*3");
            What::Search
        }
        "search-plus" | "search-colon" | "search-gt" | "search-eq" => {
            // A bare sign, as the trigger tiles leave it: the mode is picked and the panel waits for what follows.
            let sign = match name {
                "search-plus" => "+",
                "search-colon" => ":",
                "search-gt" => ">",
                _ => "=",
            };
            st.drafts.insert(Field::Search, TextBox::new(sign));
            st.field = Some(Field::Search);
            st.results = crate::search::results(st, sign);
            What::Search
        }
        "search-pills" => {
            // The arrows inside the drawer: the first row that has actions is chosen and its first pill is focused.
            copy(st);
            st.drafts.insert(Field::Search, TextBox::new("picture"));
            st.field = Some(Field::Search);
            st.results = crate::search::results(st, "picture");
            if let Some(i) = st.results.iter().position(|h| !h.more.is_empty()) {
                st.selected = i;
                st.hit_action = Some(0);
            }
            What::Search
        }
        "search-picture" => {
            // A copied picture: the chosen row's drawer shows the thumbnail and the pills.
            copy(st);
            st.drafts.insert(Field::Search, TextBox::new("picture"));
            st.field = Some(Field::Search);
            st.results = crate::search::results(st, "picture");
            What::Search
        }
        "search-todos" | "search-notes" | "search-stash" | "search-controls" => {
            // The kept things and the switches, found by the same box.
            let q = match name {
                "search-todos" => "invoice",
                "search-notes" => "design review",
                "search-stash" => "north",
                _ => "wifi",
            };
            if name == "search-controls" {
                st.net.wifi = Some(true);
                st.net.name = "Home-5G".into();
                st.net.bluetooth = Some(false);
            }
            st.drafts.insert(Field::Search, TextBox::new(q));
            st.field = Some(Field::Search);
            st.results = crate::search::results(st, q);
            st.selected = 0;
            What::Search
        }
        "menu-tile" => {
            use smooth_core::config::{StartPin, Tile, TileKind};
            st.cfg.bar.start_pins = Some(vec![StartPin::Tile(Tile { kind: TileKind::Site, target: "https://github.com".into(), alias: "gh".into(), name: "GitHub".into(), items: Vec::new() })]);
            What::Menu(Menu::Tile(0))
        }
        "plugin-single" | "plugin-loading" | "plugin-failed" => {
            // The one panel every plug-in module draws in; no module ships with the fork, this is made up.
            use smooth_core::plug::{Item, Panel, Status, Tone};
            let base = |status: Status| Panel { module: "demo".into(), title: "Hot lists".into(), tone: Tone::Warm, status, chips: vec![], items: vec![], note: "Enter opens".into() };
            st.module = Some(match name {
                "plugin-loading" => Panel { status: Status::Loading, ..base(Status::Idle) },
                "plugin-failed" => Panel { status: Status::Failed(tr("Could not connect").into()), ..base(Status::Idle) },
                _ => Panel {
                    items: vec![Item {
                        title: "Something everybody is reading right now".into(),
                        sub: "12.3万".into(),
                        badge: String::new(),
                        open: "https://example.com/1".into(),
                        copy: String::new(),
                    }],
                    ..base(Status::Ready)
                },
            });
            st.drafts.insert(Field::Module, TextBox::default());
            st.field = Some(Field::Module);
            What::Plugin
        }
        "plugin-chips" => {
            // How a module with chips and rows looks.
            use smooth_core::plug::{Chip, Item, Panel, Status, Tone};
            st.module = Some(Panel {
                module: "demo".into(),
                title: "Hot lists · Weibo".into(),
                tone: Tone::Cool,
                status: Status::Ready,
                chips: vec![
                    Chip { id: "weibo".into(), label: "Weibo".into(), active: true },
                    Chip { id: "zhihu".into(), label: "Zhihu".into(), active: false },
                    Chip { id: "bilibili".into(), label: "Bilibili".into(), active: false },
                    Chip { id: "douyin".into(), label: "Douyin".into(), active: false },
                ],
                items: (1..=6)
                    .map(|i| Item {
                        title: format!("Something everybody is reading right now, number {i}"),
                        sub: "12.3万".into(),
                        badge: i.to_string(),
                        open: format!("https://example.com/{i}"),
                        copy: String::new(),
                    })
                    .collect(),
                note: String::new(),
            });
            st.drafts.insert(Field::Module, TextBox::new("微博"));
            st.field = Some(Field::Module);
            st.module_sel = 1;
            What::Plugin
        }
        "shell" | "shell-running" | "shell-failed" => {
            let cmd = "Get-ChildItem -Name".to_string();
            let state = match name {
                "shell-running" => ShellState::Running,
                "shell-failed" => ShellState::Failed("The command took too long and was stopped".into()),
                _ => ShellState::Done("Desktop\nDocuments\nDownloads\nMusic\nPictures\nVideos\nwin.ini".into()),
            };
            st.shell = Some(ShellOut { cmd, token: 1, state });
            What::Shell
        }
        "code" => What::Code,
        "update" | "updating" | "updated" | "stuck" => {
            st.update = new_version(name != "updated");
            match name {
                "updating" => st.update.stage = Stage::Fetching(0.46),
                "stuck" => st.update.stage = Stage::Failed(tr("What arrived is not what was published").into()),
                _ => {}
            }
            What::Update
        }
        "clips" | "clips-pictures" | "clips-search" | "clips-empty" | "shot" | "pill-shot" => {
            copy(st);
            if name.ends_with("pictures") {
                st.sort = Sort::Pictures;
            }
            if name.ends_with("search") {
                st.drafts.insert(Field::Clips, TextBox::new("the"));
            }
            if name.ends_with("empty") {
                st.stash = Default::default();
            }
            st.field = Some(Field::Clips);
            st.clips = st.stash.find(st.draft(Field::Clips), st.sort);
            st.selected = st.newest();
            match name {
                "shot" => What::Shot,
                "pill-shot" => {
                    (st.track, st.code) = (None, None);
                    What::Island(Island::Pill)
                }
                _ => What::Clips,
            }
        }
        "about" => {
            st.update = new_version(true);
            What::Settings(Page::About)
        }
        "newer" => {
            st.update = new_version(true);
            What::Home
        }
        "switcher" => What::Switcher,
        "windows" => What::Windows("Notes".into()),
        "media-preview" | "media-paused" => {
            let id = "MSEdge";
            st.players.push(os::media::Player { key: 1, app: id.into(), playing: name == "media-preview", can_play_pause: true, can_prev: true, can_next: true });
            st.owner.insert(401, id.into());
            st.wins.push(os::wins::Win { hwnd: 401, title: "Northern Lights – The Quiet Hours".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: true, monitor: 1 });
            What::Windows(id.into())
        }
        "carried" => What::Carried(61),
        "quick" => What::Quick(Quick::Main),
        "quick-input" => What::Quick(Quick::Input),
        "quick-color" => What::Quick(Quick::Color),
        "tray-quick" | "tray-pins" | "tray-bar" | "background" | "background-empty" => {
            for (id, label) in [
                ("Microsoft.Windows.Explorer", "Explorer"),
                (r"C:\Windows\System32\notepad.exe", "Notepad"),
                (r"C:\Windows\System32\Taskmgr.exe", "Task Manager"),
                ("MSEdge", "Microsoft Edge"),
                (r"C:\Windows\System32\SnippingTool.exe", "Snipping Tool"),
                (r"C:\Windows\System32\mstsc.exe", "Remote Desktop"),
            ] {
                let Some(p) = crate::icons::load(id, None) else { continue };
                let i = st.tray.len();
                st.icons.borrow_mut().insert(format!("tray:{i}"), Some(Bitmap::new(p.w, p.h, p.bgra.clone())));
                let mut icon = os::tray::Icon::default();
                icon.tip = label.into();
                icon.pin_key = id.into();
                icon.image = Some(Arc::new(p));
                st.tray.push(icon);
                if matches!(i, 0 | 2 | 3) {
                    st.cfg.bar.toggle_tray_pin(id);
                }
            }
            match name {
                "tray-bar" => {
                    st.cfg.bar.order.retain(|i| !matches!(i, Island::Wallpaper | Island::Github | Island::Ai));
                    st.tasks.retain(|t| matches!(t.id.as_str(), "Microsoft.Windows.Explorer" | "MSEdge" | "Notes"));
                    st.code = None;
                    return Some(vec![]);
                }
                "tray-quick" => What::Quick(Quick::Main),
                "background" => What::Background,
                "tray-pins" => {
                    st.tray_pins_open = true;
                    What::Background
                }
                "background-empty" => {
                    st.tray.clear();
                    What::Background
                }
                _ => What::Background,
            }
        }
        "wifi" | "wifi-refreshing" => {
            st.net.scanning = name == "wifi-refreshing";
            What::Quick(Quick::Wifi)
        }
        "bluetooth" => What::Quick(Quick::Bluetooth),
        "mixer" | "mixer-empty" => {
            st.mixer = true;
            if name == "mixer-empty" {
                st.sound.sessions.clear();
            }
            What::Quick(Quick::Main)
        }
        "sound" => What::Quick(Quick::Sound),
        "power" => What::Quick(Quick::Power),
        "weather" => What::Weather,
        "menu" => What::Menu(Menu::App("Notes".into())),
        "menu-start" => What::Menu(Menu::StartApp("Notes".into())),
        "menu-language" => What::Menu(Menu::Language),
        "menu-uninstall" => What::Menu(Menu::Uninstall("Notes".into())),
        "tip" => What::Tip("Visual Studio Code".into()),
        "welcome0" => What::Welcome(0),
        "welcome1" => What::Welcome(1),
        "welcome2" => What::Welcome(2),
        _ => match name.split_once('-') {
            Some(("settings", p)) => What::Settings(page(p)?),
            Some(("widget", i)) => What::Widget(island(i)?),
            Some(("pill", mode)) => {
                if mode != "music" {
                    st.track = None;
                }
                let soon = Instant::now() + Duration::from_secs(60);
                match mode {
                    "toast" => st.toast = st.notes.first().map(|n| Toast { note: n.clone(), until: soon, to: To::Sender }),
                    "agent" => st.agents = Some(vec![agent("Dark theme for the settings", Phase::Question)]),
                    "agents" => st.agents = Some(vec![agent("Dark theme for the settings", Phase::Working), agent("Release notes", Phase::Working)]),
                    "code" => {}
                    "volume" => st.volume_until = Some(soon),
                    "timer" => st.timer = Some(Timer { total: 1500, ends: Instant::now() + Duration::from_secs(1112), paused: None, focus: true }),
                    _ => {}
                }
                st.cfg.alerts.agents = Agents::All;
                if mode != "code" {
                    st.code = None;
                }
                if mode == "next" {
                    st.events[0].start = st.now + 720;
                }
                What::Island(Island::Pill)
            }
            _ => return None,
        },
    }])
}

/// Somebody has been copying for a while; the pictures are the ones Windows comes with.
fn copy(st: &mut State) {
    let utc = os::util::now();
    let mut put = |k, ago, p| {
        st.stash.push(k, utc - ago, p);
    };
    let mut at = 86400 * 3;
    for (i, name) in [
        "Screen\\img105",
        "Wallpaper\\ThemeB\\img25",
        "Wallpaper\\ThemeC\\img30",
        "Screen\\img104",
        "Wallpaper\\ThemeD\\img33",
        "Wallpaper\\ThemeA\\img21",
        "Wallpaper\\Windows\\img19",
        "Screen\\img101",
    ]
    .into_iter()
    .enumerate()
    {
        let path = format!("C:\\Windows\\Web\\{name}.jpg");
        if let Ok(Pixels { w, h, .. }) = os::image::load(&path, 4096) {
            let bytes = std::fs::metadata(&path).map_or(0, |m| m.len());
            put(StashKind::Image(path), at, Some(Picture { w, h, bytes, shot: i % 2 == 1 }));
            at /= 3;
        }
    }
    put(StashKind::Text("#2f7cf6".into()), 400, None);
    put(
        StashKind::Text("The harbour office opens at eight. Bring the blue folder and both sets of keys, and ask for the tide table at the desk.\n\nThe boat leaves from the second pier.".into()),
        200,
        None,
    );
    put(StashKind::Files(vec![r"C:\Windows\notepad.exe".into(), r"C:\Windows\win.ini".into()]), 120, None);
    put(StashKind::Text("https://www.rust-lang.org/learn".into()), 50, None);
    if let Some(i) = st.stash.items.iter().find(|i| i.shot()) {
        st.shot = Some(Shot { id: i.id, until: Instant::now() + Duration::from_secs(60), away: false });
    }
}

/// The parts of views, each in a file of its own and without the glass, for putting them together elsewhere.
/// `layers.json` says where everything goes. A view can have a value: `pill-volume:0.4`, `search:timer 10`.
fn layers(gfx: &Rc<Gfx>, demo: impl Fn() -> State, mut icons: std::collections::HashMap<String, Option<Rc<Bitmap>>>, dir: &std::path::Path, names: &[&String], scale: f32) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    let sh = &gfx.shared;
    let four = |r: Rect| serde_json::json!([r.x, r.y, r.w, r.h]);
    let hex = |c: Color| serde_json::json!([c.r, c.g, c.b, c.a]);
    let mut all = serde_json::Map::new();
    for (n, full) in names.iter().enumerate() {
        let (name, value) = full.split_once(':').unwrap_or((full, ""));
        let mut st = demo();
        let Some(list) = pick(&mut st, name) else {
            eprintln!("unknown view: {name}");
            continue;
        };
        crate::views::start::warm_sections(&st);
        let number = value.parse::<f32>().ok();
        match (name, number) {
            ("pill-volume", Some(v)) => st.sound.volume = v,
            ("pill-timer", Some(v)) => st.timer = Some(Timer { total: 600, ends: Instant::now(), paused: None, focus: false }).map(|t| Timer { ends: t.ends + Duration::from_secs_f32(v), ..t }),
            ("switcher", Some(v)) => {
                st.selected = v as usize;
                st.switch.truncate(6);
            }
            ("search", _) if !value.is_empty() => {
                st.drafts.insert(Field::Search, TextBox::new(value));
                st.results = crate::search::results(&st, value);
                st.selected = 0;
            }
            _ => {}
        }
        let mut ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0, keyboard: None };
        let whole = list.is_empty();
        let parts: Vec<(What, Rect)> = if whole {
            layout::islands(&st, sh, &mut ctx, None).into_iter().map(|(i, r)| (What::Island(i), r)).collect()
        } else {
            let s = views::size(&st, sh, ctx, &list[0]);
            vec![(list[0].clone(), rect(0.0, 0.0, s.0, s.1))]
        };
        for (what, r) in parts {
            let key = match &what {
                What::Island(i) if whole => format!("{full}/{}", format!("{i:?}").to_lowercase()),
                _ => full.to_string(),
            };
            let file = |k: &str| format!("{n}{}{k}.png", if whole { key.rsplit('/').next().unwrap_or("") } else { "" });
            let mut out = Out::default();
            // Twice: the first time finds out which pictures are needed.
            for _ in 0..2 {
                st.icons.borrow_mut().extend(icons.clone());
                let (w, h) = ((r.w * scale).ceil() as u32, (r.h * scale).ceil() as u32);
                let bgra = gfx.offscreen(w, h, scale, |p| {
                    p.inner(rect(0.0, 0.0, r.w, r.h), |p| {
                        let mut ui = Ui::new(p, &st, ctx);
                        views::draw(&mut ui, &what);
                        out = ui.out;
                    });
                    if let Some((a, h)) = out.body {
                        p.clip(a);
                        p.inner(rect(a.x, a.y, a.w, h), |p| views::body(&mut Ui::new(p, &st, ctx), &what));
                        p.unclip();
                    }
                })?;
                os::image::save_png(&dir.join(file("")), &Pixels { w, h, bgra })?;
                for k in st.wanted.borrow_mut().drain() {
                    icons.entry(k.clone()).or_insert_with(|| crate::icons::load(&k, None).map(|p| Bitmap::new(p.w, p.h, p.bgra)));
                }
            }
            let mut sprites = vec![];
            for (i, s) in out.sprites.iter().enumerate() {
                let (w, h) = ((s.r.w * scale * 1.5).ceil() as u32, (s.r.h * scale * 1.5).ceil() as u32);
                let bgra = gfx.offscreen(w, h, scale * 1.5, |p| draw_sprite(p, &st.pal, &s.draw, p.area()))?;
                let name = file(&format!("-{i}"));
                os::image::save_png(&dir.join(&name), &Pixels { w, h, bgra })?;
                sprites.push(serde_json::json!({ "key": s.key, "at": four(s.r), "file": name }));
            }
            let view = serde_json::json!({
                "file": file(""), "at": four(r), "radius": views::radius(&what, r.h), "sprites": sprites,
                "ring": out.ring.map(|(r, q)| serde_json::json!([r.x, r.y, r.w, r.h, q])),
                "wave": out.wave.map(|(r, c)| serde_json::json!({ "at": four(r), "colour": hex(c) })),
                "caret": out.caret.map(four),
                "windows": out.thumbs.iter().map(|(h, r)| serde_json::json!({ "id": h, "at": four(*r) })).collect::<Vec<_>>(),
                "spots": out.spots.iter().map(|s| serde_json::json!({ "name": s.label, "at": four(s.r) })).collect::<Vec<_>>(),
            });
            all.insert(key, view);
        }
        let p = &st.pal;
        all.insert("palette".into(), serde_json::json!({ "accent": hex(p.accent), "text": hex(p.text), "dim": hex(p.dim), "rim": hex(p.rim), "top": hex(p.tint.0), "bottom": hex(p.tint.1) }));
    }
    let _ = std::fs::write(dir.join("layers.json"), serde_json::Value::Object(all).to_string());
    Ok(())
}

fn new_version(newer: bool) -> Update {
    let own = Version::own();
    let item = |t: &str| Note::Item(t.into());
    let notes = vec![
        Note::Head("New".into()),
        item("Velour updates itself: the pill tells when there is a new version, one click brings it."),
        item("Windows can be moved to another screen by dragging their preview."),
        Note::Head("Better".into()),
        item("Alt+Tab lays windows out wider than tall."),
        item("Notifications show the picture of whoever wrote."),
    ];
    let version = if newer { Version::new(own.major, own.minor + 1, 0) } else { own };
    let release = Release { version, notes, url: String::new(), api: String::new(), size: 1, sum: String::new(), page: String::new() };
    Update { release: Some(release), stage: Stage::Rest, looked: Some(Date::new(2026, 5, 14).at(16 * 60)) }
}

fn agent(title: &str, phase: Phase) -> Agent {
    Agent { id: title.into(), title: title.into(), project: "Notes".into(), run: String::new(), phase, source: Default::default() }
}

fn glass(p: &mut Painter, st: &State, r: Rect, radius: f32) {
    let shadow = st.cfg.look.shadow.clamp(0.0, 1.0);
    for i in (1..=14).rev() {
        let g = i as f32 * 1.6;
        p.fill(rect(r.x - g, r.y - g + 5.0, r.w + 2.0 * g, r.h + 2.0 * g), radius + g, Color::BLACK.alpha((if st.pal.dark { 0.018 } else { 0.007 }) * shadow));
    }
    p.fill_gradient(r, radius, &[(0.0, st.pal.tint.0), (1.0, st.pal.tint.1)], false);
    p.stroke(r, radius, 1.0, st.pal.rim);
}

/// One view the way the compositor would show it.
pub fn view(p: &mut Painter, st: &State, ctx: Ctx, w: &What, r: Rect) -> Out {
    let mut out = Out::default();
    if st.start_nav && matches!(w, What::Start) {
        // In motion the page underneath has faded and shrunk away, leaving only the floating marks.
        p.inner(r, |p| {
            let mut a = p.area().inset(18.0, 18.0);
            a.cut_top(48.0 + 10.0 + 34.0 + 12.0);
            a.cut_bottom(40.0);
            a.cut_bottom(10.0);
            let items = crate::views::start::nav_items(st, a);
            let ui = Ui::new(p, st, ctx);
            crate::views::start::paint_nav(&ui, &items);
        });
        return out;
    }
    p.inner(r, |p| {
        let mut ui = Ui::new(p, st, ctx);
        views::draw(&mut ui, w);
        out = ui.out;
        if let Some((r, q)) = out.ring {
            p.stroke(r, q, 2.0, st.pal.accent);
        }
        for s in &out.sprites {
            draw_sprite(p, &st.pal, &s.draw, s.r);
        }
        if let Some((r, c)) = out.wave {
            for i in 0..5 {
                let h = r.h * [0.45, 0.8, 1.0, 0.6, 0.3][i];
                p.fill(rect(r.x + i as f32 * 5.6, r.cy() - h / 2.0, 3.4, h), 1.7, c);
            }
        }
        if let Some((r, t, s)) = &out.marquee {
            p.text(t, *r, *s);
        }
        if let Some(r) = out.caret {
            p.fill(r, 0.8, st.pal.accent);
        }
        for (_, r) in &out.thumbs {
            p.fill_gradient(*r, 9.0, &[(0.0, rgb(0x2b3350)), (1.0, rgb(0x10131f))], false);
        }
        if let Some((r, h)) = out.body {
            p.clip(r);
            p.inner(rect(r.x, r.y, r.w, h), |p| {
                let mut ui = Ui::new(p, st, ctx);
                views::body(&mut ui, w);
                let o = ui.out;
                if let Some((r, q)) = o.ring {
                    p.stroke(r, q, 2.0, st.pal.accent);
                }
                if let Some(c) = o.caret {
                    p.fill(c, 0.8, st.pal.accent);
                }
            });
            p.unclip();
        }
    });
    out
}
fn paint(gfx: &Rc<Gfx>, st: &State, list: &[What], scale: f32, kb: Option<f32>) -> Result<(u32, u32, Vec<u8>)> {
    let sh = &gfx.shared;
    let mut ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0, keyboard: None };
    if let Some(top) = kb {
        ctx.keyboard = Some(rect(0.0, top, ctx.w, ctx.h - top));
    }
    let (w, h) = match list.first() {
        None => (1920.0, 130.0),
        Some(x) => {
            let s = views::size(st, sh, ctx, x);
            (s.0 + 80.0, s.1 + 80.0)
        }
    };
    let (pw, ph) = ((w * scale) as u32, (h * scale) as u32);
    let px = gfx.offscreen(pw, ph, scale, |p| {
        match &st.wallpaper {
            Some(b) => p.image(b, p.area(), 0.0, 1.0),
            None => p.fill_gradient(p.area(), 0.0, &[(0.0, rgb(0x3a4a7a)), (1.0, rgb(0xb0688c))], true),
        }
        match list.first() {
            None => {
                let all = layout::islands(st, sh, &mut ctx, None);
                for (i, r) in all {
                    let r = r.offset(0.0, h - ctx.h);
                    let what = What::Island(i);
                    glass(p, st, r, views::radius(&what, r.h));
                    view(p, st, ctx, &what, r);
                }
            }
            Some(x) => {
                let r = rect(40.0, 40.0, w - 80.0, h - 80.0);
                glass(p, st, r, views::radius(x, r.h));
                view(p, st, ctx, x, r);
            }
        }
    })?;
    Ok((pw, ph, px))
}

/// A made-up day, so that every view has something to show.
fn demo(dark: bool, wall: Option<&str>, accent: Option<Color>) -> State {
    let mut cfg = Config::default();
    cfg.general.name = "Ada".into();
    cfg.bar.order = vec![
        Island::Wallpaper,
        Island::Github,
        Island::Cpu,
        Island::Memory,
        Island::Weather,
        Island::Status,
        Island::Background,
        Island::Pill,
        Island::Search,
        Island::Start,
        Island::Apps,
        Island::Ai,
        Island::Disk,
        Island::ShowDesktop,
        Island::TouchKeyboard,
        Island::Input,
    ];
    cfg.weather.town = Some(Town { name: "Kraków".into(), region: "Małopolskie, Polska".into(), lat: 50.0, lon: 20.0 });
    cfg.feeds.github = "ada".into();
    cfg.bar.hidden_apps = vec!["Hidden".into()];
    let mut st = State::new(cfg, os::util::SystemLook { dark, transparency: true, animations: true, h24: true, language: "en", accent: None });
    let day = Date::new(2026, 5, 14);
    (st.now, st.day) = (day.at(16 * 60 + 29), day);
    st.user = "Ada Nowak".into();
    let picture = match wall {
        Some(f) => os::image::load(f, if accent.is_some() { 4096 } else { 480 }).ok(),
        None => None,
    };
    if let (None, Some(a)) = (&picture, accent) {
        st.accent = a;
        st.cfg.bar.order.retain(|i| *i != Island::Wallpaper);
    }
    if let Some(mut p) = picture {
        let pixels = p.rgba();
        if let Some(m) = smooth_core::color::monet(&pixels) {
            st.monet = m.accent;
            st.monet_palette = m.palette;
        }
        match accent {
            Some(a) => {
                st.accent = a;
                st.cfg.bar.order.retain(|i| *i != Island::Wallpaper);
            }
            None => {
                st.accent = smooth_core::color::accent(&pixels).unwrap_or(st.accent);
                p.blur(9);
            }
        }
        st.wallpaper = Some(Bitmap::new(p.w, p.h, p.bgra));
    }
    let accent = if st.cfg.look.accent == "monet" { st.monet } else { st.accent };
    let pal = Palette::new(dark, accent, st.cfg.look.tint);
    st.pal = (if st.cfg.look.accent == "monet" { pal.with_families(st.monet_palette) } else { pal }).with_wall_tint(st.monet, st.cfg.look.wall_tint);
    let app = |id: &str, name: &str, t: &str| os::apps::App { id: id.into(), name: name.into(), target: t.into(), ..Default::default() };
    st.apps = vec![
        app("Microsoft.Windows.Explorer", "Explorer", ""),
        app("Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Notepad", ""),
        app("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", "Calculator", ""),
        app("Microsoft.Paint_8wekyb3d8bbwe!App", "Paint", ""),
        app("Microsoft.WindowsTerminal_8wekyb3d8bbwe!App", "Terminal", ""),
        app("MSEdge", "Microsoft Edge", ""),
        app("Notes", "Notes", ""),
        app("windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel", "Settings", ""),
    ];
    let notes = &mut st.apps[6];
    (notes.target, notes.remove) = (r"C:\Program Files\Notes\notes.exe".into(), Remove::Entry(Entry { name: "Notes".into(), ..Default::default() }));
    let ids: Vec<String> = st.apps.iter().map(|a| a.id.clone()).collect();
    st.taskbar_pins = ids[..5].to_vec();
    st.tasks = ids
        .iter()
        .enumerate()
        .map(|(i, id)| Task { id: id.clone(), windows: if i % 2 == 0 { (0..1 + i as isize / 3).map(|k| (i * 10) as isize + k + 1).collect() } else { vec![] }, pinned: i < 5 })
        .collect();
    for t in &st.tasks {
        for w in &t.windows {
            st.owner.insert(*w, t.id.clone());
            let title = match w {
                1 => "Pictures",
                21 => "Calculator",
                41 => "cargo build",
                42 => "~/projects",
                61 => "Packing list",
                62 => "Recipes",
                _ => "Ideas for the garden",
            };
            st.wins.push(os::wins::Win { hwnd: *w, title: title.into(), aumid: t.id.clone(), exe: String::new(), pid: 1, minimized: w % 4 == 3, monitor: 1 });
        }
    }
    st.active = 21;
    st.attention.insert(61);
    st.switch = st.wins.iter().map(|w| w.hwnd).collect();
    st.selected = 1;
    let mut cover = vec![];
    for y in 0..96u32 {
        for x in 0..96u32 {
            let d = ((x as f32 - 60.0).hypot(y as f32 - 38.0) / 26.0).min(1.0);
            cover.extend_from_slice(&[(150.0 - 70.0 * d) as u8, (120.0 + 60.0 * (1.0 - d)) as u8, (240.0 - 60.0 * d - y as f32 * 0.6) as u8, 255]);
        }
    }
    let cover = Arc::new(Pixels { w: 96, h: 96, bgra: cover });
    let tint = smooth_core::color::accent(&cover.rgba());
    st.cover = Some((cover.clone(), Bitmap::new(96, 96, cover.bgra.clone()), tint));
    st.track = Some(os::media::Track {
        app: "MSEdge".into(),
        title: "Northern Lights".into(),
        artist: "The Quiet Hours".into(),
        cover: Some(cover),
        playing: true,
        position: 83.0,
        duration: 214.0,
        at: Instant::now(),
        can_next: true,
        can_prev: true,
        can_seek: true,
        sources: 2,
    });
    let dev = |id: &str, name: &str, h| os::audio::Device { id: id.into(), name: name.into(), headphones: h };
    let ses = |exe: &str, volume, muted| os::audio::Session { exe: exe.into(), volume, muted, playing: true };
    st.sound = os::audio::Sound {
        volume: 0.62,
        muted: false,
        device: "a".into(),
        devices: vec![dev("a", "Headphones", true), dev("b", "Desk speakers", false)],
        sessions: vec![ses(r"C:\Windows\explorer.exe", 0.8, false), ses(r"C:\Windows\notepad.exe", 0.4, true), ses("", 0.5, false)],
    };
    let wifi = |s: &str, signal, secure, known, connected| os::net::Wifi { ssid: s.into(), signal, secure, known, connected, profile: String::new() };
    let bt = |n: &str, connected, battery| os::net::Bluetooth { name: n.into(), connected, battery };
    st.net = os::net::Net {
        online: true,
        name: "Lighthouse".into(),
        wireless: true,
        bars: 3,
        wifi: Some(true),
        scanning: false,
        bluetooth: Some(true),
        networks: vec![wifi("Lighthouse", 90, true, true, true), wifi("Harbour Guest", 70, false, false, false), wifi("Library", 40, true, false, false)],
        blocked: false,
        failed: Some("Harbour Guest".into()),
        devices: vec![bt("Headphones", true, Some(80)), bt("Keyboard", false, None)],
    };
    st.wifi_ask = Some("Library".into());
    st.battery = Some(os::power::Battery { percent: 78, charging: false, plugged: false, saver: false, minutes: Some(312) });
    st.screens = vec![os::power::Screen { monitor: 1, level: 0.7 }];
    st.mode = Some(os::power::Mode::Balanced);
    st.plans = vec![os::power::Plan { id: 1, name: "Balanced".into(), active: true }, os::power::Plan { id: 2, name: "High performance".into(), active: false }];
    const GB: u64 = 1 << 30;
    let disk = |letter, label: &str, free, total, busy| os::stats::Disk { letter, label: label.into(), free: free * GB, total: total * GB, busy };
    st.stats =
        os::stats::Stats { cpu: 0.41, gpu: 0.27, mem_used: 27 * GB, mem_total: 32 * GB, disks: vec![disk('C', "", 296, 953, 0.23), disk('D', "Games", 120, 1862, 0.04)], down: 1.4e6, up: 9.2e4 };
    st.cpu = (0..60).map(|i| 0.25 + 0.2 * (i as f32 * 0.35).sin().abs() + if i % 13 == 0 { 0.25 } else { 0.0 }).collect();
    st.traffic = (0..60).map(|i| (6e5 + 5e5 * (i as f32 * 0.3).sin(), 1e5 + 8e4 * (i as f32 * 0.5).cos())).collect();
    st.top = [("explorer", 0.12, 900), ("notepad", 0.06, 420), ("regedit", 0.02, 300), ("write", 0.01, 210), ("hh", 0.01, 120), ("splwow64", 0.0, 80)]
        .iter()
        .map(|p| os::stats::Process { exe: format!(r"C:\Windows\{}.exe", p.0), cpu: p.1, memory: p.2 << 20 })
        .collect();
    let utc = os::util::now();
    let note = |id, app: &str, aumid: &str, title: &str, body: &str, ago| os::notify::Note {
        id,
        app: app.into(),
        aumid: aumid.into(),
        title: title.into(),
        body: body.into(),
        at: utc - ago,
        face: None,
        link: None,
    };
    st.notes = vec![
        note(1, "Mail", "MSEdge", "Olek Kowal", "Are we still on for tomorrow? I can bring the prints.", 240),
        note(2, "Calendar", "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Design review", "Starts in 15 minutes in the small room", 3000),
    ];
    st.code = Some(Code { digits: "482913".into(), from: "Messages".into(), copied: false, until: Instant::now() + Duration::from_secs(60) });
    for (t, k) in [
        (500, StashKind::Text("https://www.rust-lang.org/learn".into())),
        (90, StashKind::Files(vec![r"C:\Windows\notepad.exe".into(), "b".into()])),
        (40, StashKind::Text("Meet at the north entrance, 13:00".into())),
        (5, StashKind::Code { code: "482913".into(), from: "Messages".into() }),
    ] {
        st.stash.push(k, utc - t, None);
    }
    st.stash.items[1].pinned = true;
    st.todos = [("Send the invoice", false), ("Water the plants", false), ("Book train tickets", true)].iter().map(|t| Todo { text: t.0.into(), done: t.1, day }).collect();
    // Quick settings made up states: hotspot and HDR offered and off, two input layouts with a Chinese IME active.
    st.hotspot = os::hotspot::Status::Off;
    st.hdr = os::display::Hdr::Off;
    st.input = os::ime::Input {
        layouts: vec![os::ime::Layout { hkl: 0x0409_0409, name: "English (United States)".into() }, os::ime::Layout { hkl: 0x0804_0804, name: "中文(简体) - 美式键盘".into() }],
        active: 0x0804_0804,
        has_ime: true,
        native: true,
        full_shape: false,
        symbol: true,
    };
    // Colour profile page made up state: an HDR display with the current HDR profile and a mix of installed ones.
    st.profiles = os::profile::Profiles {
        display: "LQ144P1JX01".into(),
        advanced: true,
        current: "SurfaceHDR.icm".into(),
        other: "SurfacesRGB.icm".into(),
        profiles: vec!["SurfaceHDR.icm".into(), "sRGB Color Space Profile.icm".into(), "SurfacesRGB.icm".into(), "SurfaceVivid.icm".into(), "HDR 校准配置文件 2025-8-3 125344.icc".into()],
    };
    let ev = |t: &str, place: &str, d: i64, m: i64, len: i64| Event { title: t.into(), place: place.into(), start: day.add(d).at(m), end: day.add(d).at(m + len), all_day: false };
    st.events = vec![ev("Design review", "Small room", 0, 990, 45), ev("Dinner with Ola", "", 0, 1140, 90), ev("Dentist", "", 2, 600, 30), ev("Release day", "", 4, 540, 60)];
    st.own = vec![OwnEvent { title: "Call the bank".into(), start: day.at(17 * 60 + 30) }];
    st.weather = Some(Weather {
        temp: 17.0,
        feels: 15.4,
        wind: 14.0,
        humidity: 62.0,
        sky: Sky::Partly,
        day: true,
        hours: (0..24).map(|i| (((16 + i) % 24) as u8, 17.0 - i as f32 * 0.4, if i % 5 == 3 { Sky::Rain } else { Sky::Partly }, i as f32 * 7.0 % 60.0)).collect(),
        days: (0..7).map(|i| (day.add(i), 6.0 + i as f32, 15.0 + (i % 3) as f32 * 2.0, [Sky::Partly, Sky::Rain, Sky::Clear][i as usize % 3])).collect(),
    });
    let win = |label: &str, used, left, length| Window { label: label.into(), used, resets_at: utc + left, length };
    let plan = |id: &str, name: &str, maker: &str, windows, ago| Plan { id: id.into(), name: name.into(), maker: maker.into(), windows, seen: utc - ago, spare: 0 };
    st.accounts = vec![
        plan("claude", "Claude", "Claude", vec![win("", 58.0, 7200, 18000), win("", 34.0, 4 * 86400, 7 * 86400)], 0),
        plan("codex", "Codex", "Codex", vec![win("", 81.0, 9000, 18000), win("", 61.0, 2 * 86400, 7 * 86400)], 4000),
        plan("opencode-go", "OpenCode Go", "OpenCode", vec![win("", 19.0, 7200, 18000), win("", 43.0, 2 * 86400, 7 * 86400), win("", 4.0, 20 * 86400, 30 * 86400)], 0),
    ];
    st.found = crate::jobs::Found { t3: Some(2), claude: true, opencode_go: true, ..Default::default() };
    st.github = (0..200).map(|i| (day.add(i - 199), [0, 2, 1, 3, 4, 0, 1][(i * i) as usize % 7], (i * i) as u32 % 7 * 2)).map(|(d, l, n)| (d, l, if l == 0 { 0 } else { n.max(1) })).collect();
    for d in 0..7 {
        for (i, a) in ids.iter().enumerate().take(5) {
            st.screen.add(day.add(-d), a, 900 * (5 - i as i64) + d * 700);
        }
    }
    st.recent = vec![("notepad.exe".into(), r"C:\Windows\notepad.exe".into()), ("win.ini".into(), r"C:\Windows\win.ini".into())];
    let recent_item = |title: &str, sub: &str, icon: IconRef, tint: Tint, action: crate::search::HistoryAction| crate::search::HistoryItem {
        title: title.into(),
        sub: sub.into(),
        kind: "App".into(),
        icon,
        tint,
        action,
    };
    st.search_history = vec![
        recent_item(
            "Notepad",
            "",
            IconRef::App("Microsoft.WindowsNotepad_8wekyb3d8bbwe!App".into()),
            Tint::Accent,
            crate::search::HistoryAction::Launch("Microsoft.WindowsNotepad_8wekyb3d8bbwe!App".into()),
        ),
        recent_item("GitHub: rust", "github.com", IconRef::Glyph(g::GLOBE), Tint::Neutral, crate::search::HistoryAction::Url("https://github.com/search?q=rust".into())),
        recent_item("Wi-Fi", "Lighthouse", IconRef::Glyph(g::WIFI[3]), Tint::Cool, crate::search::HistoryAction::Wifi(false)),
        recent_item("Weather", "Kraków", IconRef::Glyph(g::SUN), Tint::Warm, crate::search::HistoryAction::Open("weather".into())),
        recent_item("6.21371 mi", "10 km to mi", IconRef::Glyph(g::CALC), Tint::Warm, crate::search::HistoryAction::Copy("6.21371 mi".into())),
        recent_item("Clipboard", "Win+V", IconRef::Glyph(g::STASH), Tint::Pink, crate::search::HistoryAction::Open("clips".into())),
    ];
    st.wallpapers = os::wallpaper::choices(12);
    st.towns = vec![];
    st
}
