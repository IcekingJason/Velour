//! The bar: the islands and the pill at rest.
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::Align;
use smooth_core::agents::{Phase, Source};
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Ai, ControlCenterStyle, Count, Detail, DiskShows, Island, Number};
use smooth_core::date::{countdown, minutes, Date};
use smooth_core::feeds::Sky;
use smooth_core::i18n::{plural, span, tr, weekday_short};
use smooth_core::usage::Window;
use smooth_core::{rect, Rect};

pub const H: f32 = 40.0;
pub const PILL_H: f32 = 46.0;
pub const SLOT: f32 = 42.0;
/// The sprite of the mark, among those of the apps.
const START: &str = "start:";
/// The sprite of the two-tone Apps sign shown when the apps island has no icons.
const APPS_SIGN: &str = "apps-sign:";
/// The sprite of the magnifier on the Search button.
const FIND: &str = "search:";
/// The sprite of the monitor on the Show desktop button.
const DESK: &str = "show-desktop:";
/// The sprite of the list on the background apps (tray) button.
const TRAY_BUTTON: &str = "background:";
/// The sprite of the keyboard on the optional touch keyboard button.
const KEYS: &str = "touch-keyboard:";
/// The sprite of the input method mark on the optional input button.
const INPUT: &str = "input:";
/// The picture of a screenshot in the pill.
const SHOT_H: f32 = 34.0;
const SHOT_GAP: f32 = 6.0;
pub const SHOT_ROUND: f32 = 10.0;
pub const CODE_SIZE: (f32, f32) = (400.0, 196.0);

/// Lays things out from left to right. Without a painter it only measures.
struct Flow<'u, 'a, 'p> {
    ui: Option<&'u mut Ui<'a, 'p>>,
    sh: &'u Shared,
    c: Palette,
    x: f32,
    h: f32,
}
impl<'a, 'p> Flow<'_, 'a, 'p> {
    fn add(&mut self, w: f32, f: impl FnOnce(&mut Ui<'a, 'p>, Rect)) {
        let r = rect(self.x, 0.0, w, self.h);
        if let Some(ui) = &mut self.ui {
            f(ui, r);
        }
        self.x += w;
    }
    fn gap(&mut self, w: f32) {
        self.x += w;
    }
    fn text(&mut self, s: &str, size: f32, weight: u16, col: Color) {
        self.sized(s, s, size, weight, col);
    }
    /// Text in the space `like` would take, so that the island does not twitch with every digit.
    fn sized(&mut self, s: &str, like: &str, size: f32, weight: u16, col: Color) {
        let w = self.sh.measure(s, size, weight, None).0.max(self.sh.measure(like, size, weight, None).0).ceil() + 1.0;
        self.add(w, |ui, r| ui.text(s, r, size, weight, col));
    }
    fn icon(&mut self, glyph: char, size: f32, col: Color) {
        self.add(size + 2.0, |ui, r| ui.p.icon(glyph, r, size, col));
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, i: Island) -> (f32, f32) {
    let h = if i == Island::Pill { pill_height(st) } else { H };
    let mut f = Flow { ui: None, sh, c: st.pal, x: 0.0, h };
    island(&mut f, st, ctx, i);
    (f.x.ceil(), h)
}
pub fn pill_height(st: &State) -> f32 {
    match st.pill() {
        Pill::Toast => 62.0,
        _ => PILL_H,
    }
}
pub fn draw(ui: &mut Ui, i: Island) {
    let (st, ctx, c, h) = (ui.st, ui.ctx, ui.c, ui.p.area().h);
    let sh = ui.p.shared();
    if let Some(whole) = whole(st, i) {
        let a = ui.p.area();
        let s = ui.spot(a, &whole.0, a.h / 2.0, whole.1);
        s.alt = Act::Open(What::Menu(Menu::Bar));
        if i == Island::Input {
            s.alt = Act::Open(What::Menu(Menu::Input));
        }
        s.detail = detail(st, i);
        s.take = st.shot.map(|s| s.id).filter(|_| i == Island::Pill && st.pill() == Pill::Shot);
        // Without words on it, it says them when pointed at.
        s.tip = match i {
            Island::Ai if st.cfg.ai.detail == Detail::Rings && st.cfg.ai.number != Number::Trio => Some(s.detail.clone()),
            Island::Input => Some(if s.detail.is_empty() { s.label.clone() } else { s.detail.clone() }),
            Island::ShowDesktop | Island::Search | Island::Background | Island::TouchKeyboard => Some(s.label.clone()),
            _ => None,
        };
        // The Search, Show desktop, background apps, touch keyboard and input buttons are pure icons now, with the
        // sprite giving way when each is pressed.
        s.pic = match i {
            Island::Search => Some(FIND.into()),
            Island::ShowDesktop => Some(DESK.into()),
            Island::Background => Some(TRAY_BUTTON.into()),
            Island::TouchKeyboard => Some(KEYS.into()),
            Island::Input => Some(INPUT.into()),
            _ => None,
        };
    }
    island(&mut Flow { ui: Some(ui), sh, c, x: 0.0, h }, st, ctx, i);
}

/// What an island says, in words.
fn detail(st: &State, i: Island) -> String {
    let s = &st.stats;
    match i {
        Island::Memory if s.mem_total > 0 => format!("{}, {}", percent(s.mem_used as f32 / s.mem_total as f32), bytes(s.mem_used)),
        Island::Cpu => percent(s.cpu),
        Island::Disk => s.disks.first().map_or(String::new(), |d| match st.cfg.bar.disk {
            DiskShows::Free => format!("{}: {}", d.letter, tr("{} free").replace("{}", &bytes(d.free))),
            DiskShows::Activity => format!("{}: {}", d.letter, tr("{} active").replace("{}", &percent(d.busy))),
        }),
        Island::Network => format!("{} {}, {} {}", tr("Download"), speed(s.down), tr("Upload"), speed(s.up)),
        Island::Ai => {
            let cfg = &st.cfg.ai;
            let all: Vec<_> = if cfg.number == Number::Trio {
                let labels = [tr("Rolling"), tr("Week"), tr("Month")];
                st.accounts
                    .iter()
                    .zip(smooth_core::usage::seats(cfg, &st.accounts))
                    .filter(|x| x.1 == smooth_core::config::Seat::Bar)
                    .filter_map(|(p, _)| {
                        let parts: Vec<_> = p.trio(utc(st)).iter().zip(labels).filter_map(|(w, l)| Some(format!("{l} {}", percent(cfg.shown(w.as_ref()?.used / 100.0))))).collect();
                        (!parts.is_empty()).then(|| format!("{} {}", p.name, parts.join(", ")))
                    })
                    .collect()
            } else {
                on_bar(st).map(|(p, w)| format!("{} {}", p.name, percent(st.cfg.ai.shown(w.used / 100.0)))).collect()
            };
            let what = if cfg.count == Count::Left && !all.is_empty() { format!("{} ", tr("Left:")) } else { String::new() };
            what + &all.join(", ")
        }
        Island::ScreenTime => span(st.screen.total(Date::of(st.now))),
        Island::Weather => st.weather.as_ref().map(|w| degrees(st, w.temp)).unwrap_or_default(),
        Island::Search => tr("Search apps, files and the web").into(),
        Island::Input => {
            let layout = st.input.layouts.iter().find(|l| l.hkl == st.input.active).map(|l| l.name.clone()).unwrap_or_default();
            let mode = if st.input.has_ime {
                if st.input.native {
                    Some(tr("Native input"))
                } else {
                    Some(tr("Direct input"))
                }
            } else {
                None
            };
            let extra = [(st.input.has_ime && st.input.full_shape).then_some(tr("Full width")), (st.input.has_ime && st.input.symbol).then_some(tr("Chinese punctuation"))];
            [Some(layout), mode.map(str::to_string), extra[0].map(str::to_string), extra[1].map(str::to_string)].into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")
        }
        _ => String::new(),
    }
}

/// Islands that are one big button: what they are called and what they open.
fn whole(st: &State, i: Island) -> Option<(String, Act)> {
    let w = |s: &'static str| Some((tr(s).to_string(), Act::Toggle(What::Widget(i))));
    match i {
        Island::Pill => Some(match st.pill() {
            Pill::Toast => {
                let t = st.toast.as_ref()?;
                (
                    format!("{}: {}. {}", t.note.app, t.note.title, t.note.body),
                    match &t.to {
                        To::Sender => Act::NoteOpen(t.note.id),
                        To::Agent(source, id) => Act::Agent(*source, id.clone()),
                        To::Update => Act::Open(What::Update),
                    },
                )
            }
            Pill::Agents => match st.busy_agents()[..] {
                [a] => (format!("{}: {}", a.title, doing(a.phase)), Act::Agent(a.source, a.id.clone())),
                _ => {
                    let list = st.busy_agents();
                    let source = list.first().map(|a| a.source);
                    let same = |s: Source| list.iter().all(|a| a.source == s);
                    let label = match source {
                        Some(Source::OpenCode) if same(Source::OpenCode) => "OpenCode",
                        Some(Source::T3) if same(Source::T3) => "T3 Code",
                        _ => tr("Agents"),
                    };
                    let act = source.and_then(|s| st.agent_app(s)).map_or(Act::Toggle(What::Home), |a| Act::App(a.id.clone()));
                    (label.into(), act)
                }
            },
            Pill::Shot => (tr("Screenshot").into(), Act::Open(What::Shot)),
            Pill::Code => (format!("{}: {}", tr("Copy"), st.code.as_ref()?.digits), Act::CopyCode),
            Pill::Media => (st.track.as_ref().map(|t| format!("{} – {}", t.title, t.artist))?, Act::Toggle(What::Home)),
            _ => (tr("Home").to_string(), Act::Toggle(What::Home)),
        }),
        Island::Memory => w("Memory"),
        Island::Cpu => w("Processor"),
        Island::Disk => w("Disks"),
        Island::Network => w("Network"),
        Island::Ai => w("AI limits"),
        Island::Github => w("GitHub"),
        Island::ScreenTime => w("Screen time"),
        Island::Wallpaper => w("Wallpaper"),
        Island::Weather => Some((tr("Weather").into(), Act::Toggle(What::Weather))),
        Island::ShowDesktop => Some((super::settings::island_name(i).into(), Act::ShowDesktop)),
        // The search box on the bar: a click grows the Search panel out of it (or opens it above, when panels float).
        Island::Search => Some((tr("Search").into(), Act::Toggle(What::Search))),
        Island::Status | Island::Start | Island::Apps | Island::Tray => None,
        // The background apps panel is its own small anchored panel, outside quick settings.
        Island::Background => Some((tr("Apps in the background").into(), Act::Toggle(What::Background))),
        // Optional buttons: the touch keyboard, and the input method that toggles the IME mode, or switches to the
        // next layout when there is no IME. Right click lists every layout and the IME mode and sub-modes.
        Island::TouchKeyboard => Some((tr("Touch keyboard").into(), Act::TouchKeyboard)),
        Island::Input => Some((tr("Input method").into(), Act::InputToggle)),
    }
}

/// The colour of a limit's arc and its track on the bar. Past the guide of an even pace until the reset, the arc
/// leans towards amber just as the bars in the AI limits panel do.
fn ring_colors(c: &Palette, w: &Window, now: i64, base: Color) -> (Color, Color) {
    let v = (w.used / 100.0).clamp(0.0, 1.0);
    let ahead = w.gone(now).is_some_and(|g| v > g + 1e-4);
    let col = if ahead && v <= 0.8 { base.mix(c.warn, 0.45) } else { base };
    let track = if ahead || v > 0.8 { col.alpha(0.3) } else { c.track };
    (col, track)
}

/// One ring of an account in `Number::Trio`: the arc shows what the setting asks for (what is left or what is
/// used), while the colour still follows how much has been used so a nearly spent limit stays amber or red.
fn trio_ring(ai: &Ai, c: &Palette, w: &Window, now: i64) -> (f32, Color, Color) {
    let v = (w.used / 100.0).clamp(0.0, 1.0);
    let (col, track) = ring_colors(c, w, now, load_color(c, v));
    (ai.shown(v), col, track)
}

/// One account's three concentric rings for `Number::Trio`: rolling outside, week in the middle, month inside. A slot
/// the account has no window for leaves its ring out.
fn trio_glyph(ui: &Ui, r: Rect, trio: &[Option<Window>; 3], ai: &Ai) {
    let c = ui.c;
    let now = utc(ui.st);
    for (i, (radius, width)) in [(10.4, 2.2), (7.0, 2.2), (3.7, 2.2)].into_iter().enumerate() {
        let Some(w) = &trio[i] else { continue };
        let (shown, col, track) = trio_ring(ai, &c, w, now);
        ui.p.ring(r.cx(), r.cy(), radius, width, shown, col, track);
    }
}

/// The three numbers of `Number::Trio` in ring order, skipping the rings an account does not have.
fn trio_numbers(st: &State, trio: &[Option<Window>; 3]) -> String {
    trio.iter().filter_map(|w| Some(percent(st.cfg.ai.shown(w.as_ref()?.used / 100.0)))).collect::<Vec<_>>().join(" / ")
}

/// The accounts shown on the bar that have at least one of the rolling, week and month windows.
fn trio_on_bar(st: &State) -> Vec<(&smooth_core::usage::Plan, [Option<Window>; 3])> {
    let now = utc(st);
    st.accounts
        .iter()
        .zip(smooth_core::usage::seats(&st.cfg.ai, &st.accounts))
        .filter(|x| x.1 == smooth_core::config::Seat::Bar)
        .filter_map(|(p, _)| {
            let trio = p.trio(now);
            trio.iter().any(|w| w.is_some()).then_some((p, trio))
        })
        .take(3)
        .collect()
}

/// The AI accounts on the bar, each with the limit that stands for it.
fn on_bar(st: &State) -> impl Iterator<Item = (&smooth_core::usage::Plan, smooth_core::usage::Window)> {
    let seats = smooth_core::usage::seats(&st.cfg.ai, &st.accounts);
    st.accounts.iter().zip(seats).filter(|x| x.1 == smooth_core::config::Seat::Bar).filter_map(|(p, _)| Some((p, p.main(st.cfg.ai.number, utc(st))?)))
}

pub fn percent(v: f32) -> String {
    smooth_core::i18n::percent((v.clamp(0.0, 1.0) * 100.0).round() as u32)
}
pub fn load_color(c: &Palette, v: f32) -> Color {
    if v > 0.92 {
        c.bad
    } else if v > 0.8 {
        c.warn
    } else {
        c.accent
    }
}
/// The empty part next to it. That is all there is to see of a limit with nothing left, so it has to say so.
pub fn load_track(c: &Palette, v: f32) -> Color {
    if v > 0.8 {
        load_color(c, v).alpha(0.3)
    } else {
        c.track
    }
}
/// How far a limit is used, in words.
pub fn limit(ai: &Ai, used: f32) -> String {
    let p = percent(ai.shown(used / 100.0));
    match ai.count {
        Count::Left => tr("{} left").replace("{}", &p),
        Count::Used => p,
    }
}
pub fn speed(v: f64) -> String {
    format!("{}{}", bytes(v as u64), tr("/s"))
}

fn gauge(f: &mut Flow, v: f32, glyph: char) {
    let c = f.c;
    f.add(24.0, |ui, r| {
        ui.p.ring(r.cx(), r.cy(), 11.0, 2.4, v, load_color(&c, v), c.track);
        ui.p.icon(glyph, r, 10.0, c.dim);
    });
}

pub fn sky_glyph(s: Sky, day: bool) -> &'static str {
    match s {
        Sky::Clear if day => "☀️",
        Sky::Clear => "🌙",
        Sky::Partly if day => "⛅",
        Sky::Partly | Sky::Cloudy => "☁️",
        Sky::Fog => "🌫️",
        Sky::Rain => "🌧️",
        Sky::Snow => "🌨️",
        Sky::Storm => "⛈️",
    }
}
pub fn degrees(st: &State, t: f32) -> String {
    let t = if st.cfg.weather.units == smooth_core::config::Units::Fahrenheit { t * 1.8 + 32.0 } else { t };
    format!("{}°", t.round() as i32)
}
pub fn net_glyph(st: &State) -> char {
    let n = &st.net;
    if n.name.is_empty() {
        g::OFFLINE
    } else if n.wireless {
        g::WIFI[n.bars.min(4) as usize]
    } else {
        g::ETHERNET
    }
}
pub fn volume_glyph(st: &State) -> char {
    let s = &st.sound;
    match (s.volume * 100.0) as u32 {
        _ if s.muted => g::MUTE,
        0 => g::VOLUME[0],
        1..=33 => g::VOLUME[1],
        34..=66 => g::VOLUME[2],
        _ => g::VOLUME[3],
    }
}
pub fn battery_glyph(b: &smooth_platform::power::Battery) -> char {
    let i = (b.percent as usize + 5) / 10;
    if b.plugged {
        g::CHARGING[i.min(10)]
    } else {
        g::BATTERY[i.min(10)]
    }
}

/// The circular three-in-one status control: one round button holding a single smart glyph, wrapped in an open ring.
/// Its upper arc fills with the actual volume level and the arc in its bottom gap fills with the battery level.
/// Hovering shows all three readings in its tooltip; clicking opens Quick settings.
fn status_dial(ui: &mut Ui, st: &State, r: Rect) {
    let c = ui.c;
    let (cx, cy) = (r.cx(), r.cy());
    let level = st.battery.as_ref().map_or(0.0, |b| (b.percent as f32 / 100.0).clamp(0.0, 1.0));
    let volume = if st.sound.muted { 0.0 } else { st.sound.volume.clamp(0.0, 1.0) };
    // No outer disc or border: the arcs and the single glyph float directly on the island glass.
    // Upper arc: a faint track with the real volume level drawn on it. The bottom gap stays clear for the battery.
    let ring = 12.6;
    let (top_from, top_span) = (0.65, 0.70);
    ui.p.arc(cx, cy, ring, 2.0, top_from, top_from + top_span, c.track);
    if volume > 0.002 {
        ui.p.arc(cx, cy, ring, 2.0, top_from, top_from + top_span * volume, c.text.alpha(0.82));
    }
    // Bottom arc: separated from the upper arc on both sides, filled from left to right with the battery level.
    let (from, span) = (0.42, 0.16);
    ui.p.arc(cx, cy, ring, 2.6, from, from + span, c.track);
    if level > 0.0 {
        let col = match st.battery.as_ref() {
            Some(b) if b.percent <= 10 && !b.plugged => c.bad,
            Some(b) if b.percent <= 20 && !b.plugged => c.warn,
            _ => c.good,
        };
        ui.p.arc(cx, cy, ring, 2.6, from + span * (1.0 - level), from + span, col);
    }
    // One glyph in the middle, chosen by what is happening: the speaker while muted or while the volume is being
    // changed, the network otherwise. The tooltip still gives all three readings.
    let show_volume = st.sound.muted || st.volume_until.is_some_and(|t| t > std::time::Instant::now());
    let glyph = if show_volume { volume_glyph(st) } else { net_glyph(st) };
    let col = if show_volume {
        if st.sound.muted {
            c.dim
        } else {
            c.text
        }
    } else if st.net.online {
        c.text
    } else {
        c.dim
    };
    ui.p.icon(glyph, rect(cx - 8.5, cy - 9.0, 17.0, 17.0), 14.5, col);
    // Hover tells the readings that the default style spells out.
    let net = if st.net.name.is_empty() { tr("Not connected").to_string() } else { st.net.name.clone() };
    let sound = if st.sound.muted { tr("Muted").to_string() } else { percent(st.sound.volume) };
    let mut parts = vec![format!("{}: {net}", tr("Network")), format!("{}: {sound}", tr("Sound"))];
    if let Some(b) = &st.battery {
        let p = smooth_core::i18n::percent(b.percent);
        parts.push(if b.charging { format!("{}: {p}, {}", tr("Battery"), tr("Charging")) } else { format!("{}: {p}", tr("Battery")) });
    }
    let detail = parts.join(" · ");
    let s = ui.spot(rect(cx - 16.0, cy - 16.0, 32.0, 32.0), tr("Quick settings"), 16.0, Act::Toggle(What::Quick(Quick::Main)));
    s.alt = Act::Open(What::Menu(Menu::Bar));
    s.detail = detail.clone();
    s.tip = Some(detail);
}

fn pinned_tray(st: &State) -> impl Iterator<Item = usize> + '_ {
    st.cfg.bar.tray_pins.iter().filter_map(|key| st.tray.iter().position(|t| t.available() && t.pin_key == *key))
}

fn tray(f: &mut Flow, st: &State, ctx: Ctx) {
    let pins: Vec<_> = pinned_tray(st).collect();
    if pins.is_empty() {
        return;
    }
    let slots = ((ctx.w * 0.18 / 32.0) as usize).max(2);
    let visible = if pins.len() > slots { slots - 1 } else { pins.len() };
    f.gap(5.0);
    for &i in &pins[..visible] {
        f.add(32.0, |ui, r| super::quick::tray_icon(ui, i, r.center(32.0, 32.0)));
    }
    if visible < pins.len() {
        f.add(36.0, |ui, r| {
            let q = r.center(36.0, 32.0);
            ui.center(&format!("+{}", pins.len() - visible), q, 12.0, 600, ui.c.dim);
            ui.spot(q, tr("In the background"), 11.0, Act::Open(What::Background));
        });
    }
    f.gap(5.0);
}

fn island(f: &mut Flow, st: &State, ctx: Ctx, i: Island) {
    let c = f.c;
    let day = Date::of(st.now);
    match i {
        Island::Pill => return pill(f, st),
        Island::Start => return start_button(f, st),
        Island::Search => return search_button(f, st),
        Island::Background => return background_button(f, st),
        Island::TouchKeyboard => return keyboard_button(f, st),
        Island::Input => return input_button(f, st),
        Island::Apps => return apps(f, st, ctx),
        Island::Weather => return weather_island(f, st),
        Island::Tray => return tray(f, st, ctx),
        Island::ShowDesktop => return desk_button(f, st),
        Island::Status => {
            f.gap(6.0);
            let chunk = |f: &mut Flow, label: &str, detail: String, act: Act, draw: &mut dyn FnMut(&mut Flow)| {
                let from = f.x;
                // The clickable area goes under what is drawn, so reserve it first.
                f.gap(9.0);
                draw(f);
                f.gap(9.0);
                let r = rect(from, 4.0, f.x - from, f.h - 8.0);
                if let Some(ui) = &mut f.ui {
                    let s = ui.spot(r, label, 16.0, act);
                    s.alt = Act::Open(What::Menu(Menu::Bar));
                    s.detail = detail;
                }
            };
            if st.cfg.look.control_center == ControlCenterStyle::Circular {
                // The network, sound and battery icons are one round control: network and sound glyphs inside an
                // open ring, and a contrasting arc along its bottom gap for the battery level.
                if !st.in_use.microphone.is_empty() {
                    f.icon(g::MIC, 13.0, c.warn);
                    f.gap(4.0);
                }
                if !st.in_use.camera.is_empty() {
                    f.icon(g::CAMERA, 13.0, c.good);
                    f.gap(4.0);
                }
                f.gap(3.0);
                f.add(32.0, |ui, slot| status_dial(ui, st, slot.center(32.0, 32.0)));
                f.gap(3.0);
            } else {
                let now = format!("{}, {}", if st.net.name.is_empty() { tr("Not connected") } else { &st.net.name }, percent(st.sound.volume));
                chunk(f, tr("Quick settings"), now, Act::Toggle(What::Quick(Quick::Main)), &mut |f| {
                    if !st.in_use.microphone.is_empty() {
                        f.icon(g::MIC, 13.0, c.warn);
                        f.gap(7.0);
                    }
                    if !st.in_use.camera.is_empty() {
                        f.icon(g::CAMERA, 13.0, c.good);
                        f.gap(7.0);
                    }
                    f.icon(net_glyph(st), 15.0, if st.net.online { c.text } else { c.dim });
                    f.gap(8.0);
                    f.icon(volume_glyph(st), 15.0, if st.sound.muted { c.dim } else { c.text });
                    if let Some(b) = &st.battery {
                        f.gap(8.0);
                        f.icon(battery_glyph(b), 17.0, if b.percent <= 10 && !b.plugged { c.bad } else { c.text });
                        f.gap(3.0);
                        f.sized(&smooth_core::i18n::percent(b.percent), "88%", 12.5, 400, c.dim);
                    }
                });
            }
            // The date follows the pattern chosen under Appearance, or the language when none is set.
            let written = st.date_pattern(day);
            let full = written.clone().unwrap_or_else(|| smooth_core::i18n::long_date(day));
            let short = written.unwrap_or_else(|| format!("{} {}", weekday_short(day.weekday()), day.d));
            let now = full + ", " + &st.clock(minutes(st.now));
            chunk(f, tr("Date and time"), now, Act::Toggle(What::Calendar), &mut |f| {
                f.text(&short, 13.0, 400, c.dim);
                f.gap(7.0);
                f.sized(&st.clock(minutes(st.now)), &st.clock(20 * 60), 13.5, 600, c.text);
            });
            f.gap(6.0);
            return;
        }
        _ => {}
    }
    f.gap(10.0);
    match i {
        Island::Memory => {
            let s = &st.stats;
            let v = if s.mem_total > 0 { s.mem_used as f32 / s.mem_total as f32 } else { 0.0 };
            gauge(f, v, g::MEMORY);
            f.gap(8.0);
            f.sized(&percent(v), "88%", 13.0, 600, c.text);
            f.gap(6.0);
            f.sized(&bytes(s.mem_used), &bytes(s.mem_total), 12.5, 400, c.dim);
        }
        Island::Cpu => {
            let v = st.stats.cpu;
            f.icon(g::CPU, 15.0, c.dim);
            f.gap(7.0);
            f.sized(&percent(v), "88%", 13.0, 600, c.text);
            f.gap(8.0);
            f.add(52.0, |ui, r| {
                let mut h: Vec<f32> = st.cpu.iter().copied().collect();
                while h.len() < 30 {
                    h.insert(0, 0.0);
                }
                ui.p.chart(rect(r.x, 11.0, r.w, r.h - 22.0), &h[h.len() - 30..], 1.6, load_color(&c, v), true);
            });
        }
        Island::Disk => {
            let d = st.stats.disks.first().cloned().unwrap_or_default();
            match st.cfg.bar.disk {
                DiskShows::Free => {
                    let v = if d.total > 0 { 1.0 - d.free as f32 / d.total as f32 } else { 0.0 };
                    gauge(f, v, g::DISK);
                    f.gap(8.0);
                    f.text(&bytes(d.free), 13.0, 600, c.text);
                    f.gap(5.0);
                    f.text(tr("free"), 12.5, 400, c.dim);
                }
                DiskShows::Activity => {
                    gauge(f, d.busy, g::DISK);
                    f.gap(8.0);
                    f.sized(&percent(d.busy), "88%", 13.0, 600, c.text);
                }
            }
        }
        Island::Search => {
            // A small box on the bar: the magnifier and what it is for.
            f.icon(g::SEARCH, 14.0, c.dim);
            f.gap(7.0);
            f.text(tr("Search"), 12.5, 400, c.dim);
        }
        Island::Network => {
            for (glyph, v) in [('↓', st.stats.down), ('↑', st.stats.up)] {
                f.text(&glyph.to_string(), 13.0, 600, c.accent);
                f.gap(4.0);
                f.sized(&speed(v), "88.8 MB/s", 12.5, 400, c.text);
                f.gap(if glyph == '↓' { 8.0 } else { 0.0 });
            }
        }
        Island::Ai => {
            let mut any = false;
            let cfg = &st.cfg.ai;
            // Three rings: every account on the bar shows rolling (outside), week and month (inside) together.
            if cfg.number == Number::Trio {
                let rows = trio_on_bar(st);
                if !rows.is_empty() {
                    if cfg.detail == Detail::Rings {
                        // Only rings: the quiet glyph, one per account, centred like the single ring glyph.
                        f.x = (f.h - 24.0) / 2.0;
                        for (k, (_, trio)) in rows.iter().enumerate() {
                            if k > 0 {
                                f.gap(2.0);
                            }
                            f.add(24.0, |ui, r| trio_glyph(ui, r, trio, cfg));
                        }
                        f.x += (f.h - 24.0) / 2.0;
                        return;
                    }
                    // Numbers: the three values in ring order; names too when asked for.
                    for (k, (p, trio)) in rows.iter().enumerate() {
                        f.gap(if k > 0 { 12.0 } else { 0.0 });
                        f.add(24.0, |ui, r| trio_glyph(ui, r, trio, cfg));
                        f.gap(7.0);
                        if cfg.detail == Detail::Names {
                            f.text(&p.name, 12.5, 400, c.dim);
                            f.gap(5.0);
                        }
                        let text = trio_numbers(st, trio);
                        f.sized(&text, "88% / 88% / 88%", 13.0, 600, c.text);
                    }
                    return;
                }
            }
            if cfg.detail == Detail::Rings && on_bar(st).next().is_some() {
                // One small thing, quiet until a limit is nearly used up. The rest is a click away.
                f.x = (f.h - 24.0) / 2.0;
                let now = utc(st);
                f.add(24.0, |ui, r| {
                    for (i, (_, w)) in on_bar(st).take(3).enumerate() {
                        let v = (w.used / 100.0).clamp(0.0, 1.0);
                        let base = if v > 0.8 { load_color(&c, v) } else { c.dim };
                        let (col, track) = ring_colors(&c, &w, now, base);
                        ui.p.ring(r.cx(), r.cy(), 10.6 - 3.7 * i as f32, 2.3, cfg.shown(v), col, track);
                    }
                });
                f.x += (f.h - 24.0) / 2.0;
                return;
            }
            let now = utc(st);
            for (p, w) in on_bar(st) {
                let v = (w.used / 100.0).clamp(0.0, 1.0);
                let shown = cfg.shown(v);
                let (col, track) = ring_colors(&c, &w, now, load_color(&c, v));
                f.gap(if any { 12.0 } else { 0.0 });
                any = true;
                f.add(20.0, |ui, r| ui.p.ring(r.cx(), r.cy(), 8.5, 3.0, shown, col, track));
                f.gap(7.0);
                if cfg.detail == Detail::Names {
                    f.text(&p.name, 12.5, 400, c.dim);
                    f.gap(5.0);
                }
                f.sized(&percent(shown), "88%", 13.0, 600, c.text);
            }
            if !any {
                f.icon(g::BOLT, 14.0, c.dim);
                f.gap(7.0);
                f.text(tr("AI limits"), 12.5, 400, c.dim);
            }
        }
        Island::Github => {
            let today = st.github.iter().find(|d| d.0 == day).map_or(0, |d| d.2);
            f.icon(g::CODE, 14.0, c.dim);
            f.gap(8.0);
            f.text(&today.to_string(), 13.0, 600, c.text);
            f.gap(5.0);
            f.text(tr("today"), 12.5, 400, c.dim);
            f.gap(9.0);
            for i in (0..7).rev() {
                let level = st.github.iter().find(|d| d.0 == day.add(-i)).map_or(0, |d| d.1);
                f.add(10.0, |ui, r| ui.p.fill(r.center(10.0, 10.0), 3.0, level_color(&c, level)));
                f.gap(if i > 0 { 3.0 } else { 0.0 });
            }
        }
        Island::ScreenTime => {
            for (id, _) in st.screen.top(day, 3) {
                f.add(20.0, |ui, r| ui.picture(&IconRef::App(id), r.center(20.0, 20.0)));
                f.gap(3.0);
            }
            f.gap(5.0);
            f.text(&span(st.screen.total(day)), 13.0, 600, c.text);
        }
        Island::Wallpaper => {
            f.x = 5.0;
            f.add(74.0, |ui, r| {
                let r = r.inset(0.0, 5.0);
                match &st.wallpaper {
                    Some(b) => ui.p.image(b, r, r.h / 2.0, 1.0),
                    None => ui.p.fill(r, r.h / 2.0, c.track),
                }
            });
            f.gap(5.0);
            return;
        }
        _ => {}
    }
    f.gap(14.0);
}

/// Seconds since 1970 in UTC; the state keeps local time.
pub fn utc(_: &State) -> i64 {
    smooth_platform::util::now()
}
pub fn level_color(c: &Palette, level: u8) -> Color {
    match level {
        0 => c.track,
        n => c.accent.alpha([0.35, 0.55, 0.78, 1.0][(n as usize - 1).min(3)]),
    }
}

/// The Start button as an island of its own: a round, two-tone mark that hops and grows under the pointer. It can be
/// dragged anywhere along the bar, away from the apps.
fn start_button(f: &mut Flow, st: &State) {
    let icon = st.cfg.bar.icon_size;
    // The whole island is a 40 px circle, like the desktop and AI buttons; the spot is that circle so pressing
    // anywhere on it gives way and glows.
    f.add(H, |ui, r| {
        ui.out.sprites.push(Sprite { key: START.into(), r: r.center(icon, icon), draw: Drawn::Mark, magnify: true });
        let s = ui.spot(r, tr("Start"), r.h / 2.0, Act::Toggle(What::Start));
        s.alt = Act::Open(What::Menu(Menu::Power));
        s.pic = Some(START.into());
        s.tip = Some(tr("Start").into());
    });
}

/// The Search button: a pure icon in the same round, two-tone manner as Start — the lens in the accent, the handle in
/// its companion tone. No words beside it; the tooltip, the screen reader and its detail say what it is for.
fn search_button(f: &mut Flow, st: &State) {
    let icon = st.cfg.bar.icon_size;
    f.add(H, |ui, r| {
        ui.out.sprites.push(Sprite { key: FIND.into(), r: r.center(icon, icon), draw: Drawn::Search, magnify: true });
    });
}

/// The button for apps in the background: a filled two-tone list in a circle like Start and Search. Its panel opens
/// anchored to it and is never pulled to the middle by the floating-panel setting.
fn background_button(f: &mut Flow, st: &State) {
    let icon = st.cfg.bar.icon_size;
    f.add(H, |ui, r| {
        ui.out.sprites.push(Sprite { key: TRAY_BUTTON.into(), r: r.center(icon, icon), draw: Drawn::Tray, magnify: true });
    });
}

/// Show desktop: a filled two-tone monitor in a 40 px circle, the same round button as Start and Search.
fn desk_button(f: &mut Flow, st: &State) {
    let icon = st.cfg.bar.icon_size;
    f.add(H, |ui, r| {
        ui.out.sprites.push(Sprite { key: DESK.into(), r: r.center(icon, icon), draw: Drawn::Desk, magnify: true });
    });
}

/// The optional touch keyboard button: a Fluent keyboard in the same two tones and 40 px circle as the other buttons.
fn keyboard_button(f: &mut Flow, st: &State) {
    let icon = st.cfg.bar.icon_size;
    f.add(H, |ui, r| {
        ui.out.sprites.push(Sprite { key: KEYS.into(), r: r.center(icon, icon), draw: Drawn::Art(Art::Keyboard), magnify: true });
    });
}

/// The optional input method button: a Fluent keyboard in the same two tones and 40 px circle as the other buttons,
/// showing `中` while the IME is in its native mode and `A` for plain letters.
fn input_button(f: &mut Flow, st: &State) {
    let icon = st.cfg.bar.icon_size;
    let native = st.input.has_ime && st.input.native;
    f.add(H, |ui, r| {
        ui.out.sprites.push(Sprite { key: INPUT.into(), r: r.center(icon, icon), draw: Drawn::Input(native), magnify: true });
    });
}

/// The weather island, a component of its own beside the status island: the sky or moon and the temperature, or a
/// quiet placeholder until a town is chosen.
fn weather_island(f: &mut Flow, st: &State) {
    let c = f.c;
    f.gap(12.0);
    if let Some(w) = &st.weather {
        f.text(sky_glyph(w.sky, w.day), 14.0, 400, c.text);
        f.gap(6.0);
        f.text(&degrees(st, w.temp), 13.0, 600, c.text);
    } else {
        f.icon(g::SUN, 14.0, c.dim);
        f.gap(7.0);
        f.text(tr("Weather"), 12.5, 400, c.dim);
    }
    f.gap(12.0);
}

fn apps(f: &mut Flow, st: &State, ctx: Ctx) {
    let c = f.c;
    let icon = st.cfg.bar.icon_size;
    let tasks = st.tasks_on(ctx.monitor);
    if tasks.is_empty() {
        // No apps yet: keep the island useful as a round two-tone All apps sign that opens Start.
        f.add(H, |ui, r| {
            ui.out.sprites.push(Sprite { key: APPS_SIGN.into(), r: r.center(icon, icon), draw: Drawn::Art(Art::Apps), magnify: true });
            let s = ui.spot(r, tr("Start"), r.h / 2.0, Act::Toggle(What::Start));
            s.alt = Act::Open(What::Menu(Menu::Bar));
            s.pic = Some(APPS_SIGN.into());
            s.tip = Some(tr("Start").into());
        });
        return;
    }
    f.gap(5.0);
    let n = tasks.len().min(ctx.apps);
    for t in &tasks[..n] {
        f.add(SLOT, |ui, r| {
            let name = st.app_name(&t.id);
            let on = t.windows.contains(&st.active);
            let alert = st.alert(t);
            let open = if t.windows.is_empty() { String::new() } else { format!(", {}", plural(t.windows.len() as u64, "window", "windows")) };
            let s = ui.spot(r.center(38.0, 34.0), &format!("{name}{open}"), 11.0, Act::App(t.id.clone()));
            s.alt = Act::Open(What::Menu(Menu::App(t.id.clone())));
            s.tip = Some(name.clone());
            s.drag = Some(t.id.clone());
            s.pic = s.drag.clone();
            let icon = rect(r.cx() - icon / 2.0, r.cy() - icon / 2.0 - 1.0, icon, icon);
            let key = st.cfg.bar.icons.get(&t.id).unwrap_or(&t.id);
            let draw = match ui.st.icon(key) {
                Some(b) => Drawn::Icon(b, 1.0),
                // No icon yet (or none at all, on any monitor): the same two-tone All apps sign Start uses.
                None => Drawn::Art(Art::Apps),
            };
            ui.out.sprites.push(Sprite { key: t.id.clone(), r: icon, draw, magnify: true });
            if !t.windows.is_empty() {
                let w = if on {
                    16.0
                } else if t.windows.len() > 1 {
                    9.0
                } else {
                    4.0
                };
                let col = if alert {
                    c.warn
                } else if on {
                    c.accent
                } else {
                    c.faint
                };
                ui.out.sprites.push(Sprite { key: format!("dot:{}", t.id), r: rect(r.cx() - w / 2.0, r.bottom() - 6.0, w, 3.4), draw: Drawn::Dot(col), magnify: false });
            }
        });
    }
    if n < tasks.len() {
        f.add(SLOT, |ui, r| {
            let alert = tasks[n..].iter().any(|t| st.alert(t));
            ui.p.icon(g::MORE, r, 16.0, if alert { c.warn } else { c.dim });
            ui.spot(r.center(36.0, 32.0), tr("More apps"), 11.0, Act::Toggle(What::Widget(Island::Apps)));
        });
    }
    f.gap(5.0);
}

/// What an agent is up to.
pub fn doing(p: Phase) -> &'static str {
    match p {
        Phase::Question => tr("Waiting for your answer"),
        Phase::Approval => tr("Waiting for your permission"),
        Phase::Failed => tr("Stopped by an error"),
        Phase::Done => tr("Finished"),
        Phase::Working | Phase::Idle => tr("At work"),
    }
}
pub fn greeting(st: &State) -> String {
    let hello = match minutes(st.now) / 60 {
        5..=11 => tr("Good morning"),
        12..=17 => tr("Good afternoon"),
        18..=22 => tr("Good evening"),
        _ => tr("Good night"),
    };
    let name = if st.cfg.general.name.is_empty() { st.user.split(' ').next().unwrap_or("") } else { &st.cfg.general.name };
    if name.is_empty() {
        hello.into()
    } else {
        format!("{hello}, {name}")
    }
}
/// The colour of the album cover, if that is wanted and there is one; otherwise the pink family tone.
pub fn music_color(st: &State) -> Color {
    st.cover.as_ref().and_then(|c| c.2).filter(|_| st.cfg.look.album_colour).unwrap_or_else(|| super::search::tint_color(&st.pal, Tint::Pink))
}

/// Where the picture of a screenshot sits in the pill.
pub fn shot_place(st: &State) -> Option<Rect> {
    let p = st.stash.get(st.shot?.id)?.picture?;
    let w = (SHOT_H * p.w as f32 / p.h.max(1) as f32).clamp(SHOT_H, 64.0).round();
    Some(rect(SHOT_GAP, (PILL_H - SHOT_H) / 2.0, w, SHOT_H))
}

fn pill(f: &mut Flow, st: &State) {
    let c = f.c;
    match st.pill() {
        Pill::Idle => {
            f.gap(18.0);
            f.add(8.0, |ui, r| ui.p.circle(r.cx(), r.cy(), 3.5, c.accent));
            f.gap(9.0);
            f.text(&greeting(st), 13.5, 600, c.text);
            f.gap(20.0);
        }
        Pill::Agents => {
            let list = st.busy_agents();
            let Some(a) = list.first() else { return };
            let waits = a.phase.waits();
            let app = st.agent_app(a.source).map(|a| a.id.clone());
            f.gap(11.0);
            f.add(26.0, |ui, r| match &app {
                Some(id) => ui.picture(&IconRef::App(id.clone()), r.center(26.0, 26.0)),
                None => ui.p.icon(g::CODE, r, 16.0, c.dim),
            });
            f.gap(10.0);
            let n = list.len() as u64;
            let title = match n {
                1 => a.title.clone(),
                _ if waits => plural(n, "agent waits for you", "agents wait for you"),
                _ => plural(n, "agent at work", "agents at work"),
            };
            let w = f.sh.measure(&title, 13.0, 600, None).0.ceil() + 2.0;
            f.add(w.clamp(60.0, 230.0), |ui, r| {
                if n > 1 {
                    return ui.text(&title, r, 13.0, 600, if waits { c.warn } else { c.text });
                }
                ui.text(&title, rect(r.x, 6.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(doing(a.phase), rect(r.x, 23.0, r.w, 16.0), 11.5, 400, if waits { c.warn } else { c.dim });
            });
            f.gap(18.0);
        }
        Pill::Media => {
            let Some(t) = &st.track else { return };
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                let r = r.center(30.0, 30.0);
                match &st.cover {
                    Some(k) => ui.p.image(&k.1, r, 9.0, 1.0),
                    None => ui.picture(&IconRef::App(t.app.clone()), r),
                }
            });
            f.gap(10.0);
            let w = f.sh.measure(&t.title, 13.0, 600, None).0.max(f.sh.measure(&t.artist, 11.5, 400, None).0).ceil() + 2.0;
            let shown = w.clamp(60.0, 210.0);
            f.add(shown, |ui, r| {
                let full = ui.p.measure(&t.title, 13.0, 600);
                let (title, artist) = if t.artist.is_empty() { (r, None) } else { (rect(r.x, 6.0, r.w, 18.0), Some(rect(r.x, 23.0, r.w, 16.0))) };
                let style = Ui::style(13.0, 600, c.text, Align::Left);
                if full > r.w && st.cfg.look.marquee && st.look.animations {
                    ui.out.marquee = Some((title, t.title.clone(), style));
                } else {
                    ui.p.text(&t.title, title, style);
                }
                if let Some(a) = artist {
                    ui.text(&t.artist, a, 11.5, 400, c.dim);
                }
            });
            f.gap(14.0);
            f.add(26.0, |ui, r| ui.out.wave = Some((r.center(26.0, 20.0), music_color(st))));
            f.gap(16.0);
        }
        Pill::Timer => {
            let Some(t) = &st.timer else { return };
            let left = t.left().as_secs_f32();
            f.gap(10.0);
            f.add(28.0, |ui, r| {
                ui.p.ring(r.cx(), r.cy(), 12.0, 3.0, left / t.total.max(1) as f32, c.accent, c.track);
                ui.p.icon(if t.focus { g::FOCUS } else { g::TIMER }, r, 11.0, c.dim);
            });
            f.gap(10.0);
            f.sized(&countdown(left.ceil() as i64), &countdown(t.total), 15.0, 600, c.text);
            f.gap(8.0);
            f.text(
                if t.paused.is_some() {
                    tr("Paused")
                } else if t.focus {
                    tr("Focus")
                } else {
                    tr("Timer")
                },
                12.5,
                400,
                c.dim,
            );
            f.gap(10.0);
            f.add(30.0, |ui, r| {
                let r = r.center(30.0, 30.0);
                let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
                ui.icon_button(r, gl, l, Act::TimerPause);
            });
            f.gap(8.0);
        }
        Pill::Toast => {
            let Some(Toast { note: n, .. }) = &st.toast else { return };
            f.gap(16.0);
            f.add(32.0, |ui, r| match smooth_core::color::Color::parse(&n.body) {
                _ if !n.aumid.is_empty() || n.face.is_some() => ui.sender(n, r.center(34.0, 34.0)),
                Some(picked) => ui.p.fill(r.center(30.0, 30.0), 9.0, picked),
                None if n.app == smooth_core::APP => super::welcome::mark(ui, r.center(26.0, 26.0)),
                None => ui.p.icon(g::BELL, r, 20.0, c.dim),
            });
            f.gap(13.0);
            let body = n.body.replace('\n', " · ");
            let w = f.sh.measure(&n.title, 13.5, 600, None).0.max(f.sh.measure(&body, 12.5, 400, None).0).clamp(150.0, 330.0).ceil() + 2.0;
            f.add(w, |ui, r| {
                ui.text(if n.title.is_empty() { &n.app } else { &n.title }, rect(r.x, 11.0, r.w, 20.0), 13.5, 600, c.text);
                ui.text(if body.is_empty() { &n.app } else { &body }, rect(r.x, 31.0, r.w, 18.0), 12.5, 400, c.dim);
            });
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                ui.icon_button(r.center(28.0, 28.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
            });
            f.gap(12.0);
        }
        Pill::Shot => {
            let Some((shot, item, place)) = st.shot.and_then(|s| Some((s, st.stash.get(s.id)?, shot_place(st)?))) else { return };
            f.gap(SHOT_GAP);
            f.add(place.w, |ui, r| {
                let r = r.center(place.w, place.h);
                match item.face().and_then(|p| st.icon(&format!("{}{p}", crate::icons::BIG))) {
                    Some(b) if !shot.away => {
                        ui.p.image(&b, r, SHOT_ROUND, 1.0);
                        ui.p.stroke(r, SHOT_ROUND, 1.0, c.line);
                    }
                    // Its place, until it is there.
                    _ => ui.p.fill(r, SHOT_ROUND, c.track),
                }
            });
            f.gap(11.0);
            let (title, sub) = (tr("Screenshot"), tr("Drag it anywhere"));
            let w = f.sh.measure(title, 13.0, 600, None).0.max(f.sh.measure(sub, 11.5, 400, None).0).ceil() + 2.0;
            f.add(w, |ui, r| {
                ui.text(title, rect(r.x, 6.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(sub, rect(r.x, 23.0, r.w, 16.0), 11.5, 400, c.dim);
            });
            f.gap(20.0);
        }
        Pill::Code => {
            let Some(k) = &st.code else { return };
            f.gap(18.0);
            f.icon(g::KEY, 14.0, c.dim);
            f.gap(9.0);
            f.text(&spaced(&k.digits), 16.0, 600, c.text);
            f.gap(10.0);
            f.icon(if k.copied { g::CHECK } else { g::COPY }, 14.0, if k.copied { c.good } else { c.dim });
            f.gap(18.0);
        }
        Pill::Volume => {
            let v = if st.sound.muted { 0.0 } else { st.sound.volume };
            f.gap(16.0);
            f.icon(volume_glyph(st), 16.0, c.text);
            f.gap(12.0);
            f.add(130.0, |ui, r| {
                let b = rect(r.x, r.cy() - 3.0, r.w, 6.0);
                ui.p.fill(b, 3.0, c.track);
                ui.p.fill(rect(b.x, b.y, (b.w * v).max(if v > 0.0 { 6.0 } else { 0.0 }), b.h), 3.0, c.accent);
            });
            f.gap(12.0);
            f.sized(&percent(v), "100%", 13.0, 600, c.text);
            f.gap(16.0);
        }
        Pill::Next(start, title) => {
            let min = (start - st.now + 59) / 60;
            f.gap(16.0);
            f.icon(g::CALENDAR, 15.0, c.accent);
            f.gap(10.0);
            let w = f.sh.measure(&title, 13.0, 600, None).0.min(210.0).ceil() + 1.0;
            f.add(w, |ui, r| ui.text(&title, r, 13.0, 600, c.text));
            f.gap(8.0);
            f.text(&if min > 0 { tr("in {}").replace("{}", &format!("{min} {}", tr("min"))) } else { tr("now").to_string() }, 12.5, 400, c.dim);
            f.gap(18.0);
        }
    }
}

/// `482913` → `482 913`.
pub fn spaced(d: &str) -> String {
    let n = d.chars().count();
    if n < 5 || d.contains(['-', ' ']) {
        return d.into();
    }
    d.chars().take(n / 2).chain([' ']).chain(d.chars().skip(n / 2)).collect()
}

/// A one-time code from a notification.
pub fn code(ui: &mut Ui) {
    let Some(k) = &ui.st.code else { return };
    let c = ui.c;
    let mut a = ui.p.area().inset(22.0, 20.0);
    let mut head = a.cut_top(22.0);
    ui.icon_button(head.cut_right(24.0), g::CLOSE, tr("Close"), Act::Close);
    ui.p.icon(g::KEY, head.cut_left(18.0), 14.0, c.dim);
    head.cut_left(8.0);
    ui.text(&tr("Code from {}").replace("{}", &k.from), head, 13.0, 400, c.dim);
    a.cut_top(16.0);
    let row = a.cut_top(60.0);
    let n = k.digits.chars().count();
    let half = if n >= 5 { n / 2 } else { n };
    let (w, gap, mid) = (((row.w - 16.0) / n as f32 - 6.0).min(48.0), 6.0, 14.0);
    let total = n as f32 * w + (n as f32 - 1.0) * gap + if half < n { mid - gap } else { 0.0 };
    let mut x = row.cx() - total / 2.0;
    for (i, ch) in k.digits.chars().enumerate() {
        let r = rect(x, row.y, w, row.h);
        ui.p.fill(r, 13.0, if k.copied { c.good.alpha(0.22) } else { c.card });
        ui.center(&ch.to_string(), r, 28.0, 600, if k.copied { c.good } else { c.text });
        x += w + if i + 1 == half { mid } else { gap };
    }
    let b = a.cut_bottom(38.0);
    let (gl, l) = if k.copied { (g::CHECK, tr("Copied")) } else { (g::COPY, tr("Copy")) };
    ui.button(b, Some(gl), l, if k.copied { Kind::Normal } else { Kind::Primary }, Act::CopyCode);
}

#[cfg(test)]
mod tests {
    #[test]
    fn show_desktop_is_a_button_without_a_panel() {
        use super::*;
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let st = State::new(Default::default(), look);
        assert!(matches!(whole(&st, Island::ShowDesktop), Some((_, Act::ShowDesktop))));
    }

    #[test]
    fn the_search_box_opens_the_search_panel() {
        use super::*;
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let st = State::new(Default::default(), look);
        // Toggle, so that a click on the box in floating mode closes the panel again.
        assert!(matches!(whole(&st, Island::Search), Some((ref label, Act::Toggle(What::Search))) if label == "Search"));
        assert_eq!(detail(&st, Island::Search), "Search apps, files and the web");
    }

    #[test]
    fn the_start_button_is_an_island_and_the_search_button_is_a_pure_icon() {
        use super::*;
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let st = State::new(Default::default(), look);
        let sh = smooth_compose::Gfx::fonts().unwrap();
        let ctx = Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0, keyboard: None };
        // Start is its own island now, not a mark inside the apps island; its click spot is drawn with its sprite.
        assert!(whole(&st, Island::Start).is_none());
        // Start, Search and the background apps button can be switched off in Settings, but kept when on.
        assert!(!Island::Start.fixed() && !Island::Search.fixed() && !Island::Background.fixed());
        assert!(Island::Start.kept() && Island::Search.kept() && Island::Background.kept());
        // Each is a 40 × 40 circle, the same size as Show desktop and the AI button: no slot padding beside them.
        for i in [Island::Start, Island::Search, Island::Background] {
            assert_eq!(size(&st, &sh, ctx, i), (H, H), "{i:?}");
        }
        // Search still toggles the Search panel over the whole button and keeps its description for screen readers.
        assert!(matches!(whole(&st, Island::Search), Some((ref l, Act::Toggle(What::Search))) if l == "Search"));
        assert_eq!(detail(&st, Island::Search), "Search apps, files and the web");
        assert!(matches!(whole(&st, Island::Background), Some((_, Act::Toggle(What::Background)))));
        // The Three rings AI option keeps the accounts on the bar whose limits are three rings, not one.
        let mut st = st;
        st.cfg.ai.number = Number::Trio;
        let p = smooth_core::usage::Plan {
            id: "go".into(),
            name: "Go".into(),
            maker: "OpenCode".into(),
            windows: vec![
                smooth_core::usage::Window { label: String::new(), used: 10.0, resets_at: 0, length: 5 * 3600 },
                smooth_core::usage::Window { label: String::new(), used: 40.0, resets_at: 0, length: 7 * 86_400 },
                smooth_core::usage::Window { label: String::new(), used: 80.0, resets_at: 0, length: 30 * 86_400 },
            ],
            ..Default::default()
        };
        st.accounts = vec![p];
        let rows = trio_on_bar(&st);
        assert_eq!(rows.len(), 1);
        assert_eq!(trio_numbers(&st, &rows[0].1), "90% / 60% / 20%");
        assert!(detail(&st, Island::Ai).contains("Rolling 90%") && detail(&st, Island::Ai).contains("Month 20%"));
        // The rings follow the same choice as the numbers: what is left by default, what is used when asked.
        let w = smooth_core::usage::Window { label: String::new(), used: 90.0, resets_at: 0, length: 5 * 3600 };
        let (left, col_left, track_left) = trio_ring(&st.cfg.ai, &st.pal, &w, 0);
        assert!((left - 0.1).abs() < 1e-6, "90% used leaves 10% in the arc");
        st.cfg.ai.count = smooth_core::config::Count::Used;
        let (used, col_used, track_used) = trio_ring(&st.cfg.ai, &st.pal, &w, 0);
        assert!((used - 0.9).abs() < 1e-6, "what is used fills 90% of the arc");
        assert_eq!((col_left, track_left), (col_used, track_used), "the warning colours still follow how much is used");
        // Past the even pace of a window, the ring leans towards amber like the bars in the panel.
        let now = 5 * 3600;
        let ahead = smooth_core::usage::Window { label: String::new(), used: 40.0, resets_at: now + 3600, length: 5 * 3600 };
        let (_, calm, _) = trio_ring(&st.cfg.ai, &st.pal, &ahead, now);
        let (_, shifted, track_shifted) = trio_ring(&st.cfg.ai, &st.pal, &ahead, now - 3 * 3600);
        assert_eq!(calm, st.pal.accent);
        assert_ne!(shifted, calm, "ahead of pace shifts the ring colour");
        assert_eq!(track_shifted, shifted.alpha(0.3));
    }

    #[test]
    fn the_input_button_shows_and_toggles_the_input_method() {
        use super::*;
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.input = smooth_platform::ime::Input {
            layouts: vec![smooth_platform::ime::Layout { hkl: 1, name: "English".into() }, smooth_platform::ime::Layout { hkl: 2, name: "Chinese".into() }],
            active: 2,
            has_ime: true,
            native: true,
            full_shape: false,
            symbol: true,
        };
        assert!(matches!(whole(&st, Island::Input), Some((ref l, Act::InputToggle)) if l == "Input method"));
        assert!(matches!(whole(&st, Island::TouchKeyboard), Some((ref l, Act::TouchKeyboard)) if l == "Touch keyboard"), "the touch keyboard button stays on the bar");
        assert_eq!(detail(&st, Island::Input), "Chinese · Native input · Chinese punctuation");
        st.input.native = false;
        st.input.full_shape = true;
        assert_eq!(detail(&st, Island::Input), "Chinese · Direct input · Full width · Chinese punctuation");
        let sh = smooth_compose::Gfx::fonts().unwrap();
        let ctx = Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0, keyboard: None };
        for i in [Island::Input, Island::ShowDesktop] {
            assert_eq!(size(&st, &sh, ctx, i), (H, H));
        }
        // Old configs that named the touch keyboard button keep it; the input button is a separate optional island.
        let old = smooth_core::config::Config::parse("[bar]\norder = [\"pill\", \"touch-keyboard\"]\n");
        assert_eq!(old.bar.order, [Island::Weather, Island::Status, Island::Background, Island::Pill, Island::Search, Island::TouchKeyboard, Island::Start, Island::Apps]);
        assert!(!old.bar.order.contains(&Island::Input));
        let with_input = smooth_core::config::Config::parse("[bar]\norder = [\"pill\", \"touch-keyboard\", \"input\"]\n");
        assert!(with_input.bar.order.contains(&Island::TouchKeyboard) && with_input.bar.order.contains(&Island::Input));
    }

    #[test]
    fn codes_are_split_in_half() {
        assert_eq!(super::spaced("482913"), "482 913");
        assert_eq!(super::spaced("1234"), "1234");
        assert_eq!(super::spaced("AB-12-CD"), "AB-12-CD");
    }
}
