//! A piece of glass together with what is in it. Painting happens only here; everything that
//! moves is handed to the compositor.
use crate::state::{Field, State, TileDrop, What};
use crate::ui::{draw_sprite, Ctx, Drawn, Out, Spot, Sprite, Ui};
use crate::views;
use smooth_compose::glass::{ease, fade, go, put, scale, span, ui_color, zoom};
use smooth_compose::parts::{glide, soft_edges, Caret, Frame, Lens, Marquee, Wave};
use smooth_compose::play;
use smooth_compose::{Gfx, Glass, GlassStyle, Layer, Shape};
use smooth_core::color::Color;
use smooth_core::config::Edge;
use smooth_core::{rect, Rect};
use smooth_motion::{Motion, Spring};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

/// What painting needs to know.
pub struct Cx<'a> {
    pub gfx: &'a Rc<Gfx>,
    pub st: &'a State,
    pub motion: Motion,
    pub ctx: Ctx,
    pub scale: f32,
    pub lens: &'a Lens,
}

const TILE: f32 = 480.0;
/// Where strip `i` begins and how high it is. It ends on a whole pixel, or two strips would share one,
/// and what is translucent would show a line there.
fn strip(i: i32, total: f32, k: f32) -> (f32, f32) {
    let tile = tile(k);
    let y = i as f32 * tile;
    // A hair less than whole pixels, as layers round up.
    (y, (tile - 0.01 / k).min(total - y).max(1.0))
}
fn tile(k: f32) -> f32 {
    (TILE * k).round() / k
}
/// How much an icon grows right under the pointer.
const GROWTH: f32 = 1.4;

pub fn px(r: Rect, k: f32) -> Rect {
    let (x, y) = ((r.x * k).round(), (r.y * k).round());
    rect(x, y, (r.right() * k).round() - x, (r.bottom() * k).round() - y)
}

/// One of the clickable places of a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Chrome(usize),
    Body(usize),
}

/// The scrolled part. It is painted in strips, and only the ones near the view exist.
struct Body {
    clip: ContainerVisual,
    scroller: ContainerVisual,
    strips: BTreeMap<i32, Layer>,
    hover: Frame,
    ring: Option<Frame>,
    focus: Option<Frame>,
    caret: Option<Caret>,
    thumb: SpriteVisual,
    area: Rect,
    total: f32,
    scroll: f32,
    out: Out,
}

impl Body {
    fn new(cx: &Cx, host: &ContainerVisual, area: Rect, total: f32) -> Result<Body> {
        let c = &cx.gfx.compositor;
        let k = cx.scale;
        let a = px(area, k);
        let clip = c.CreateContainerVisual()?;
        clip.SetOffset(Vector3 { X: a.x, Y: a.y, Z: 0.0 })?;
        clip.SetSize(Vector2 { X: a.w, Y: a.h })?;
        clip.SetClip(&c.CreateInsetClip()?)?;
        let scroller = c.CreateContainerVisual()?;
        clip.Children()?.InsertAtTop(&scroller)?;
        let hover = Frame::new(cx.gfx, (a.w, total * k), 0.0, cx.st.pal.glow)?;
        scroller.Children()?.InsertAtTop(&hover.visual)?;
        let thumb = c.CreateSpriteVisual()?;
        thumb.SetBrush(&c.CreateColorBrushWithColor(smooth_compose::glass::ui_color(cx.st.pal.faint))?)?;
        thumb.SetOpacity(0.0)?;
        clip.Children()?.InsertAtTop(&thumb)?;
        // Under the chrome, so a card drawn over the list (Start's quick navigation) stays on top of it.
        host.Children()?.InsertAtBottom(&clip)?;
        Ok(Body { clip, scroller, strips: BTreeMap::new(), hover, ring: None, focus: None, caret: None, thumb, area, total, scroll: 0.0, out: Out::default() })
    }
    fn paint(&mut self, cx: &Cx, w: &What, again: bool) -> Result<()> {
        let k = cx.scale;
        let tile = tile(k);
        let last = ((self.total / tile).ceil() as i32 - 1).max(0);
        let from = (((self.scroll - tile * 0.5) / tile).floor() as i32).clamp(0, last);
        let to = (((self.scroll + self.area.h + tile * 0.5) / tile).floor() as i32).clamp(0, last);
        let kids = self.scroller.Children()?;
        self.strips.retain(|i, l| {
            let keep = (from - !again as i32..=to + !again as i32).contains(i);
            if !keep {
                let _ = kids.Remove(&l.visual);
            }
            keep
        });
        for i in from..=to {
            if self.strips.contains_key(&i) && !again {
                continue;
            }
            let (y, h) = strip(i, self.total, k);
            let fresh = !self.strips.contains_key(&i);
            if fresh {
                self.strips.insert(i, cx.gfx.layer()?);
            }
            let l = &self.strips[&i];
            let out = &mut self.out;
            l.paint(self.area.w, h, k, |p| {
                p.inner(rect(0.0, -y, self.area.w, self.total), |p| {
                    let mut ui = Ui::new(p, cx.st, cx.ctx);
                    views::body(&mut ui, w);
                    *out = ui.out;
                })
            })?;
            if fresh {
                let top = (y * k).round();
                l.visual.SetOffset(Vector3 { X: 0.0, Y: top, Z: 0.0 })?;
                if self.limit() > 0.0 {
                    soft_edges(cx.gfx, l, &self.scroller.cast()?, top, self.area.h * k, self.total * k, 26.0 * k)?;
                }
                kids.InsertAtBottom(&l.visual)?;
            }
        }
        match self.out.ring {
            Some((r, q)) => {
                if self.ring.is_none() {
                    let f = Frame::new(cx.gfx, (self.area.w * k, self.total * k), (2.0 * k).round(), cx.st.pal.accent)?;
                    kids.InsertAtTop(&f.visual)?;
                    self.ring = Some(f);
                }
                self.ring.as_ref().unwrap().go(px(r, k), q * k, cx.motion.follow(), Duration::ZERO)?;
            }
            None => {
                if let Some(f) = self.ring.take() {
                    kids.Remove(&f.visual)?;
                }
            }
        }
        match (self.out.caret, &self.caret) {
            (Some(r), Some(c)) => c.place(px(r, k))?,
            (Some(r), None) => {
                let c = Caret::new(cx.gfx, cx.st.pal.accent)?;
                kids.InsertAtTop(&c.visual)?;
                c.place(px(r, k))?;
                self.caret = Some(c);
            }
            (None, _) => {
                if let Some(c) = self.caret.take() {
                    kids.Remove(&c.visual)?;
                }
            }
        }
        Ok(())
    }
    /// Scroll no further than it takes to see all of `r`.
    fn show(&mut self, cx: &Cx, w: &What, r: Rect) -> Result<()> {
        let spring = cx.motion.follow().map(|s| Spring::new(s.omega, 1.0));
        // Clear of the edges, where everything fades. At the top the heading above it comes along.
        const EDGE: f32 = 24.0;
        if r.y < 60.0 {
            self.go(cx, w, 0.0, spring)
        } else if r.y - EDGE < self.scroll {
            self.go(cx, w, r.y - EDGE, spring)
        } else if r.bottom() + EDGE > self.scroll + self.area.h {
            self.go(cx, w, r.bottom() + EDGE - self.area.h, spring)
        } else {
            Ok(())
        }
    }
    fn limit(&self) -> f32 {
        (self.total - self.area.h).max(0.0)
    }
    /// Put the mark on the right edge where the scrolling has got to.
    fn mark(&self, k: f32, spring: Option<Spring>) -> Result<()> {
        let h = (self.area.h * self.area.h / self.total.max(1.0)).max(24.0);
        let y = (self.area.h - h) * self.scroll / self.limit().max(1.0);
        self.thumb.SetSize(Vector2 { X: (3.0 * k).round(), Y: h * k })?;
        glide(&self.thumb, ((self.area.w - 4.0) * k).round(), y * k, spring)
    }
    fn go(&mut self, cx: &Cx, w: &What, to: f32, spring: Option<Spring>) -> Result<()> {
        let to = to.clamp(0.0, self.limit());
        if to == self.scroll {
            return Ok(());
        }
        self.scroll = to;
        self.paint(cx, w, false)?;
        glide(&self.scroller, 0.0, -(to * cx.scale).round(), spring)?;
        // Show for a moment where we are.
        self.mark(cx.scale, spring)?;
        let a = cx.gfx.compositor.CreateScalarKeyFrameAnimation()?;
        for (t, v) in [(0.1, 1.0), (0.6, 1.0), (1.0, 0.0)] {
            a.InsertKeyFrame(t, v)?;
        }
        a.SetDuration(smooth_compose::glass::span(Duration::from_millis(900)))?;
        self.thumb.StartAnimation(h!("Opacity"), &a)
    }
    /// Move the list directly by `by` units of the interface, following a finger without easing.
    fn pan_by(&mut self, cx: &Cx, w: &What, by: f32) -> Result<bool> {
        let to = (self.scroll + by).clamp(0.0, self.limit());
        if (to - self.scroll).abs() < 0.01 {
            return Ok(false);
        }
        self.scroll = to;
        self.paint(cx, w, false)?;
        glide(&self.scroller, 0.0, -(to * cx.scale).round(), None)?;
        self.mark(cx.scale, None)?;
        Ok(true)
    }
    /// Begin where the page before this one had got to.
    fn resume(&mut self, cx: &Cx, w: &What, at: f32) -> Result<()> {
        self.scroll = at.clamp(0.0, self.limit());
        self.paint(cx, w, false)?;
        glide(&self.scroller, 0.0, -(self.scroll * cx.scale).round(), None)?;
        self.mark(cx.scale, None)
    }
}

/// A sprite on screen. A picture has two parts: the outer one glides to its place and grows under
/// the pointer, the picture inside gives way and hops.
struct Live {
    sprite: Sprite,
    pic: Option<(ContainerVisual, Layer)>,
    dot: Option<Frame>,
}

/// What can happen to a picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Poke {
    Down,
    Up,
    /// So many units high.
    Hop(f32),
    Dip,
}
/// How far a hop goes when something opens, and when it only comes to the front.
pub const LEAP: f32 = 15.0;
pub const STEP: f32 = 6.0;

/// Start's letter quick navigation, floating above the page while its content gives way.
struct NavView {
    root: ContainerVisual,
}

/// A letter coming forward into place: larger and clear, settling to its size in `time` after `delay`.
fn enter(v: &Visual, scale_from: f32, opacity_from: f32, opacity_to: f32, time: Duration, delay: Duration) -> Result<()> {
    let c = v.Compositor()?;
    if time.is_zero() {
        v.SetOpacity(opacity_to)?;
        v.SetScale(Vector3 { X: 1.0, Y: 1.0, Z: 1.0 })?;
        return Ok(());
    }
    let e = ease(&c)?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    if !delay.is_zero() {
        a.SetDelayTime(span(delay))?;
        a.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
    }
    a.InsertKeyFrame(0.0, opacity_from)?;
    a.InsertKeyFrameWithEasingFunction(1.0, opacity_to, &e)?;
    a.SetDuration(span(time))?;
    v.StartAnimation(h!("Opacity"), &a)?;
    let s = c.CreateScalarKeyFrameAnimation()?;
    if !delay.is_zero() {
        s.SetDelayTime(span(delay))?;
        s.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
    }
    s.InsertKeyFrame(0.0, scale_from)?;
    s.InsertKeyFrameWithEasingFunction(1.0, 1.0, &e)?;
    s.SetDuration(span(time))?;
    v.StartAnimation(h!("Scale.X"), &s)?;
    v.StartAnimation(h!("Scale.Y"), &s)
}

/// A short horizontal slide for the Start page swap.
fn slide_x(v: &impl Interface, from: f32, to: f32, time: Duration) -> Result<()> {
    if time.is_zero() || from == to {
        return Ok(());
    }
    let v: Visual = v.cast()?;
    let c = v.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    a.InsertKeyFrame(0.0, from)?;
    a.InsertKeyFrameWithEasingFunction(1.0, to, &ease(&c)?)?;
    a.SetDuration(span(time))?;
    v.StartAnimation(h!("Offset.X"), &a)
}

/// One tile painted into its own layer while Start's quick-launch grid is dragged.
struct DragItem {
    wrap: ContainerVisual,
    layer: Layer,
    tile: smooth_core::config::Tile,
}

/// The compositor layers of a dragged quick-launch grid: each tile follows the pointer or its slot on transforms,
/// the drop hint line grows and glides between gaps, and neighbours lean away from the line on a quick spring.
struct DragView {
    host: ContainerVisual,
    items: Vec<DragItem>,
    line: SpriteVisual,
    mark: Frame,
    line_on: bool,
    line_vertical: bool,
    over: Option<TileDrop>,
    settle: bool,
    /// Last target of each tile: left, top (physical pixels) and scale.
    last: Vec<(f32, f32, f32)>,
}

fn paint_tile_layer(l: &Layer, cx: &Cx, st: &State, tile: &smooth_core::config::Tile, cw: f32, k: f32) -> Result<()> {
    let more = 1.25;
    l.paint(cw, crate::views::start::TILE, k * more, |p| {
        let ui = Ui::new(p, st, cx.ctx);
        let a = ui.p.area();
        crate::views::start::paint_tile_visual(&ui, a, tile);
    })?;
    l.stretch()?;
    l.visual.SetSize(Vector2 { X: cw * k, Y: crate::views::start::TILE * k })?;
    Ok(())
}

impl DragView {
    #[allow(clippy::too_many_arguments)]
    fn create(cx: &Cx, st: &State, d: &crate::state::TileDrag, content_w: f32, origin: (f32, f32), page_size: (f32, f32), root: &ContainerVisual) -> Result<DragView> {
        let c = &cx.gfx.compositor;
        let k = cx.scale;
        let cw = content_w / crate::views::start::COLS as f32;
        let host = c.CreateContainerVisual()?;
        let mut items = Vec::with_capacity(d.tiles.len());
        for (i, tile) in d.tiles.iter().enumerate() {
            let wrap = c.CreateContainerVisual()?;
            wrap.SetSize(Vector2 { X: cw * k, Y: crate::views::start::TILE * k })?;
            wrap.SetCenterPoint(Vector3 { X: cw * k / 2.0, Y: crate::views::start::TILE * k / 2.0, Z: 0.0 })?;
            let l = cx.gfx.layer()?;
            paint_tile_layer(&l, cx, st, tile, cw, k)?;
            if i == d.from {
                // The picked tile is raised off the list with a soft shadow, so it never hides where it will land.
                let sh = c.CreateDropShadow()?;
                sh.SetMask(l.brush())?;
                sh.SetBlurRadius(20.0 * k)?;
                sh.SetOffset(Vector3 { X: 0.0, Y: 6.0 * k, Z: 0.0 })?;
                sh.SetOpacity(0.42)?;
                l.visual.SetShadow(&sh)?;
            }
            wrap.Children()?.InsertAtTop(&l.visual)?;
            let r = crate::views::start::slot_rect(content_w, i);
            wrap.SetOffset(Vector3 { X: ((r.x + origin.0) * k).round(), Y: ((r.y + origin.1) * k).round(), Z: 0.0 })?;
            wrap.SetScale(Vector3 { X: 1.0, Y: 1.0, Z: 1.0 })?;
            host.Children()?.InsertAtBottom(&wrap)?;
            items.push(DragItem { wrap, layer: l, tile: tile.clone() });
        }
        if let Some(dragged) = items.get(d.from) {
            host.Children()?.Remove(&dragged.wrap)?;
            host.Children()?.InsertAtTop(&dragged.wrap)?;
        }
        let line = c.CreateSpriteVisual()?;
        line.SetBrush(&c.CreateColorBrushWithColor(ui_color(st.pal.text.alpha(0.15)))?)?;
        line.SetOpacity(0.0)?;
        host.Children()?.InsertAtTop(&line)?;
        // Outline around the tile or folder a dragged tile would merge into; it lives in page coordinates too.
        let mark = Frame::new(cx.gfx, page_size, (2.0 * k).round(), st.pal.accent)?;
        host.Children()?.InsertAtTop(&mark.visual)?;
        // Above the chrome and the scrolled list, so the raised tile is never cut off by the header or the footer.
        root.Children()?.InsertAtTop(&host)?;
        let n = d.tiles.len();
        Ok(DragView { host, items, line, mark, line_on: false, line_vertical: true, over: None, settle: false, last: vec![(f32::NAN, f32::NAN, f32::NAN); n] })
    }

    #[allow(clippy::too_many_arguments)]
    fn sync(&mut self, cx: &Cx, st: &State, d: &crate::state::TileDrag, content_w: f32, origin: (f32, f32), repaint: bool) -> Result<()> {
        let k = cx.scale;
        let cw = content_w / crate::views::start::COLS as f32;
        let n = d.tiles.len();
        if self.items.len() != n {
            return Ok(());
        }
        if repaint {
            for it in &self.items {
                paint_tile_layer(&it.layer, cx, st, &it.tile, cw, k)?;
            }
        }
        let reduced = cx.motion.reduced;
        let settle = d.settling;
        let over_changed = self.over != d.over || self.settle != settle;
        let spring_order = cx.motion.reorder();
        let spring_lift = cx.motion.lift();

        let gap = match d.over {
            Some(TileDrop::Gap(gk)) if gk != d.from && !settle => crate::views::start::gap_line(&d.tiles, d.from, gk, content_w).map(|(r, v)| (r, v, gk)),
            _ => None,
        };
        let merge_target = match d.over {
            Some(TileDrop::Merge(t)) if !settle => Some(t),
            _ => None,
        };

        let mut targets: Vec<(f32, f32, f32, Duration)> = vec![(0.0, 0.0, 1.0, Duration::ZERO); n];
        if settle {
            let merge = match d.over {
                Some(TileDrop::Merge(t)) if d.result.is_some() && !d.cancel => Some(t),
                _ => None,
            };
            let kk = match d.over {
                Some(TileDrop::Gap(kk)) if d.result.is_some() && !d.cancel => kk.min(n.saturating_sub(1)),
                _ => d.from,
            };
            for (i, target) in targets.iter_mut().enumerate() {
                if let Some(merge_idx) = merge {
                    if i == d.from {
                        let j = if merge_idx < d.from { merge_idx } else { merge_idx.saturating_sub(1) };
                        let r = crate::views::start::slot_rect(content_w, j);
                        *target = ((r.x + origin.0) * k, (r.y + origin.1) * k, 0.3, Duration::ZERO);
                    } else {
                        let j = if i < d.from { i } else { i - 1 };
                        let r = crate::views::start::slot_rect(content_w, j);
                        *target = ((r.x + origin.0) * k, (r.y + origin.1) * k, 1.0, Duration::ZERO);
                    }
                } else {
                    let final_idx = if d.cancel || d.result.is_none() {
                        i
                    } else if i == d.from {
                        kk
                    } else {
                        let j = if i < d.from { i } else { i - 1 };
                        if j < kk {
                            j
                        } else {
                            j + 1
                        }
                    };
                    let r = crate::views::start::slot_rect(content_w, final_idx.min(n.saturating_sub(1)));
                    *target = ((r.x + origin.0) * k, (r.y + origin.1) * k, 1.0, Duration::ZERO);
                }
            }
        } else {
            let lift = if reduced { 1.0 } else { 1.06 };
            for (i, target) in targets.iter_mut().enumerate() {
                if i == d.from {
                    *target = ((d.pointer.0 - d.grip.0 + origin.0) * k, (d.pointer.1 - d.grip.1 + origin.1) * k, lift, Duration::ZERO);
                } else {
                    let j = if i < d.from { i } else { i - 1 };
                    let r = crate::views::start::slot_rect(content_w, j);
                    let (mut dx, mut dy, mut delay) = (0.0, 0.0, Duration::ZERO);
                    if let Some((_, vertical, gk)) = gap {
                        if !reduced {
                            let (rx, ry, ms) = crate::views::start::ripple(j, gk, vertical);
                            dx = rx;
                            dy = ry;
                            delay = Duration::from_millis(ms);
                        }
                    }
                    *target = ((r.x + dx + origin.0) * k, (r.y + dy + origin.1) * k, 1.0, delay);
                }
            }
        }

        let (last, items) = (&mut self.last, &self.items);
        for (i, (target, (slot, it))) in targets.iter().zip(last.iter_mut().zip(items.iter())).enumerate() {
            let (tx, ty, ts, delay) = *target;
            let old = *slot;
            let pos_changed = old.0.is_nan() || old.1.is_nan() || (old.0 - tx).abs() > 0.01 || (old.1 - ty).abs() > 0.01;
            let scale_changed = old.2.is_nan() || (old.2 - ts).abs() > 0.001;
            if pos_changed {
                if !settle && i == d.from {
                    // The picked tile follows the pointer one to one.
                    glide(&it.wrap, tx, ty, None)?;
                } else {
                    let spring = spring_order;
                    let after = if settle || !over_changed { Duration::ZERO } else { delay };
                    go(&it.wrap, h!("Offset.X"), None, tx, spring, after)?;
                    go(&it.wrap, h!("Offset.Y"), None, ty, spring, after)?;
                }
            }
            if scale_changed {
                let spring = if !settle && i == d.from { spring_lift } else { spring_order };
                go(&it.wrap, h!("Scale.X"), None, ts, spring, Duration::ZERO)?;
                go(&it.wrap, h!("Scale.Y"), None, ts, spring, Duration::ZERO)?;
            }
            *slot = (tx, ty, ts);
        }

        // Drop hint: a faint thin line in the gap; it grows from its middle when it appears and glides to each gap.
        match gap {
            Some((lr, vertical, _)) => {
                let pr = px(lr.offset(origin.0, origin.1), k);
                let fresh = !self.line_on || self.line_vertical != vertical;
                if fresh {
                    self.line.SetSize(Vector2 { X: pr.w.max(1.0), Y: pr.h.max(1.0) })?;
                    self.line.SetOffset(Vector3 { X: pr.x.round(), Y: pr.y.round(), Z: 0.0 })?;
                    self.line.SetCenterPoint(Vector3 { X: pr.w / 2.0, Y: pr.h / 2.0, Z: 0.0 })?;
                    put(&self.line, h!("Opacity"), 1.0)?;
                    self.line.SetScale(Vector3 { X: if vertical { 1.0 } else { 0.0 }, Y: if vertical { 0.0 } else { 1.0 }, Z: 1.0 })?;
                    if vertical {
                        go(&self.line, h!("Scale.Y"), Some(0.0), 1.0, spring_order, Duration::ZERO)?;
                    } else {
                        go(&self.line, h!("Scale.X"), Some(0.0), 1.0, spring_order, Duration::ZERO)?;
                    }
                } else {
                    let spring = if reduced { None } else { cx.motion.follow() };
                    glide(&self.line, pr.x.round(), pr.y.round(), spring)?;
                }
                self.line_vertical = vertical;
                self.line_on = true;
            }
            None => {
                if self.line_on {
                    self.line_on = false;
                    let time = if reduced { Duration::ZERO } else { cx.motion.popover().mul_f32(0.6) };
                    fade(&self.line, None, 0.0, time, Duration::ZERO)?;
                }
            }
        }

        // Merge hint: an outline around the tile or folder the dragged tile would join.
        match merge_target {
            Some(target) => {
                let j = if target < d.from { target } else { target.saturating_sub(1) };
                let r = crate::views::start::slot_rect(content_w, j);
                let pr = px(r.offset(origin.0, origin.1).inset(3.0, 3.0), k);
                let spring = if reduced { None } else { cx.motion.follow() };
                self.mark.go(pr, 15.0 * k, spring, if reduced { Duration::ZERO } else { cx.motion.popover().mul_f32(0.6) })?;
            }
            None => {
                let time = if reduced { Duration::ZERO } else { cx.motion.popover().mul_f32(0.6) };
                self.mark.hide(time)?;
            }
        }
        self.over = d.over;
        self.settle = settle;
        Ok(())
    }
}

/// One content of the glass. Another panel is a new page fading in; another list under the
/// same chrome keeps this page and cross-fades only the list.
pub struct Page {
    root: ContainerVisual,
    above: ContainerVisual,
    chrome: Layer,
    size: Rect,
    body: Option<Body>,
    hover: Option<Frame>,
    ring: Option<Frame>,
    focus: Option<Frame>,
    caret: Option<Caret>,
    wave: Option<(Rect, Color, Wave)>,
    marquee: Option<(Rect, String, Marquee)>,
    sprites: HashMap<String, Live>,
    nav: Option<NavView>,
    nav_on: bool,
    drag: Option<DragView>,
    /// On their way out: from where to take them, and when.
    gone: Vec<(ContainerVisual, Visual, Instant)>,
    turned: bool,
    /// Follows the pointer, so it is not told where to be.
    pub held: Option<String>,
    pub out: Out,
}

impl Page {
    fn new(cx: &Cx, glass: &Glass) -> Result<Page> {
        let c = &cx.gfx.compositor;
        let (root, above) = (c.CreateContainerVisual()?, c.CreateContainerVisual()?);
        let chrome = cx.gfx.layer()?;
        root.Children()?.InsertAtTop(&chrome.visual)?;
        glass.content.Children()?.InsertAtTop(&root)?;
        glass.above.Children()?.InsertAtTop(&above)?;
        Ok(Page {
            root,
            above,
            chrome,
            size: Rect::default(),
            body: None,
            hover: None,
            ring: None,
            focus: None,
            caret: None,
            wave: None,
            marquee: None,
            sprites: HashMap::new(),
            nav: None,
            nav_on: false,
            drag: None,
            gone: vec![],
            turned: false,
            held: None,
            out: Out::default(),
        })
    }

    fn drop_part(&self, v: &impl Interface) {
        if let Ok(v) = v.cast::<Visual>() {
            let _ = self.root.Children().and_then(|c| c.Remove(&v));
        }
    }

    /// The list that was there fades out under the new one, then goes.
    fn retire(&mut self, cx: &Cx, old: Body, slide: f32) -> Result<()> {
        let out = cx.motion.content_out();
        if slide != 0.0 && !out.is_zero() {
            let x = px(old.area, cx.scale).x;
            slide_x(&old.clip, x, x - slide * 28.0 * cx.scale, out)?;
        }
        fade(&old.clip, None, 0.0, out, Duration::ZERO)?;
        self.gone.push((self.root.clone(), old.clip.cast()?, Instant::now() + out));
        Ok(())
    }

    /// `at`: the glass' target in units of the interface. `swap`: another list under the same
    /// chrome, so the list cross-fades and starts at its top, however alike the two lists are. `slide`: direction of a
    /// short horizontal slide for the swap (Start's Pinned / All apps pages).
    fn paint(&mut self, cx: &Cx, glass: &Glass, w: &What, at: Rect, swap: bool, slide: f32) -> Result<()> {
        let k = cx.scale;
        let p = px(at, k);
        if (p.w, p.h) != (self.size.w, self.size.h) {
            self.size = p;
            glass.pin(&self.root, p.w, p.h)?;
            glass.pin(&self.above, p.w, p.h)?;
            // These are as large as the page.
            for f in [self.hover.take(), self.ring.take(), self.focus.take()].into_iter().flatten() {
                self.drop_part(&f.visual);
            }
        }
        let mut out = Out::default();
        self.chrome.paint(at.w, at.h, k, |p| {
            let mut ui = Ui::new(p, cx.st, cx.ctx);
            views::draw(&mut ui, w);
            out = ui.out;
        })?;
        self.out = out;
        self.parts(cx)?;
        self.sprites(cx, at)?;
        match self.out.body {
            Some((area, total)) => {
                if swap || self.body.as_ref().is_none_or(|b| b.area != area || b.total != total) {
                    self.clear_drag();
                    let was = self.body.take();
                    let mut b = Body::new(cx, &self.root, area, total)?;
                    if swap {
                        b.scroll = 0.0;
                        let time = cx.motion.content_in();
                        if slide != 0.0 && !time.is_zero() {
                            let p = px(area, k);
                            let x0 = p.x + slide * 28.0 * k;
                            b.clip.SetOffset(Vector3 { X: x0, Y: p.y, Z: 0.0 })?;
                            slide_x(&b.clip, x0, p.x, time)?;
                        }
                        fade(&b.clip, Some(0.0), 1.0, time, Duration::ZERO)?;
                        if let Some(old) = was {
                            self.retire(cx, old, slide)?;
                        }
                    } else if let Some(old) = was {
                        self.drop_part(&old.clip);
                        b.scroll = old.scroll.clamp(0.0, b.limit());
                        glide(&b.scroller, 0.0, -(b.scroll * k).round(), None)?;
                    }
                    // It must be in its place before it is seen for the first time.
                    b.mark(k, None)?;
                    self.body = Some(b);
                }
                self.body.as_mut().unwrap().paint(cx, w, true)?;
            }
            None => {
                self.clear_drag();
                if let Some(b) = self.body.take() {
                    if swap {
                        self.retire(cx, b, 0.0)?;
                    } else {
                        self.drop_part(&b.clip);
                    }
                }
            }
        }
        self.sync_tile_drag(cx, w, true)?;
        self.sync_nav(cx, w)?;
        if swap {
            // Places have new numbers: no frame may stay on the place it had.
            self.hover(cx, None)?;
            self.focus(cx, w, None)?;
        }
        Ok(())
    }

    /// Whether the dragged-grid compositor layers are showing on this page.
    pub(crate) fn has_drag(&self) -> bool {
        self.drag.is_some()
    }
    fn clear_drag(&mut self) {
        if let Some(v) = self.drag.take() {
            let _ = self.root.Children().and_then(|c| c.Remove(&v.host));
        }
    }
    /// Keep the dragged quick-launch grid in step with the state: create its layers, move tiles on transforms, update
    /// the drop hint line. `repaint`: tiles' pictures may need painting again (icons arrived).
    pub(crate) fn sync_tile_drag(&mut self, cx: &Cx, w: &What, repaint: bool) -> Result<()> {
        let st = cx.st;
        let want = matches!(w, What::Start) && st.tile_drag.is_some() && self.body.is_some();
        if !want {
            self.clear_drag();
            return Ok(());
        }
        let Some(d) = st.tile_drag.as_ref() else { return Ok(()) };
        let Some(body) = self.body.as_ref() else { return Ok(()) };
        let (content_w, origin) = (body.area.w, (body.area.x, body.area.y - body.scroll));
        if self.drag.is_none() || self.drag.as_ref().is_some_and(|v| v.items.len() != d.tiles.len()) {
            self.clear_drag();
            let page_size = (self.size.w, self.size.h);
            let root = self.root.clone();
            let view = DragView::create(cx, st, d, content_w, origin, page_size, &root)?;
            self.drag = Some(view);
        }
        if let Some(v) = self.drag.as_mut() {
            v.sync(cx, st, d, content_w, origin, repaint)?;
        }
        Ok(())
    }

    /// Start's letter quick navigation: the page content fades and shrinks into the glass while the letters float in
    /// one after another from just in front of it.
    fn sync_nav(&mut self, cx: &Cx, w: &What) -> Result<()> {
        let want = matches!(w, What::Start) && cx.st.start_nav && self.out.body.is_some();
        if want && !self.nav_on {
            self.nav_on = true;
            self.dim_page(cx, true)?;
            let (area, _) = self.out.body.unwrap();
            let items = crate::views::start::nav_items(cx.st, area);
            let k = cx.scale;
            let root = cx.gfx.compositor.CreateContainerVisual()?;
            for (i, item) in items.iter().enumerate() {
                let cell = px(item.cell, k);
                let l = cx.gfx.layer()?;
                let more = 1.35;
                l.paint(item.cell.w.max(1.0), item.cell.h.max(1.0), k * more, |p| {
                    crate::views::start::paint_nav_item(p, &cx.st.pal, item, p.area());
                })?;
                l.stretch()?;
                l.visual.SetSize(Vector2 { X: cell.w, Y: cell.h })?;
                l.visual.SetOffset(Vector3 { X: cell.x, Y: cell.y, Z: 0.0 })?;
                l.visual.SetCenterPoint(Vector3 { X: cell.w / 2.0, Y: cell.h / 2.0, Z: 0.0 })?;
                l.visual.SetOpacity(0.0)?;
                l.visual.SetScale(Vector3 { X: 1.35, Y: 1.35, Z: 1.0 })?;
                root.Children()?.InsertAtTop(&l.visual)?;
                let delay = if cx.motion.reduced { Duration::ZERO } else { Duration::from_millis((i as u64 * 8).min(160)) };
                let time = if cx.motion.reduced { Duration::ZERO } else { Duration::from_millis(220) };
                let v: Visual = l.visual.cast()?;
                enter(&v, 1.35, 0.0, 1.0, time, delay)?;
            }
            self.above.Children()?.InsertAtBottom(&root)?;
            self.nav = Some(NavView { root });
        } else if !want && self.nav_on {
            self.nav_on = false;
            self.dim_page(cx, false)?;
            if let Some(nav) = self.nav.take() {
                let time = if cx.motion.reduced { Duration::ZERO } else { Duration::from_millis(120) };
                let v: Visual = nav.root.cast()?;
                if time.is_zero() {
                    let _ = self.above.Children()?.Remove(&nav.root);
                } else {
                    fade(&v, None, 0.0, time, Duration::ZERO)?;
                    self.gone.push((self.above.clone(), v, Instant::now() + time));
                }
            }
        }
        Ok(())
    }

    /// Fade and shrink the page content under Start's letter navigation, and bring it back afterwards.
    fn dim_page(&self, cx: &Cx, on: bool) -> Result<()> {
        let v: Visual = self.root.cast()?;
        let c = &cx.gfx.compositor;
        v.SetCenterPoint(Vector3 { X: self.size.w / 2.0, Y: self.size.h / 2.0, Z: 0.0 })?;
        let (of, ot, sf, st) = if on { (1.0, 0.0, 1.0, 0.90) } else { (0.0, 1.0, 0.90, 1.0) };
        let time = if cx.motion.reduced { Duration::ZERO } else { Duration::from_millis(if on { 230 } else { 190 }) };
        if time.is_zero() {
            put(&v, h!("Opacity"), ot)?;
            put(&v, h!("Scale.X"), st)?;
            put(&v, h!("Scale.Y"), st)?;
        } else {
            let e = ease(c)?;
            let a = c.CreateScalarKeyFrameAnimation()?;
            a.InsertKeyFrame(0.0, of)?;
            a.InsertKeyFrameWithEasingFunction(1.0, ot, &e)?;
            a.SetDuration(span(time))?;
            v.StartAnimation(h!("Opacity"), &a)?;
            let s = c.CreateScalarKeyFrameAnimation()?;
            s.InsertKeyFrame(0.0, sf)?;
            s.InsertKeyFrameWithEasingFunction(1.0, st, &e)?;
            s.SetDuration(span(time))?;
            v.StartAnimation(h!("Scale.X"), &s)?;
            v.StartAnimation(h!("Scale.Y"), &s)?;
        }
        Ok(())
    }

    fn parts(&mut self, cx: &Cx) -> Result<()> {
        let (k, pal, kids) = (cx.scale, &cx.st.pal, self.root.Children()?);
        let area = (self.size.w, self.size.h);
        match self.out.ring {
            Some((r, q)) => {
                if self.ring.is_none() {
                    let f = Frame::new(cx.gfx, area, (2.0 * k).round(), pal.accent)?;
                    kids.InsertAtTop(&f.visual)?;
                    self.ring = Some(f);
                }
                self.ring.as_ref().unwrap().go(px(r, k), q * k, cx.motion.follow(), Duration::ZERO)?;
            }
            None => {
                if let Some(f) = self.ring.take() {
                    self.drop_part(&f.visual);
                }
            }
        }
        match self.out.wave {
            Some((r, c)) => {
                let r = px(r, k);
                match &mut self.wave {
                    Some((at, col, w)) if *at == r => {
                        if *col != c {
                            *col = c;
                            w.color(cx.gfx, c)?;
                        }
                    }
                    _ => {
                        if let Some(w) = self.wave.take() {
                            self.drop_part(&w.2.visual);
                        }
                        let w = Wave::new(cx.gfx, r, c)?;
                        kids.InsertAtTop(&w.visual)?;
                        self.wave = Some((r, c, w));
                    }
                }
            }
            None => {
                if let Some(w) = self.wave.take() {
                    self.drop_part(&w.2.visual);
                }
            }
        }
        match self.out.marquee.clone() {
            Some((r, t, s)) => {
                let r = px(r, k);
                if self.marquee.as_ref().is_none_or(|m| m.0 != r || m.1 != t) {
                    if let Some(m) = self.marquee.take() {
                        self.drop_part(&m.2.visual);
                    }
                    let m = Marquee::new(cx.gfx, r, k, &t, s)?;
                    kids.InsertAtTop(&m.visual)?;
                    self.marquee = Some((r, t, m));
                }
            }
            None => {
                if let Some(m) = self.marquee.take() {
                    self.drop_part(&m.2.visual);
                }
            }
        }
        match self.out.caret {
            Some(r) => {
                if self.caret.is_none() {
                    let c = Caret::new(cx.gfx, pal.accent)?;
                    kids.InsertAtTop(&c.visual)?;
                    self.caret = Some(c);
                }
                self.caret.as_ref().unwrap().place(px(r, k))?;
            }
            None => {
                if let Some(c) = self.caret.take() {
                    self.drop_part(&c.visual);
                }
            }
        }
        Ok(())
    }

    /// Match the sprites on screen with the ones the view declared: move, change, add, remove. `at`: where this page
    /// sits on the screen, so that the lens can find a sprite in any island, not only in one of its own.
    fn sprites(&mut self, cx: &Cx, at: Rect) -> Result<()> {
        let k = cx.scale;
        let kids = self.above.Children()?;
        let list = std::mem::take(&mut self.out.sprites);
        let first = self.sprites.is_empty();
        let mut old = std::mem::take(&mut self.sprites);
        for s in &list {
            let r = px(s.r, k);
            let was = old.remove(&s.key);
            let fresh = was.is_none();
            let mut live = was.unwrap_or(Live { sprite: s.clone(), pic: None, dot: None });
            let q = r.h / 2.0;
            match &s.draw {
                Drawn::Dot(col) => {
                    if live.dot.is_none() {
                        let f = Frame::new(cx.gfx, (self.size.w * 4.0, self.size.h * 2.0), 0.0, *col)?;
                        kids.InsertAtBottom(&f.visual)?;
                        live.dot = Some(f);
                    }
                    let d = live.dot.as_ref().unwrap();
                    if live.sprite.draw != s.draw {
                        d.color(cx.gfx, *col)?;
                    }
                    d.go(r, q, cx.motion.follow(), cx.motion.content_in())?;
                }
                _ => {
                    let changed = live.sprite.draw != s.draw || live.sprite.r.w != s.r.w;
                    if live.pic.is_none() {
                        let (holder, l) = (cx.gfx.compositor.CreateContainerVisual()?, cx.gfx.layer()?);
                        holder.Children()?.InsertAtTop(&l.visual)?;
                        kids.InsertAtTop(&holder)?;
                        live.pic = Some((holder, l));
                    }
                    let (holder, l) = live.pic.as_ref().unwrap();
                    if fresh || changed || l.stale() {
                        // Twice the pixels where the picture may grow.
                        let more = if s.magnify { 2.0 } else { 1.0 };
                        l.paint(s.r.w, s.r.h, k * more, |p| {
                            let a = p.area();
                            draw_sprite(p, &cx.st.pal, &s.draw, a)
                        })?;
                        l.stretch()?;
                        l.visual.SetSize(Vector2 { X: r.w, Y: r.h })?;
                        holder.SetSize(Vector2 { X: r.w, Y: r.h })?;
                    }
                    if fresh {
                        // It stands on the edge of the screen; the mark turns around its middle.
                        let ground = if s.draw == Drawn::Mark { r.h / 2.0 } else { self.ground(cx, r.h) };
                        l.visual.SetCenterPoint(Vector3 { X: r.w / 2.0, Y: ground, Z: 0.0 })?;
                    }
                    if fresh && s.magnify {
                        holder.SetCenterPoint(Vector3 { X: r.w / 2.0, Y: self.ground(cx, r.h), Z: 0.0 })?;
                        if cx.st.cfg.bar.magnify && !cx.motion.reduced {
                            cx.lens.attach(&holder.cast()?, 92.0 * k, GROWTH, at.x * k)?;
                        }
                    }
                    if self.held.as_deref() != Some(&s.key) {
                        glide(holder, r.x, r.y, cx.motion.follow().filter(|_| !fresh))?;
                    }
                    if fresh && !first {
                        fade(holder, Some(0.0), 1.0, cx.motion.content_in(), Duration::ZERO)?;
                        scale(&l.visual, Some(0.35), 1.0, cx.motion.bounce(), Duration::ZERO)?;
                    }
                }
            }
            live.sprite = s.clone();
            self.sprites.insert(s.key.clone(), live);
        }
        let out = cx.motion.popover();
        for (_, l) in old {
            let v: Visual = match (&l.pic, &l.dot) {
                (Some((holder, l)), _) => {
                    zoom(&l.visual, None, 0.4, out)?;
                    holder.cast()?
                }
                (_, Some(d)) => d.visual.cast()?,
                _ => continue,
            };
            fade(&v, None, 0.0, out, Duration::ZERO)?;
            self.gone.push((self.above.clone(), v, Instant::now() + out));
        }
        self.out.sprites = list;
        Ok(())
    }
    /// Put a held sprite under the pointer.
    pub fn carry(&self, key: &str, x: f32, k: f32) -> Result<()> {
        if let Some((l, s)) = self.sprites.get(key).and_then(|l| Some((l.pic.as_ref()?, &l.sprite))) {
            glide(&l.0, ((x - s.r.w / 2.0) * k).round(), (s.r.y * k).round(), None)?;
        }
        Ok(())
    }

    /// The side of a picture that is towards the edge of the screen.
    fn ground(&self, cx: &Cx, h: f32) -> f32 {
        if cx.st.cfg.bar.edge == Edge::Bottom {
            h
        } else {
            0.0
        }
    }
    /// Let a picture feel what happened to it.
    pub fn poke(&self, cx: &Cx, key: &str, p: Poke) -> Result<()> {
        let Some((_, l)) = self.sprites.get(key).and_then(|l| l.pic.as_ref()) else { return Ok(()) };
        let up = if cx.st.cfg.bar.edge == Edge::Bottom { cx.scale } else { -cx.scale };
        let v: Visual = l.visual.cast()?;
        match p {
            _ if cx.motion.reduced => Ok(()),
            Poke::Down => scale(&v, None, 0.8, cx.motion.feedback(), Duration::ZERO),
            Poke::Up => scale(&v, None, 1.0, cx.motion.bounce(), Duration::ZERO),
            Poke::Hop(_) if cx.motion.hop().is_zero() => scale(&v, None, 1.0, cx.motion.bounce(), Duration::ZERO),
            // A smaller hop takes less time.
            Poke::Hop(high) => play::hop(&v, high * up, cx.motion.hop().mul_f32((high / LEAP).sqrt().min(1.0))),
            Poke::Dip => play::dip(&v, 7.0 * up, cx.motion.bounce()),
        }
    }
    /// The pictures come out one after another, starting at the pointer. `x` is where that is on the page.
    pub fn emerge(&self, cx: &Cx, x: f32, after: Duration) -> Result<()> {
        let down = if cx.st.cfg.bar.edge == Edge::Bottom { 30.0 } else { -30.0 } * cx.scale;
        for l in self.sprites.values().filter(|l| l.sprite.magnify) {
            let Some((_, p)) = &l.pic else { continue };
            let far = (l.sprite.r.cx() - x).abs();
            let after = after + cx.motion.wave(far * 2.2);
            let on = cx.motion.emerge((1.0 - far / 400.0).max(0.0));
            go(&p.visual, h!("Offset.Y"), on.map(|_| down), 0.0, on, after)?;
            scale(&p.visual, on.map(|_| 0.3), 1.0, on, after)?;
        }
        Ok(())
    }
    /// The mark lies on its side while Start is open.
    pub fn turn(&mut self, cx: &Cx, on: bool) -> Result<()> {
        if std::mem::replace(&mut self.turned, on) == on {
            return Ok(());
        }
        match self.sprites.values().find(|l| l.sprite.draw == Drawn::Mark).and_then(|l| l.pic.as_ref()) {
            Some((_, l)) => go(&l.visual, h!("RotationAngleInDegrees"), None, if on { 90.0 } else { 0.0 }, cx.motion.panel(), Duration::ZERO),
            None => Ok(()),
        }
    }

    /// A place gives way under the finger and lights up from there; `None` when it is let go.
    pub fn press(&mut self, cx: &Cx, p: Place, at: Option<(f32, f32)>) -> Result<()> {
        let k = cx.scale;
        let frame = match p {
            Place::Chrome(_) => self.hover.as_ref(),
            Place::Body(_) => self.body.as_ref().map(|b| &b.hover),
        };
        if let Some(f) = frame {
            let (by, on) = if at.is_some() { (2.0 * k, cx.motion.feedback()) } else { (0.0, cx.motion.bounce()) };
            f.squeeze(by, on)?;
        }
        let time = cx.motion.bloom();
        let Some(((x, y), (r, q))) = at.zip(self.spot(p).and_then(|s| Some((s.r, s.glow?)))).filter(|_| !time.is_zero()) else { return Ok(()) };
        let c = cx.st.pal.glow;
        let light = c.alpha((c.a * 3.2).min(0.5));
        // Above what is painted, below what moves.
        let (host, above, x, y): (_, Visual, _, _) = match (p, &self.body) {
            (Place::Body(_), Some(b)) => (b.scroller.clone(), b.hover.visual.cast()?, x - b.area.x, y - b.area.y + b.scroll),
            _ => (self.root.clone(), self.chrome.visual.cast()?, x, y),
        };
        let v = play::bloom(cx.gfx, px(r, k), q * k, (x * k, y * k), light, time)?;
        host.Children()?.InsertAbove(&v, &above)?;
        self.gone.push((host, v.cast()?, Instant::now() + time));
        Ok(())
    }

    pub fn levels(&self, v: &[f32; 5], time: Duration) {
        if let Some(w) = &self.wave {
            let _ = w.2.set(v, time);
        }
    }
    pub fn has_wave(&self) -> bool {
        self.wave.is_some()
    }

    /// What is at a point of the page. Later spots lie on top of earlier ones; the chrome is above the scrolled list.
    pub fn hit(&self, x: f32, y: f32) -> Option<Place> {
        if let Some(i) = self.out.spots.iter().rposition(|s| s.r.contains(x, y)) {
            return Some(Place::Chrome(i));
        }
        let b = self.body.as_ref().filter(|b| b.area.contains(x, y))?;
        let (bx, by) = (x - b.area.x, y - b.area.y + b.scroll);
        b.out.spots.iter().rposition(|s| s.r.contains(bx, by)).map(Place::Body)
    }
    pub fn spot(&self, p: Place) -> Option<&Spot> {
        match p {
            Place::Chrome(i) => self.out.spots.get(i),
            Place::Body(i) => self.body.as_ref()?.out.spots.get(i),
        }
    }
    /// Where a spot is on the page, scrolling included.
    pub fn place(&self, p: Place) -> Option<Rect> {
        let r = self.spot(p)?.r;
        Some(match (p, &self.body) {
            (Place::Body(_), Some(b)) => r.offset(b.area.x, b.area.y - b.scroll),
            _ => r,
        })
    }
    /// Whether something in the scrolled part can be seen.
    pub fn in_view(&self, r: Rect) -> bool {
        self.body.as_ref().is_none_or(|b| r.bottom() > b.area.y + 2.0 && r.y < b.area.bottom() - 2.0)
    }
    /// All places in reading order: what is above the scrolled part, the part itself, the rest.
    pub fn order(&self) -> Vec<Place> {
        let chrome = (0..self.out.spots.len()).map(Place::Chrome);
        let Some(b) = &self.body else { return chrome.collect() };
        let (top, bottom): (Vec<_>, Vec<_>) = chrome.partition(|p| matches!(p, Place::Chrome(i) if self.out.spots[*i].r.y < b.area.y));
        top.into_iter().chain((0..b.out.spots.len()).map(Place::Body)).chain(bottom).collect()
    }
    /// The place of a field's text on the page and the size of its letters.
    pub fn edit(&self, f: Field) -> Option<(Rect, f32)> {
        let find = |o: &Out| o.edits.iter().find(|e| e.0 == f).map(|e| (e.1, e.2));
        find(&self.out).or_else(|| {
            let b = self.body.as_ref()?;
            find(&b.out).map(|(r, s)| (r.offset(b.area.x, b.area.y - b.scroll), s))
        })
    }
    /// The caret on the page, for input methods.
    pub fn caret(&self) -> Option<Rect> {
        self.out.caret.or_else(|| {
            let b = self.body.as_ref()?;
            b.out.caret.map(|r| r.offset(b.area.x, b.area.y - b.scroll))
        })
    }

    pub fn hover(&mut self, cx: &Cx, p: Option<Place>) -> Result<()> {
        let k = cx.scale;
        let glow = p.and_then(|p| self.spot(p).and_then(|s| Some((p, s.r, s.glow?))));
        let (time, spring) = (cx.motion.content_in().mul_f32(0.6), cx.motion.feedback());
        // Within a list the highlight slides, across the page it does not.
        let near = |f: &Frame, r: Rect| {
            spring.filter(|_| {
                f.at().is_some_and(|a| (a.w - r.w).abs() < 1.0 && (a.cx() - r.cx()).abs().min((a.cy() - r.cy()).abs()) < 1.0 && (a.cx() - r.cx()).hypot(a.cy() - r.cy()) < r.w.max(r.h) * 1.6)
            })
        };
        let mut done = [false; 2];
        match glow {
            Some((Place::Chrome(_), r, q)) => {
                if self.hover.is_none() {
                    let f = Frame::new(cx.gfx, (self.size.w, self.size.h), 0.0, cx.st.pal.glow)?;
                    self.root.Children()?.InsertAbove(&f.visual, &self.chrome.visual)?;
                    self.hover = Some(f);
                }
                let f = self.hover.as_ref().unwrap();
                let r = px(r, k);
                f.go(r, q * k, near(f, r), time)?;
                done[0] = true;
            }
            Some((Place::Body(_), r, q)) => {
                if let Some(b) = &self.body {
                    let r = px(r, k);
                    b.hover.go(r, q * k, near(&b.hover, r), time)?;
                    done[1] = true;
                }
            }
            None => {}
        }
        if let Some(f) = self.hover.as_ref().filter(|_| !done[0]) {
            f.hide(time)?;
        }
        if let Some(b) = self.body.as_ref().filter(|_| !done[1]) {
            b.hover.hide(time)?;
        }
        Ok(())
    }

    /// The frame that shows where the keyboard is.
    pub fn focus(&mut self, cx: &Cx, w: &What, p: Option<Place>) -> Result<()> {
        if let Some(f) = &self.focus {
            f.hide(Duration::ZERO)?;
        }
        if let Some(f) = self.body.as_ref().and_then(|b| b.focus.as_ref()) {
            f.hide(Duration::ZERO)?;
        }
        let Some((p, r, q)) = p.and_then(|p| self.spot(p).map(|s| (p, s.r, s.glow.unwrap_or(10.0)))) else { return Ok(()) };
        let k = cx.scale;
        let make = |w: f32, h: f32| Frame::new(cx.gfx, (w, h), (2.0 * k).round(), cx.st.pal.text);
        match p {
            Place::Chrome(_) => {
                if self.focus.is_none() {
                    let f = make(self.size.w, self.size.h)?;
                    self.root.Children()?.InsertAtTop(&f.visual)?;
                    self.focus = Some(f);
                }
                self.focus.as_ref().unwrap().go(px(r, k), q * k, None, Duration::ZERO)
            }
            Place::Body(_) => {
                let Some(b) = &mut self.body else { return Ok(()) };
                if b.focus.is_none() {
                    let f = make(b.area.w * k, b.total * k)?;
                    b.scroller.Children()?.InsertAtTop(&f.visual)?;
                    b.focus = Some(f);
                }
                b.focus.as_ref().unwrap().go(px(r, k), q * k, None, Duration::ZERO)?;
                b.show(cx, w, r)
            }
        }
    }

    /// Bring what is selected, or the field being typed in, into view in the scrolled part.
    pub fn reveal(&mut self, cx: &Cx, w: &What) -> Result<()> {
        let Some(b) = self.body.as_mut() else { return Ok(()) };
        if let Some((r, _)) = b.out.ring {
            return b.show(cx, w, r);
        }
        if let Some(f) = cx.st.field {
            if let Some((_, r, _)) = b.out.edits.iter().find(|(g, ..)| *g == f) {
                return b.show(cx, w, *r);
            }
        }
        Ok(())
    }
    /// Returns whether there was anything to scroll. The pointer may be anywhere on the page.
    pub fn scroll(&mut self, cx: &Cx, w: &What, by: f32) -> Result<bool> {
        let spring = cx.motion.follow().map(|s| Spring::new(s.omega, 1.0));
        match self.body.as_mut().filter(|b| b.limit() > 0.0) {
            Some(b) => b.go(cx, w, b.scroll + by, spring).map(|_| true),
            None => Ok(false),
        }
    }
    /// Scroll straight to a place in the scrolled list (in interface units from its top).
    pub fn scroll_to(&mut self, cx: &Cx, w: &What, to: f32) -> Result<()> {
        let spring = cx.motion.follow().map(|s| Spring::new(s.omega, 1.0));
        match self.body.as_mut() {
            Some(b) => b.go(cx, w, to, spring),
            None => Ok(()),
        }
    }
    /// Whether the page has a list that can scroll.
    pub fn scrollable(&self) -> bool {
        self.body.as_ref().is_some_and(|b| b.limit() > 0.0)
    }
    /// Follow a finger dragging the scrolled part. Returns whether the list actually moved.
    pub fn pan(&mut self, cx: &Cx, w: &What, by: f32) -> Result<bool> {
        match self.body.as_mut().filter(|b| b.limit() > 0.0) {
            Some(b) => b.pan_by(cx, w, by),
            None => Ok(false),
        }
    }

    fn leave(&self, time: Duration) -> Result<()> {
        fade(&self.root, None, 0.0, time, Duration::ZERO)?;
        fade(&self.above, None, 0.0, time, Duration::ZERO)
    }
    fn remove(&self, glass: &Glass) {
        let _ = glass.content.Children().and_then(|c| c.Remove(&self.root));
        let _ = glass.above.Children().and_then(|c| c.Remove(&self.above));
    }
    fn tick(&mut self, now: Instant) -> Option<Instant> {
        // Touching the compositor without need would wake this thread again, forever.
        self.gone.retain(|(host, v, t)| {
            if now >= *t {
                let _ = host.Children().and_then(|c| c.Remove(v));
            }
            now < *t
        });
        self.gone.iter().map(|g| g.2).min()
    }
}

pub struct Surface {
    pub what: What,
    key: views::Key,
    /// The list under the chrome changed since anyone asked: places have new numbers.
    pub swapped: bool,
    pub glass: Glass,
    pub page: Page,
    old: Vec<(Page, Instant)>,
    /// Where it is or is heading, in units of the interface.
    pub rect: Rect,
}

impl Surface {
    /// `anchor`: the point that stays while the glass grows.
    pub fn new(cx: &Cx, style: &GlassStyle, overlay: (f32, f32), what: &What, r: Rect, anchor: (f32, f32)) -> Result<Surface> {
        let glass = Glass::new(cx.gfx, overlay)?;
        if matches!(what, What::Menu(_)) {
            glass.over()?;
        }
        glass.style(style, &cx.st.pal)?;
        glass.set_anchor(anchor.0, anchor.1)?;
        let mut s = Surface { what: what.clone(), key: views::key(cx.st, what), swapped: false, page: Page::new(cx, &glass)?, glass, old: vec![], rect: r };
        s.glass.move_to(s.shape(cx, r), None)?;
        s.page.paint(cx, &s.glass, what, r, false, 0.0)?;
        Ok(s)
    }
    fn shape(&self, cx: &Cx, r: Rect) -> Shape {
        Shape { rect: px(r, cx.scale), radius: views::radius(&self.what, r.h) * cx.scale }
    }
    /// Show `what` at `r`. Paints only when `dirty` touches what is shown.
    pub fn update(&mut self, cx: &Cx, what: &What, r: Rect, dirty: u32, spring: Option<Spring>) -> Result<()> {
        let key = views::key(cx.st, what);
        let mut change = views::change(&self.key, &key);
        let other = self.what != *what;
        if change == views::Change::InPlace && other && !views::flows(&self.what, what) {
            change = views::Change::Page;
        }
        self.what = what.clone();
        let sized = (px(r, cx.scale).w, px(r, cx.scale).h) != (self.page.size.w, self.page.size.h);
        if change == views::Change::Content {
            // The chrome is painted again where it stands; only the list cross-fades. Start's two pages also slide.
            let slide = if matches!(what, What::Start) {
                match (self.key.content(), key.content()) {
                    ("Home", "Apps") | ("Home", "Recent") | ("Recent", "Apps") => 1.0,
                    ("Apps", "Home") | ("Recent", "Home") | ("Apps", "Recent") => -1.0,
                    _ => 0.0,
                }
            } else {
                0.0
            };
            self.key = key;
            self.swapped = true;
            self.page.paint(cx, &self.glass, what, r, true, slide)?;
        } else if change == views::Change::Page {
            self.key = key;
            let ring = self.page.ring.as_ref().and_then(|f| f.at());
            let mut next = Page::new(cx, &self.glass)?;
            // The selection frame crosses over from the old page.
            if let Some(at) = ring {
                let f = Frame::new(cx.gfx, (px(r, cx.scale).w, px(r, cx.scale).h), (2.0 * cx.scale).round(), cx.st.pal.accent)?;
                f.go(at, 12.0 * cx.scale, None, Duration::ZERO)?;
                next.root.Children()?.InsertAtTop(&f.visual)?;
                next.size = px(r, cx.scale);
                self.glass.pin(&next.root, next.size.w, next.size.h)?;
                self.glass.pin(&next.above, next.size.w, next.size.h)?;
                next.ring = Some(f);
            }
            next.paint(cx, &self.glass, what, r, false, 0.0)?;
            let (out, into) = (cx.motion.content_out(), cx.motion.content_in());
            if !into.is_zero() {
                let (ax, ay) = self.glass.anchor();
                for v in [&next.root, &next.above] {
                    fade(v, Some(0.0), 1.0, into, out.mul_f32(0.5))?;
                    // It opens up together with the glass.
                    v.SetCenterPoint(Vector3 { X: next.size.w * ax, Y: next.size.h * ay, Z: 0.0 })?;
                    zoom(v, Some(0.95), 1.0, into * 3)?;
                }
            }
            let was = std::mem::replace(&mut self.page, next);
            was.leave(out)?;
            self.old.push((was, Instant::now() + out));
        } else if sized || other || dirty & views::topics(what) != 0 {
            self.page.paint(cx, &self.glass, what, r, false, 0.0)?;
        }
        self.rect = r;
        self.glass.move_to(self.shape(cx, r), spring)
    }
    /// Colours or sizes changed: start over, without a transition.
    pub fn redo(&mut self, cx: &Cx, style: &GlassStyle) -> Result<()> {
        self.glass.style(style, &cx.st.pal)?;
        for (p, _) in self.old.drain(..) {
            p.remove(&self.glass);
        }
        let mut next = Page::new(cx, &self.glass)?;
        next.paint(cx, &self.glass, &self.what, self.rect, false, 0.0)?;
        if let (Some(b), Some(old)) = (&mut next.body, &self.page.body) {
            b.resume(cx, &self.what, old.scroll)?;
        }
        std::mem::replace(&mut self.page, next).remove(&self.glass);
        Ok(())
    }
    pub fn content_width(&self) -> Option<f32> {
        self.page.body.as_ref().map(|b| b.area.w)
    }
    /// A point of the page in the scrolled body's content units, or `None` when the body is not there.
    pub fn content_point(&self, lx: f32, ly: f32) -> Option<(f32, f32)> {
        let b = self.page.body.as_ref()?;
        Some((lx - b.area.x, ly - b.area.y + b.scroll))
    }
    /// A point of the overlay as a point of the page, if it is on this glass.
    pub fn local(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        self.rect.contains(x, y).then_some((x - self.rect.x, y - self.rect.y))
    }
    /// Whether `x`, `y` in this surface's own units falls inside its scrolled list (and that list can scroll).
    pub fn scrollable_at(&self, x: f32, y: f32) -> bool {
        self.page.body.as_ref().is_some_and(|b| b.limit() > 0.0 && b.area.contains(x, y))
    }
    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        let glass = &self.glass;
        self.old.retain(|(p, t)| {
            if now >= *t {
                p.remove(glass);
            }
            now < *t
        });
        let a = self.glass.tick(now).ok().flatten();
        let b = self.page.tick(now);
        self.old.iter().map(|o| o.1).chain(a).chain(b).min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strips_meet_without_sharing_a_pixel() {
        for screen in [1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 3.0] {
            for size in [0.88, 1.0, 1.14, 1.3] {
                let k: f32 = screen * size;
                for i in 0..20 {
                    let (y, h) = strip(i, 1e5, k);
                    let next = strip(i + 1, 1e5, k).0;
                    assert_eq!((y * k).round() + (h * k).ceil(), (next * k).round(), "strip {i} at {k}");
                    assert!(((y * k) - (y * k).round()).abs() < 0.01);
                }
            }
        }
    }
}
