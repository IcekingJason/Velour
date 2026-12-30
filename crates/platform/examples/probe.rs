//! Print what the modules see. `cargo run -p smooth-platform --example probe -- wins apps`
use smooth_platform::*;
use std::time::Instant;
fn show<T: std::fmt::Debug>(what: &'static str) -> Post<T> {
    std::sync::Arc::new(move |v| println!("{what}: {v:?}"))
}
fn wait(ms: u64) {
    std::thread::sleep(std::time::Duration::from_millis(ms));
}
fn main() {
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
    }
    for a in std::env::args().skip(1) {
        let t = Instant::now();
        println!("== {a}");
        match a.as_str() {
            "sys" => {
                println!("{:?}", util::system_look());
                for m in util::monitors() {
                    println!("{m:?}");
                }
                println!("local-utc {} idle {} name set: {}", util::local_now() - util::now(), util::idle_seconds(), !util::user_name().is_empty());
            }
            "wins" => {
                let l = wins::Lister::default();
                for (w, aside) in l.list(false) {
                    println!("{} [{}] {} min={} full={:?} left out={aside:?}", w.title.chars().take(24).collect::<String>(), w.aumid, w.exe, w.minimized, wins::fullscreen(w.hwnd));
                }
                let t = Instant::now();
                l.list(false);
                println!("second listing {:?}", t.elapsed());
            }
            "apps" => {
                let v = apps::installed();
                println!("{} apps, {:?}", v.len(), t.elapsed());
                for a in v.iter().step_by((v.len() / 12).max(1)) {
                    println!("{a:?}");
                }
                for a in v.iter().filter(|a| std::env::args().skip(2).any(|n| a.name.to_lowercase().contains(&n.to_lowercase()) || a.target.to_lowercase().contains(&n.to_lowercase()))) {
                    println!("asked for {a:?}");
                }
                println!("games: {:?}", apps::steam().iter().map(|a| &a.name).collect::<Vec<_>>());
                println!("pins: {:#?}", apps::taskbar_pins());
                println!("recent: {}", apps::recent(8).len());
            }
            "input" => {
                let snap = ime::snapshot(0);
                println!("input: active 0x{:X} has_ime={} native={} layouts={}", snap.active, snap.has_ime, snap.native, snap.layouts.len());
                for l in &snap.layouts {
                    println!("   0x{:X} {}", l.hkl, l.name);
                }
                println!("hdr: {:?}", display::hdr());
                println!("hotspot: {:?}", hotspot::status());
            }
            "keyboard" => {
                println!("touch keyboard open: {} bounds: {:?}", ime::touch_keyboard_open(), ime::keyboard_bounds());
                if std::env::args().any(|a| a == "toggle") {
                    println!("toggled: {}", ime::touch_keyboard());
                }
            }
            "groups" => {
                for lang in ["en-US", "zh-CN", "ja-JP", "ru-RU"] {
                    let row: Vec<String> = ['微', '腾', '阿', '百', '网', '7', 'é', 'あ', 'か', '한', 'Ж', 'A', 'z']
                        .iter()
                        .map(|c| {
                            let s = util::character_group(*c, lang).unwrap_or_default();
                            let escaped: String = s.chars().map(|x| if x.is_ascii() { x.to_string() } else { format!("\\u{{{:X}}}", x as u32) }).collect();
                            format!("{c}={escaped}")
                        })
                        .collect();
                    println!("{lang}: {}", row.join(" "));
                }
            }
            "colors" => {
                let esc = |s: &str| -> String { s.chars().map(|x| if x.is_ascii() { x.to_string() } else { format!("\\u{{{:X}}}", x as u32) }).collect() };
                let snap = profile::snapshot(0);
                println!("profiles: display={} advanced={} current={} other={}", esc(&snap.display), snap.advanced, esc(&snap.current), esc(&snap.other));
                for p in &snap.profiles {
                    println!("   {}{}", if p.eq_ignore_ascii_case(&snap.current) { "* " } else { "  " }, esc(p));
                }
                if std::env::var("COLOR_TEST").is_ok() && !snap.current.is_empty() {
                    // Setting the profile that is already the default must be accepted and leave everything as it was.
                    let ok = profile::choose(0, &snap.current);
                    let after = profile::snapshot(0);
                    println!("choose(current)={ok} unchanged={}", after.current.eq_ignore_ascii_case(&snap.current));
                }
            }
            "appgroups" => {
                // Mirrors the Start panel's grouping to check real names against Windows' collation.
                let group = |name: &str, tag: &str| -> String {
                    let first = name.trim().chars().next().unwrap_or('#');
                    let f = smooth_core::search::fold(first).to_ascii_uppercase();
                    if f.is_ascii_uppercase() {
                        return f.to_string();
                    }
                    if let Some(label) = util::character_group(first, tag) {
                        if let Some(letter) = label.chars().rev().find(|c| c.is_ascii_alphabetic()) {
                            return letter.to_ascii_uppercase().to_string();
                        }
                        let head = label.split('/').next().unwrap_or(&label).trim();
                        if !head.is_empty() && head != "#" {
                            return head.to_string();
                        }
                    }
                    "#".into()
                };
                let names: Vec<String> = apps::installed().into_iter().map(|a| a.name).collect();
                for tag in ["zh-CN", "zh-TW", "ja-JP", "en-US", "ru-RU"] {
                    let mut buckets: std::collections::BTreeMap<String, Vec<String>> = Default::default();
                    for n in &names {
                        buckets.entry(group(n, tag)).or_default().push(n.clone());
                    }
                    println!("{tag}: {} names in {} headings", names.len(), buckets.len());
                    for (k, v) in &buckets {
                        let escaped: String = k.chars().map(|x| if x.is_ascii() { x.to_string() } else { format!("\\u{{{:X}}}", x as u32) }).collect();
                        let sample: Vec<String> = v.iter().take(6).map(|n| n.chars().flat_map(|c| c.escape_unicode()).collect()).collect();
                        println!("   {escaped} ({}): {}", v.len(), sample.join(", "));
                    }
                }
            }
            "folders" => {
                let v = apps::installed();
                let mut groups: std::collections::BTreeMap<String, Vec<String>> = Default::default();
                for a in &v {
                    let key = if a.folder.is_empty() { "(top)".to_string() } else { a.folder.clone() };
                    groups.entry(key).or_default().push(a.name.clone());
                }
                println!("{} apps in {} groups (shortcut-only: {})", v.len(), groups.len(), v.iter().filter(|a| a.id.contains(":\\")).count());
                let mut seen: std::collections::BTreeMap<String, Vec<String>> = Default::default();
                for a in &v {
                    let g = if a.folder.is_empty() { "(top)".to_string() } else { a.folder.clone() };
                    seen.entry(a.name.to_lowercase()).or_default().push(g);
                }
                for (n, where_) in &seen {
                    if where_.len() > 1 {
                        println!("same name: {n} in {where_:?}");
                    }
                }
                for (g, mut names) in groups {
                    names.sort_by_key(|n| n.to_lowercase());
                    if g == "(top)" {
                        println!("{g} ({}) : {}", names.len(), names.iter().take(12).cloned().collect::<Vec<_>>().join(", "));
                    } else {
                        println!("{g} ({}): {}", names.len(), names.join(", "));
                    }
                }
            }
            "icons" => {
                for id in
                    apps::taskbar_pins().into_iter().map(|p| p.id).chain(apps::installed().into_iter().rev().take(std::env::var("ICONS").ok().and_then(|n| n.parse().ok()).unwrap_or(24)).map(|a| a.id))
                {
                    let t = Instant::now();
                    let size = std::env::var("ICON_SIZE").ok().and_then(|s| s.parse().ok()).unwrap_or(64);
                    println!("{id}: {:?} {:?}", apps::icon(&id, size, false), t.elapsed());
                }
            }
            "audio" => {
                let tx = audio::start(show("sound"));
                let _ = tx.send(audio::Cmd::Watch(true));
                audio::listen(String::new(), show("levels"));
                wait(700);
                audio::stop_listening();
            }
            "media" => {
                let _tx = media::start(show("track"), show("players"));
                wait(900);
            }
            "net" => {
                let tx = net::start(show("net"), show("device"));
                let _ = tx.send(net::Cmd::Scan);
                let _ = tx.send(net::Cmd::Devices);
                wait(4000);
            }
            // Without their names, so that the answer can be shown to somebody else.
            "devices" => {
                let one = |d: &net::Bluetooth| println!("  {:?}, connected: {}, battery: {:?}", d.kind, d.connected, d.battery);
                let t = Instant::now();
                let list = std::sync::Arc::new(move |n: net::Net| {
                    println!("{} devices after {:?}", n.devices.len(), t.elapsed());
                    n.devices.iter().for_each(one);
                });
                let tx = net::start(list, show("one came or left"));
                let _ = tx.send(net::Cmd::Devices);
                wait(3000);
                let _ = tx.send(net::Cmd::WatchDevices(true));
                wait(3000);
            }
            "power" => {
                println!("{:?} {:?}", power::battery(), power::mode());
                println!("{:?}", power::plans());
                let tx = power::brightness(show("screens"));
                let _ = tx.send(power::Cmd::Refresh);
                wait(2500);
            }
            "stats" => {
                let mut s = stats::Sampler::default();
                let ask = stats::Ask { disks: true, disk_activity: true, gpu: true, celsius: true, ..Default::default() };
                s.sample(&ask);
                s.top(5, stats::By::Cpu, &Default::default());
                wait(500);
                let t = Instant::now();
                println!("{:?} in {:?}", s.sample(&ask), t.elapsed());
                let t = Instant::now();
                println!("{:#?} in {:?}", s.top(4, stats::By::Cpu, &Default::default()), t.elapsed());
            }
            "clip" => println!(
                "{}",
                match clipboard::read_changed(0, &mut 0) {
                    Some(clipboard::Clip::Text(t)) => format!("text, {} characters", t.chars().count()),
                    Some(clipboard::Clip::Files(f)) => format!("{} files", f.len()),
                    Some(clipboard::Clip::Image(p)) => format!("{p:?}"),
                    Some(clipboard::Clip::Png(b)) => format!("PNG, {} bytes", b.len()),
                    None => "nothing".into(),
                }
            ),
            "notes" => {
                let _tx = notify::start(std::sync::Arc::new(|e| match e {
                    notify::Event::Denied => println!("denied"),
                    notify::Event::All(v, new) => println!("{} notes from {:?}, new {new:?}", v.len(), v.iter().map(|n| &n.app).collect::<Vec<_>>()),
                }));
                wait(2500);
            }
            "files" => {
                for q in ["smooth", "zdj", "pdf"] {
                    let t = Instant::now();
                    let r = files::search(q, 8);
                    println!("{q}: {:?} in {:?}", r.map(|v| v.len()), t.elapsed());
                    let t = Instant::now();
                    println!("  elsewhere: {} in {:?}", files::elsewhere(q, 8).len(), t.elapsed());
                }
            }
            // Time to switch to Xbox mode and back.
            "xbox" => {
                wins::watch_xbox(show("xbox mode"));
                wait(60000);
            }
            "tidy" => util::give_back(),
            // Time to look at the process from outside.
            "pause" => wait(4000),
            "tray" => {
                let (tx, rx) = std::sync::mpsc::channel();
                tray::start(std::sync::Arc::new(move |e| {
                    let _ = tx.send(e);
                }));
                wait(3000);
                tray::stop();
                let last = rx.try_iter().filter_map(|e| if let tray::Event::Icons(v) = e { Some(v) } else { None }).last().unwrap_or_default();
                for i in last {
                    let exe = util::process_path(tray::owner_pid(&i)).unwrap_or_default();
                    println!("{} uid={} hidden={} of windows={} picture={}", exe.rsplit('\\').next().unwrap_or(""), i.uid, i.hidden, i.of_windows(), i.image.is_some());
                }
            }
            "wall" => {
                let p = wallpaper::current(100, 100);
                if let wallpaper::Picture::File(f) = &p {
                    println!("{f}");
                }
                let mut x = wallpaper::pixels(&p, 320, 180);
                println!("accent {:?}", smooth_core::color::accent(&x.rgba()).map(|c| c.hex()));
                x.blur(8);
                println!("{} choices", wallpaper::choices(60).len());
            }
            "web" => println!("{:?}", web::get("https://api.open-meteo.com/v1/forecast?latitude=52&longitude=21&current=temperature_2m").map(|t| t.len())),
            "everything" => {
                for q in std::env::args().skip(2) {
                    let t = Instant::now();
                    match everything::search(&q, 8, false) {
                        everything::Outcome::Hits(h) => {
                            println!("{q}: {} hits in {:?}", h.len(), t.elapsed());
                            for x in h {
                                println!("   {} ({})", x.path, if x.folder { "folder" } else { "file" });
                            }
                        }
                        everything::Outcome::None => println!("{q}: Everything answered, nothing found, in {:?}", t.elapsed()),
                        everything::Outcome::Unavailable => println!("{q}: Everything is not available ({:?})", t.elapsed()),
                    }
                }
            }
            "indexer" => {
                // `probe indexer [id] [words...]`: registered indexers, or one of them searching.
                let mut args = std::env::args().skip(2);
                let id = args.next();
                let q = args.collect::<Vec<_>>().join(" ");
                for p in indexer::all() {
                    println!("registered: {} ({}) available={}", p.name(), p.id(), p.available());
                }
                if let Some(id) = id {
                    match indexer::get(&id) {
                        None => println!("no indexer {id:?}"),
                        Some(p) => {
                            let mut pass = 0;
                            let out = p.stream(&q, 8, &mut |hits| {
                                pass += 1;
                                println!("  pass {pass} ({:?}): {} hits", t.elapsed(), hits.len());
                                for h in hits {
                                    println!("     {} ({})", h.path, if h.folder { "folder" } else { "file" });
                                }
                            });
                            println!("  {out:?} in {:?}", t.elapsed());
                        }
                    }
                }
            }
            "uapi" => match uapi::get("https://uapis.cn/api/v1/saying", std::env::args().nth(2).as_deref().unwrap_or(""), 8000) {
                Ok(a) => println!("quota {:?}\n{}", a.quota, a.body),
                Err(e) => println!("failed: {}", e.message()),
            },
            "suggest" => {
                let q = std::env::args().nth(2).unwrap_or_default();
                let url = format!("https://api.bing.com/qsonhs.aspx?type=cb&q={}&cb=window.bing.sug", smooth_core::search::encode(&q));
                match web::request("GET", &url, &[], None, 256 << 10, &[], 600, 600, |_| {}) {
                    Ok(r) => println!("{} {:?}", r.status, smooth_core::page::bing_suggestions(&r.text(), 6)),
                    Err(e) => println!("failed: {e}"),
                }
            }
            "preview" => {
                let url = std::env::args().nth(2).unwrap_or_default();
                match web::request("GET", &url, &[("Accept", "text/html")], None, 256 << 10, &[], 3000, 3000, |_| {}) {
                    Ok(r) => println!("{} {:?}", r.status, smooth_core::page::preview(&r.text(), &url)),
                    Err(e) => println!("failed: {e}"),
                }
            }
            "ps" => println!("{:?}", powershell::run(&std::env::args().skip(2).collect::<Vec<_>>().join(" "), powershell::TIMEOUT)),
            "tray-missing" => {
                let t = Instant::now();
                let v = tray::recover_missing(&[]);
                println!("{} recovered icon(s) in {:?}", v.len(), t.elapsed());
                for i in v {
                    println!("  {:?} key={} tip={:?} synthetic={:?}", i.image, i.pin_key, i.tip, i.synthetic);
                }
            }
            "opencode-agents" => {
                println!("stamp {:?}", opencode::agent_stamp());
                match opencode::agents() {
                    None => println!("no OpenCode session database"),
                    Some(v) => {
                        println!("{} session(s)", v.len());
                        for a in v.iter().take(20) {
                            println!("  {:?} {:?} [{}] {} · {}", a.by, a.phase, a.id, a.title, a.project);
                        }
                    }
                }
            }
            "opencode-go" => match opencode::login() {
                None => println!("no OpenCode Go login found"),
                Some(l) => {
                    println!("{} API key(s), Console sign-in: {}", l.keys.len(), l.console.is_some());
                    for (i, k) in l.keys.iter().enumerate() {
                        let bearer = format!("Bearer {}", k.key);
                        let t = Instant::now();
                        match web::request("GET", opencode::USAGE, &[("Authorization", bearer.as_str()), ("Accept", "application/json")], None, 64 << 10, &[], 4000, 8000, |_| {}) {
                            Ok(r) => {
                                let body = r.text();
                                let seen = util::now();
                                match smooth_core::usage::opencode_go(&body, seen) {
                                    Some(p) => println!("key {i} {label:?}: {} in {:?} -> {p:?}", r.status, t.elapsed(), label = k.label),
                                    None => println!("key {i} {label:?}: {} in {:?} -> {}", r.status, t.elapsed(), &body[..body.len().min(200)], label = k.label),
                                }
                            }
                            Err(e) => println!("key {i}: failed {e}"),
                        }
                    }
                }
            },
            "privacy" => {
                privacy::watch(show("in use"));
                wait(200);
            }
            _ => println!("unknown"),
        }
        println!("   {:?}", t.elapsed());
    }
}
