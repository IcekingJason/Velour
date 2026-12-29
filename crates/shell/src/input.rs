//! The mouse and the keyboard.
use crate::acts::At;
use crate::app::{App, Tick};
use crate::overlay::{Cargo, Panel, Side, Slot};
use crate::state::*;
use crate::surface::{Place, Poke};
use crate::ui::Role;
use crate::uia::Ask;
use crate::views::topic;
use crate::win::{self, Button, Ev, PointerEvent, PointerKind, PointerPhase};
use smooth_core::config::{Bar, Island};
use smooth_core::edit::{Move, TextBox};
use smooth_core::i18n::tr;
use smooth_core::layout::{drop_index, move_item};
use smooth_core::{rect, Rect};
use smooth_platform::{audio, clipboard, keys, taskbar, util, wins};
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::*;

/// What the held mouse button is doing. Screens are given by their input window.
pub enum Grab {
    None,
    /// Pressed on a place; it counts when released on the same one.
    Press {
        win: isize,
        slot: Slot,
        place: Place,
        label: String,
        button: Button,
        x: f32,
        y: f32,
        drag: Option<String>,
        take: Option<u64>,
    },
    /// The slider and its box, and whether it is one of the thick ones.
    Slide(Slide, Rect, bool),
    Text(Field, Slot),
    /// An app being moved along the bar.
    App(String, isize),
    /// A tile being moved to another place (or into a folder) in the quick-launch grid.
    Tile,
    Island(Island),
    /// A window hanging on the pointer by its picture.
    Window,
}

/// Pointer travel that turns a click into a drag.
const APP_DRAG: f32 = 5.0;
const TILE_DRAG: f32 = 6.0;
const ISLAND_DRAG: f32 = 9.0;
const TAKE_DRAG: f32 = 6.0;
/// A click on a preview may be a hurried one.
const WINDOW_DRAG: f32 = 14.0;
/// How far one notch of the wheel scrolls.
const NOTCH: f32 = 92.0;
/// How far a finger may wander before a touch becomes a drag or a pan.
const TOUCH_SLOP: f32 = 8.0;
/// How long a finger (or pen tip) rests before its press becomes a right click.
const LONG_PRESS_MS: u64 = 480;
/// A flick at least this fast (interface units per millisecond) keeps scrolling after the finger lifts.
const FLING_MIN: f32 = 0.14;
/// How quickly a fling slows down (per millisecond).
const FLING_FRICTION: f32 = 0.0055;

/// The touch or pen contact that is currently driving the pointer.
#[derive(Clone, Copy, Debug)]
pub struct Touch {
    pub id: u32,
    pub kind: PointerKind,
    pub win: isize,
    /// Desktop units of the interface where the contact started and where it was last seen.
    pub start: (f32, f32),
    pub last: (f32, f32),
    pub moved: f32,
    pub right: bool,
    /// A second finger came down during this contact: it becomes a gesture, not a click.
    pub multi: bool,
    /// A long press already turned this contact into a right click; the lift must not click again.
    pub consumed: bool,
    /// The surface that is being scrolled by dragging its body, if the finger started panning.
    pub pan: Option<Slot>,
    /// A scrollable list under the point where the contact began, even in a gap between its rows.
    pub scroll: Option<Slot>,
    /// Vertical scroll velocity in interface units per millisecond.
    pub vy: f32,
    pub last_at: Instant,
    /// The Windows pointer time of the last move.
    pub last_time: u32,
}

/// A scroll that keeps going after a touch flick.
#[derive(Clone, Copy, Debug)]
pub struct Fling {
    pub win: isize,
    pub slot: Slot,
    pub vy: f32,
    pub at: Instant,
}

impl App {
    fn index(&self, win: isize) -> Option<usize> {
        self.screens.iter().position(|s| s.input == win)
    }

    pub fn input(&mut self, e: Ev) {
        match e {
            Ev::Move(h, x, y) => self.moved(h, x, y),
            Ev::Leave(h) => {
                // Automatic checks only pretend to have a pointer, so Windows says it is not here.
                if matches!(self.grab, Grab::None) && !self.run.hands_off {
                    if let Some(n) = self.index(h) {
                        self.point(n, None);
                    }
                }
            }
            Ev::Press(h, b, x, y) => self.press(h, b, x, y, false),
            Ev::Release(h, b, x, y) => self.release(h, b, x, y, false),
            Ev::Pointer(e) => self.pointer_event(e),
            // Letting go ourselves also reports this, perhaps after the next press.
            Ev::Lost if !win::captured() => self.let_go(),
            Ev::Wheel(h, d, x, y) => self.wheel(h, d, x, y),
            Ev::Key(k) => self.key_down(k),
            Ev::Char(c) => self.typed(c),
            Ev::Ime(ime) => self.ime(ime),
            _ => {}
        }
    }

    // The mouse.

    /// The pointer moved on screen `n`; if the bar is away, see whether it is being called.
    fn at_the_edge(&mut self, n: usize) {
        // What is full screen has the edge to itself: a video has buttons there, and in a game the
        // pointer goes anywhere without being seen.
        if self.screens[n].side == Side::Here || self.waiting(Tick::Reveal) || self.covered.contains(&self.screens[n].m.id) {
            return;
        }
        // While the bar is away, a panel in the middle of the screen hears the pointer too.
        if !self.at_edge(&self.screens[n]) {
            return;
        }
        let x = self.screens[n].point(self.last.0 - self.screens[n].m.x, 0).0;
        self.screens[n].touched(&self.st, self.motion, x);
        self.after(Tick::Reveal, 30);
    }
    fn moved(&mut self, h: isize, sx: i32, sy: i32) {
        let Some(n) = self.index(h) else { return };
        let pos = (sx, sy);
        self.last = pos;
        if self.switch_cursor.is_some() && pointer_moved(&mut self.switch_cursor, pos) && matches!(self.hover, Some((_, Slot::Sheet, _))) {
            // Re-evaluate hover if a synthetic move already cached the spot under the still cursor.
            self.hover = None;
        }
        if matches!(self.grab, Grab::Window) {
            return self.haul();
        }
        self.at_the_edge(n);
        let (x, y) = self.screens[n].desktop_point(sx, sy);
        match &self.grab {
            Grab::None => {
                self.point(n, Some((x, y)));
                self.point_clip();
            }
            Grab::Press { slot, place, x: px, y: py, take: Some(id), button: Button::Left, .. } => {
                if (x - px).hypot(y - py) > TAKE_DRAG {
                    let (id, slot, place, scale) = (*id, *slot, *place, self.screens[n].scale);
                    self.grab = Grab::None;
                    self.squeeze(n, slot, false);
                    self.feel(n, slot, place, None);
                    self.point(n, None);
                    self.take_out(id, scale);
                }
            }
            Grab::Press { slot, place, x: px, y: py, drag, button, .. } => {
                let far = (x - px).hypot(y - py);
                if *button != Button::Left {
                    return;
                }
                // A tile of the quick-launch grid, dragged: it changes places with the tiles it passes over.
                if far > TILE_DRAG {
                    let tile = self.screens[n].spot(*slot, *place).and_then(|(s, _)| match &s.act {
                        Act::TileOpen(i) => Some(*i),
                        _ => None,
                    });
                    if let Some(from) = tile {
                        let (slot, place) = (*slot, *place);
                        self.hide_tip();
                        self.squeeze(n, slot, false);
                        self.feel(n, slot, place, None);
                        // Starting another drag while the last one was settling finishes the last one first.
                        self.cancel(Tick::TileSettle);
                        if self.st.tile_drag.is_some() {
                            self.finish_tile_drag();
                        }
                        let tiles = crate::views::start::tiles(&self.st);
                        let Some(surface) = self.screens[n].surface(slot) else { return };
                        let (lx, ly) = (x - surface.rect.x, y - surface.rect.y);
                        let (cw, point) = match (surface.content_width(), surface.content_point(lx, ly)) {
                            (Some(w), Some(p)) => (w, p),
                            _ => return,
                        };
                        let slot_r = crate::views::start::slot_rect(cw, from);
                        let grip = (point.0 - slot_r.x, point.1 - slot_r.y);
                        self.st.tile_sel = Some(from);
                        self.st.tile_drag = Some(TileDrag { tiles, from, grip, pointer: point, over: Some(TileDrop::Gap(from)), settling: false, cancel: false, result: None });
                        self.grab = Grab::Tile;
                        win::set_cursor(win::Cursor::Move);
                        self.dirty |= topic::SEARCH | topic::VIEW;
                        return;
                    }
                }
                match (slot, drag.clone()) {
                    (Slot::Bar(Island::Apps), Some(key)) if far > APP_DRAG => {
                        let place = *place;
                        self.hide_tip();
                        self.feel(n, Slot::Bar(Island::Apps), place, None);
                        self.grab = Grab::App(key, h);
                        self.drag_app(n, x);
                    }
                    (Slot::Bar(i), None) if far > ISLAND_DRAG && *i != Island::Pill && self.shown.panel.is_none() => {
                        let i = *i;
                        let place = *place;
                        self.hide_tip();
                        self.squeeze(n, Slot::Bar(i), false);
                        self.feel(n, Slot::Bar(i), place, None);
                        self.grab = Grab::Island(i);
                        self.drag_island(n, i, x);
                    }
                    (Slot::Pop, None) if far > WINDOW_DRAG && matches!(self.panel(), Some(What::Windows(_))) => {
                        let (place, px, py) = (*place, *px, *py);
                        let Some((Act::Window(win), r)) = self.screens[n].spot(Slot::Pop, place).map(|(s, r)| (s.act.clone(), r)) else { return };
                        let home = self.screens[n].nest(&self.st).unwrap_or_default();
                        self.feel(n, Slot::Pop, place, None);
                        self.close(false);
                        self.point(n, None);
                        // An earlier press does not count.
                        util::pressed(VK_ESCAPE);
                        self.grab = Grab::Window;
                        self.shown.cargo = Some(Cargo { win, at: self.last, grip: (px - r.x, py - r.y), home, to: None });
                        self.haul();
                    }
                    _ => {}
                }
            }
            Grab::Slide(s, r, thick) => {
                let (s, r, thick) = (s.clone(), *r, *thick);
                self.slide(&s, r, thick, x);
            }
            Grab::Text(f, slot) => {
                let (f, slot) = (*f, *slot);
                self.place_caret(n, slot, f, x, true);
            }
            Grab::App(..) => self.drag_app(n, x),
            Grab::Tile => self.drag_tile(n, x, y),
            Grab::Island(i) => {
                let i = *i;
                self.drag_island(n, i, x);
            }
            Grab::Window => {}
        }
    }

    /// The window on the pointer follows it, and where it would go is marked.
    pub fn haul(&mut self) {
        let Some(mut c) = self.shown.cargo else { return };
        // The keyboard belongs to another program, so nobody tells us about its keys.
        self.later(Tick::Haul, 60);
        if util::pressed(VK_ESCAPE) || !wins::exists(c.win) {
            win::capture(None);
            return self.let_go();
        }
        c.at = self.last;
        let (x, y) = c.at;
        let glass = |s: &crate::overlay::Overlay| {
            let (x, y) = s.point(x - s.m.x, y - s.m.y);
            s.hit(&self.st, x, y).is_some()
        };
        let back = c.home.contains(x as f32, y as f32) || self.screens.iter().any(glass);
        c.to = if back { None } else { wins::landing(c.win, x, y) };
        self.shown.cargo = Some(c);
        if self.dirty == 0 {
            // Nothing else has changed, so there is no need to look at everything.
            self.aside();
            for s in &mut self.screens {
                if s.haul(&self.st, self.motion, Some(&c), 0).is_err() {
                    self.dirty |= topic::VIEW;
                }
            }
        }
    }
    fn drop_window(&mut self) {
        self.dirty |= topic::VIEW;
        let Some((win, to)) = self.shown.cargo.take().and_then(|c| Some((c.win, c.to?))) else { return };
        if wins::move_to(win, &to) {
            if !self.run.hands_off {
                wins::front(win);
            }
            self.after(Tick::Windows, 200);
        } else {
            self.say(tr("This window stays where it is"), tr("It runs as administrator, so Windows does not let others move it."));
        }
    }

    /// The pointer is at a point of screen `n`, or has left it.
    pub fn point(&mut self, n: usize, at: Option<(f32, f32)>) {
        let win = self.screens[n].input;
        let hit = at.and_then(|(x, y)| self.screens[n].hit(&self.st, x, y)).filter(|(s, _)| self.shown.menu.is_none() || *s == Slot::Menu).map(|(s, p)| (win, s, p));
        self.pointer = at.map(|(x, y)| (win, x, y));
        // The icons that grow under the pointer: the app buttons and the round Start, Search, background apps,
        // Show desktop and touch keyboard buttons.
        let lifts = |slot: Slot| matches!(slot, Slot::Bar(Island::Apps | Island::Start | Island::Search | Island::Background | Island::ShowDesktop | Island::TouchKeyboard | Island::Input));
        let over_apps = hit.as_ref().is_some_and(|h| lifts(h.1));
        if hit == self.hover {
            if let (true, Some((x, _))) = (over_apps, at) {
                self.screens[n].lens_to(x);
            }
            return;
        }
        let was = std::mem::replace(&mut self.hover, hit);
        // Another surface than before: that one loses its highlight.
        if let Some((w, slot, _)) = was.filter(|w| hit.is_none_or(|h| (h.0, h.1) != (w.0, w.1))) {
            if let Some(k) = self.index(w) {
                let _ = self.screens[k].with(&self.st, self.motion, slot, |cx, s| s.page.hover(cx, None));
                if let Slot::Bar(i) = slot {
                    self.screens[k].lift(&self.st, i, false, self.motion);
                }
                if lifts(slot) {
                    self.screens[k].magnify(None, self.motion);
                }
            }
        }
        if let Some((_, slot, place)) = hit {
            let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.hover(cx, place));
            if let (Slot::Bar(i), true) = (slot, was.is_none_or(|w| (w.0, w.1) != (win, slot))) {
                self.screens[n].lift(&self.st, i, true, self.motion);
            }
            let was_on = was.as_ref().is_some_and(|w| w.0 == win && lifts(w.1));
            if over_apps && !was_on {
                self.screens[n].magnify(at.map(|a| a.0), self.motion);
            }
        }
        let spot = hit.and_then(|(_, s, p)| self.screens[n].spot(s, p?)).map(|(s, _)| s.clone());
        let on_field = spot.as_ref().is_some_and(|s| s.role == Role::Field);
        let draggable = self.panel() == Some(&What::Start) && self.st.start_page == StartPage::Home && spot.as_ref().is_some_and(|s| matches!(s.act, Act::TileOpen(_)));
        let cursor = if matches!(self.grab, Grab::Tile) {
            win::Cursor::Move
        } else if on_field {
            win::Cursor::Text
        } else if draggable && self.st.tile_drag.is_none() {
            win::Cursor::Hand
        } else {
            win::Cursor::Arrow
        };
        win::set_cursor(cursor);
        // Pointing chooses in the switcher only after the cursor has moved.
        if let (Some(What::Switcher), Some(Act::Window(w))) = (self.panel(), spot.as_ref().map(|s| &s.act)) {
            if self.switch_cursor.is_none() {
                if let Some(i) = self.st.switch.iter().position(|x| x == w).filter(|i| *i != self.st.selected) {
                    self.st.selected = i;
                    self.dirty |= topic::VIEW;
                }
            }
        }
        self.previews(hit, spot.map(|s| (s.act, s.tip)));
    }

    /// Tooltips, and pictures of an app's windows when pointing at it.
    fn previews(&mut self, hit: Option<(isize, Slot, Option<Place>)>, spot: Option<(Act, Option<String>)>) {
        self.hide_tip();
        // Whoever has just called the bar is still looking for something, not pointing at it.
        let calling = self.revealed.is_some() && self.screens.iter().any(|s| self.at_edge(s));
        let rest = if calling { 1000 } else { 450 };
        let windows = match &spot {
            Some((Act::App(id), _)) if matches!(hit, Some((_, Slot::Bar(_), _))) => self.st.tasks.iter().find(|t| t.id == *id).filter(|t| !t.windows.is_empty()).map(|t| t.id.clone()),
            _ => None,
        };
        if self.soft {
            let over_it = matches!(hit, Some((_, s, _)) if s == Slot::Pop || matches!(s, Slot::Bar(i) if self.panel().and_then(crate::overlay::panel_owner) == Some(i)));
            match (&windows, self.panel()) {
                (Some(a), Some(What::Windows(b))) if a == b => self.cancel(Tick::Unhover),
                // From one app to the next without waiting.
                (Some(_), Some(What::Windows(_))) => {
                    self.cancel(Tick::Unhover);
                    self.after(Tick::Tip, 60);
                }
                _ if over_it => self.cancel(Tick::Unhover),
                _ => self.after(Tick::Unhover, 260),
            }
            if windows.is_none() && spot.as_ref().is_some_and(|s| s.1.is_some()) {
                self.after(Tick::Tip, rest);
            }
        } else if self.shown.panel.is_none() && matches!(spot, Some((Act::Open(What::Shot), _))) {
            // Long enough for a pointer that only passes by.
            self.after(Tick::Tip, 140);
        } else if windows.is_some() && self.shown.panel.is_none() || windows.is_none() && spot.is_some_and(|s| s.1.is_some()) {
            self.after(Tick::Tip, rest);
        }
    }
    fn hide_tip(&mut self) {
        self.cancel(Tick::Tip);
        if self.shown.tip.take().is_some() {
            self.dirty |= topic::VIEW;
        }
    }
    /// The pointer has rested on something long enough.
    pub fn show_tip(&mut self) {
        let Some((win, slot, Some(place))) = self.hover else { return };
        let Some(n) = self.index(win) else { return };
        if !matches!(self.grab, Grab::None) || self.shown.menu.is_some() {
            return;
        }
        let Some((s, r)) = self.screens[n].spot(slot, place).map(|(s, r)| (s.clone(), r)) else { return };
        let mon = self.screens[n].m.id;
        if let (Act::App(id), Slot::Bar(_)) = (&s.act, slot) {
            if self.st.tasks.iter().any(|t| t.id == *id && !t.windows.is_empty()) {
                if self.soft || self.shown.panel.is_none() {
                    self.open_soft(What::Windows(id.clone()), mon, r);
                }
                return;
            }
        }
        if matches!(s.act, Act::Open(What::Shot)) && self.shown.panel.is_none() {
            return self.open_soft(What::Shot, mon, r);
        }
        if let Some(t) = s.tip.filter(|t| !t.is_empty()) {
            if self.soft {
                self.close(false);
            }
            self.shown.tip = Some(Panel { what: What::Tip(t), monitor: mon, from: r });
            self.dirty |= topic::VIEW;
        }
    }

    fn press(&mut self, h: isize, button: Button, sx: i32, sy: i32, pointer: bool) {
        // Touching a flipping list stops it where it is.
        if self.fling.take().is_some() {
            self.cancel(Tick::Fling);
        }
        let Some(n) = self.index(h) else { return };
        if matches!(self.grab, Grab::Window) {
            // Any other button means "never mind".
            win::capture(None);
            return self.let_go();
        }
        let (x, y) = self.screens[n].desktop_point(sx, sy);
        self.point(n, Some((x, y)));
        self.hide_tip();
        self.show_focus(None);
        let hit = self.screens[n].hit(&self.st, x, y);
        if self.shown.menu.is_some() && !matches!(hit, Some((Slot::Menu, _))) {
            self.close_menu();
            // The menu was in the way of whatever is under it: this click only closed it.
            return;
        }
        let Some((slot, place)) = hit else { return };
        let Some((spot, r)) = place.and_then(|p| self.screens[n].spot(slot, p)).map(|(s, r)| (s.clone(), r)) else {
            // On an empty part of the bar the right button still means the bar's menu.
            if self.is_island(n, slot) && button == Button::Right {
                self.open_menu(What::Menu(Menu::Bar), self.screens[n].m.id, x, y);
            } else {
                self.set_field(self.home_field());
            }
            return;
        };
        let place = place.unwrap();
        // A tray right-click hands focus over on release, after the click is confirmed.
        if button != Button::Right || !matches!(spot.alt, Act::TrayMenu(_)) {
            self.resume_tray_input(h);
        }
        // Using a panel that opened by itself makes it stay, and gives it the keyboard.
        if self.soft && button == Button::Left && matches!(spot.act, Act::Field(_)) {
            self.keep_open(h);
        }
        // Back from another window to one of ours that stayed open.
        if slot == Slot::Sheet && matches!(self.panel(), Some(What::Settings(_) | What::Welcome(_))) && wins::foreground() != h {
            self.keep_open(h);
        }
        // Touch and pen contacts are captured by the pointer system; only the mouse needs mouse capture.
        if !pointer {
            win::capture(Some(h));
        }
        self.grab = match (&spot.act, button) {
            (Act::Slide(s), Button::Left) => {
                let thick = spot.r.h > 26.0;
                self.slide(s, r, thick, x);
                Grab::Slide(s.clone(), r, thick)
            }
            (Act::Field(f), Button::Left) => {
                self.set_field(Some(*f));
                self.place_caret(n, slot, *f, x, win::held(VK_SHIFT));
                Grab::Text(*f, slot)
            }
            _ => {
                if button == Button::Left && matches!(slot, Slot::Bar(_)) {
                    self.squeeze(n, slot, true);
                }
                self.feel(n, slot, place, Some((x, y)));
                Grab::Press { win: h, slot, place, label: spot.label.clone(), button, x, y, drag: spot.drag.clone(), take: spot.take }
            }
        };
    }
    /// What was pressed gives way and lights up at that point; `None` when it is let go.
    fn feel(&mut self, n: usize, slot: Slot, place: Place, at: Option<(f32, f32)>) {
        let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| {
            s.page.press(cx, place, at.map(|(x, y)| (x - s.rect.x, y - s.rect.y)))?;
            match s.page.spot(place).and_then(|p| p.pic.as_ref()) {
                Some(key) => s.page.poke(cx, key, if at.is_some() { Poke::Down } else { Poke::Up }),
                None => Ok(()),
            }
        });
    }
    /// A panel that has grown out of an island takes its place, but is not the bar.
    fn is_island(&self, n: usize, slot: Slot) -> bool {
        matches!(slot, Slot::Bar(_)) && matches!(self.screens[n].surface(slot).map(|s| &s.what), Some(What::Island(_)))
    }
    /// The glass gives way a little under the finger.
    fn squeeze(&mut self, n: usize, slot: Slot, down: bool) {
        let on = if down { self.motion.feedback() } else { self.motion.bounce() };
        let island = matches!(self.screens[n].surface(slot).map(|s| &s.what), Some(What::Island(i)) if *i != Island::Apps);
        // Letting go always counts, whatever the island has become since.
        if !down || island && !self.motion.reduced {
            let _ = self.screens[n].with(&self.st, self.motion, slot, |_, s| s.glass.press(down, on));
        }
    }

    fn release(&mut self, h: isize, button: Button, sx: i32, sy: i32, pointer: bool) {
        let Some(n) = self.index(h) else { return };
        if matches!(self.grab, Grab::Window) {
            self.moved(h, sx, sy);
        }
        let (x, y) = self.screens[n].desktop_point(sx, sy);
        let monitor = self.screens[n].m.id;
        let grab = std::mem::replace(&mut self.grab, Grab::None);
        if !pointer {
            win::capture(None);
        }
        match grab {
            Grab::Press { win, slot, place, label, button: b, .. } if win == h && b == button => {
                self.squeeze(n, slot, false);
                self.feel(n, slot, place, None);
                let hit = self.screens[n].hit(&self.st, x, y);
                let Some((spot, from)) = self.screens[n].spot(slot, place).map(|(s, r)| (s.clone(), r)) else { return };
                // The page may have changed in the meantime; then this is a different button.
                if hit != Some((slot, Some(place))) || spot.label != label {
                    return;
                }
                let at = At { monitor, slot, from, x, y };
                match button {
                    Button::Left => self.act(spot.act, at),
                    Button::Right => self.right_click(n, slot, place, x, y),
                    Button::Middle => match spot.act {
                        Act::App(id) if slot == Slot::Bar(Island::Apps) && self.st.cfg.bar.middle_click_closes => self.act(Act::CloseApp(id), at),
                        Act::App(id) => self.act(Act::NewWindow(id), at),
                        Act::Window(w) => self.act(Act::CloseWindow(w), at),
                        _ => {} // any other middle button does nothing
                    },
                }
            }
            Grab::Press { slot, place, .. } => {
                self.squeeze(n, slot, false);
                self.feel(n, slot, place, None);
            }
            Grab::Slide(s, ..) => self.slide_end(&s),
            Grab::App(id, _) => self.drop_app(n, &id),
            Grab::Tile => self.drop_tile(),
            Grab::Island(..) => {
                self.shown.held = None;
                self.dirty |= topic::VIEW;
            }
            Grab::Window => self.drop_window(),
            _ => {}
        }
        // What was pressed may have taken the bar off this screen.
        if let Some(n) = self.screens.iter().position(|s| s.m.id == monitor) {
            self.point(n, Some((x, y)));
        }
    }
    /// A right click (or a long press, or a pen barrel button) on a place of the screen.
    fn right_click(&mut self, n: usize, slot: Slot, place: Place, x: f32, y: f32) {
        let Some((spot, from)) = self.screens[n].spot(slot, place).map(|(s, r)| (s.clone(), r)) else { return };
        // The menu is about this one, so the card next to the results should be too.
        if let Act::Result(i) = spot.act {
            self.st.selected = i;
            self.st.hit_action = None;
            self.dirty |= topic::SEARCH;
        }
        let act = match (&spot.alt, slot) {
            (Act::None, _) if self.is_island(n, slot) => Act::Open(What::Menu(Menu::Bar)),
            (Act::TrayMenu(i), _) if win::held(VK_SHIFT) => {
                let Some(icon) = self.st.tray.get(*i) else { return };
                let pid = smooth_platform::tray::owner_pid(icon);
                let end = (pid != 0 && !wins::is_shell(pid)).then_some(pid);
                Act::Open(What::Menu(Menu::Tray(end, icon.pin_key.clone())))
            }
            _ => spot.alt,
        };
        self.act(act, At { monitor: self.screens[n].m.id, slot, from, x, y });
    }

    // Touch and pen.

    fn touch_keyboard(&self) {
        if self.run.hands_off {
            return;
        }
        util::thread("touch keyboard", || {
            if !smooth_platform::ime::touch_keyboard_open() {
                let _ = smooth_platform::ime::touch_keyboard();
            }
        });
    }

    fn pointer_event(&mut self, e: PointerEvent) {
        match e.phase {
            PointerPhase::Down => self.pointer_down(e),
            PointerPhase::Move => self.pointer_move(e),
            PointerPhase::Up => self.pointer_up(e),
            PointerPhase::Cancel => self.pointer_cancel(e.id),
            PointerPhase::Hover => {
                // A hovering pen moves the highlight and tooltips like a mouse would.
                if e.kind == PointerKind::Pen && self.touch.is_none() && matches!(self.grab, Grab::None) {
                    self.moved(e.window, e.x, e.y);
                }
            }
            PointerPhase::Leave => {
                if e.kind == PointerKind::Pen && self.touch.is_none() && matches!(self.grab, Grab::None) && !self.run.hands_off {
                    if let Some(n) = self.index(e.window) {
                        self.point(n, None);
                    }
                }
            }
            PointerPhase::Wheel(delta) => {
                if delta != 0 {
                    if self.fling.take().is_some() {
                        self.cancel(Tick::Fling);
                    }
                    self.wheel(e.window, delta, e.x, e.y);
                }
            }
        }
    }

    fn pointer_down(&mut self, e: PointerEvent) {
        if self.contacts.contains(&e.id) {
            return;
        }
        // A pen taking over while a palm rests on the screen, or a second finger during a touch.
        if let Some(t) = self.touch {
            if e.kind == PointerKind::Pen && t.kind == PointerKind::Touch {
                self.pointer_cancel(t.id);
                self.contacts.clear();
            } else {
                self.contacts.push(e.id);
                if let Some(t) = &mut self.touch {
                    t.multi = true;
                }
                self.cancel(Tick::LongPress);
                return;
            }
        }
        if !self.contacts.is_empty() {
            // An earlier contact is still down (the active one was cancelled); wait until all of them lift.
            self.contacts.push(e.id);
            return;
        }
        let Some(n) = self.index(e.window) else { return };
        let (x, y) = self.screens[n].desktop_point(e.x, e.y);
        if self.fling.take().is_some() {
            self.cancel(Tick::Fling);
        }
        let button = if e.right { Button::Right } else { Button::Left };
        let field_before = self.st.field;
        let scroll = self.screens[n].scroll_target(x, y);
        let now = Instant::now();
        self.touch = Some(Touch {
            id: e.id,
            kind: e.kind,
            win: e.window,
            start: (x, y),
            last: (x, y),
            moved: 0.0,
            right: e.right,
            multi: false,
            consumed: false,
            pan: None,
            scroll,
            vy: 0.0,
            last_at: now,
            last_time: e.time,
        });
        self.contacts.push(e.id);
        if button == Button::Left {
            self.later(Tick::LongPress, LONG_PRESS_MS);
        }
        self.press(e.window, button, e.x, e.y, true);
        // Tapping a text box with a finger or pen brings up the touch keyboard when it is not already there.
        if button == Button::Left && self.st.field.is_some() && (self.st.field != field_before || matches!(self.grab, Grab::Text(..))) {
            self.touch_keyboard();
        }
    }

    fn pointer_move(&mut self, e: PointerEvent) {
        let Some(mut t) = self.touch else { return };
        // A second finger cancels a plain tap or drag, but the first finger may keep scrolling the list it started.
        if t.id != e.id || t.consumed || (t.multi && t.pan.is_none()) {
            return;
        }
        let Some(n) = self.index(e.window) else { return };
        let (x, y) = self.screens[n].desktop_point(e.x, e.y);
        let now = Instant::now();
        let dt = e.time.wrapping_sub(t.last_time) as f32;
        let prev = t.last;
        if dt > 0.0 && dt < 300.0 {
            let v = (y - prev.1) / dt;
            t.vy = (t.vy * 0.55 + v * 0.45).clamp(-6.0, 6.0);
        }
        t.last = (x, y);
        t.last_at = now;
        t.last_time = e.time;
        t.moved = t.moved.max((x - t.start.0).hypot(y - t.start.1));
        let mut start_pan = false;
        if t.pan.is_none() && !t.right {
            let (dx, dy) = (x - t.start.0, y - t.start.1);
            match self.grab {
                Grab::Press { win, slot, place, take, .. } if win == e.window => {
                    let scrollable = self.screens[n].surface(slot).is_some_and(|s| s.page.scrollable());
                    if wants_pan(dx, dy, t.moved, take.is_none(), scrollable) {
                        // The finger is pulling a scrollable list: let go of the button under it and pan instead.
                        self.squeeze(n, slot, false);
                        self.feel(n, slot, place, None);
                        self.grab = Grab::None;
                        self.point(n, None);
                        t.pan = Some(slot);
                        t.vy = 0.0;
                        start_pan = true;
                    }
                }
                Grab::None => {
                    // A gap between rows of a scrollable list still scrolls it.
                    if let Some(slot) = t.scroll {
                        if wants_pan(dx, dy, t.moved, true, true) {
                            t.pan = Some(slot);
                            t.vy = 0.0;
                            start_pan = true;
                        }
                    }
                }
                _ => {}
            }
        }
        self.touch = Some(t);
        if t.moved > TOUCH_SLOP {
            self.cancel(Tick::LongPress);
        }
        if start_pan {
            return;
        }
        if let Some(slot) = t.pan {
            let by = -(y - prev.1);
            if by != 0.0 {
                let moved = self.screens[n]
                    .with(&self.st, self.motion, slot, |cx, s| {
                        let what = s.what.clone();
                        s.page.pan(cx, &what, by)
                    })
                    .and_then(Result::ok)
                    .unwrap_or(false);
                if moved {
                    self.dirty |= topic::VIEW;
                } else if let Some(t) = &mut self.touch {
                    t.vy = 0.0;
                }
            }
            return;
        }
        self.moved(e.window, e.x, e.y);
    }

    fn pointer_up(&mut self, e: PointerEvent) {
        self.contacts.retain(|c| *c != e.id);
        let Some(t) = self.touch else { return };
        if t.id != e.id {
            return;
        }
        self.touch = None;
        self.cancel(Tick::LongPress);
        let Some(n) = self.index(e.window) else { return };
        if t.consumed {
            self.point(n, None);
            return;
        }
        if let Some(slot) = t.pan {
            self.point(n, None);
            if self.contacts.is_empty() && t.last_at.elapsed() < Duration::from_millis(140) && t.vy.abs() >= FLING_MIN {
                self.fling = Some(Fling { win: e.window, slot, vy: -t.vy, at: Instant::now() });
                self.after(Tick::Fling, 16);
            }
            return;
        }
        if t.multi {
            self.let_go();
            self.point(n, None);
            return;
        }
        let button = if t.right { Button::Right } else { Button::Left };
        self.release(e.window, button, e.x, e.y, true);
        if self.index(e.window).is_some() {
            self.point(n, None);
        }
    }

    fn pointer_cancel(&mut self, id: u32) {
        self.contacts.retain(|c| *c != id);
        let Some(t) = self.touch else { return };
        if t.id != id {
            return;
        }
        self.touch = None;
        self.cancel(Tick::LongPress);
        if t.pan.is_none() {
            self.let_go();
        }
        if let Some(n) = self.index(t.win) {
            self.point(n, None);
        }
    }

    /// A touch or pen contact has rested long enough on one place: open what a right click would.
    pub fn long_press(&mut self) {
        let Some(t) = self.touch else { return };
        if t.consumed || t.multi || t.right || t.pan.is_some() {
            return;
        }
        let Some(n) = self.index(t.win) else { return };
        let Grab::Press { win, slot, place, .. } = self.grab else { return };
        if win != t.win || t.moved > TOUCH_SLOP {
            return;
        }
        self.squeeze(n, slot, false);
        self.feel(n, slot, place, None);
        self.grab = Grab::None;
        if let Some(t) = &mut self.touch {
            t.consumed = true;
        }
        self.right_click(n, slot, place, t.last.0, t.last.1);
    }

    /// One step of a list still coasting after a flick.
    pub fn fling_tick(&mut self) {
        let Some(f) = self.fling.take() else { return };
        let now = Instant::now();
        let dt = now.saturating_duration_since(f.at).as_secs_f32() * 1000.0;
        if dt <= 0.0 {
            self.fling = Some(f);
            self.after(Tick::Fling, 8);
            return;
        }
        let Some(n) = self.index(f.win) else { return };
        let dt = dt.min(32.0);
        let by = f.vy * dt;
        let moved = self.screens[n]
            .with(&self.st, self.motion, f.slot, |cx, s| {
                let what = s.what.clone();
                s.page.pan(cx, &what, by)
            })
            .and_then(Result::ok)
            .unwrap_or(false);
        if moved {
            self.dirty |= topic::VIEW;
        }
        let vy = fling_speed(f.vy, dt);
        if moved && vy.abs() >= 0.03 {
            self.fling = Some(Fling { vy, at: now, ..f });
            self.after(Tick::Fling, 16);
        }
    }

    /// The button was released where we could not see it.
    pub fn let_go(&mut self) {
        match std::mem::replace(&mut self.grab, Grab::None) {
            Grab::None => {}
            Grab::Press { win, slot, place, .. } => {
                if let Some(n) = self.index(win) {
                    self.squeeze(n, slot, false);
                    self.feel(n, slot, place, None);
                }
            }
            Grab::Slide(s, ..) => self.slide_end(&s),
            Grab::App(id, win) => {
                if let Some(n) = self.index(win) {
                    self.drop_app(n, &id);
                }
            }
            Grab::Tile => self.drop_tile(),
            Grab::Island(..) => {
                self.shown.held = None;
                self.dirty |= topic::VIEW;
            }
            Grab::Window => {
                self.shown.cargo = None;
                self.dirty |= topic::VIEW;
            }
            Grab::Text(..) => {}
        }
    }

    fn slide(&mut self, s: &Slide, r: Rect, thick: bool, x: f32) {
        let v = if thick { (x - r.x - r.h / 2.0) / (r.w - r.h) } else { (x - r.x) / r.w };
        self.slide_to(s, v.clamp(0.0, 1.0));
    }
    pub fn slide_to(&mut self, s: &Slide, v: f32) {
        match s {
            Slide::Volume => {
                if self.st.sound.muted && v > 0.0 {
                    let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                }
                (self.st.sound.volume, self.st.sound.muted) = (v, false);
                let _ = self.to.audio.send(audio::Cmd::Volume(v));
                self.dirty |= topic::SOUND;
            }
            Slide::App(exe) => {
                for x in self.st.sound.sessions.iter_mut().filter(|x| x.exe == *exe) {
                    x.volume = v;
                }
                let _ = self.to.audio.send(audio::Cmd::Session(exe.clone(), v));
                self.dirty |= topic::SOUND;
            }
            Slide::Brightness(m) => {
                for x in self.st.screens.iter_mut().filter(|x| x.monitor == *m) {
                    x.level = v;
                }
                let _ = self.to.light.send(smooth_platform::power::Cmd::Set(*m, v));
                self.dirty |= topic::SOUND;
            }
            Slide::Seek => {
                if let Some(t) = &mut self.st.track {
                    (t.position, t.at) = (t.duration * v as f64, Instant::now());
                    self.dirty |= topic::MEDIA;
                }
            }
            Slide::Tint => self.set(|c| c.look.tint = 0.3 + 0.65 * v),
            Slide::WallTint => self.set(|c| c.look.wall_tint = v.clamp(0.0, 1.0)),
            Slide::Shadow => self.set(|c| c.look.shadow = v.clamp(0.0, 1.0)),
            Slide::IconSize => self.set(|c| c.bar.icon_size = (Bar::ICON_SIZE_MIN + (Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN) * v).round()),
        }
    }
    fn slide_end(&mut self, s: &Slide) {
        // A song is moved once, when the finger lifts.
        if let (Slide::Seek, Some(t)) = (s, &self.st.track) {
            let _ = self.to.media.send(smooth_platform::media::Cmd::Seek(t.position));
        }
    }

    fn drag_app(&mut self, n: usize, x: f32) {
        let Grab::App(id, _) = &self.grab else { return };
        let id = id.clone();
        let scale = self.screens[n].scale;
        let _ = self.screens[n].with(&self.st, self.motion, Slot::Bar(Island::Apps), |_, s| {
            s.page.held = Some(id.clone());
            s.page.carry(&id, x - s.rect.x, scale)
        });
        // The others make room.
        let Some(s) = self.screens[n].surface(Slot::Bar(Island::Apps)) else { return };
        let centres: Vec<(String, f32)> = s.page.out.spots.iter().filter_map(|p| Some((p.drag.clone()?, p.r.cx() + s.rect.x))).collect();
        let Some(from) = centres.iter().position(|c| c.0 == id) else { return };
        let to = drop_index(&centres.iter().map(|c| c.1).collect::<Vec<_>>(), from, x);
        if to != from {
            let place = |st: &State, k: &str| st.order.iter().position(|o| o == k);
            if let (Some(a), Some(b)) = (place(&self.st, &id), place(&self.st, &centres[to].0)) {
                move_item(&mut self.st.order, a, b);
                self.windows();
            }
        }
    }
    fn drop_app(&mut self, n: usize, _id: &str) {
        let _ = self.screens[n].with(&self.st, self.motion, Slot::Bar(Island::Apps), |_, s| s.page.held = None);
        self.dirty |= topic::APPS;
        let pins: Vec<String> = self.st.order.iter().filter(|o| self.st.pins().contains(o)).cloned().collect();
        if pins != self.st.pins() {
            self.set(|c| c.bar.pins = Some(pins));
        }
    }
    /// While a tile is dragged, the compositor layers follow the pointer: the others close up, lean away from the
    /// drop line and later settle back. The settings are written once, when the drop has settled.
    fn drag_tile(&mut self, n: usize, x: f32, y: f32) {
        let Some((cw, point)) = self.screens[n].start_content(x, y) else { return };
        let Some(d) = self.st.tile_drag.as_mut() else { return };
        if d.settling {
            return;
        }
        d.pointer = point;
        d.over = crate::views::start::drop_at(&d.tiles, d.from, point, cw, d.grip);
        if let Some(o) = d.over {
            self.st.tile_sel = Some(match o {
                TileDrop::Gap(k) => k.min(d.tiles.len().saturating_sub(1)),
                TileDrop::Merge(i) => i,
            });
        }
        self.screens[n].drag_tiles(&self.st, self.motion);
    }
    fn drop_tile(&mut self) {
        let reduced = self.motion.reduced;
        let Some(d) = self.st.tile_drag.as_mut() else { return };
        if d.settling {
            return;
        }
        let (from, over) = (d.from, d.over);
        let mut cancel = true;
        if let Some(over) = over {
            let same_slot = matches!(over, TileDrop::Gap(k) if k == from);
            if !same_slot {
                let result = crate::views::start::drop_order(&d.tiles, from, over);
                let same = result == d.tiles;
                d.result = Some(result);
                d.cancel = same;
                d.over = Some(over);
                cancel = same;
            }
        }
        if cancel {
            d.result = None;
            d.cancel = true;
        }
        d.settling = true;
        self.cancel(Tick::TileSettle);
        self.dirty |= topic::SEARCH | topic::VIEW;
        if reduced {
            self.finish_tile_drag();
        } else {
            self.after(Tick::TileSettle, 360);
        }
    }
    /// Escape while dragging: the tile springs back to where it came from and nothing is saved.
    pub fn cancel_tile_drag(&mut self) {
        self.grab = Grab::None;
        win::capture(None);
        win::set_cursor(win::Cursor::Arrow);
        let reduced = self.motion.reduced;
        if let Some(d) = self.st.tile_drag.as_mut() {
            if d.settling {
                return;
            }
            d.settling = true;
            d.cancel = true;
            d.result = None;
            d.over = Some(TileDrop::Gap(d.from));
        }
        self.dirty |= topic::SEARCH | topic::VIEW;
        self.cancel(Tick::TileSettle);
        if reduced {
            self.finish_tile_drag();
        } else {
            self.after(Tick::TileSettle, 360);
        }
    }
    fn drag_island(&mut self, n: usize, i: Island, x: f32) {
        self.shown.held = Some((i, x));
        self.dirty |= topic::VIEW;
        // The first island to the right of the pointer comes after it.
        let next = self.screens[n].bar.iter().filter(|b| b.0 != i && b.1.rect.cx() > x).min_by(|a, b| a.1.rect.x.total_cmp(&b.1.rect.x)).map(|b| b.0);
        let mut order = self.st.cfg.bar.order.clone();
        order.retain(|o| *o != i);
        let at = next.and_then(|k| order.iter().position(|o| *o == k)).unwrap_or(order.len());
        order.insert(at, i);
        if order != self.st.cfg.bar.order {
            self.set(|c| c.bar.order = order);
        }
    }

    fn wheel(&mut self, h: isize, delta: i32, sx: i32, sy: i32) {
        if self.fling.take().is_some() {
            self.cancel(Tick::Fling);
        }
        let Some(n) = self.index(h) else { return };
        let (x, y) = self.screens[n].desktop_point(sx, sy);
        let Some((slot, _)) = self.screens[n].hit(&self.st, x, y) else { return };
        let bar = matches!(self.screens[n].surface(slot).map(|s| &s.what), Some(What::Island(Island::Pill | Island::Status)));
        if bar {
            // Fine wheels send many small steps.
            self.turned += delta;
            let steps = self.turned / 60;
            if steps != 0 {
                self.turned -= steps * 60;
                self.volume(steps);
            }
            return;
        }
        let scrolled = self.screens[n]
            .with(&self.st, self.motion, slot, |cx, s| {
                let what = s.what.clone();
                s.page.scroll(cx, &what, -delta as f32 / 120.0 * NOTCH)
            })
            .and_then(Result::ok)
            .unwrap_or(false);
        if scrolled {
            // Painting new strips asked for their pictures; this lets the loader pick them up now, not after some
            // unrelated event happens to repaint the page.
            self.dirty |= topic::VIEW;
        }
        self.hover = None;
        self.point(n, Some((x, y)));
        self.point_clip();
    }
    /// Louder or quieter, and show how much.
    pub fn volume(&mut self, steps: i32) {
        let _ = self.to.audio.send(audio::Cmd::Step(steps));
        self.st.sound.volume = (self.st.sound.volume + steps as f32 / 100.0).clamp(0.0, 1.0);
        if steps > 0 {
            self.st.sound.muted = false;
        }
        self.volume_shown();
    }
    pub fn volume_shown(&mut self) {
        self.st.volume_until = Some(Instant::now() + Duration::from_millis(1500));
        self.dirty |= topic::SOUND | topic::PILL;
    }

    // Text.

    /// The field that has the caret when nothing else does.
    fn home_field(&self) -> Option<Field> {
        match self.panel()? {
            What::Search => Some(Field::Search),
            What::Clips => Some(Field::Clips),
            What::Plugin => Some(Field::Module),
            _ => None,
        }
    }
    /// A key was pressed while no field had the caret. Start hands over to the Search panel; the others take their
    /// own field (the clips list, a module's line).
    fn take_typing(&mut self, keep_ime: bool) {
        if self.st.field.is_some() {
            return;
        }
        if self.panel() == Some(&What::Start) {
            let monitor = self.shown.panel.as_ref().map(|p| p.monitor);
            self.st.start_nav = false;
            self.st.start_page = StartPage::Home;
            if keep_ime {
                // Do not cancel the input method's composition: it is the first key of what the user is typing.
                self.open_ime(What::Search, monitor);
            } else {
                self.open(What::Search, monitor, None);
            }
            // Opening Search starts with an empty box; the key that opened it is typed in by the caller.
            self.st.drafts.insert(Field::Search, TextBox::default());
            if keep_ime {
                self.set_field_keep_ime(Some(Field::Search));
            } else {
                self.set_field(Some(Field::Search));
            }
        } else {
            self.set_field(self.home_field());
        }
    }
    fn composing(&self) -> bool {
        self.st.field.and_then(|f| self.st.drafts.get(&f)).is_some_and(TextBox::composing)
    }
    fn cancel_ime(&mut self) {
        if let Some(f) = self.st.field {
            if let Some(t) = self.st.drafts.get_mut(&f) {
                if t.preedit.take().is_some() {
                    self.dirty |= topic::EDIT;
                }
            }
        }
        if let Some((n, _)) = self.front() {
            win::cancel_ime(self.screens[n].input);
        }
    }
    pub fn set_field(&mut self, f: Option<Field>) {
        self.assign_field(f, true);
    }
    /// Move the caret to a field without telling the input method to drop what it is composing.
    pub(crate) fn set_field_keep_ime(&mut self, f: Option<Field>) {
        self.assign_field(f, false);
    }
    fn assign_field(&mut self, f: Option<Field>, cancel_ime: bool) {
        if self.st.field == f {
            return;
        }
        if cancel_ime {
            self.cancel_ime();
        }
        self.commit_field();
        self.st.field = f;
        if let Some(f) = f {
            self.st.drafts.entry(f).or_default();
        }
        self.dirty |= topic::EDIT;
    }
    fn place_caret(&mut self, n: usize, slot: Slot, f: Field, x: f32, select: bool) {
        if self.composing() {
            self.cancel_ime();
        }
        // The field may be in a scrolled part whose top is now below the keyboard.
        self.reveal = true;
        let Some((left, size)) = self.screens[n].surface(slot).and_then(|s| s.page.edit(f).map(|(r, q)| (r.x + s.rect.x, q))) else { return };
        let sh = self.gfx.shared.clone();
        let Some(t) = self.st.drafts.get_mut(&f) else { return };
        let shown = if f == Field::WifiPassword { "•".repeat(t.len()) } else { t.text.clone() };
        t.place(sh.char_at(&shown, size, 400, x - left), select);
        self.dirty |= topic::EDIT;
    }
    /// Typing into a field; `true` when it changed the text.
    fn edit_key(&mut self, f: Field, k: VIRTUAL_KEY, ctrl: bool, shift: bool) -> bool {
        let host = self.link_host();
        let t = self.st.drafts.entry(f).or_default();
        let before = t.text.clone();
        match k {
            VK_LEFT => t.go(if ctrl { Move::WordLeft } else { Move::Left }, shift),
            VK_RIGHT => t.go(if ctrl { Move::WordRight } else { Move::Right }, shift),
            VK_HOME => t.go(Move::Start, shift),
            VK_END => t.go(Move::End, shift),
            VK_BACK => t.delete(if ctrl { Move::WordLeft } else { Move::Left }),
            VK_DELETE => t.delete(if ctrl { Move::WordRight } else { Move::Right }),
            VK_A if ctrl => t.select_all(),
            VK_C | VK_X | VK_INSERT if ctrl => {
                let s = t.selected();
                // A password is never copied out.
                if !s.is_empty() && f != Field::WifiPassword {
                    clipboard::write(host, &clipboard::Clip::Text(s));
                    if k == VK_X {
                        t.insert("");
                    }
                }
            }
            VK_V if ctrl => {
                if let Some(clipboard::Clip::Text(s)) = clipboard::read(host) {
                    t.insert(&s);
                }
            }
            _ => return false,
        }
        self.dirty |= topic::EDIT;
        self.st.drafts[&f].text != before
    }
    pub fn ime(&mut self, ime: win::Ime) {
        if self.shown.menu.is_some() {
            return;
        }
        self.take_typing(true);
        let Some(f) = self.st.field else { return };
        self.show_focus(None);
        match ime {
            win::Ime::Preedit(s, cursor) => {
                self.st.drafts.entry(f).or_default().set_preedit(&s, cursor);
                self.dirty |= topic::EDIT;
            }
            win::Ime::Commit(s) => {
                let changed = !s.is_empty();
                self.st.drafts.entry(f).or_default().commit_preedit(&s);
                self.dirty |= topic::EDIT;
                if changed {
                    self.edited(f);
                }
            }
            win::Ime::End => {
                if let Some(t) = self.st.drafts.get_mut(&f) {
                    if t.preedit.take().is_some() {
                        self.dirty |= topic::EDIT;
                    }
                }
            }
        }
    }
    pub fn typed(&mut self, c: char) {
        if self.key_used || c.is_control() || win::held(VK_CONTROL) && !win::held(VK_MENU) {
            return;
        }
        if self.shown.menu.is_some() {
            return;
        }
        let from_start = self.st.field.is_none() && self.panel() == Some(&What::Start);
        self.take_typing(false);
        let Some(f) = self.st.field else { return };
        self.show_focus(None);
        if from_start {
            // The first key in Start opens Search already containing what was typed.
            self.st.drafts.insert(f, TextBox::new(c.encode_utf8(&mut [0; 4])));
        } else {
            self.st.drafts.entry(f).or_default().insert(c.encode_utf8(&mut [0; 4]));
        }
        self.dirty |= topic::EDIT;
        self.edited(f);
    }
    /// The text of a field is different now.
    pub fn edited(&mut self, f: Field) {
        match f {
            Field::Search => {
                let q = self.st.draft(f).trim().to_string();
                // A module's trigger word opens it straight away: `热榜 微博` (for a module somebody adds).
                if matches!(self.panel(), Some(What::Start | What::Search)) {
                    if let Some((plugin, rest)) = crate::plugins::trigger(&q) {
                        self.open_module(plugin, rest);
                        return;
                    }
                }
                (self.st.results, self.st.selected) = (crate::search::results(&self.st, self.st.draft(f)), 0);
                self.st.tile_sel = None;
                self.st.hit_action = None;
                // What people type next after `:`; a page's own name for an address.
                if smooth_core::search::suggestions(&q).is_some_and(|r| !r.is_empty()) && self.st.cfg.search.suggest {
                    self.later(Tick::Suggest, 180);
                }
                if smooth_core::search::as_url(&q).is_some() {
                    self.later(Tick::Preview, 320);
                }
                self.later(Tick::Files, 260);
                self.dirty |= topic::SEARCH;
            }
            Field::Module => {
                self.later(Tick::Module, 220);
                self.dirty |= topic::EDIT | topic::VIEW;
            }
            Field::Town => self.later(Tick::Towns, 350),
            Field::Filter => self.filter_switcher(),
            Field::Clips => self.first_clip(),
            _ => {}
        }
    }

    // The keyboard.

    fn key_down(&mut self, k: u16) {
        let k = VIRTUAL_KEY(k);
        self.key_used = false;
        if self.composing() {
            return;
        }
        if k == VK_ESCAPE && matches!(self.grab, Grab::Tile) {
            self.cancel_tile_drag();
            return;
        }
        let (ctrl, shift) = (win::held(VK_CONTROL), win::held(VK_SHIFT));
        if self.shown.panel.is_none() && self.shown.menu.is_none() {
            return;
        }
        let menu = self.shown.menu.is_some();
        let searching = self.panel() == Some(&What::Search) && !self.st.draft(Field::Search).trim().is_empty();
        match k {
            VK_ESCAPE if menu => return self.close_menu(),
            VK_ESCAPE => {
                if self.panel() == Some(&What::Start) && self.st.start_nav {
                    self.st.start_nav = false;
                    self.dirty |= topic::VIEW;
                    return;
                }
                if self.panel() == Some(&What::Start) && self.st.start_page != StartPage::Home {
                    self.st.start_page = StartPage::Home;
                    self.dirty |= topic::VIEW;
                    return;
                }
                // Inside the drawer of the chosen row: Esc goes back to the row first.
                if self.panel() == Some(&What::Search) && self.st.hit_action.is_some() {
                    self.st.hit_action = None;
                    self.dirty |= topic::SEARCH;
                    return;
                }
                if let Some(f @ (Field::TileAlias | Field::TileName)) = self.st.field {
                    // Leaving a tile's alias or folder name as it was.
                    self.st.tile_edit = None;
                    self.st.drafts.insert(f, TextBox::default());
                    self.set_field(None);
                    self.dirty |= topic::VIEW;
                    return;
                }
                match self.st.field {
                    Some(f) if !self.st.draft(f).is_empty() && matches!(f, Field::Search | Field::Filter | Field::Clips) => {
                        self.st.drafts.insert(f, TextBox::default());
                        self.dirty |= topic::EDIT;
                        self.edited(f);
                    }
                    Some(Field::WifiPassword) => {
                        self.set_field(None);
                        self.forget_password();
                        self.dirty |= topic::VIEW;
                    }
                    _ => self.close(true),
                }
                return;
            }
            _ if self.clips_key(k, ctrl) => return,
            VK_TAB => return self.step(if shift { -1 } else { 1 }),
            VK_UP | VK_DOWN if menu => return self.step(if k == VK_UP { -1 } else { 1 }),
            VK_UP | VK_DOWN if searching && self.focus.is_none() => {
                // Another row: the drawer's pills are left behind.
                self.st.hit_action = None;
                let n = self.st.results.len().min(crate::views::search::ROWS);
                if n > 0 {
                    self.st.selected = (self.st.selected + if k == VK_UP { n - 1 } else { 1 }) % n;
                    self.dirty |= topic::SEARCH;
                    self.reveal = true;
                }
                return;
            }
            // In the drawer of the chosen row: → steps into its pills, ← → walk them, ← on the first goes back.
            VK_LEFT | VK_RIGHT if searching && self.focus.is_none() && !menu => {
                let count = self.st.results.get(self.st.selected).map_or(0, |h| crate::views::search::pill_count(&self.gfx.shared, h));
                if let Some(next) = crate::views::search::step_pill(self.st.hit_action, count, k == VK_RIGHT) {
                    self.st.hit_action = next;
                    self.dirty |= topic::SEARCH;
                    return;
                }
                // Nothing to walk (no pills, or ← on the row itself): the key belongs to the caret in the box.
            }
            // In the trigger grid of the empty Search panel: arrows move through the tiles.
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN if self.panel() == Some(&What::Search) && self.st.draft(Field::Search).trim().is_empty() && self.focus.is_none() && !menu => {
                let n = crate::views::search::features().len();
                if n > 0 {
                    let cols = crate::views::search::TILE_COLS;
                    let cur = self.st.selected.min(n - 1);
                    let next = match k {
                        VK_LEFT => cur.saturating_sub(1),
                        VK_RIGHT => (cur + 1).min(n - 1),
                        VK_UP => cur.saturating_sub(cols),
                        _ => (cur + cols).min(n - 1),
                    };
                    if next != cur {
                        self.st.selected = next;
                        self.dirty |= topic::SEARCH | topic::VIEW;
                        self.reveal = true;
                    }
                }
                return;
            }
            VK_UP | VK_DOWN if self.panel() == Some(&What::Plugin) && self.focus.is_none() && !menu => {
                let n = self.st.module.as_ref().map_or(0, |p| p.items.len().min(7));
                if n > 0 {
                    self.st.module_sel = (self.st.module_sel + if k == VK_UP { n - 1 } else { 1 }) % n;
                    self.dirty |= topic::VIEW;
                }
                return;
            }
            // In the quick-launch grid: arrows choose a tile, Alt + left/right moves it.
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN if self.panel() == Some(&What::Start) && self.st.start_page == StartPage::Home && !searching && self.focus.is_none() && !menu => {
                let n = crate::views::start::tiles(&self.st).len();
                let alt = win::held(VK_MENU);
                if alt && matches!(k, VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN) {
                    if let Some(i) = self.st.tile_sel {
                        const COLS: isize = 6;
                        let delta = match k {
                            VK_LEFT => -1,
                            VK_RIGHT => 1,
                            VK_UP => -COLS,
                            _ => COLS,
                        };
                        self.act(Act::TileMove(i, delta), self.keyboard());
                    }
                    return;
                }
                if n > 0 {
                    const COLS: usize = 6;
                    let back = matches!(k, VK_UP | VK_LEFT);
                    let cur = self.st.tile_sel.map_or(if back { n - 1 } else { 0 }, |c| c.min(n - 1));
                    let next = match k {
                        VK_LEFT => cur.saturating_sub(1),
                        VK_RIGHT => (cur + 1).min(n - 1),
                        VK_UP => cur.saturating_sub(COLS),
                        _ => (cur + COLS).min(n - 1),
                    };
                    self.st.tile_sel = Some(next);
                    self.dirty |= topic::SEARCH | topic::VIEW;
                    self.reveal = true;
                }
                return;
            }
            VK_RETURN if self.focus.is_none() => {
                if searching {
                    // A pill of the drawer has the arrows: Enter does what it says.
                    if let Some(i) = self.st.hit_action {
                        if let Some((_, _, act)) = self.st.results.get(self.st.selected).and_then(|h| h.more.get(i)).cloned() {
                            self.act(act, self.keyboard());
                        }
                        return;
                    }
                    let hit = self.st.results.get(self.st.selected).cloned();
                    if let Some(h) = hit {
                        let admin = h.more.iter().find(|m| ctrl && matches!(m.2, Act::Admin(_))).map(|m| m.2.clone());
                        self.remember_search(&h);
                        self.act(admin.unwrap_or(h.act), self.keyboard());
                    }
                } else if let Some(f @ (Field::TileAlias | Field::TileName)) = self.st.field {
                    self.submit(f);
                } else if self.panel() == Some(&What::Search) {
                    // The trigger grid: Enter takes the chosen tile.
                    if let Some(f) = crate::views::search::features().get(self.st.selected) {
                        let act = f.act.clone();
                        self.act(act, self.keyboard());
                    }
                } else if self.panel() == Some(&What::Plugin) {
                    self.module_item(self.st.module_sel, self.keyboard());
                } else if self.panel() == Some(&What::Start) && self.st.start_page == StartPage::Home && self.st.tile_sel.is_some() {
                    let i = self.st.tile_sel.unwrap_or(0);
                    self.act(Act::TileOpen(i), self.keyboard());
                } else if self.panel() == Some(&What::Shell) {
                    let text = crate::views::shell::output(&self.st);
                    if !text.is_empty() {
                        self.act(Act::Copy(text), self.keyboard());
                    }
                } else if let Some(f) = self.st.field {
                    self.submit(f);
                } else if let Some(What::Welcome(n)) = self.panel() {
                    let next = if *n < 2 { Act::Open(What::Welcome(n + 1)) } else { Act::Close };
                    self.act(next, self.keyboard());
                }
                return;
            }
            VK_RETURN | VK_SPACE if self.focus.is_some() => {
                self.key_used = true;
                return self.press_focus(false);
            }
            VK_APPS | VK_F10 if (k == VK_APPS || shift) && !menu => return self.press_focus(true),
            _ => {}
        }
        if let (Some(f), None) = (self.st.field, self.focus) {
            if self.edit_key(f, k, ctrl, shift) {
                self.edited(f);
            }
            if !matches!(k, VK_UP | VK_DOWN) {
                return;
            }
        }
        match k {
            VK_LEFT | VK_RIGHT if self.nudge(if k == VK_LEFT { -0.05 } else { 0.05 }) => {}
            VK_LEFT => self.go(-1.0, 0.0),
            VK_RIGHT => self.go(1.0, 0.0),
            VK_UP => self.go(0.0, -1.0),
            VK_DOWN => self.go(0.0, 1.0),
            _ => {}
        }
    }
    /// An action started from the keyboard happens on the open panel.
    pub fn keyboard(&self) -> At {
        let monitor = self.shown.panel.as_ref().map_or(self.st.monitor, |p| p.monitor);
        let r = self.screens.iter().find(|s| s.m.id == monitor).and_then(|s| s.island(Island::Pill)).unwrap_or_default();
        At { monitor, slot: Slot::Pop, from: r, x: r.cx(), y: r.y }
    }
    /// The surface that has the keyboard.
    pub fn front(&self) -> Option<(usize, Slot)> {
        let p = self.shown.menu.as_ref().or(self.shown.panel.as_ref())?;
        let n = self.screens.iter().position(|s| s.m.id == p.monitor)?;
        let slot = [Slot::Menu, Slot::Sheet, Slot::Pop].into_iter().find(|s| self.screens[n].surface(*s).is_some());
        Some((n, slot.or_else(|| crate::overlay::grows_from(&self.st, &p.what).map(Slot::Bar))?))
    }
    /// Move the focus along the reading order.
    fn step(&mut self, by: isize) {
        let Some((n, slot)) = self.front() else { return };
        let Some(s) = self.screens[n].surface(slot) else { return };
        let all = s.page.order();
        if all.is_empty() {
            return;
        }
        let now = self.focus.filter(|f| f.1 == slot).and_then(|f| all.iter().position(|p| *p == f.2));
        let next = match now {
            Some(i) => (i as isize + by).rem_euclid(all.len() as isize) as usize,
            None if by < 0 => all.len() - 1,
            // From a field to what comes after it.
            None => {
                let field = self.st.field.and_then(|f| all.iter().position(|p| matches!(s.page.spot(*p).map(|s| &s.act), Some(Act::Field(g)) if *g == f)));
                field.map_or(0, |i| (i + 1) % all.len())
            }
        };
        self.focus_on(n, slot, all[next]);
    }
    /// Move the focus to the nearest place in a direction.
    fn go(&mut self, dx: f32, dy: f32) {
        let Some((n, slot)) = self.front() else { return };
        let Some(s) = self.screens[n].surface(slot) else { return };
        let all: Vec<(Place, Rect)> = s.page.order().into_iter().filter_map(|p| Some((p, s.page.place(p)?))).collect();
        let here = match self.focus.filter(|f| f.1 == slot).and_then(|f| s.page.place(f.2)) {
            Some(r) => r,
            None => match self.st.field.and_then(|f| s.page.edit(f)) {
                Some((r, _)) => r,
                None => return self.step(1),
            },
        };
        let best = all
            .into_iter()
            .filter_map(|(p, r)| {
                let (ox, oy) = (r.cx() - here.cx(), r.cy() - here.cy());
                let (along, across) = if dx != 0.0 { (ox * dx, (oy.abs() - (r.h + here.h) / 2.0).max(0.0)) } else { (oy * dy, (ox.abs() - (r.w + here.w) / 2.0).max(0.0)) };
                let edge = if dx != 0.0 { along - (r.w + here.w) / 2.0 } else { along - (r.h + here.h) / 2.0 };
                (edge > -4.0 && along > 1.0).then(|| (p, edge.max(0.0) + across * 3.0 + if dx != 0.0 { oy.abs() } else { ox.abs() } * 0.2))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((p, _)) = best {
            self.focus_on(n, slot, p);
        }
    }
    fn focus_on(&mut self, n: usize, slot: Slot, p: Place) {
        let act = self.screens[n].spot(slot, p).map(|s| s.0.act.clone());
        if let Some(Act::Field(f)) = act {
            // A field shows its own caret.
            self.show_focus(None);
            self.set_field(Some(f));
            self.reveal = true;
            return;
        }
        if self.st.field.is_some() && self.st.field != self.home_field() {
            self.set_field(None);
        }
        self.show_focus(Some((self.screens[n].input, slot, p)));
    }
    pub fn show_focus(&mut self, f: Option<(isize, Slot, Place)>) {
        if f.is_none() && self.focus.is_none() {
            return;
        }
        if let Some((w, slot, _)) = self.focus.filter(|o| f.is_none_or(|n| (n.0, n.1) != (o.0, o.1))) {
            if let Some(n) = self.index(w) {
                let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.focus(cx, &s.what.clone(), None));
            }
        }
        self.focus = f;
        if let Some((w, slot, p)) = f {
            if let Some(n) = self.index(w) {
                let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.focus(cx, &s.what.clone(), Some(p)));
                self.focus_name = self.screens[n].spot(slot, p).map(|s| s.0.label.clone()).unwrap_or_default();
            }
        }
        crate::uia::focused(self);
    }
    fn press_focus(&mut self, menu: bool) {
        let Some((w, slot, p)) = self.focus else { return };
        let Some(n) = self.index(w) else { return };
        let Some((s, r)) = self.screens[n].spot(slot, p).map(|(s, r)| (s.clone(), r)) else { return };
        // Shift+F10 opens the normal menu, never the Shift+right click action (End task).
        let act = if menu { s.alt } else { s.act };
        let (x, y) = if matches!(act, Act::Tray(_) | Act::TrayMenu(_)) { r.center_point() } else { (r.x, r.bottom()) };
        self.act(act, At { monitor: self.screens[n].m.id, slot, from: r, x, y });
    }
    /// Arrow keys on a slider change it.
    fn nudge(&mut self, by: f32) -> bool {
        let Some((w, slot, p)) = self.focus else { return false };
        let Some(n) = self.index(w) else { return false };
        let Some((Act::Slide(s), v)) = self.screens[n].spot(slot, p).map(|(s, _)| (s.act.clone(), s.value)) else { return false };
        self.slide_to(&s, (v + by).clamp(0.0, 1.0));
        self.slide_end(&s);
        true
    }
    /// After repainting: places have new numbers or are gone, and pages may be new.
    pub fn check_focus(&mut self) {
        // A list changed under its chrome: a place kept by number would be another control.
        let swapped: Vec<(isize, Slot)> = self.screens.iter_mut().flat_map(|s| s.swapped().into_iter().map(move |slot| (s.input, slot))).collect();
        if let Some((w, slot, p)) = self.focus.filter(|f| swapped.contains(&(f.0, f.1))) {
            // The tab that was pressed is still there, and the keyboard goes on from it.
            let name = self.index(w).and_then(|n| self.screens[n].spot(slot, p)).map(|s| s.0.label.as_str());
            if name != Some(self.focus_name.as_str()) {
                self.show_focus(None);
            }
        }
        if self.hover.is_some_and(|h| swapped.contains(&(h.0, h.1))) {
            self.hover = None;
        }
        if std::mem::take(&mut self.focus_tray) && self.panel() == Some(&What::Background) && self.shown.menu.is_none() {
            if let Some((n, slot)) = self.front() {
                let p = self.screens[n].surface(slot).and_then(|s| first_tray(s.page.order().into_iter().filter_map(|p| Some((p, &s.page.spot(p)?.act)))));
                if let Some(p) = p {
                    self.focus_on(n, slot, p);
                }
            }
        } else if let Some((w, slot, p)) = self.focus {
            let there = self.index(w).is_some_and(|n| self.screens[n].spot(slot, p).is_some());
            self.show_focus(there.then_some((w, slot, p)));
        }
        if let (Some((w, x, y)), Grab::None) = (self.pointer, &self.grab) {
            if let Some(n) = self.index(w) {
                let over = self.hover;
                let hit = self.screens[n].hit(&self.st, x, y).map(|(s, p)| (w, s, p));
                if hit == over {
                    if let Some((_, slot, place)) = over {
                        let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.hover(cx, place));
                    }
                } else {
                    self.point(n, Some((x, y)));
                }
            }
        }
        if self.st.field.is_some() {
            if let Some((n, slot)) = self.front() {
                let s = &self.screens[n];
                if let Some(r) = s.surface(slot).and_then(|f| Some(f.page.caret()?.offset(f.rect.x, f.rect.y))) {
                    let r = crate::surface::px(r, s.scale);
                    win::caret(s.input, r.x as i32 - s.input_bounds.0, r.y as i32 - s.input_bounds.1, r.h as i32);
                }
            }
        }
    }

    // Keys pressed anywhere, from the hook.

    pub fn key(&mut self, k: keys::Key) {
        use keys::Key;
        let toggle = |a: &mut App, w: What, any: bool| {
            let here = a.here();
            let open = a.shown.panel.as_ref().filter(|_| !a.soft).map(|p| (&p.what, p.monitor));
            match answer(open, &w, here, any) {
                Answer::Close => a.close(true),
                Answer::Open => a.open(w, Some(here), None),
                Answer::Move => {
                    // The keyboard goes back to the same window as before.
                    let before = a.before;
                    a.close(false);
                    a.before = before;
                    a.open(w, Some(here), None)
                }
            }
        };
        match k {
            Key::Win => toggle(self, What::Start, true),
            Key::Search => toggle(self, What::Search, false),
            Key::Clips => toggle(self, What::Clips, false),
            Key::Sound => toggle(self, What::Quick(Quick::Sound), false),
            Key::Quick => toggle(self, What::Quick(Quick::Main), false),
            Key::Notifications => {
                if self.panel() == Some(&What::Home) && self.st.tab != Tab::Notes {
                    self.set_field(None);
                    self.st.tab = Tab::Notes;
                    self.open(What::Home, Some(self.here()), None);
                } else {
                    self.st.tab = Tab::Notes;
                    toggle(self, What::Home, false);
                }
            }
            Key::Tray => {
                // Open the background apps panel, anchored to its own button on the bar, and focus its first icon.
                self.open(What::Background, Some(self.here()), None);
                // The icons only have places once the panel has been painted.
                self.focus_tray = true;
            }
            Key::App(n, new) => {
                // Counted along the bar of the main screen, whatever the others show.
                let at = At { monitor: self.st.main, ..self.keyboard() };
                if let Some(id) = self.st.tasks_on(at.monitor).get(n).map(|t| t.id.clone()) {
                    self.act(if new { Act::NewWindow(id) } else { Act::App(id) }, at);
                }
            }
            Key::VolumeUp => self.volume(2),
            Key::VolumeDown => self.volume(-2),
            Key::Mute => {
                let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                self.st.sound.muted ^= true;
                self.volume_shown();
            }
            Key::Switch(back) => {
                if self.st.switch.is_empty() {
                    self.windows();
                    self.switch_all = self.st.wins.iter().map(|w| w.hwnd).collect();
                    self.st.switch = self.switch_all.clone();
                    self.st.selected = 0;
                    self.st.drafts.remove(&Field::Filter);
                    // A quick press switches at once, without showing anything.
                    self.after(Tick::Switcher, 90);
                }
                self.choose(if back { -1 } else { 1 });
            }
            Key::Native(k, shift) => self.native(VIRTUAL_KEY(k), shift),
            Key::SwitchKey(k) => self.switch_key(VIRTUAL_KEY(k)),
            Key::SwitchDone => {
                let to = self.st.switch.get(self.st.selected).copied();
                self.end_switch(to.is_none());
                if let Some(h) = to {
                    wins::activate(h);
                }
            }
        }
    }
    /// What Windows does with Win and a letter. Only asked for when Windows did not get to see the keys.
    fn native(&mut self, k: VIRTUAL_KEY, shift: bool) {
        let program = match k {
            VK_L => return util::session::lock(),
            VK_UP | VK_DOWN => return wins::resize(wins::foreground(), k == VK_UP),
            VK_S if shift => "ms-screenclip:",
            VK_G => "ms-gamebar:",
            VK_I => "ms-settings:",
            VK_P => "DisplaySwitch.exe",
            VK_E => "explorer.exe",
            VK_R => {
                self.close(false);
                return util::thread("run", || {
                    taskbar::run_dialog();
                });
            }
            VK_D | VK_M => return self.show_desktop(),
            _ => return,
        };
        self.close(false);
        util::thread("open", move || {
            util::run(program, "", false);
        });
    }
    fn choose(&mut self, by: isize) {
        let n = self.st.switch.len();
        if n > 0 {
            self.st.selected = (self.st.selected as isize + by).rem_euclid(n as isize) as usize;
            self.dirty |= topic::VIEW;
        }
    }
    pub fn open_switcher(&mut self) {
        if keys::SWITCHING.load(Relaxed) && !self.switch_all.is_empty() {
            self.open(What::Switcher, Some(self.here()), None);
        }
    }
    fn end_switch(&mut self, back: bool) {
        if self.panel() == Some(&What::Switcher) {
            self.close(back);
        } else {
            self.clear_switch();
        }
    }
    pub fn clear_switch(&mut self) {
        self.cancel(Tick::Switcher);
        keys::SWITCHING.store(false, Relaxed);
        self.st.switch.clear();
        self.switch_all.clear();
    }
    fn switch_key(&mut self, k: VIRTUAL_KEY) {
        let filter = !self.st.draft(Field::Filter).is_empty();
        match k {
            VK_ESCAPE => return self.end_switch(true),
            VK_LEFT => return self.choose(-1),
            VK_RIGHT => return self.choose(1),
            VK_UP | VK_DOWN => return self.go_switcher(if k == VK_UP { -1.0 } else { 1.0 }),
            VK_DELETE => {
                if let Some(h) = self.st.switch.get(self.st.selected).copied() {
                    wins::close(h);
                    self.st.wins.retain(|x| x.hwnd != h);
                    self.st.switch.retain(|x| *x != h);
                    self.switch_all.retain(|x| *x != h);
                    self.st.selected = self.st.selected.min(self.st.switch.len().saturating_sub(1));
                    self.dirty |= topic::ALL;
                }
                return;
            }
            VK_RETURN => return self.key(keys::Key::SwitchDone),
            VIRTUAL_KEY(0x31..=0x39) if !filter => {
                let i = (k.0 - VK_1.0) as usize;
                if i < self.st.switch.len() {
                    self.st.selected = i;
                    self.key(keys::Key::SwitchDone);
                }
                return;
            }
            VK_BACK => self.st.drafts.entry(Field::Filter).or_default().delete(Move::Left),
            _ => {
                let c = unsafe { char::from_u32(MapVirtualKeyW(k.0 as u32, MAPVK_VK_TO_CHAR) & 0xffff) };
                let Some(c) = c.filter(|c| c.is_alphanumeric() || *c == ' ') else { return };
                self.st.drafts.entry(Field::Filter).or_default().insert(&c.to_lowercase().to_string());
            }
        }
        self.filter_switcher();
    }
    /// One row up or down.
    fn go_switcher(&mut self, dy: f32) {
        let Some((n, slot)) = self.front() else { return };
        let Some(s) = self.screens[n].surface(slot) else { return };
        let Some(here) = s.page.out.spots.get(self.st.selected).map(|s| s.r) else { return };
        let best = s.page.out.spots.iter().enumerate().filter(|(_, s)| (s.r.y - here.y) * dy > 1.0).min_by(|a, b| {
            let d = |r: &Rect| (r.y - here.y).abs() * 10.0 + (r.cx() - here.cx()).abs();
            d(&a.1.r).total_cmp(&d(&b.1.r))
        });
        if let Some((i, _)) = best {
            self.st.selected = i;
            self.dirty |= topic::VIEW;
        }
    }
    fn filter_switcher(&mut self) {
        let q = self.st.draft(Field::Filter).trim().to_string();
        let st = &self.st;
        let fits = |h: &isize| {
            let Some(w) = st.wins.iter().find(|w| w.hwnd == *h) else { return false };
            let app = st.owner.get(h).map(|o| st.app_name(o)).unwrap_or_default();
            q.is_empty() || smooth_core::search::score(&q, &app).max(smooth_core::search::score(&q, &w.title)).is_some()
        };
        let v: Vec<isize> = self.switch_all.iter().filter(|h| fits(h)).copied().collect();
        self.st.switch = v;
        self.st.selected = 0;
        self.dirty |= topic::VIEW | topic::EDIT;
        if self.waiting(Tick::Switcher) {
            self.later(Tick::Switcher, 0);
        }
    }

    /// Put a panel that opened by itself under the user's control.
    fn keep_open(&mut self, h: isize) {
        self.soft = false;
        self.cancel(Tick::Unhover);
        if !self.run.hands_off {
            let front = wins::foreground();
            if !self.screens.iter().any(|s| s.input == front) {
                self.before = front;
            }
            win::focus(h);
        }
    }

    // Dragging from other programs.

    pub fn dragged(&mut self, h: isize, at: Option<(i32, i32)>) {
        let Some(n) = self.index(h) else { return };
        match at {
            Some((sx, sy)) => {
                self.last = (sx, sy);
                self.at_the_edge(n);
                let (x, y) = self.screens[n].desktop_point(sx, sy);
                let on_pill = matches!(self.screens[n].hit(&self.st, x, y), Some((Slot::Bar(Island::Pill), _)));
                if on_pill && self.shown.panel.is_none() && self.st.cfg.home.stash {
                    (self.st.tab, self.st.day) = (Tab::Stash, self.st.today());
                    if let (m, Some(r)) = (self.screens[n].m.id, self.screens[n].island(Island::Pill)) {
                        self.open_soft(What::Home, m, r);
                    }
                }
                self.cancel(Tick::Unhover);
            }
            None => self.after(Tick::Unhover, 350),
        }
    }
    pub fn dropped(&mut self, _h: isize, files: Vec<String>, text: Option<String>) {
        use smooth_core::stash::StashKind;
        if !files.is_empty() {
            self.keep(StashKind::Files(files));
        } else if let Some(t) = text.filter(|t| !t.trim().is_empty()) {
            self.keep(StashKind::Text(t));
        }
        self.after(Tick::Unhover, 1200);
    }
    /// Asked for by a screen reader.
    pub fn asked(&mut self, h: isize, id: usize, what: Ask) {
        let Some((slot, place)) = crate::uia::decode(id) else { return };
        let Some(n) = self.index(h) else { return };
        let Some((s, r)) = self.screens[n].spot(slot, place).map(|(s, r)| (s.clone(), r)) else { return };
        match (what, &s.act) {
            (Ask::Focus, _) => self.focus_on(n, slot, place),
            (Ask::Value(v), Act::Slide(x)) => {
                self.slide_to(x, v);
                self.slide_end(x);
            }
            (Ask::Text(t), Act::Field(f)) => {
                self.set_field(Some(*f));
                self.st.drafts.insert(*f, TextBox::new(&t));
                self.dirty |= topic::EDIT;
                self.edited(*f);
            }
            _ => self.act(s.act, At { monitor: self.screens[n].m.id, slot, from: r, x: r.x, y: r.bottom() }),
        }
    }

    /// Beside the pointer, far enough for its shadow not to change the colour being picked.
    pub fn cursor_tip(&mut self, text: String, x: i32, y: i32) {
        let id = util::monitor_at(x, y);
        let Some(s) = self.screens.iter().find(|s| s.m.id == id) else { return };
        let (ux, uy) = s.point(x - s.m.x, y - s.m.y);
        let side = if ux + 180.0 > s.ctx.w { -90.0 } else { 90.0 };
        self.shown.picker = Some(Panel { what: What::Tip(text), monitor: id, from: rect(ux + side - 20.0, uy + 10.0, 40.0, 20.0) });
        self.dirty |= topic::VIEW;
    }
}

fn first_tray<'a>(mut spots: impl Iterator<Item = (Place, &'a Act)>) -> Option<Place> {
    spots.find_map(|(p, a)| matches!(a, Act::Tray(_)).then_some(p))
}

/// What a key for a panel does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    Open,
    Close,
    /// What is open is on another screen than the pointer.
    Move,
}
/// `open`: the panel that is open and its screen. `any`: the key closes every panel, not only its own.
fn answer(open: Option<(&What, isize)>, key: &What, here: isize, any: bool) -> Answer {
    match open {
        Some((w, _)) if !any && w != key => Answer::Open,
        Some((_, screen)) if screen == here => Answer::Close,
        Some(_) => Answer::Move,
        None => Answer::Open,
    }
}

/// Whether a touch that started on a pressed control should become a vertical scroll of the list under it.
fn wants_pan(dx: f32, dy: f32, moved: f32, free: bool, scrollable: bool) -> bool {
    scrollable && free && moved > TOUCH_SLOP && dy.abs() > dx.abs() * 1.15
}

/// The speed left after `dt` milliseconds of coasting friction.
fn fling_speed(vy: f32, dt: f32) -> f32 {
    vy * (-FLING_FRICTION * dt).exp()
}

fn pointer_moved(origin: &mut Option<(i32, i32)>, at: (i32, i32)) -> bool {
    match *origin {
        Some(start) if (at.0 - start.0).abs().max((at.1 - start.1).abs()) <= 4 => false,
        Some(_) => {
            *origin = None;
            true
        }
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn win_b_skips_controls_and_hidden_icons() {
        let controls = [(Place::Chrome(0), &Act::Wifi(true))];
        assert_eq!(first_tray(controls.into_iter()), None);
        let icons = [(Place::Chrome(1), &Act::Tray(3)), (Place::Chrome(2), &Act::Tray(6))];
        assert_eq!(first_tray(controls.into_iter().chain(icons)), Some(Place::Chrome(1)));
    }

    #[test]
    fn a_key_opens_its_panel_where_the_pointer_is() {
        let (start, home, clips) = (What::Start, What::Home, What::Clips);
        assert_eq!(answer(None, &start, 1, true), Answer::Open);
        assert_eq!(answer(Some((&start, 1)), &start, 1, true), Answer::Close);
        assert_eq!(answer(Some((&start, 1)), &start, 2, true), Answer::Move);
        // The Windows key closes whatever is open, but only on its own screen.
        assert_eq!(answer(Some((&home, 1)), &start, 1, true), Answer::Close);
        assert_eq!(answer(Some((&home, 1)), &start, 2, true), Answer::Move);
        assert_eq!(answer(Some((&start, 1)), &clips, 1, false), Answer::Open);
        assert_eq!(answer(Some((&clips, 1)), &clips, 2, false), Answer::Move);
    }

    #[test]
    fn a_vertical_drag_on_a_scrollable_list_pans_instead_of_clicking() {
        // A mostly vertical pull past the slop inside a free list pans; horizontal pulls and short nudges do not.
        assert!(wants_pan(2.0, 10.0, 10.2, true, true));
        assert!(!wants_pan(10.0, 2.0, 10.2, true, true), "a horizontal drag can still move a tile or app");
        assert!(!wants_pan(2.0, 10.0, 10.2, false, true), "a stash item being dragged out keeps its drag");
        assert!(!wants_pan(2.0, 10.0, 10.2, true, false), "the bar itself has nothing to scroll");
        assert!(!wants_pan(2.0, 6.0, 6.3, true, true));
    }

    #[test]
    fn a_fling_slows_down_and_keeps_its_sign() {
        assert!(fling_speed(1.0, 16.0) < 1.0 && fling_speed(1.0, 16.0) > 0.8);
        assert!(fling_speed(-1.0, 16.0) < 0.0 && fling_speed(-1.0, 16.0).abs() < 1.0);
        assert_eq!(fling_speed(0.0, 16.0), 0.0);
    }

    #[test]
    fn switcher_ignores_still_cursor_until_it_moves() {
        let mut origin = Some((500, 300));
        assert!(!pointer_moved(&mut origin, (500, 300)));
        assert!(!pointer_moved(&mut origin, (504, 297)));
        assert_eq!(origin, Some((500, 300)));
        assert!(pointer_moved(&mut origin, (505, 300)));
        assert_eq!(origin, None);
        assert!(pointer_moved(&mut origin, (500, 300)));
    }
}
