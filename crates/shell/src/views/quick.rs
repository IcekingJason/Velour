//! Quick settings: what the status island grows into.
use super::bar::{battery_glyph, net_glyph, percent, volume_glyph};
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use smooth_platform::display::Hdr;
use smooth_platform::hotspot::Status as Hotspot;
use smooth_platform::ime::Layout;
use smooth_platform::power::Mode;
use std::rc::Rc;

const W: f32 = 384.0;
const PAD: f32 = 16.0;
/// How many rows of small shortcut tiles the main panel shows (4 tiles each): 8 existing ones and 4 new controls.
const SHORTCUT_ROWS: usize = 3;
/// The IME and input layout page: the height of one layout, IME or colour profile row.
const INPUT_ROW: f32 = 38.0;
/// The slim entry in the main panel that opens the IME and input layout page (its card is 44 px, inset 2 px).
const INPUT_ENTRY: f32 = 48.0;
/// The colour profile page: the display and mode caption, and the heading over its list of profiles.
const COLOR_CAPTION: f32 = 50.0;
const COLOR_HEAD: f32 = 28.0;

fn shortcuts_height() -> f32 {
    SHORTCUT_ROWS as f32 * 74.0 + 4.0
}
fn has_ime_row(st: &State) -> bool {
    st.input.has_ime && !st.input.layouts.is_empty()
}
fn input_page_rows(st: &State) -> usize {
    st.input.layouts.len() + usize::from(has_ime_row(st))
}

fn tray(st: &State) -> Vec<usize> {
    st.tray.iter().enumerate().filter(|(_, i)| i.available()).map(|(i, _)| i).collect()
}

fn tray_label(st: &State, i: usize) -> String {
    let tip = &st.tray[i].tip;
    if tip.is_empty() {
        tr("App in the background").to_string()
    } else {
        tip.replace(['\r', '\n'], " ")
    }
}

pub(super) fn toggle_pin(key: String) -> Act {
    Act::Set(Rc::new(move |cfg| cfg.bar.toggle_tray_pin(&key)))
}

pub(super) fn tray_icon(ui: &mut Ui, i: usize, q: Rect) {
    let tip = tray_label(ui.st, i);
    let s = ui.spot(q, &tip, 11.0, Act::Tray(i));
    s.alt = Act::TrayMenu(i);
    s.tip = Some(tip);
    ui.picture(&IconRef::File(format!("tray:{i}")), q.center(16.0, 16.0));
}
fn brightness(st: &State, ctx: Ctx) -> Option<&smooth_platform::power::Screen> {
    st.screens.iter().find(|s| s.monitor == ctx.monitor)
}

#[test]
fn brightness_never_controls_a_different_screen() {
    let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
    let mut st = State::new(Default::default(), look);
    let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0, keyboard: None };
    st.screens.push(smooth_platform::power::Screen { monitor: 2, level: 0.5 });
    assert!(brightness(&st, ctx).is_none());
    st.screens.push(smooth_platform::power::Screen { monitor: 1, level: 0.3 });
    assert_eq!(brightness(&st, ctx).unwrap().level, 0.3);
}

pub fn size(st: &State, ctx: Ctx, q: Quick) -> (f32, f32) {
    let h = match q {
        Quick::Main => {
            let sliders = 1.0 + brightness(st, ctx).is_some() as u8 as f32;
            PAD * 2.0 + 2.0 * 62.0 + 8.0 + 12.0 + sliders * 48.0 + shortcuts_height() + INPUT_ENTRY + 36.0
        }
        Quick::Wifi | Quick::Bluetooth => 440.0,
        Quick::Tray => (PAD * 2.0 + 48.0 + tray(st).len().max(1) as f32 * 46.0).min(500.0),
        Quick::Sound => (PAD * 2.0 + 48.0 + 28.0 + st.sound.devices.len() as f32 * 44.0 + 44.0 + session_height(st)).min(620.0),
        Quick::Power => PAD * 2.0 + 48.0 + if st.battery.is_some() { 76.0 } else { 0.0 } + if st.mode.is_some() { 28.0 + 40.0 + 12.0 } else { 0.0 } + 28.0 + st.plans.len() as f32 * 42.0 + 44.0,
        Quick::Input => ctx.fit(PAD * 2.0 + 48.0 + input_page_rows(st).max(1) as f32 * INPUT_ROW + 10.0 + 36.0, 24.0),
        Quick::Color => {
            ctx.fit(PAD * 2.0 + 48.0 + COLOR_CAPTION + COLOR_HEAD + st.profiles.profiles.len().max(1) as f32 * INPUT_ROW + 10.0 + 36.0, 24.0)
        }
    };
    (W, ctx.fit(h, 24.0))
}

pub fn draw(ui: &mut Ui, q: Quick) {
    let a = ui.p.area().inset(PAD, PAD);
    match q {
        Quick::Main => main(ui, a),
        Quick::Tray => {
            let mut a = a;
            head(ui, &mut a, tr("Show on the bar"), None);
            let n = tray(ui.st).len();
            if n == 0 {
                ui.center(tr("No tray icons"), a, 13.0, 400, ui.c.dim);
            } else {
                ui.out.body = Some((a, n as f32 * 46.0));
            }
        }
        Quick::Wifi => wifi(ui, a),
        Quick::Bluetooth => bluetooth(ui, a),
        Quick::Sound => {
            let mut a = a;
            head(ui, &mut a, tr("Sound"), None);
            let st = ui.st;
            ui.out.body = Some((a, 28.0 + st.sound.devices.len() as f32 * 44.0 + 44.0 + session_height(st)));
        }
        Quick::Power => power(ui, a),
        Quick::Input => input_page(ui, a),
        Quick::Color => colour_page(ui, a),
    }
}

fn head(ui: &mut Ui, a: &mut Rect, title: &str, switch: Option<(bool, Act)>) {
    let mut h = a.cut_top(36.0);
    a.cut_top(12.0);
    ui.icon_button(h.cut_left(34.0).center(32.0, 32.0), g::BACK, tr("Back"), Act::Open(What::Quick(Quick::Main)));
    h.cut_left(8.0);
    if let Some((on, act)) = switch {
        ui.toggle(h.cut_right(46.0), 0.0, 12.0, on, title, act);
    }
    ui.text(title, h, 15.0, 600, ui.c.text);
}

/// A wide tile: the left part switches, the arrow leads further. On, it takes the tonal container and sign of its
/// kind (Wi-Fi cool, Sound pink, Power warm…), drawn from the theme's six tones; the primary accent stays for the
/// slider and the head's switch.
#[allow(clippy::too_many_arguments)]
fn wide(ui: &mut Ui, r: Rect, glyph: char, title: &str, sub: &str, on: bool, act: Act, more: Option<Act>, tint: Tint) {
    let c = ui.c;
    let tone = super::search::tint_color(&c, tint);
    ui.p.fill(r, 17.0, if on { super::search::soft(&c, tone, 0.24) } else { c.card });
    let s = ui.spot(r, &format!("{title}: {sub}"), 17.0, act);
    s.role = Role::Toggle(on);
    let mut a = r.inset(11.0, 0.0);
    let i = a.cut_left(36.0).center(36.0, 36.0);
    ui.p.circle(i.cx(), i.cy(), 18.0, if on { tone } else { c.track });
    ui.p.icon(glyph, i, 16.0, if on { smooth_core::color::ink_on(tone) } else { c.text });
    a.cut_left(10.0);
    if let Some(m) = more {
        let b = a.cut_right(22.0);
        ui.p.icon(g::RIGHT, b, 11.0, c.dim);
        ui.spot(rect(b.x - 6.0, r.y, r.right() - b.x + 6.0, r.h), &format!("{title}: {}", tr("more")), 17.0, m);
    }
    ui.text(title, rect(a.x, a.cy() - 18.0, a.w, 18.0), 13.0, 600, c.text);
    ui.text(sub, rect(a.x, a.cy() + 1.0, a.w, 16.0), 11.5, 400, c.dim);
}

/// A small shortcut tile: lit, it wears the full tone of its kind with the ink that reads on it.
fn small(ui: &mut Ui, r: Rect, glyph: char, label: &str, on: Option<bool>, act: Act, tint: Tint) {
    let c = ui.c;
    let lit = on == Some(true);
    let tone = super::search::tint_color(&c, tint);
    let ink = smooth_core::color::ink_on(tone);
    ui.p.fill(r, 15.0, if lit { tone } else { c.card });
    ui.p.icon(glyph, rect(r.x, r.y + 9.0, r.w, 24.0), 17.0, if lit { ink } else { c.text });
    // A longer name ("Touch keyboard") steps down a little so it never runs past its tile.
    let size = if ui.p.measure(label, 10.8, 400) > r.w - 6.0 { 9.6 } else { 10.8 };
    ui.center(label, rect(r.x + 3.0, r.bottom() - 25.0, r.w - 6.0, 16.0), size, 400, if lit { ink } else { c.dim });
    let s = ui.spot(r, label, 15.0, act);
    if let Some(v) = on {
        s.role = Role::Toggle(v);
    }
}

pub fn mode_name(m: Mode) -> &'static str {
    match m {
        Mode::Efficiency => tr("Efficiency"),
        Mode::Balanced => tr("Balanced"),
        Mode::Performance => tr("Performance"),
    }
}

fn main(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let n = &st.net;
    let row = a.cut_top(62.0).columns(2, 8.0);
    let name = if n.name.is_empty() { tr("Not connected") } else { &n.name };
    match n.wifi {
        Some(on) if n.wireless || n.name.is_empty() => {
            wide(ui, row[0], if on { net_glyph(st) } else { g::WIFI[0] }, "Wi-Fi", if on { name } else { tr("Off") }, on, Act::Wifi(!on), Some(Act::Open(What::Quick(Quick::Wifi))), Tint::Cool)
        }
        w => wide(
            ui,
            row[0],
            net_glyph(st),
            tr("Network"),
            name,
            n.online,
            if w.is_some() { Act::Open(What::Quick(Quick::Wifi)) } else { Act::Url("ms-settings:network".into()) },
            w.map(|_| Act::Open(What::Quick(Quick::Wifi))),
            Tint::Cool,
        ),
    }
    let bt = n.bluetooth.unwrap_or(false);
    let sub = match n.devices.iter().find(|d| d.connected) {
        _ if n.bluetooth.is_none() => tr("Not available"),
        _ if !bt => tr("Off"),
        Some(d) => &d.name,
        None => tr("On"),
    };
    wide(ui, row[1], g::BLUETOOTH, "Bluetooth", sub, bt, Act::Bluetooth(!bt), n.bluetooth.map(|_| Act::Open(What::Quick(Quick::Bluetooth))), Tint::Violet);
    a.cut_top(8.0);
    let row = a.cut_top(62.0).columns(2, 8.0);
    let out = st.sound.devices.iter().find(|d| d.id == st.sound.device);
    wide(
        ui,
        row[0],
        if out.is_some_and(|d| d.headphones) { g::HEADPHONES } else { g::SPEAKER },
        tr("Sound"),
        out.map_or(tr("No output"), |d| &d.name),
        !st.sound.muted && out.is_some(),
        Act::Mute,
        Some(Act::Open(What::Quick(Quick::Sound))),
        Tint::Pink,
    );
    let plan = st.mode.map(mode_name).or(st.plans.iter().find(|p| p.active).map(|p| p.name.as_str())).unwrap_or("");
    let saver = st.battery.is_some_and(|b| b.saver) || st.mode == Some(Mode::Efficiency);
    wide(ui, row[1], if saver { g::LEAF } else { g::SPEED }, tr("Power"), plan, saver, Act::Open(What::Quick(Quick::Power)), Some(Act::Open(What::Quick(Quick::Power))), Tint::Warm);
    a.cut_top(12.0);
    if let Some(s) = brightness(st, ui.ctx) {
        ui.slider(a.cut_top(38.0), s.level, Some(g::SUN), tr("Brightness"), Slide::Brightness(s.monitor));
        a.cut_top(10.0);
    }
    let mut volume = a.cut_top(38.0);
    let button = volume.cut_right(38.0);
    volume.cut_right(6.0);
    ui.slider(volume, if st.sound.muted { 0.0 } else { st.sound.volume }, Some(volume_glyph(st)), tr("Volume"), Slide::Volume);
    a.cut_top(10.0);

    let label = tr("Volume mixer");
    let toggle = ui.icon_button(button, if st.mixer { g::UP } else { g::DOWN }, label, Act::Mixer);
    toggle.role = Role::Toggle(st.mixer);
    toggle.tip = Some(label.into());

    // Use the tile area so the volume control and the tray stay under the pointer.
    let mut tiles = a.cut_top(shortcuts_height());
    if st.mixer {
        ui.text(label, tiles.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
        tiles.cut_bottom(12.0);
        ui.out.body = Some((tiles, session_height(st)));
    } else {
        shortcuts(ui, tiles);
    }
    // The slim entry opens the IME and input layout page; the layouts and IME mode live there, not in this panel.
    input_entry(ui, a.cut_top(INPUT_ENTRY).inset(0.0, 2.0));
    let mut foot = a.cut_top(36.0);
    ui.icon_button(foot.cut_right(36.0), g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power)));
    ui.icon_button(foot.cut_right(36.0), g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General)));
    ui.icon_button(foot.cut_right(36.0), g::LOCK, tr("Lock"), Act::Session(Session::Lock));
    if let Some(b) = &st.battery {
        ui.p.icon(battery_glyph(b), foot.cut_left(24.0), 18.0, c.text);
        foot.cut_left(6.0);
        let left = b.minutes.map(|m| format!(" · {}", smooth_core::i18n::span(m as i64 * 60))).unwrap_or_default();
        ui.text(&(smooth_core::i18n::percent(b.percent) + &left), foot, 12.5, 400, c.dim);
    } else if let Some(m) = st.in_use.microphone.first() {
        ui.p.icon(g::MIC, foot.cut_left(20.0), 14.0, c.warn);
        foot.cut_left(6.0);
        ui.text(&tr("{} is listening").replace("{}", &st.app_name(m)), foot, 12.5, 400, c.dim);
    }
}

fn shortcuts(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let focus = st.timer.as_ref().is_some_and(|t| t.focus);
    // Mobile hotspot: available only where Windows can host one; elsewhere the tile opens the Windows page.
    let (hs_on, hs_act) = match st.hotspot {
        Hotspot::Unavailable => (None, Act::Url("ms-settings:network-mobilehotspot".into())),
        Hotspot::On => (Some(true), Act::Hotspot(false)),
        Hotspot::Off => (Some(false), Act::Hotspot(true)),
        Hotspot::Busy => (Some(false), Act::None),
    };
    // HDR: a real switch where a display supports advanced colour; otherwise the tile opens display settings.
    let (hdr_on, hdr_act) = match st.hdr {
        Hdr::Unavailable => (None, Act::Url("ms-settings:display-advanced".into())),
        Hdr::On => (Some(true), Act::Hdr(false)),
        Hdr::Off => (Some(false), Act::Hdr(true)),
    };
    let tiles: [(char, &str, Option<bool>, Act, Tint); 12] = [
        (g::BELL, tr("Quiet"), Some(st.cfg.alerts.do_not_disturb), Act::Set(Rc::new(|c| c.alerts.do_not_disturb ^= true)), Tint::Violet),
        (g::FOCUS, tr("Focus"), Some(focus), if focus { Act::TimerStop } else { Act::Focus }, Tint::Mint),
        (
            g::BRUSH,
            if c.dark { tr("Dark") } else { tr("Light") },
            Some(c.dark),
            {
                let dark = c.dark;
                Act::Set(Rc::new(move |c| c.look.theme = if dark { smooth_core::config::Theme::Light } else { smooth_core::config::Theme::Dark }))
            },
            Tint::Accent,
        ),
        (g::PICTURE, tr("Screenshot"), None, Act::Url("ms-screenclip:".into()), Tint::Pink),
        (g::PICKER, tr("Colour picker"), None, Act::ColorPicker, Tint::Warm),
        (g::NIGHT, tr("Night light"), None, Act::Url("ms-settings:nightlight".into()), Tint::Warm),
        (g::CAST, tr("Cast"), None, Act::Url("ms-settings-connectabledevices:devicediscovery".into()), Tint::Cool),
        (g::ACCESS, tr("Accessibility"), None, Act::Url("ms-settings:easeofaccess".into()), Tint::Mint),
        (g::WIFI[4], tr("Mobile hotspot"), hs_on, hs_act, Tint::Cool),
        (g::SCREEN, "HDR", hdr_on, hdr_act, Tint::Warm),
        (g::BRUSH, tr("Colour profile"), None, Act::Open(What::Quick(Quick::Color)), Tint::Pink),
        (g::KEYBOARD, tr("Touch keyboard"), None, Act::TouchKeyboard, Tint::Mint),
    ];
    let mut it = tiles.into_iter();
    for _ in 0..SHORTCUT_ROWS {
        for r in a.cut_top(66.0).columns(4, 8.0) {
            if let Some((gl, l, on, act, tint)) = it.next() {
                small(ui, r, gl, l, on, act, tint);
            }
        }
        a.cut_top(8.0);
    }
}

/// One installed keyboard layout or input method as a choice card; the active one wears the accent and a tick.
fn layout_row(ui: &mut Ui, r: Rect, l: &Layout, active: bool) {
    choice(ui, r, &l.name, active, Act::InputLayout(l.hkl));
}

/// The IME conversion mode as a card: native input (Chinese, Japanese, Korean) against plain letters, with a switch.
fn ime_row(ui: &mut Ui, r: Rect, native: bool) {
    let c = ui.c;
    ui.p.fill(r, 12.0, c.card);
    let mut a = r.inset(14.0, 0.0);
    let sw = a.cut_right(54.0).center(38.0, 20.0);
    let value = if native { tr("Native input") } else { tr("Direct input") };
    let vw = ui.p.measure(value, 12.0, 400) + 8.0;
    ui.right(value, a.cut_right(vw), 12.0, 400, c.dim);
    ui.text(tr("IME mode"), a, 13.0, 400, c.text);
    ui.p.fill(sw, 10.0, if native { c.accent } else { c.track });
    if !native {
        ui.p.stroke(sw, 10.0, 1.0, c.line);
    }
    let x = if native { sw.right() - 10.0 } else { sw.x + 10.0 };
    ui.p.circle(x, sw.cy(), 7.0, if native { c.on_accent } else { c.dim });
    ui.spot(r, &format!("{}: {value}", tr("IME mode")), 12.0, Act::ImeMode(!native)).role = Role::Toggle(native);
}

/// Cuts `s` with an ellipsis so that it fits in `width` at this size and weight.
fn ellipsize(ui: &Ui, s: &str, size: f32, weight: u16, width: f32) -> String {
    if ui.p.measure(s, size, weight) <= width {
        return s.to_string();
    }
    let mut out = String::new();
    for ch in s.chars() {
        let mut next = out.clone();
        next.push(ch);
        next.push('…');
        if ui.p.measure(&next, size, weight) > width {
            break;
        }
        out.push(ch);
    }
    out.push('…');
    out
}

/// A colour profile's file name without its `.icm`/`.icc` ending, as the list shows it.
fn profile_label(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    for ext in [".icm", ".icc"] {
        if lower.ends_with(ext) {
            return name[..name.len() - ext.len()].to_string();
        }
    }
    name.to_string()
}

/// The slim card in the main panel for the IME and input layout page: its name, the layout in use and the IME mode.
fn input_entry(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let title = tr("IME and input layout");
    let mut sub = st.input.layouts.iter().find(|l| l.hkl == st.input.active).map(|l| l.name.clone()).unwrap_or_default();
    if st.input.has_ime {
        let mode = if st.input.native { tr("Native input") } else { tr("Direct input") };
        if sub.is_empty() {
            sub = mode.to_string();
        } else {
            sub = format!("{sub} · {mode}");
        }
    }
    if sub.is_empty() {
        sub = tr("No input layouts").to_string();
    }
    ui.p.fill(r, 12.0, c.card);
    let mut a = r.inset(12.0, 0.0);
    let badge = a.cut_left(28.0).center(28.0, 28.0);
    let tone = super::search::tint_color(&c, Tint::Cool);
    ui.p.fill(badge, 8.0, super::search::soft(&c, tone, 0.26));
    ui.p.icon(g::KEYBOARD, badge, 14.0, if c.dark { tone } else { c.text });
    a.cut_left(10.0);
    ui.p.icon(g::RIGHT, a.cut_right(18.0), 11.0, c.dim);
    ui.text(title, rect(a.x, a.y + 5.0, a.w, 18.0), 13.0, 500, c.text);
    let sub = ellipsize(ui, &sub, 11.5, 400, a.w);
    ui.text(&sub, rect(a.x, a.y + 23.0, a.w, 16.0), 11.5, 400, c.dim);
    ui.spot(r, &format!("{title}: {sub}"), 12.0, Act::Open(What::Quick(Quick::Input)));
}

/// The page for choosing the display's colour profile: the profiles installed for displays, the one in effect now
/// ticked, and Windows' Color Management for anything more (adding profiles, calibration).
fn colour_page(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    head(ui, &mut a, tr("Colour profile"), None);
    let cap = a.cut_top(COLOR_CAPTION);
    let display = if st.profiles.display.is_empty() { tr("This display") } else { st.profiles.display.as_str() };
    let shown = ellipsize(ui, display, 13.5, 600, cap.w - 4.0);
    ui.text(&shown, rect(cap.x + 2.0, cap.y, cap.w - 4.0, 20.0), 13.5, 600, c.text);
    let hint = if st.profiles.advanced {
        tr("HDR is on: choosing sets this display's HDR profile")
    } else {
        tr("HDR is off: choosing sets this display's SDR profile")
    };
    let hint = ellipsize(ui, hint, 11.5, 400, cap.w - 4.0);
    ui.text(&hint, rect(cap.x + 2.0, cap.y + 21.0, cap.w - 4.0, 18.0), 11.5, 400, c.dim);
    let list_head = a.cut_top(COLOR_HEAD);
    ui.text(tr("Installed profiles"), list_head.inset(4.0, 0.0), 12.5, 600, c.dim);
    let foot = a.cut_bottom(36.0);
    a.cut_bottom(10.0);
    ui.button(foot, None, tr("Color Management"), Kind::Normal, Act::Url("colorcpl.exe".into()));
    if st.profiles.profiles.is_empty() {
        ui.empty(a, g::BRUSH, tr("No colour profiles"), "");
    } else {
        ui.out.body = Some((a, st.profiles.profiles.len() as f32 * INPUT_ROW));
    }
}

/// The page with every installed input layout and the IME mode, for when there are more than the main panel shows.
fn input_page(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    head(ui, &mut a, tr("IME and input layout"), None);
    let foot = a.cut_bottom(36.0);
    a.cut_bottom(10.0);
    ui.button(foot, None, tr("Language settings"), Kind::Normal, Act::Url("ms-settings:keyboard".into()));
    if st.input.layouts.is_empty() {
        ui.empty(a, g::KEYBOARD, tr("No input layouts"), "");
    } else {
        ui.out.body = Some((a, input_page_rows(st) as f32 * INPUT_ROW));
    }
}

fn wifi(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let on = st.net.wifi.unwrap_or(false);
    head(ui, &mut a, "Wi-Fi", st.net.wifi.map(|on| (on, Act::Wifi(!on))));
    let mut foot = a.cut_bottom(36.0);
    if on {
        let refresh = foot.cut_left(132.0);
        foot.cut_left(8.0);
        if st.net.scanning {
            ui.button(refresh, None, tr("Refreshing…"), Kind::Quiet, Act::None).glow = None;
        } else {
            ui.button(refresh, Some(g::REFRESH), tr("Refresh"), Kind::Normal, Act::RefreshWifi);
        }
    }
    ui.button(foot, None, tr("Network settings"), Kind::Normal, Act::Url("ms-settings:network-wifi".into()));
    a.cut_bottom(10.0);
    if !on {
        ui.empty(a, g::WIFI[0], tr("Wi-Fi is off"), "");
    } else if st.net.blocked {
        ui.empty(rect(a.x, a.y, a.w, a.h - 40.0), g::PLACE, tr("Windows hides the network list"), tr("Allow location access for desktop apps"));
        ui.button(rect(a.cx() - 90.0, a.bottom() - 110.0, 180.0, 34.0), None, tr("Open settings"), Kind::Normal, Act::Url("ms-settings:privacy-location".into()));
    } else if st.net.networks.is_empty() {
        ui.empty(a, g::WIFI[4], tr("Looking for networks…"), "");
    } else {
        let ask = st.wifi_ask.is_some() as u8 as f32 * 46.0;
        ui.out.body = Some((a, st.net.networks.len() as f32 * 48.0 + ask));
    }
}

fn bluetooth(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let on = st.net.bluetooth.unwrap_or(false);
    head(ui, &mut a, "Bluetooth", st.net.bluetooth.map(|on| (on, Act::Bluetooth(!on))));
    let foot = a.cut_bottom(36.0);
    ui.button(foot, Some(g::ADD), tr("Devices"), Kind::Normal, Act::Url("ms-settings:bluetooth".into()));
    a.cut_bottom(10.0);
    if !on {
        ui.empty(a, g::BLUETOOTH, tr("Bluetooth is off"), "");
    } else if st.net.devices.is_empty() {
        ui.empty(a, g::BLUETOOTH, tr("No paired devices"), "");
    } else {
        ui.out.body = Some((a, st.net.devices.len() as f32 * 48.0));
    }
}

fn power(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    head(ui, &mut a, tr("Power"), None);
    if let Some(b) = &st.battery {
        let mut r = a.cut_top(64.0);
        a.cut_top(12.0);
        ui.card(r);
        r = r.inset(16.0, 0.0);
        let ring = r.cut_left(44.0);
        let col = if b.percent <= 15 && !b.plugged { c.bad } else { c.good };
        ui.p.ring(ring.cx(), ring.cy(), 18.0, 4.5, b.percent as f32 / 100.0, col, c.track);
        r.cut_left(12.0);
        ui.text(&smooth_core::i18n::percent(b.percent), rect(r.x, r.cy() - 21.0, r.w, 22.0), 17.0, 600, c.text);
        let sub = if b.charging {
            tr("Charging").to_string()
        } else if b.plugged {
            tr("Plugged in").to_string()
        } else {
            b.minutes.map_or(tr("On battery").to_string(), |m| tr("{} left").replace("{}", &smooth_core::i18n::span(m as i64 * 60)))
        };
        ui.text(&sub, rect(r.x, r.cy() + 2.0, r.w, 18.0), 12.5, 400, c.dim);
    }
    if let Some(m) = st.mode {
        ui.text(tr("Mode"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
        let items: Vec<_> = [Mode::Efficiency, Mode::Balanced, Mode::Performance].into_iter().map(|x| (mode_name(x).to_string(), x == m, Act::Mode(x))).collect();
        ui.segments(a.cut_top(40.0), &items);
        a.cut_top(12.0);
    }
    ui.text(tr("Plan"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
    for p in &st.plans {
        let r = a.cut_top(42.0).inset(0.0, 2.0);
        choice(ui, r, &p.name, p.active, Act::Plan(p.id));
    }
    a.cut_top(8.0);
    ui.button(a.cut_top(36.0), None, tr("Power settings"), Kind::Normal, Act::Url("ms-settings:powersleep".into()));
}

fn choice(ui: &mut Ui, r: Rect, label: &str, on: bool, act: Act) {
    let c = ui.c;
    ui.p.fill(r, 12.0, if on { c.accent.alpha(0.22) } else { c.card });
    let mut a = r.inset(14.0, 0.0);
    if on {
        ui.p.icon(g::CHECK, a.cut_right(20.0), 13.0, c.accent);
    }
    ui.text(label, a, 13.0, if on { 600 } else { 400 }, c.text);
    ui.spot(r, label, 12.0, act).role = Role::Radio(on);
}

pub fn body(ui: &mut Ui, q: Quick) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    match q {
        Quick::Tray => {
            for i in tray(st) {
                let r = a.cut_top(46.0).inset(0.0, 2.0);
                let key = st.tray[i].pin_key.clone();
                let label = tray_label(st, i);
                let on = st.cfg.bar.tray_pins.contains(&key);
                ui.p.fill(r, 13.0, c.card);
                ui.toggle(r, 12.0, 13.0, on, &label, toggle_pin(key));
                let mut row = r.inset(12.0, 0.0);
                ui.picture(&IconRef::File(format!("tray:{i}")), row.cut_left(22.0).center(16.0, 16.0));
                row.cut_left(10.0);
                row.cut_right(54.0);
                ui.text(&label, row, 13.0, 500, c.text);
            }
        }
        Quick::Wifi => {
            for w in &st.net.networks {
                let r = a.cut_top(48.0).inset(0.0, 2.0);
                let ask = w.secure && !w.known;
                ui.spot(r, &w.ssid, 12.0, if w.connected { Act::Disconnect } else { Act::Connect(w.ssid.clone(), ask) }).role = Role::Radio(w.connected);
                let mut r = r.inset(12.0, 0.0);
                ui.p.icon(g::WIFI[(w.signal as usize / 25).clamp(1, 4)], r.cut_left(20.0), 16.0, if w.connected { super::search::tint_color(&c, Tint::Cool) } else { c.text });
                r.cut_left(12.0);
                if w.secure {
                    ui.p.icon(g::LOCK, r.cut_right(18.0), 11.0, c.faint);
                }
                if w.connected {
                    ui.text(&w.ssid, rect(r.x, r.y + 4.0, r.w, 20.0), 13.0, 600, c.text);
                    ui.text(tr("Connected"), rect(r.x, r.y + 22.0, r.w, 16.0), 11.5, 400, c.dim);
                } else if st.net.failed.as_deref() == Some(&w.ssid) {
                    ui.text(&w.ssid, rect(r.x, r.y + 4.0, r.w, 20.0), 13.0, 400, c.text);
                    ui.text(tr("Could not connect"), rect(r.x, r.y + 22.0, r.w, 16.0), 11.5, 400, c.warn);
                } else {
                    ui.text(&w.ssid, r, 13.0, 400, c.text);
                }
                if st.wifi_ask.as_deref() == Some(&w.ssid) {
                    let mut f = a.cut_top(46.0).inset(0.0, 4.0);
                    ui.button(f.cut_right(90.0), None, tr("Connect"), Kind::Primary, Act::Submit(Field::WifiPassword));
                    f.cut_right(8.0);
                    ui.field(f, Field::WifiPassword, tr("Password"), Some(g::KEY), 13.0);
                }
            }
        }
        Quick::Bluetooth => {
            for d in &st.net.devices {
                let mut r = a.cut_top(48.0).inset(12.0, 2.0);
                ui.p.icon(g::BLUETOOTH, r.cut_left(20.0), 15.0, if d.connected { c.accent } else { c.dim });
                r.cut_left(12.0);
                if let Some(b) = d.battery {
                    ui.right(&smooth_core::i18n::percent(b), r.cut_right(44.0), 12.5, 600, c.dim);
                }
                ui.text(&d.name, rect(r.x, r.y + 4.0, r.w, 20.0), 13.0, 600, c.text);
                ui.text(if d.connected { tr("Connected") } else { tr("Paired") }, rect(r.x, r.y + 22.0, r.w, 16.0), 11.5, 400, c.dim);
            }
        }
        Quick::Sound => {
            ui.text(tr("Play through"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
            for d in &st.sound.devices {
                let r = a.cut_top(44.0).inset(0.0, 2.0);
                choice(ui, r, &d.name, d.id == st.sound.device, Act::Output(d.id.clone()));
            }
            a.cut_top(12.0);
            ui.text(tr("Apps"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
            a.cut_top(4.0);
            sessions(ui, a);
        }
        Quick::Main if st.mixer => sessions(ui, a),
        Quick::Input => {
            for l in &st.input.layouts {
                layout_row(ui, a.cut_top(INPUT_ROW).inset(0.0, 2.0), l, l.hkl == st.input.active);
            }
            if has_ime_row(st) {
                ime_row(ui, a.cut_top(INPUT_ROW).inset(0.0, 2.0), st.input.native);
            }
        }
        Quick::Color => {
            for name in &st.profiles.profiles {
                let r = a.cut_top(INPUT_ROW).inset(0.0, 2.0);
                let on = !st.profiles.current.is_empty() && name.eq_ignore_ascii_case(&st.profiles.current);
                let label = profile_label(name);
                // The tick takes 26 px from the right when this row is the active profile.
                let room = r.w - 28.0 - if on { 26.0 } else { 0.0 };
                let shown = ellipsize(ui, &label, 13.0, if on { 600 } else { 400 }, room);
                choice(ui, r, &shown, on, Act::ColorProfile(name.clone()));
            }
        }
        _ => {}
    }
}

fn session_height(st: &State) -> f32 {
    st.sound.sessions.len().max(1) as f32 * 56.0
}

fn sessions(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    if st.sound.sessions.is_empty() {
        ui.text(tr("Nothing is playing"), a.cut_top(40.0).inset(4.0, 0.0), 13.0, 400, c.faint);
    }
    for s in &st.sound.sessions {
        let mut r = a.cut_top(56.0).inset(4.0, 2.0);
        let name = if s.exe.is_empty() { tr("System sounds").to_string() } else { st.app_name(&s.exe) };
        let i = r.cut_left(32.0).center(30.0, 30.0);
        if s.exe.is_empty() {
            ui.p.icon(g::SPEAKER, i, 18.0, c.dim);
        } else {
            ui.picture(&IconRef::App(s.exe.clone()), i);
        }
        ui.spot(i, &format!("{} {name}", if s.muted { tr("Unmute") } else { tr("Mute") }), 9.0, Act::MuteApp(s.exe.clone(), !s.muted)).role = Role::Toggle(s.muted);
        r.cut_left(12.0);
        let mut top = r.cut_top(24.0);
        ui.right(&if s.muted { tr("Muted").to_string() } else { percent(s.volume) }, top.cut_right(64.0), 11.5, 400, c.dim);
        ui.text(&name, top, 12.5, 600, c.text);
        let line = r.cut_top(18.0);
        let v = if s.muted { 0.0 } else { s.volume };
        let b = rect(line.x, line.cy() - 3.0, line.w, 6.0);
        ui.p.fill(b, 3.0, c.track);
        ui.p.fill(rect(b.x, b.y, (b.w * v).max(6.0), 6.0), 3.0, c.accent);
        ui.p.circle(b.x + 6.0 + (b.w - 12.0) * v, b.cy(), 7.0, c.accent.mix(c.text, 0.35));
        let s = ui.spot(line, &name, 0.0, Act::Slide(Slide::App(s.exe.clone())));
        s.role = Role::Slider;
        s.glow = None;
        s.value = v;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixer_keeps_volume_and_tray_in_place() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0, keyboard: None };
        let closed = size(&st, ctx, Quick::Main);
        st.mixer = true;
        assert_eq!(size(&st, ctx, Quick::Main), closed);
        assert_eq!(session_height(&st), 56.0);
        st.sound.sessions = vec![smooth_platform::audio::Session { exe: String::new(), volume: 0.5, muted: false, playing: true }; 10];
        assert_eq!(size(&st, ctx, Quick::Main), closed);
        assert_eq!(session_height(&st), 560.0);
    }

    #[test]
    fn layouts_live_on_their_own_page_not_in_the_main_panel() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0, keyboard: None };
        let short_main = size(&st, ctx, Quick::Main);
        let short_page = size(&st, ctx, Quick::Input);
        st.input = smooth_platform::ime::Input {
            layouts: (0..6).map(|i| smooth_platform::ime::Layout { hkl: i + 1, name: format!("Layout {i}") }).collect(),
            active: 1,
            has_ime: true,
            native: true,
        };
        assert_eq!(size(&st, ctx, Quick::Main), short_main, "more layouts never make the main panel taller");
        assert!(size(&st, ctx, Quick::Input).1 > short_page.1, "they make the input page taller");
    }

    #[test]
    fn colour_profile_page_lists_profiles_and_clamps_to_the_screen() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 600.0, keyboard: None };
        st.profiles = smooth_platform::profile::Profiles {
            display: "LQ144P1JX01".into(),
            advanced: true,
            current: "SurfaceHDR.icm".into(),
            other: String::new(),
            profiles: (0..30).map(|i| format!("p{i}.icm")).collect(),
        };
        let (w, h) = size(&st, ctx, Quick::Color);
        assert_eq!(w, W);
        assert!((h - (ctx.h - 24.0)).abs() < 0.01, "a long list is capped to the screen and scrolls");
        st.profiles.profiles.truncate(3);
        assert!(size(&st, ctx, Quick::Color).1 < ctx.h - 24.0);
        assert_eq!(profile_label("SurfaceHDR.icm"), "SurfaceHDR");
        assert_eq!(profile_label("HDR 校准.ICC"), "HDR 校准");
        assert_eq!(profile_label("no-extension"), "no-extension");
    }
}
