//! Doing what was asked for.
use crate::app::{App, Tick};
use crate::jobs;
use crate::overlay::{grows_from, panel_owner, Slot};
use crate::state::*;
use crate::surface::{Poke, STEP};
use crate::views::topic;
use smooth_core::agents::Source;
use smooth_core::config::Tile;
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::removal::Remove;
use smooth_core::stash::StashKind;
use smooth_core::store::{OwnEvent, Todo};
use smooth_core::{quickadd, Rect};
use smooth_platform::{apps, audio, clipboard, display, hotspot, ime, media, net, notify, power, profile, taskbar, tray, util, wallpaper, wins};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::RECT;

/// Where an action was started.
#[derive(Clone, Copy)]
pub struct At {
    pub monitor: isize,
    pub slot: Slot,
    pub from: Rect,
    pub x: f32,
    pub y: f32,
}

impl App {
    pub fn show_desktop(&mut self) {
        self.close(false);
        if !taskbar::toggle_desktop() {
            self.say(tr("Show desktop"), tr("That did not work"));
        }
    }
    pub fn act(&mut self, a: Act, at: At) {
        // Doing anything leaves the drawer's pills behind: the next Enter is for the row again.
        self.st.hit_action = None;
        // A menu is gone once something was chosen from it.
        if at.slot == Slot::Menu {
            self.close_menu();
        }
        match a {
            Act::None | Act::Slide(_) => {}
            Act::Open(What::Menu(m)) => {
                // A menu of the bar has nothing to do with the panel that is open next to it.
                if matches!(at.slot, Slot::Bar(i) if self.panel().is_some_and(|p| grows_from(&self.st, p) != Some(i))) {
                    self.close(false);
                }
                self.open_menu(What::Menu(m), at.monitor, at.x, at.y)
            }
            // It must not take the keyboard from whatever the screenshot is for.
            Act::Open(What::Shot) => self.open_soft(What::Shot, at.monitor, at.from),
            Act::Open(w) => {
                let from = matches!(w, What::Windows(_)).then_some(at.from);
                self.open(w, Some(at.monitor), from)
            }
            Act::Toggle(w) => {
                if self.is_open(&w, at.monitor) && !self.soft {
                    self.close(true)
                } else {
                    let from = (self.st.cfg.bar.floating_panels && panel_owner(&w).is_some() || matches!(w, What::Widget(smooth_core::config::Island::Apps) | What::Calendar)).then_some(at.from);
                    self.open(w, Some(at.monitor), from)
                }
            }
            Act::Close => self.close(true),

            Act::App(id) => self.app(&id, at.monitor),
            Act::Windows(id) => self.open(What::Windows(id), Some(at.monitor), Some(at.from)),
            Act::Launch(id) => self.launch(id, false),
            Act::Admin(id) => self.launch(id, true),
            Act::NewWindow(id) => self.launch(id, false),
            Act::Pin(id) => {
                let mut v = self.st.pins().to_vec();
                if !v.contains(&id) {
                    v.push(id);
                }
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::Unpin(id) => {
                let mut v = self.st.pins().to_vec();
                v.retain(|p| *p != id);
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::StartPin(id, on) => {
                let mut v = crate::views::start::tiles(&self.st);
                v.retain(|t| !(t.kind == smooth_core::config::TileKind::App && t.target == id));
                if on {
                    v.push(Tile { kind: smooth_core::config::TileKind::App, target: id, alias: String::new(), name: String::new(), items: Vec::new() });
                }
                self.save_tiles(v);
            }
            Act::TilePin(t) => {
                let mut v = crate::views::start::tiles(&self.st);
                if let Some(at) = v.iter().position(|x| x.kind == t.kind && x.target == t.target) {
                    v.remove(at);
                } else {
                    v.push(t);
                }
                self.save_tiles(v);
            }
            Act::TileOpen(i) => {
                let Some(t) = crate::views::start::tiles(&self.st).get(i).cloned() else { return };
                if t.kind == smooth_core::config::TileKind::Folder {
                    // The folder popup opens beside its tile over the Start panel, without closing Start.
                    self.st.tile_sel = Some(i);
                    self.open_menu_from(What::Menu(Menu::TileFolder(i)), at.monitor, at.from);
                    return;
                }
                let a = crate::views::start::tile_open(&t);
                self.act(a, at);
            }
            Act::TileMove(i, delta) => {
                let mut v = crate::views::start::tiles(&self.st);
                if i < v.len() {
                    let to = (i as isize + delta).clamp(0, v.len() as isize - 1) as usize;
                    if to != i {
                        smooth_core::layout::move_item(&mut v, i, to);
                        self.st.tile_sel = Some(to);
                        self.save_tiles(v);
                    }
                }
            }
            Act::TileRemove(i) => {
                let mut v = crate::views::start::tiles(&self.st);
                if i < v.len() {
                    v.remove(i);
                    self.st.tile_sel = self.st.tile_sel.filter(|s| *s < v.len());
                    if self.st.tile_edit == Some(i) {
                        self.st.tile_edit = None;
                    }
                    self.save_tiles(v);
                }
            }
            Act::TileUngroup(i) => {
                let mut v = crate::views::start::tiles(&self.st);
                if i < v.len() && v[i].kind == smooth_core::config::TileKind::Folder {
                    let items = std::mem::take(&mut v[i].items);
                    if items.is_empty() {
                        v.remove(i);
                    } else {
                        v.splice(i..=i, items);
                    }
                    self.st.tile_sel = Some(i);
                    self.save_tiles(v);
                }
            }
            Act::TileAlias(i) => {
                let v = crate::views::start::tiles(&self.st);
                let Some(t) = v.get(i) else { return };
                self.st.tile_edit = Some(i);
                self.st.drafts.insert(Field::TileAlias, TextBox::new(&crate::views::start::tidy_alias(&t.alias)));
                self.set_field(Some(Field::TileAlias));
                self.dirty |= topic::VIEW;
            }
            Act::TileRename(i) => {
                let v = crate::views::start::tiles(&self.st);
                let Some(t) = v.get(i) else { return };
                if t.kind != smooth_core::config::TileKind::Folder {
                    return;
                }
                self.st.tile_edit = Some(i);
                self.st.drafts.insert(Field::TileName, TextBox::new(t.name.trim()));
                self.set_field(Some(Field::TileName));
                self.dirty |= topic::VIEW;
            }
            Act::Shell(cmd) => self.run_shell(cmd, at.monitor),
            Act::ModuleItem(i) => self.module_item(i, at),
            Act::ModuleChip(i) => self.module_chip(i),
            Act::ModuleRetry => self.module_fetch(),
            Act::Uninstall(id) => {
                self.expect();
                self.close(false);
                if let Some(a) = self.st.app(&id).cloned() {
                    if matches!(a.remove, Remove::Package(_)) {
                        self.say(&tr("Uninstalling {}").replace("{}", &a.name), "");
                    }
                    jobs::uninstall(&self.link, a);
                }
            }
            Act::HideApp(id) => self.set(|c| c.bar.hidden_apps.push(id)),
            Act::ChooseIcon(id) => {
                self.close(false);
                jobs::choose_icon(&self.link, id);
            }
            Act::ResetIcon(id) => self.set(|c| {
                c.bar.icons.remove(&id);
            }),
            Act::CloseApp(id) => {
                for h in self.windows_of(&id, at.monitor) {
                    wins::close(h);
                }
            }
            Act::EndTask(id) => {
                let mut pids: Vec<u32> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd) == Some(&id)).map(|w| w.pid).collect();
                pids.sort_unstable();
                pids.dedup();
                let failed = pids.into_iter().filter(|p| !wins::end_task(*p)).count();
                if failed > 0 {
                    self.say(tr("Windows did not allow it"), &self.st.app_name(&id));
                }
            }
            Act::EndProcess(pid) => {
                if !wins::end_task(pid) {
                    self.say(tr("Windows did not allow it"), "");
                }
            }
            Act::Window(h) => {
                self.close(false);
                wins::activate(h);
            }
            Act::ShowDesktop => self.show_desktop(),
            Act::CloseWindow(h) => {
                wins::close(h);
                self.st.wins.retain(|x| x.hwnd != h);
                self.st.switch.retain(|x| *x != h);
                self.switch_all.retain(|x| *x != h);
                self.st.selected = self.st.selected.min(self.st.switch.len().saturating_sub(1));
                self.dirty |= topic::ALL;
                self.after(Tick::Windows, 200);
            }

            Act::Media(c) => {
                if c == media::Cmd::Toggle {
                    // Do not wait for the player to answer.
                    if let Some(t) = &mut self.st.track {
                        (t.position, t.at, t.playing) = (t.now(), Instant::now(), !t.playing);
                        self.dirty |= topic::MEDIA;
                    }
                }
                let _ = self.to.media.send(c);
            }
            Act::Timer(s) => self.timer(s, false),
            Act::Focus => self.timer(self.st.cfg.home.focus_minutes * 60, true),
            Act::TimerPause => {
                if let Some(t) = &mut self.st.timer {
                    match t.paused.take() {
                        Some(left) => t.ends = Instant::now() + left,
                        None => t.paused = Some(t.left()),
                    }
                }
                self.cancel(Tick::Second);
                self.dirty |= topic::TIMER;
            }
            Act::TimerStop => {
                self.st.timer = None;
                self.cancel(Tick::Second);
                self.dirty |= topic::TIMER;
                if self.refresh_search() {
                    self.dirty |= topic::SEARCH;
                }
            }

            Act::Tab(t) => {
                self.set_field(None);
                self.st.tab = t;
                self.dirty |= topic::VIEW;
            }
            Act::OpenHome(t) => {
                self.st.tab = t;
                self.open(What::Home, Some(at.monitor), None);
            }
            Act::Paste(id) => self.paste(id),
            Act::StashCopy(id) => self.copy_item(id),
            Act::Sort(s) => self.sort_clips(s),
            Act::Edit(p) => self.draw_on(p),
            Act::StashPin(id) => {
                if let Some(i) = self.st.stash.items.iter_mut().find(|i| i.id == id) {
                    i.pinned ^= true;
                }
                self.forget_pictures(vec![]);
            }
            Act::StashDelete(id) => {
                let gone = self.st.stash.remove(id);
                self.forget_pictures(gone);
            }
            Act::StashClear => {
                let gone = self.st.stash.clear();
                self.forget_pictures(gone);
            }
            Act::TodoDone(i) => {
                if let Some(t) = self.st.todos.get_mut(i) {
                    t.done ^= true;
                }
                self.todos_changed();
                // The same to-do is a row of the search list: it has to say "done" there too.
                if self.refresh_search() {
                    self.dirty |= topic::SEARCH;
                }
            }
            Act::TodoDelete(i) => {
                if i < self.st.todos.len() {
                    self.st.todos.remove(i);
                }
                self.todos_changed();
            }
            Act::Agent(source, id) => {
                if self.st.toast.as_ref().is_some_and(|t| t.to == To::Agent(source, id.clone())) {
                    self.st.toast = None;
                    self.dirty |= topic::NOTES;
                }
                let link = match source {
                    Source::T3 => smooth_platform::agents::root().and_then(|r| smooth_platform::agents::link(&r, &id)),
                    Source::OpenCode => smooth_platform::opencode::link(&id),
                };
                if let Some(link) = link {
                    self.act(Act::Url(link), at);
                }
            }
            Act::NoteOpen(id) => {
                let note = self.st.notes.iter().find(|n| n.id == id).or(self.st.toast.as_ref().map(|t| &t.note)).cloned();
                self.dismiss(id);
                match note {
                    Some(notify::Note { link: Some(l), .. }) => self.act(Act::Url(l), at),
                    Some(n) if !n.aumid.is_empty() => self.show(&self.st.sender(&n)),
                    _ => {}
                }
            }
            Act::NoteDismiss(id) => {
                self.dismiss(id);
                if self.refresh_search() {
                    self.dirty |= topic::SEARCH;
                }
            }
            Act::NotesClear => {
                self.to.notes(notify::Cmd::Clear);
                self.st.notes.clear();
                self.st.toast = None;
                self.dirty |= topic::NOTES;
                if self.refresh_search() {
                    self.dirty |= topic::SEARCH;
                }
            }
            Act::CopyCode => {
                if let Some(c) = self.st.code.clone() {
                    if self.copy(&c.digits) {
                        self.st.code = Some(Code { copied: true, until: Instant::now() + Duration::from_millis(1800), ..c });
                        self.dirty |= topic::PILL;
                    }
                }
            }

            Act::Day(d) => {
                self.st.day = d;
                self.dirty |= topic::VIEW;
            }
            Act::Month => {
                self.st.month ^= true;
                self.dirty |= topic::VIEW;
            }
            Act::EventDelete(i) => {
                if i < self.st.own.len() {
                    self.st.own.remove(i);
                }
                self.events_changed();
            }
            Act::Field(f) => self.set_field(Some(f)),
            Act::Submit(f) => self.submit(f),
            Act::Result(i) => {
                if let Some(h) = self.st.results.get(i).cloned() {
                    self.remember_search(&h);
                    self.act(h.act, at);
                }
            }
            Act::SearchHistory(i) => {
                if let Some(item) = self.st.search_history.get(i).cloned() {
                    if let Some(act) = item.act() {
                        if crate::search::remember(&mut self.st.search_history, item) {
                            self.unsaved.history = true;
                            self.after(Tick::Save, 500);
                            self.dirty |= topic::SEARCH;
                        }
                        self.act(act, at);
                    }
                }
            }
            Act::SearchHistoryClear => {
                self.st.search_history.clear();
                self.unsaved.history = true;
                self.after(Tick::Save, 500);
                self.dirty |= topic::SEARCH;
            }
            Act::StartFolder(path) => {
                // Open all apps folder, or close it again; the list keeps its scroll and the sections stay in order.
                if !self.st.start_open.remove(&path) {
                    self.st.start_open.insert(path);
                }
                self.dirty |= topic::VIEW;
            }
            Act::StartNav => {
                if self.st.start_page == StartPage::Apps && self.st.cfg.search.all_apps {
                    self.st.start_nav ^= true;
                    self.dirty |= topic::VIEW;
                }
            }
            Act::StartPage(page) => {
                if page == StartPage::Apps && !self.st.cfg.search.all_apps {
                    return;
                }
                if page == StartPage::Recent && !self.st.cfg.search.recent {
                    return;
                }
                self.st.start_page = page;
                self.st.start_nav = false;
                self.st.tile_sel = None;
                if page == StartPage::Apps {
                    self.ensure_start_sections();
                }
                self.dirty |= topic::VIEW;
            }
            Act::StartJump(target) => {
                self.st.start_nav = false;
                self.st.start_page = match target {
                    StartJump::Recent => StartPage::Recent,
                    _ => StartPage::Apps,
                };
                if self.st.start_page == StartPage::Apps {
                    self.ensure_start_sections();
                }
                self.st.start_scroll = if target == StartJump::Recent { None } else { crate::views::start::jump_y(&self.st, target) };
                self.dirty |= topic::VIEW;
            }
            Act::SearchExample(text) => {
                // An example on the empty Search panel: it goes into the box and is searched for at once.
                self.st.drafts.insert(Field::Search, TextBox::new(&text));
                self.set_field(Some(Field::Search));
                self.edited(Field::Search);
                self.dirty |= topic::EDIT | topic::SEARCH;
            }
            Act::ClipsSearchClear => {
                // The clear button of the clipboard list's search field: empty it and show the whole list again.
                self.st.drafts.insert(Field::Clips, TextBox::default());
                self.set_field(Some(Field::Clips));
                self.edited(Field::Clips);
                self.dirty |= topic::EDIT | topic::VIEW;
            }

            Act::Session(s) => {
                self.close(false);
                self.save();
                match s {
                    Session::Lock => util::session::lock(),
                    Session::Sleep => util::session::sleep(),
                    Session::SignOut => util::session::sign_out(),
                    Session::Restart => util::session::restart(),
                    Session::ShutDown => util::session::shut_down(),
                }
            }

            Act::Wifi(on) => {
                self.st.net.wifi = Some(on);
                let _ = self.to.net.send(net::Cmd::WifiPower(on));
                if on {
                    self.after(Tick::Rescan, 0);
                }
                self.dirty |= topic::NET;
                // A switch flipped from the Search list: that row says how it is now.
                if self.refresh_search() {
                    self.dirty |= topic::SEARCH;
                }
            }
            Act::RefreshWifi => self.after(Tick::Rescan, 0),
            Act::RefreshWeather => {
                if self.st.cfg.weather.town.is_some() {
                    self.later(Tick::Weather, 0);
                    self.dirty |= topic::WEATHER | topic::VIEW;
                }
            }
            Act::RefreshLimits => {
                if !self.st.limits_refreshing {
                    self.st.limits_refreshing = true;
                    self.dirty |= topic::LIMITS;
                    self.later(Tick::Limits, 0);
                }
            }
            Act::Bluetooth(on) => {
                self.st.net.bluetooth = Some(on);
                let _ = self.to.net.send(net::Cmd::BluetoothPower(on));
                self.dirty |= topic::NET;
                if self.refresh_search() {
                    self.dirty |= topic::SEARCH;
                }
            }
            Act::Connect(ssid, ask) => {
                if ask {
                    self.st.drafts.insert(Field::WifiPassword, TextBox::default());
                    self.st.wifi_ask = Some(ssid);
                    self.set_field(Some(Field::WifiPassword));
                    self.dirty |= topic::VIEW;
                } else {
                    self.st.wifi_ask = None;
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, None));
                }
            }
            Act::Disconnect => {
                let _ = self.to.net.send(net::Cmd::Disconnect);
            }
            Act::Output(id) => {
                self.st.sound.device.clone_from(&id);
                let _ = self.to.audio.send(audio::Cmd::Device(id));
                self.dirty |= topic::SOUND;
            }
            Act::Mixer => {
                self.st.mixer ^= true;
                let _ = self.to.audio.send(audio::Cmd::Watch(self.st.mixer));
                self.dirty |= topic::SOUND;
            }
            Act::Mute => {
                self.st.sound.muted ^= true;
                let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                self.dirty |= topic::SOUND;
                if self.refresh_search() {
                    self.dirty |= topic::SEARCH;
                }
            }
            Act::MuteApp(exe, on) => {
                for s in self.st.sound.sessions.iter_mut().filter(|s| s.exe == exe) {
                    s.muted = on;
                }
                let _ = self.to.audio.send(audio::Cmd::SessionMute(exe, on));
                self.dirty |= topic::SOUND;
            }
            Act::Mode(m) => {
                self.st.mode = Some(m);
                let _ = self.to.power.send(power::Pick::Mode(m));
                self.dirty |= topic::POWER;
            }
            Act::Plan(id) => {
                self.st.plans.iter_mut().for_each(|p| p.active = p.id == id);
                let _ = self.to.power.send(power::Pick::Plan(id));
                self.dirty |= topic::POWER;
            }

            Act::Tray(i) => {
                let again = self.tray_click.take().is_some_and(|(k, t)| k == i && t.elapsed() < tray::double_click_time());
                if !again {
                    self.tray_click = Some((i, Instant::now()));
                    self.later(Tick::TrayClick, tray::double_click_time().as_millis() as u64);
                }
                self.tray_icon(i, at, if again { tray::Click::Double } else { tray::Click::Left });
            }
            Act::TrayMenu(i) => self.tray_icon(i, at, tray::Click::Right),

            Act::Wallpaper(p) => util::thread("set wallpaper", move || {
                wallpaper::set(&p);
            }),
            Act::ScreenDay(d) => {
                self.st.screen_day = d.clamp(-59, 0);
                self.dirty |= topic::VIEW | topic::SCREEN;
            }
            Act::Hotspot(on) => {
                if matches!(self.st.hotspot, hotspot::Status::On | hotspot::Status::Off) {
                    // Windows takes a moment to start or stop sharing; the worker reports the state it ends up in.
                    self.st.hotspot = hotspot::Status::Busy;
                    jobs::set_hotspot(&self.link, on);
                    self.dirty |= topic::NET | topic::POWER;
                }
            }
            Act::Hdr(on) => {
                let ok = display::set_hdr(on);
                self.st.hdr = display::hdr();
                // Which colour profile applies depends on HDR (advanced colour) being on, so read them again.
                self.st.profiles = profile::snapshot(self.st.monitor);
                if !ok {
                    self.say(tr("That did not work"), tr("HDR"));
                }
                self.dirty |= topic::POWER;
            }
            Act::ColorProfile(name) => {
                // Windows applies the default at once; the page stays open and the tick follows.
                let ok = profile::choose(self.st.monitor, &name);
                self.st.profiles = profile::snapshot(self.st.monitor);
                if !ok {
                    self.say(tr("That did not work"), tr("Colour profile"));
                }
                self.dirty |= topic::POWER;
            }
            Act::TouchKeyboard => {
                self.expect();
                self.close(false);
                util::thread("touch keyboard", move || {
                    let _ = ime::touch_keyboard();
                });
            }
            Act::InputToggle => {
                let target = self.input_target();
                let layouts = &self.st.input.layouts;
                if layouts.len() > 1 {
                    // With more than one keyboard layout, clicking the button walks through them.
                    let next = layouts.iter().position(|l| l.hkl == self.st.input.active).map_or(0, |i| (i + 1) % layouts.len());
                    if let Some(l) = layouts.get(next) {
                        let hkl = l.hkl;
                        if ime::switch_layout(target, hkl) {
                            self.st.input.active = hkl;
                            self.after(Tick::Input, 180);
                            self.dirty |= topic::NET | topic::POWER | topic::VIEW;
                        }
                    }
                } else if self.st.input.has_ime {
                    // A single layout with an IME: the click switches between native input and plain letters.
                    let native = !self.st.input.native;
                    if ime::set_ime_mode(target, native) {
                        self.st.input.native = native;
                        self.after(Tick::Input, 180);
                        self.dirty |= topic::NET | topic::POWER | topic::VIEW;
                    }
                }
            }
            Act::BackgroundPins(on) => {
                self.st.tray_pins_open = on;
                self.dirty |= topic::VIEW;
            }
            Act::InputLayout(hkl) => {
                let target = self.input_target();
                if ime::switch_layout(target, hkl) {
                    // Show the choice at once; the real layout and IME mode are read again a moment later.
                    self.st.input.active = hkl;
                    self.after(Tick::Input, 180);
                    self.dirty |= topic::NET | topic::POWER | topic::VIEW;
                }
            }
            Act::ImeMode(native) => {
                let target = self.input_target();
                if ime::set_ime_mode(target, native) {
                    self.st.input.native = native;
                    self.after(Tick::Input, 180);
                    self.dirty |= topic::NET | topic::POWER | topic::VIEW;
                }
            }
            Act::ImeFullShape(full) => {
                let target = self.input_target();
                if ime::set_ime_full_shape(target, full) {
                    self.st.input.full_shape = full;
                    self.after(Tick::Input, 180);
                    self.dirty |= topic::NET | topic::POWER | topic::VIEW;
                }
            }
            Act::ImeSymbol(symbol) => {
                let target = self.input_target();
                if ime::set_ime_symbol(target, symbol) {
                    self.st.input.symbol = symbol;
                    self.after(Tick::Input, 180);
                    self.dirty |= topic::NET | topic::POWER | topic::VIEW;
                }
            }
            Act::Url(u) => {
                self.expect();
                self.close(false);
                let shot = u.starts_with("ms-screenclip:");
                util::thread("open", move || {
                    if shot {
                        // Our own panel should not be in the picture.
                        std::thread::sleep(Duration::from_millis(350));
                    }
                    util::open(&u);
                });
            }
            Act::Reveal(p) => {
                self.expect();
                self.close(false);
                util::thread("open", move || util::reveal(&p));
            }
            Act::Copy(t) => {
                if self.copy(&t) {
                    self.close(true);
                    self.say(tr("Copied"), &t);
                }
            }
            Act::Town(t) => {
                self.st.drafts.insert(Field::Town, TextBox::default());
                self.set_field(None);
                self.set(|c| c.weather.town = Some(t));
            }
            Act::Set(f) => {
                self.set(|c| f(c));
                // A quiet switch or the theme, flipped from the Search list: the row follows.
                if self.refresh_search() {
                    self.dirty |= topic::SEARCH;
                }
            }
            Act::Autostart(on) => {
                if let Err(e) = crate::install::set_autostart(on) {
                    self.say(tr("That did not work"), &e.message());
                }
                self.st.autostart = crate::install::autostart();
                self.dirty |= topic::VIEW;
            }
            Act::Claude(to) => {
                let done = if to == Claude::Code { crate::install::claude_setup() } else { crate::install::claude_undo() };
                match &done {
                    Ok(()) if to == Claude::Code => self.say("Claude Code", tr("Connected. The limits appear after its next answer.")),
                    Ok(()) => {}
                    Err(e) => self.say(tr("That did not work"), e),
                }
                if done.is_ok() || to == Claude::Off {
                    self.set(|c| c.ai.claude = to != Claude::Off);
                }
                self.after(Tick::Limits, 0);
                self.st.claude_ready = crate::install::claude_ready();
                self.dirty |= topic::VIEW | topic::LIMITS;
            }
            Act::LookForUpdate => self.look_for_update(),
            Act::Update => {
                if let (Some(r), false) = (self.st.update.newer().cloned(), self.st.update.busy()) {
                    self.st.update.stage = Stage::Fetching(0.0);
                    self.dirty |= topic::UPDATE;
                    crate::update::fetch(&self.link, r, self.run.trial);
                }
            }
            Act::ColorPicker => {
                self.close(false);
                crate::pick::colour(&self.link);
            }
            Act::Quit => self.quit(),
            Act::RestartExplorer => util::thread("explorer", || {
                let mut pids: Vec<u32> = taskbar::explorer_bars().into_iter().map(wins::pid).collect();
                pids.dedup();
                for p in pids {
                    wins::end(p);
                }
                // Windows usually starts it again by itself.
                std::thread::sleep(Duration::from_secs(3));
                if taskbar::explorer_bars().is_empty() {
                    util::run("explorer.exe", "", false);
                }
            }),
        }
    }

    fn windows_of(&self, id: &str, monitor: isize) -> Vec<isize> {
        self.st.windows_on(id, monitor).iter().map(|w| w.hwnd).collect()
    }
    /// A click on an app: start it, bring it forward, put it away, or go to its next window.
    fn app(&mut self, id: &str, monitor: isize) {
        let w = self.windows_of(id, monitor);
        let front = w.iter().position(|h| *h == self.st.active);
        let away = front.is_some_and(|i| self.st.wins.iter().any(|x| x.hwnd == w[i] && x.minimized));
        let Some(first) = w.first().copied() else {
            return self.launch(id.to_string(), false);
        };
        match front.filter(|_| !away) {
            Some(i) if w.len() == 1 => {
                self.close(false);
                self.poke(id, Poke::Dip);
                wins::minimize(w[i]);
            }
            Some(_) => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                // The one at the very back comes next, so clicking again goes through all of them.
                wins::activate(*w.last().unwrap());
            }
            None => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                wins::activate(first);
            }
        }
    }
    /// A click on something an app said: bring it forward. Unlike a click on its icon, this never puts it away.
    fn show(&mut self, id: &str) {
        // On whatever screen it is.
        let all: Vec<isize> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd).is_some_and(|o| o == id)).map(|w| w.hwnd).collect();
        let Some(w) = smooth_core::tasks::to_show(&all, self.st.active) else {
            return self.launch(id.to_string(), false);
        };
        self.close(false);
        self.poke(id, Poke::Hop(STEP));
        wins::activate(w);
    }
    fn launch(&mut self, id: String, admin: bool) {
        self.expect();
        self.close(false);
        self.starts(&id);
        util::thread("launch", move || {
            apps::launch(&id, admin);
        });
    }
    fn timer(&mut self, secs: i64, focus: bool) {
        self.st.timer = Some(Timer { total: secs, ends: Instant::now() + Duration::from_secs(secs.max(1) as u64), paused: None, focus });
        self.cancel(Tick::Second);
        self.dirty |= topic::TIMER;
        if matches!(self.panel(), Some(What::Start | What::Search)) {
            self.close(true);
        }
    }
    fn dismiss(&mut self, id: u32) {
        if id != 0 {
            self.to.notes(notify::Cmd::Remove(id));
            self.st.notes.retain(|n| n.id != id);
        }
        if self.st.toast.as_ref().is_some_and(|t| t.note.id == id) {
            self.st.toast = None;
        }
        self.dirty |= topic::NOTES;
    }
    fn tray_icon(&mut self, i: usize, at: At, c: tray::Click) {
        // Keyboard users can have their pointer on an entirely different monitor.
        if let (Some(t), Some(screen)) = (self.st.tray.get(i).cloned(), self.screen(at.monitor)) {
            if let Some(program) = t.synthetic.clone() {
                // A recovered icon has no tray window of its own: a click focuses its program (or starts it again,
                // which makes programs like ZeroTier's tray UI register afresh), and a right click offers to pin it.
                if c == tray::Click::Right {
                    self.open_menu(What::Menu(Menu::Tray(None, t.pin_key.clone())), at.monitor, at.x, at.y);
                } else if let Some(w) = self.lister.list().into_iter().find(|w| w.exe.eq_ignore_ascii_case(&program)) {
                    wins::activate(w.hwnd);
                } else {
                    util::thread("background app", move || {
                        let _ = util::run(&program, "", false);
                    });
                }
                return;
            }
            let point = |x: f32, y: f32| (screen.m.x + (x * screen.scale).round() as i32, screen.m.y + (y * screen.scale).round() as i32);
            let (x, y) = point(at.x, at.y);
            let ((left, top), (right, bottom)) = (point(at.from.x, at.from.y), point(at.from.right(), at.from.bottom()));
            // Some programs open their menu with the left button too.
            if c == tray::Click::Right || self.shown.panel.is_none() {
                self.begin_tray_menu(screen.input, t.hwnd, tray::owner_pid(&t));
            }
            tray::click(&t, c, x, y, RECT { left, top, right, bottom });
        }
    }
    pub fn copy(&self, t: &str) -> bool {
        // Automatic checks leave the user's clipboard alone.
        if self.run.hands_off {
            return true;
        }
        clipboard::write(self.link_host(), &clipboard::Clip::Text(t.into()))
    }
    fn todos_changed(&mut self) {
        self.unsaved.todos = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::LISTS;
    }
    /// Remember the result that was applied. Does nothing when history is switched off or the action is not repeatable.
    pub fn remember_search(&mut self, h: &Hit) {
        if !self.st.cfg.search.history || self.panel() != Some(&What::Search) {
            return;
        }
        let Some(item) = crate::search::HistoryItem::from_hit(h) else { return };
        if crate::search::remember(&mut self.st.search_history, item) {
            self.unsaved.history = true;
            self.after(Tick::Save, 500);
            self.dirty |= topic::SEARCH;
        }
    }
    fn events_changed(&mut self) {
        self.unsaved.own = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::AGENDA;
    }

    /// Enter in a field, or the button next to it.
    pub fn submit(&mut self, f: Field) {
        let text = self.st.draft(f).trim().to_string();
        let clear = |a: &mut App| {
            a.st.drafts.insert(f, TextBox::default());
            a.dirty |= topic::EDIT;
        };
        match f {
            Field::Search | Field::Filter | Field::Clips => {}
            Field::Todo | Field::Agenda => {
                let today = self.st.today();
                // On another day's page a day has to be named only to mean a different one.
                let page = if f == Field::Agenda { self.st.day } else { today };
                let Some(e) = quickadd::parse(&text, today, page) else { return };
                let day = e.day;
                match (f, e.minutes) {
                    (Field::Todo, None) => {
                        self.st.todos.push(Todo { text: e.title, done: false, day });
                        self.todos_changed();
                    }
                    (_, m) => {
                        self.st.own.push(OwnEvent { title: e.title, start: day.at(m.unwrap_or(0)) });
                        self.events_changed();
                        if f == Field::Todo {
                            self.st.day = day;
                        }
                    }
                }
                clear(self);
            }
            Field::Timer => {
                if let Some(s) = quickadd::duration(&text) {
                    clear(self);
                    self.set_field(None);
                    self.timer(s, false);
                }
            }
            Field::WifiPassword => {
                if let Some(ssid) = self.st.wifi_ask.take() {
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, Some(self.st.draft(f).to_string())));
                }
                clear(self);
                self.set_field(None);
                self.dirty |= topic::VIEW;
            }
            Field::Town => {
                if let Some(t) = self.st.towns.first().cloned() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| c.weather.town = Some(t));
                }
            }
            Field::Calendar => {
                let url = text.replacen("webcal://", "https://", 1);
                if url.starts_with("http://") {
                    self.say(tr("Only addresses that start with https:// work"), "");
                } else if url.starts_with("https://") {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.feeds.calendars.contains(&url) {
                            c.feeds.calendars.push(url)
                        }
                    });
                }
            }
            Field::Limits => {
                // Explorer copies paths in quotes.
                let from = text.trim().trim_matches('"').to_string();
                if from.starts_with("http://") {
                    self.say(tr("Only addresses that start with https:// work"), "");
                } else if from.starts_with("https://") || std::path::Path::new(&from).is_file() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.ai.sources.contains(&from) {
                            c.ai.sources.push(from)
                        }
                    });
                } else if !from.is_empty() {
                    self.say(tr("There is no such file"), &from);
                }
            }
            Field::Name | Field::Font | Field::DateFormat | Field::Github => self.set_field(None),
            Field::TileAlias => {
                // An alias is a short word without the `@`; another tile with the same alias leaves it.
                let alias: String = crate::views::start::tidy_alias(&text).chars().take(16).collect();
                if let Some(i) = self.st.tile_edit.take() {
                    let mut v = crate::views::start::tiles(&self.st);
                    if i < v.len() {
                        if !alias.is_empty() {
                            for (k, t) in v.iter_mut().enumerate() {
                                if k != i && crate::views::start::tidy_alias(&t.alias) == alias {
                                    t.alias.clear();
                                }
                            }
                        }
                        v[i].alias = alias;
                        self.save_tiles(v);
                    }
                }
                self.st.drafts.insert(Field::TileAlias, TextBox::default());
                self.set_field(None);
                self.dirty |= topic::VIEW | topic::SEARCH;
            }
            Field::TileName => {
                // A folder's own name; empty falls back to the built-in "Folder" label.
                let name: String = text.chars().take(40).collect();
                if let Some(i) = self.st.tile_edit.take() {
                    let mut v = crate::views::start::tiles(&self.st);
                    if i < v.len() && v[i].kind == smooth_core::config::TileKind::Folder {
                        v[i].name = name;
                        self.save_tiles(v);
                    }
                }
                self.st.drafts.insert(Field::TileName, TextBox::default());
                self.set_field(None);
                self.dirty |= topic::VIEW | topic::SEARCH;
            }
            Field::Module => {
                // Enter in a module's line asks it again with the new words.
                self.module_fetch();
            }
            Field::EngineKey | Field::EngineName | Field::EngineUrl => {
                // Enter in any of the three lines adds the engine, when the keyword and the address are there.
                let (key, name, url) = (self.st.draft(Field::EngineKey).trim().to_string(), self.st.draft(Field::EngineName).trim().to_string(), self.st.draft(Field::EngineUrl).trim().to_string());
                if key.is_empty() && url.is_empty() {
                    return;
                }
                match smooth_core::search::WebEngine::build(&key, &name, &url) {
                    Ok(engine) => {
                        if self.st.cfg.search.engines.iter().any(|e| e.keyword.to_lowercase() == engine.keyword.to_lowercase()) {
                            self.say(tr("That keyword is already taken"), &engine.keyword);
                        } else {
                            for f in [Field::EngineKey, Field::EngineName, Field::EngineUrl] {
                                self.st.drafts.insert(f, TextBox::default());
                            }
                            self.set_field(None);
                            self.set(|c| c.search.engines.push(engine));
                            self.dirty |= topic::EDIT | topic::VIEW;
                        }
                    }
                    Err(smooth_core::search::EngineError::Keyword) => self.say(tr("Keyword must be one word without a leading sign"), &key),
                    Err(smooth_core::search::EngineError::Address) => self.say(tr("Address must start with http:// or https://"), &url),
                }
            }
        }
    }
    /// Fields that hold a setting take effect when they are left.
    pub fn commit_field(&mut self) {
        let Some(f) = self.st.field else { return };
        let t = self.st.draft(f).trim().to_string();
        match f {
            Field::Name => self.set(|c| c.general.name = t),
            Field::Font => self.set(|c| c.look.font = t),
            Field::DateFormat => self.set(|c| c.look.date_format = t),
            Field::Github => {
                // A pasted address of the profile is fine too.
                let name = t.trim_end_matches('/').rsplit(['/', '@']).next().unwrap_or("").to_string();
                self.set(|c| c.feeds.github = name)
            }
            _ => {}
        }
    }

    /// The colour under the pointer, and the click that takes it.
    pub fn picked(&mut self, p: Option<(smooth_core::color::Color, i32, i32, bool)>) {
        self.shown.picker = None;
        self.dirty |= topic::VIEW;
        let Some((c, x, y, taken)) = p else { return };
        let hex = c.hex();
        if taken {
            self.copy(&hex);
            self.keep(StashKind::Text(hex.clone()));
            self.say(tr("Copied"), &hex);
        } else {
            self.cursor_tip(hex, x, y);
        }
    }

    /// To-dos ticked off before today have done their duty.
    pub fn tidy(&mut self) {
        let today = self.st.today();
        self.st.todos.retain(|t| !(t.done && t.day < today));
        let old = self.st.now - 90 * 86400;
        self.st.own.retain(|e| e.start > old);
    }
}
