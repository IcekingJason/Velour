//! The one panel every plug-in module draws in: a name, a line to type in, chips, rows and a note.
use crate::state::*;
use crate::ui::*;
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::i18n::tr;
use smooth_core::plug::{Status, Tone};
use smooth_core::rect;

const PAD: f32 = 18.0;
const W: f32 = 580.0;
const ROW: f32 = 48.0;
const MAX_ROWS: usize = 7;
const FOOT: f32 = 34.0;

/// A module's colour on this theme's palette. Pastel tones always take dark text on top.
fn accent(c: &Palette, t: Tone) -> Color {
    let pastel = match t {
        Tone::Neutral => return c.accent,
        Tone::Warm => rgb(0xffd97a),
        Tone::Cool => rgb(0xa9d3ec),
        Tone::Pink => rgb(0xffb49a),
        Tone::Mint => rgb(0x8bd3b6),
    };
    // Pastel on white glass is hard to read: light themes take a deeper shade of the same tone.
    if c.dark {
        pastel
    } else {
        pastel.mix(rgb(0x2b2f36), 0.45)
    }
}
fn on_accent(c: &Palette, t: Tone) -> Color {
    match t {
        Tone::Neutral => c.on_accent,
        _ if c.dark => rgb(0x1f2328),
        _ => Color::WHITE,
    }
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let p = st.module.as_ref();
    let rows = p.map_or(1, |p| p.items.len().clamp(1, MAX_ROWS)) as f32;
    let chips = if p.is_some_and(|p| !p.chips.is_empty()) { 42.0 } else { 0.0 };
    let h = PAD + 36.0 + 8.0 + 46.0 + 10.0 + chips + rows * ROW + 8.0 + FOOT + PAD;
    (W.min(ctx.w - 24.0), h.min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let Some(p) = st.module.as_ref() else {
        ui.empty(a, g::GLOBE, tr("Loading…"), "");
        return;
    };
    let accent = accent(&c, p.tone);
    let plugin = crate::plugins::by_id(&p.module);
    let icon = plugin.map_or(g::GLOBE, |pl| pl.glyph);
    // Head: the module's mark and name, and whether it is still fetching.
    let mut head = a.cut_top(36.0);
    let badge = head.cut_left(30.0).center(28.0, 28.0);
    ui.p.fill(badge, 9.0, accent.alpha(0.22));
    ui.p.icon(icon, badge, 15.0, accent);
    let mut title = head;
    title.cut_left(10.0);
    let busy = tr("Loading…");
    if p.status == Status::Loading {
        ui.right(busy, title.cut_right(110.0), 11.5, 400, c.faint);
    }
    ui.text(&p.title, title, 15.0, 600, c.text);
    a.cut_top(8.0);
    // The line typed into: what follows the trigger word.
    let placeholder = plugin.map_or("", |pl| tr(pl.placeholder));
    ui.field(a.cut_top(46.0), Field::Module, placeholder, Some(icon), 14.0);
    a.cut_top(10.0);
    if !p.chips.is_empty() {
        let row = a.cut_top(34.0);
        let mut x = row.x;
        for (i, chip) in p.chips.iter().enumerate() {
            let w = ui.p.measure(&chip.label, 12.0, if chip.active { 600 } else { 400 }) + 22.0;
            if x + w > row.right() + 0.5 {
                break;
            }
            let r = rect(x, row.y + 3.0, w, 28.0);
            if chip.active {
                ui.p.fill(r, 14.0, accent);
            } else {
                ui.p.fill(r, 14.0, c.track);
            }
            let fg = if chip.active { on_accent(&c, p.tone) } else { c.text };
            ui.center(&chip.label, r, 12.0, if chip.active { 600 } else { 400 }, fg);
            let s = ui.spot(r, &chip.label, 14.0, Act::ModuleChip(i));
            s.role = Role::Radio(chip.active);
            x += w + 6.0;
        }
        a.cut_top(8.0);
    }
    let mut foot = a.cut_bottom(FOOT);
    a.cut_bottom(8.0);
    // The foot: what Enter does on the left, a fresh fetch on the right.
    let note = plugin.map_or(tr("Enter opens or copies"), |pl| tr(pl.hint));
    let fresh = tr("Refresh");
    let b = foot.cut_right(36.0).center(34.0, 34.0);
    ui.icon_button(b, g::REFRESH, fresh, Act::ModuleRetry).tip = Some(fresh.into());
    foot.cut_right(8.0);
    ui.text(note, foot, 11.5, 400, c.faint);
    match &p.status {
        Status::Failed(why) if p.items.is_empty() => {
            ui.empty(a, icon, tr("That did not work"), why);
            ui.button(rect(a.cx() - 60.0, a.y + 92.0, 120.0, 34.0), Some(g::REFRESH), tr("Try again"), Kind::Normal, Act::ModuleRetry);
        }
        Status::Loading | Status::Idle if p.items.is_empty() => {
            ui.empty(a, icon, tr("Loading…"), "");
        }
        _ if p.items.is_empty() => {
            ui.empty(a, icon, tr("Nothing to show"), "");
        }
        _ => {
            for (i, item) in p.items.iter().take(MAX_ROWS).enumerate() {
                let r = a.cut_top(ROW);
                let q = r.inset(0.0, 1.5);
                if i == st.module_sel {
                    ui.out.ring = Some((q, 13.0));
                }
                let s = ui.spot(q, &item.title, 13.0, Act::ModuleItem(i));
                s.role = Role::Radio(i == st.module_sel);
                let mut row = q.inset(10.0, 0.0);
                if !item.badge.is_empty() {
                    let b = row.cut_left(30.0).center(24.0, 24.0);
                    ui.p.fill(b, 7.0, accent.alpha(0.25));
                    ui.center(&item.badge, b, 11.0, 600, accent);
                    row.cut_left(8.0);
                }
                if !item.open.is_empty() {
                    let g = row.cut_right(22.0);
                    ui.p.icon(g::RIGHT, g.center(18.0, 18.0), 12.0, c.faint);
                    row.cut_right(6.0);
                }
                if item.sub.is_empty() {
                    ui.text(&item.title, row, 13.5, 600, c.text);
                } else {
                    ui.text(&item.title, rect(row.x, row.y + 4.0, row.w, 20.0), 13.5, 600, c.text);
                    ui.text(&item.sub, rect(row.x, row.y + 23.0, row.w, 17.0), 11.5, 400, c.dim);
                }
            }
        }
    }
}
