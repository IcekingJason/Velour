//! What typing in Start finds.
use crate::state::*;
use crate::ui::g;
use smooth_core::config::{Tile, TileKind};
use smooth_core::i18n::tr;
use smooth_core::removal::Remove;
use smooth_core::{calc, quickadd, search, sites, units};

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

fn hit(title: &str, sub: &str, icon: IconRef, kind: &'static str, act: Act, score: i32) -> Hit {
    Hit { title: title.into(), sub: sub.into(), icon, act, kind, more: vec![], score }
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
                let t = Tile { kind: TileKind::Web, target: u.clone(), alias: String::new(), name: String::new() };
                Some(vec![pin_start(st, t)])
            }
            _ => match &h.icon {
                IconRef::File(p) => {
                    let t = Tile { kind: TileKind::File, target: p.clone(), alias: String::new(), name: h.title.clone() };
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
    let tile = Tile { kind: TileKind::File, target: f.path.clone(), alias: String::new(), name: f.name.clone() };
    h.more = vec![(g::FOLDER, tr("Show in folder"), Act::Reveal(f.path.clone())), (g::COPY, tr("Copy the path"), Act::Copy(f.path.clone())), pin_start(st, tile)];
    h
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
    if let Some((name, url)) = search::shortcut(q) {
        v.push(hit(&format!("{}: {}", name, words[1..].join(" ")), "", IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(url), 950));
    }
    // Trigger aliases of the quick-launch tiles: `@rs` (or just `rs`) puts the tile first.
    let qn = q.to_lowercase();
    let explicit = qn.starts_with('@') || qn.starts_with('＠');
    let bare = qn.trim_start_matches(['@', '＠']);
    if !bare.is_empty() {
        for t in crate::views::start::tiles(st) {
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
    let commands: [(&'static str, char, Act); 13] = [
        ("Settings", g::SETTINGS, Act::Open(What::Settings(Page::General))),
        ("Lock", g::LOCK, Act::Session(Session::Lock)),
        ("Sleep", g::MOON, Act::Session(Session::Sleep)),
        ("Restart", g::RESTART, Act::Session(Session::Restart)),
        ("Shut down", g::POWER, Act::Session(Session::ShutDown)),
        ("Sign out", g::SIGN_OUT, Act::Session(Session::SignOut)),
        ("Focus", g::FOCUS, Act::Focus),
        ("Quick settings", g::SETTINGS, Act::Open(What::Quick(Quick::Main))),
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
        if let Some(s) = search::score(q, tr(name)).max(search::score(q, name)) {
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
    // Sites from the shelf: `b站`, `gh`, `视频`, a typo away from one.
    let matched = sites::matches(q, 4);
    let url = search::as_url(q);
    let url_host = url.as_deref().map(sites::host_of);
    let same_as_site = matched.iter().any(|(i, _)| url_host.as_deref() == Some(sites::host_of(sites::SITES[*i].url).as_str()));
    for (i, score) in matched {
        let s = &sites::SITES[i];
        let host = sites::host_of(s.url);
        let mut h = hit(s.name, &host, IconRef::Glyph(g::GLOBE), tr("Site"), Act::Url(s.url.into()), score);
        let tile = Tile { kind: TileKind::Site, target: s.url.into(), alias: String::new(), name: s.name.into() };
        h.more = vec![pin_start(st, tile), (g::COPY, tr("Copy the link"), Act::Copy(s.url.into()))];
        v.push(h);
    }
    if let Some(u) = url.filter(|_| !same_as_site) {
        let mut h = hit(q, tr("Open in the browser"), IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(u.clone()), 940);
        h.more = vec![pin_start(st, Tile { kind: TileKind::Web, target: u, alias: String::new(), name: String::new() })];
        v.push(h);
    }
    let e = st.cfg.search.engine;
    v.push(hit(q, &tr("Search with {}").replace("{}", e.name()), IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(e.url(q)), 40));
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
        assert_eq!(first("yt lofi beats"), "YouTube: lofi beats");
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
        with_tile(&mut st, Tile { kind: TileKind::Site, target: "https://github.com".into(), alias: "rs".into(), name: "GitHub".into() });
        assert_eq!(results(&st, "@rs")[0].title, "GitHub");
        assert_eq!(results(&st, "@rs")[0].kind, "Pinned");
        assert_eq!(results(&st, "rs")[0].title, "GitHub");
        assert!(matches!(results(&st, "@rs")[0].act, Act::Url(ref u) if u == "https://github.com"));
        assert_eq!(results(&st, "@r")[0].title, "GitHub");
        // Without the `@`, one letter is not enough to take over the list.
        assert!(!results(&st, "r").iter().any(|h| h.kind == "Pinned"));
        // An app tile launches the app.
        with_tile(&mut st, Tile { kind: TileKind::App, target: "notepad".into(), alias: "np".into(), name: String::new() });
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
        with_tile(&mut st, Tile { kind: TileKind::File, target: r"C:\notes.txt".into(), alias: String::new(), name: "notes.txt".into() });
        let h = file_hit(&st, &f);
        assert!(h.more.iter().any(|m| m.1 == "Unpin from Start"));
        // A site row can be pinned too, and the row of the generic address is not shown beside it.
        let site = results(&st, "gh").into_iter().find(|h| h.kind == "Site").unwrap();
        assert!(site.more.iter().any(|m| matches!(&m.2, Act::TilePin(t) if t.kind == TileKind::Site && t.target == "https://github.com")));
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
