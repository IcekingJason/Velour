//! The home panel: a strict 4 × 3 bento board.
//!
//! Six tiles on fixed footprints, the same in every layout: music, calendar and to-do span 2 × 1; the merged stash and
//! notification hub owns 2 × 2; focus and weather take 1 × 1 each. The header carries the greeting, a live status
//! capsule (permissions in use, agent states) and the clock. Configurations that switch sections off, and screens too
//! small for a 4 × 3 board, keep the older single-column panel in [`super::home_classic`].
use super::bar::{degrees, greeting};
use super::widgets::sky_name;
use super::{home_classic as classic, marks};
use crate::state::*;
use crate::ui::*;
use smooth_core::agents::{Agent, Maker, Phase};
use smooth_core::color::{ink_on, Palette};
use smooth_core::date::{countdown, minutes, part, Part};
use smooth_core::feeds::Sky;
use smooth_core::i18n::{capital, pair, tr, weekday_short};
use smooth_core::stash::{StashItem, StashKind};
use smooth_core::{rect, Rect};

const W: f32 = 820.0;
const H: f32 = 612.0;
const PAD_X: f32 = 14.0;
const PAD_Y: f32 = 10.0;
const HEAD_H: f32 = 64.0;
const NAV_H: f32 = 38.0;
const NAV_GAP: f32 = 6.0;
const GAP: f32 = 10.0;
const TILE_PAD: f32 = 12.0;
const CARD_R: f32 = 16.0;
const NOW_R: f32 = 18.0;
const EVENT: f32 = 40.0;
const TODO_ROW: f32 = 28.0;
const LIST_W: f32 = 460.0;
const LIST_PAD: f32 = 14.0;
const LIST_HEAD: f32 = 34.0;
const NOTE_ROW: f32 = 60.0;
const NOTE_GAP: f32 = 6.0;
const NOTE_STEP: f32 = NOTE_ROW + NOTE_GAP;
const NOTE_MOST: usize = 5;
const TODO_FULL_ROW: f32 = 40.0;
const TODO_FULL_MOST: usize = 6;
const TODO_FIELD_H: f32 = 40.0;
const WARM: usize = 0;
const MINT: usize = 2;
const COOL: usize = 3;
const VIOLET: usize = 4;
const PINK: usize = 5;

/// Whether the default bento board can be shown: every default section on, and enough room for four columns.
pub(crate) fn bento(st: &State, ctx: Ctx) -> bool {
    let h = &st.cfg.home;
    h.media && h.timer && h.calendar && h.todo && (h.stash || h.notifications) && ctx.w >= 780.0 && ctx.fit(H, 24.0) >= 560.0
}

fn soft(c: &Palette, col: smooth_core::color::Color, k: f32) -> smooth_core::color::Color {
    col.alpha(if c.dark { k } else { k * 0.78 })
}

fn slot(grid: Rect, col: usize, row: usize, col_span: usize, row_span: usize) -> Rect {
    let cw = (grid.w - 3.0 * GAP) / 4.0;
    let rh = (grid.h - 2.0 * GAP) / 3.0;
    rect(grid.x + col as f32 * (cw + GAP), grid.y + row as f32 * (rh + GAP), col_span as f32 * cw + (col_span as f32 - 1.0) * GAP, row_span as f32 * rh + (row_span as f32 - 1.0) * GAP)
}

/// The tab a tab is supposed to return to when lyrics close.
fn hub_home_tab(st: &State) -> Tab {
    if st.cfg.home.stash {
        Tab::Stash
    } else {
        Tab::Notes
    }
}

fn hub_notes(st: &State) -> bool {
    match st.tab {
        Tab::Notes if st.cfg.home.notifications => true,
        _ => !st.cfg.home.stash,
    }
}

fn has_lyrics(st: &State) -> bool {
    st.cfg.pill.lyrics && st.track.is_some()
}

fn player_target(st: &State, source: &str) -> Option<Act> {
    if source.is_empty() {
        return None;
    }
    let windows = st.wins.iter().filter_map(|w| Some((st.owner.get(&w.hwnd)?.as_str(), w.aumid.as_str(), w.exe.as_str())));
    if let Some(id) = smooth_core::tasks::media_owner(source, windows) {
        return Some(Act::App(id.to_owned()));
    }
    let apps: Vec<(&str, &str)> = st.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
    let idx = smooth_core::tasks::media_app(source, &apps)?;
    Some(Act::Launch(st.apps[idx].id.clone()))
}

/// The size of the Home panel in units of the interface.
pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    if bento(st, ctx) {
        (W.min(ctx.w - 32.0), ctx.fit(H, 24.0).min(H))
    } else {
        classic::size(st, ctx)
    }
}

/// The panel's content.
pub fn draw(ui: &mut Ui) {
    if bento(ui.st, ui.ctx) {
        draw_bento(ui);
    } else {
        classic::draw(ui);
    }
}

/// The scrolled part. On the bento Home it is the to-do list, even while lyrics show inline in the music tile; the
/// standalone player and the classic panel keep their own bodies.
pub fn body(ui: &mut Ui, player: bool) {
    if player || !bento(ui.st, ui.ctx) {
        classic::body(ui);
    } else {
        todo_body(ui);
    }
}

pub fn player_size(st: &State) -> (f32, f32) {
    classic::player_size(st)
}

pub fn draw_player(ui: &mut Ui) {
    classic::draw_player(ui);
}

/// Where a row of the list of the day is.
pub fn day_row(w: f32, i: usize) -> Rect {
    crest_row(w, i)
}

fn crest_row(w: f32, i: usize) -> Rect {
    rect(0.0, i as f32 * EVENT, w, EVENT)
}

/// The list of the day, drawn into the scrolled layer of the calendar tile.
pub fn day(ui: &mut Ui) {
    if bento(ui.st, ui.ctx) {
        bento_agenda(ui);
    } else {
        classic::day(ui);
    }
}

pub fn crowded_out(st: &State, ctx: Ctx) -> bool {
    !bento(st, ctx) && classic::crowded_out(st, ctx)
}

pub fn ago(st: &State, utc: i64) -> String {
    classic::ago(st, utc)
}

pub fn player_name(st: &State, source: &str) -> String {
    classic::player_name(st, source)
}

pub(super) fn transport_keys(
    ui: &mut Ui,
    keys: Rect,
    playing: bool,
    prev: Option<smooth_platform::media::Cmd>,
    toggle: Option<smooth_platform::media::Cmd>,
    next: Option<smooth_platform::media::Cmd>,
) {
    classic::transport_keys(ui, keys, playing, prev, toggle, next);
}

// ==========================================================================
// The board
// ==========================================================================
fn draw_bento(ui: &mut Ui) {
    let area = ui.p.area();
    let mut a = rect(area.x + PAD_X, area.y + PAD_Y, area.w - 2.0 * PAD_X, area.h - 2.0 * PAD_Y);
    let head = a.cut_top(HEAD_H);
    a.cut_top(GAP);
    let nav = a.cut_bottom(NAV_H);
    a.cut_bottom(NAV_GAP);
    let grid = a;

    draw_head(ui, head);

    // With a song, now / focus / weather sit on top and the hub takes rows 2–3 at the left. With nothing playing the
    // player tile is hidden and the hub grows into the whole left half for stash and notifications.
    if ui.st.track.is_some() {
        draw_now(ui, slot(grid, 0, 0, 2, 1));
        draw_hub(ui, slot(grid, 0, 1, 2, 2));
    } else {
        draw_hub(ui, slot(grid, 0, 0, 2, 3));
    }
    draw_focus(ui, slot(grid, 2, 0, 1, 1));
    draw_weather_tile(ui, slot(grid, 3, 0, 1, 1));
    draw_day(ui, slot(grid, 2, 1, 2, 1));
    draw_todo(ui, slot(grid, 2, 2, 2, 1));

    ui.nav_tabs(nav, &What::Home);
}

fn draw_head(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    // The header is a card like the tiles under it, with a quiet accent wash so the words stay easy to read.
    ui.card(r);
    let a = r.inset(18.0, 10.0);

    let hello = greeting(st);
    let mut date = st.date_pattern(st.today()).unwrap_or_else(|| capital(&st.long_date(st.today())));
    if let Some(w) = st.weather.as_ref() {
        date = format!("{date} · {} {}", sky_name(w.sky), degrees(st, w.temp));
    }
    let left_w = (ui.p.measure(&hello, 24.0, 600).max(ui.p.measure(&date, 12.0, 400)) + 2.0).clamp(120.0, (a.w * 0.38).max(120.0));
    ui.text(&hello, rect(a.x, a.y + 1.0, left_w, 28.0), 24.0, 600, c.text);
    ui.text(&date, rect(a.x, a.y + 30.0, left_w, 16.0), 12.0, 400, c.dim);

    let clock = st.clock(minutes(st.now));
    let cw = ui.p.measure(&clock, 31.0, 600);
    let avatar = 34.0_f32;
    let gap = 10.0;
    let cx = a.right() - (cw + gap + avatar);
    ui.right(&clock, rect(cx, a.cy() - 18.0, cw, 36.0), 31.0, 600, c.text);
    let av = rect(cx + cw + gap, a.cy() - avatar / 2.0, avatar, avatar);
    let name = if st.cfg.general.name.trim().is_empty() { st.user.trim() } else { st.cfg.general.name.trim() };
    let initial: String = name.chars().next().map(|ch| ch.to_uppercase().collect()).unwrap_or_else(|| "?".into());
    match st.user_picture.as_deref().and_then(|p| st.icon(p)) {
        Some(photo) => ui.p.image(&photo, av, avatar / 2.0, 1.0),
        None => {
            ui.p.circle(av.cx(), av.cy(), avatar / 2.0, soft(&c, c.accent, 0.18));
            ui.center(&initial, av, 14.0, 600, c.text);
        }
    }

    let region = rect(a.x + left_w + 14.0, a.y, (cx - 14.0 - (a.x + left_w + 14.0)).max(0.0), a.h);
    draw_status_capsule(ui, region, a.cx());
}

// --------------------------------------------------------------------------
// Live status capsule: permissions in use + agent work states (from real state)
// --------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq)]
enum PhaseGroup {
    Waiting,
    Working,
    Done,
    Failed,
}

fn phase_group(p: Phase) -> PhaseGroup {
    match p {
        Phase::Question | Phase::Approval => PhaseGroup::Waiting,
        Phase::Working => PhaseGroup::Working,
        Phase::Failed => PhaseGroup::Failed,
        Phase::Done | Phase::Idle => PhaseGroup::Done,
    }
}

fn phase_group_order(g: PhaseGroup) -> u8 {
    match g {
        PhaseGroup::Waiting => 0,
        PhaseGroup::Working => 1,
        PhaseGroup::Failed => 2,
        PhaseGroup::Done => 3,
    }
}

fn phase_tone(c: &Palette, g: PhaseGroup) -> smooth_core::color::Color {
    match g {
        PhaseGroup::Waiting => c.near(WARM),
        PhaseGroup::Working => c.near(COOL),
        PhaseGroup::Done => c.near(MINT),
        PhaseGroup::Failed => c.bad,
    }
}

fn phase_text(g: PhaseGroup) -> &'static str {
    match g {
        PhaseGroup::Waiting => tr("Waiting"),
        PhaseGroup::Working => tr("At work"),
        PhaseGroup::Done => tr("Finished"),
        PhaseGroup::Failed => tr("Failed"),
    }
}

fn maker_short(m: Maker) -> &'static str {
    match m {
        Maker::T3 => "T3",
        Maker::Copilot => "Copilot",
        Maker::OpenCode => "OpenCode",
    }
}

fn names_summary(v: &[String]) -> String {
    let list: Vec<&str> = v.iter().take(2).map(|s| s.rsplit(['\\', '/']).next().unwrap_or(s)).collect();
    if v.len() > 2 {
        format!("{} +{}", list.join(", "), v.len() - 2)
    } else {
        list.join(", ")
    }
}

fn draw_status_capsule(ui: &mut Ui, area: Rect, center_x: f32) {
    let (st, c) = (ui.st, ui.c);
    if area.w < 96.0 {
        return;
    }
    let mint = c.near(MINT);
    // Active permissions, in the order microphone, camera, screen: glyph, tone and what a hover says.
    let mut perms: Vec<(char, smooth_core::color::Color, String)> = Vec::new();
    if !st.in_use.microphone.is_empty() {
        let names = names_summary(&st.in_use.microphone);
        perms.push((g::MIC, c.near(PINK), format!("{}: {names}", tr("Microphone in use"))));
    }
    if !st.in_use.camera.is_empty() {
        let names = names_summary(&st.in_use.camera);
        perms.push((g::CAMERA, c.near(WARM), format!("{}: {names}", tr("Camera in use"))));
    }
    if st.sharing {
        perms.push((g::SCREEN, c.near(COOL), format!("{} · {}", tr("Screen sharing"), tr("Quiet while the screen is shared"))));
    }
    // One chip per maker: a maker with several sessions shows only its most pressing state, never repeats its name.
    let mut groups: Vec<(Maker, PhaseGroup, usize)> = Vec::new();
    for a in st.agents.iter().flatten().filter(|a| a.phase != Phase::Idle) {
        let grp = phase_group(a.phase);
        if let Some(g) = groups.iter_mut().find(|g| g.0 == a.by) {
            g.2 += 1;
            if phase_group_order(grp) < phase_group_order(g.1) {
                g.1 = grp;
            }
        } else {
            groups.push((a.by, grp, 1));
        }
    }
    groups.sort_by_key(|g| phase_group_order(g.1));
    let active_total: usize = groups.iter().map(|g| g.2).sum();

    struct Chip {
        tone: smooth_core::color::Color,
        maker: &'static str,
        name: &'static str,
        state: String,
    }

    let (pad_l, pad_r, dot, gap, icon_w, icon_gap, agent_gap) = (9.0, 9.0, 7.0, 7.0, 22.0_f32, 4.0_f32, 8.0_f32);
    // The chevron at the end says the capsule opens something: the whole pill is one target, never a jump to one app.
    let (chev_w, chev_gap) = (10.0_f32, 5.0_f32);
    let quiet = perms.is_empty() && groups.is_empty();
    let mut content = 0.0_f32;
    let mut sections = 0;
    if !perms.is_empty() {
        content += perms.len() as f32 * icon_w + (perms.len() - 1) as f32 * icon_gap;
        sections += 1;
    } else if quiet {
        content += icon_w + 5.0 + ui.p.measure(tr("Quiet"), 11.5, 600);
        sections += 1;
    }
    let inner_max = (area.w - pad_l - pad_r - dot - gap - chev_gap - chev_w).max(0.0);
    let sep = if sections > 0 { 15.0 } else { 0.0 };
    let mut chosen: Vec<Chip> = Vec::new();
    for (by, grp, _) in &groups {
        if chosen.len() == 2 {
            break;
        }
        let name = maker_short(*by);
        let state = phase_text(*grp).to_string();
        let w = 20.0 + 4.0 + ui.p.measure(name, 11.5, 600) + 4.0 + ui.p.measure(&state, 10.5, 600);
        let add = sep + if chosen.is_empty() { w } else { agent_gap + w };
        if content + add > inner_max {
            break;
        }
        chosen.push(Chip { tone: phase_tone(&c, *grp), maker: by.name(), name, state });
        content += add;
        if chosen.len() == 1 {
            sections += 1;
        }
    }
    let hidden: usize = active_total.saturating_sub(chosen.len());
    // Says what the number counts instead of a bare "+11": the sessions the named chips leave out.
    let more_text = if hidden > 0 { tr("+{} more").replace("{}", &hidden.to_string()) } else { String::new() };
    let more_w = if hidden > 0 { ui.p.measure(&more_text, 10.5, 600) + 14.0 } else { 0.0 };
    let show_more = !chosen.is_empty() && hidden > 0 && content + agent_gap + more_w <= inner_max;
    if show_more {
        content += agent_gap + more_w;
    }
    let total = (pad_l + dot + gap + content + chev_gap + chev_w + pad_r).min(area.w);
    // Centred on the panel's header, but never allowed to run into the greeting or the clock.
    let r = rect((center_x - total / 2.0).clamp(area.x, (area.right() - total).max(area.x)), area.cy() - 18.0, total, 36.0);
    ui.plate(r, 18.0, c.well);
    ui.p.stroke(r, 18.0, 1.0, c.edge.unwrap_or(c.line));

    let cy = r.cy();
    let mut x = r.x + pad_l;
    // Live dot with a quiet halo.
    ui.p.circle(x + 3.5, cy, 5.5, soft(&c, mint, 0.18));
    ui.p.circle(x + 3.5, cy, 3.2, mint);
    x += dot + gap;

    if !perms.is_empty() {
        for (i, (glyph, tone, _)) in perms.iter().enumerate() {
            let pr = rect(x, cy - 11.0, icon_w, icon_w);
            ui.p.fill(pr, 7.0, soft(&c, *tone, 0.18));
            ui.p.icon(*glyph, pr, 13.0, *tone);
            x += icon_w + if i + 1 < perms.len() { icon_gap } else { 0.0 };
        }
    } else if quiet {
        draw_art(ui.p, rect(x, cy - 10.0, 20.0, 20.0), Art::Lock, c.dim, c.faint);
        x += icon_w + 5.0;
        let qw = ui.p.measure(tr("Quiet"), 11.5, 600);
        ui.text(tr("Quiet"), rect(x, cy - 8.0, qw + 2.0, 16.0), 11.5, 600, c.dim);
        x += qw;
    }
    if !chosen.is_empty() {
        x += if sections > 1 || !perms.is_empty() || quiet { 7.0 } else { 0.0 };
        if !perms.is_empty() || quiet {
            ui.p.line(x, cy - 8.0, x, cy + 8.0, 1.0, c.line);
            x += 8.0;
        }
        for (i, chip) in chosen.iter().enumerate() {
            if i > 0 {
                x += agent_gap;
            }
            let mark = rect(x, cy - 10.0, 20.0, 20.0);
            ui.p.fill(mark, 6.0, soft(&c, chip.tone, 0.18));
            marks::draw(ui.p, chip.maker, rect(mark.cx() - 7.0, mark.cy() - 7.0, 14.0, 14.0), chip.tone);
            x += 20.0 + 4.0;
            let nw = ui.p.measure(chip.name, 11.5, 600);
            ui.text(chip.name, rect(x, cy - 8.0, nw + 2.0, 16.0), 11.5, 600, c.text);
            x += nw + 4.0;
            let sw = ui.p.measure(&chip.state, 10.5, 600);
            ui.text(&chip.state, rect(x, cy - 8.0, sw + 2.0, 16.0), 10.5, 600, chip.tone);
            x += sw;
        }
        if show_more {
            x += agent_gap;
            let mr = rect(x, cy - 10.0, more_w, 20.0);
            ui.p.fill(mr, 6.0, soft(&c, c.near(VIOLET), 0.18));
            ui.center(&more_text, mr, 10.5, 600, c.near(VIOLET));
            x += more_w;
        }
    }
    ui.p.icon(g::DOWN, rect(x + chev_gap, cy - 5.0, chev_w, 10.0), 10.0, c.faint);

    // One target for the whole capsule: it opens the live status panel with every permission and every session.
    let mut parts: Vec<String> = perms.iter().map(|(_, _, tip)| tip.clone()).collect();
    if quiet {
        parts.push(tr("Quiet").into());
    }
    for chip in &chosen {
        parts.push(format!("{} {}", chip.name, chip.state));
    }
    if hidden > 0 {
        parts.push(tr("+{} more").replace("{}", &hidden.to_string()));
    }
    let summary = parts.join(" · ");
    let label = format!("{}: {summary}", tr("Live status"));
    let s = ui.spot(r, &label, 18.0, Act::Open(What::Agents));
    s.tip = Some(format!("{summary} · {}", tr("See live status")));
}

// --------------------------------------------------------------------------
// Live status in full: permissions in use and every agent, opened from the capsule
// --------------------------------------------------------------------------
const AGENT_ROW: f32 = 62.0;
const PERM_ROW: f32 = 54.0;
const STATUS_HEAD: f32 = 30.0;
const STATUS_EMPTY: f32 = 34.0;
const STATUS_BODY_MAX: f32 = 384.0;

enum StatusRow {
    /// A section name on the left and what the section adds up to on the right.
    Head(&'static str, String),
    Perm {
        glyph: char,
        tone: usize,
        title: String,
        detail: String,
        badge: String,
    },
    Agent {
        id: String,
        by: Maker,
        title: String,
        project: String,
        phase: Phase,
    },
    Empty(&'static str),
}

impl StatusRow {
    fn height(&self) -> f32 {
        match self {
            StatusRow::Head(..) => STATUS_HEAD,
            StatusRow::Perm { .. } => PERM_ROW,
            StatusRow::Agent { .. } => AGENT_ROW,
            StatusRow::Empty(_) => STATUS_EMPTY,
        }
    }
}

/// What the live status panel lists, in order: permissions first, then every agent from the one that waits to the
/// one that is done. The capsule shows at most two makers and counts the rest; this is the list behind that count.
fn status_rows(st: &State) -> Vec<StatusRow> {
    let mut rows = Vec::new();

    let mut perms: Vec<StatusRow> = Vec::new();
    if !st.in_use.microphone.is_empty() {
        perms.push(StatusRow::Perm { glyph: g::MIC, tone: PINK, title: tr("Microphone in use").into(), detail: names_summary(&st.in_use.microphone), badge: tr("In use now").into() });
    }
    if !st.in_use.camera.is_empty() {
        perms.push(StatusRow::Perm { glyph: g::CAMERA, tone: WARM, title: tr("Camera in use").into(), detail: names_summary(&st.in_use.camera), badge: tr("In use now").into() });
    }
    if st.sharing {
        perms.push(StatusRow::Perm { glyph: g::SCREEN, tone: COOL, title: tr("Screen sharing").into(), detail: tr("Quiet while the screen is shared").into(), badge: tr("In use now").into() });
    }
    let note = if perms.is_empty() { String::new() } else { tr("{} in use").replace("{}", &perms.len().to_string()) };
    rows.push(StatusRow::Head("Permissions", note));
    if perms.is_empty() {
        rows.push(StatusRow::Empty(tr("No permissions in use")));
    } else {
        rows.extend(perms);
    }

    let mut agents: Vec<&Agent> = st.agents.iter().flatten().filter(|a| a.phase != Phase::Idle).collect();
    agents.sort_by_key(|a| (phase_group_order(phase_group(a.phase)), a.by as u8));
    let mut counts = Vec::new();
    for g in [PhaseGroup::Waiting, PhaseGroup::Working, PhaseGroup::Failed, PhaseGroup::Done] {
        let n = agents.iter().filter(|a| phase_group(a.phase) == g).count();
        if n > 0 {
            counts.push(format!("{n} {}", phase_text(g)));
        }
    }
    rows.push(StatusRow::Head("Agents", counts.join(" · ")));
    if agents.is_empty() {
        rows.push(StatusRow::Empty(tr("No agents are running")));
    } else {
        rows.extend(agents.into_iter().map(|a| StatusRow::Agent { id: a.id.clone(), by: a.by, title: a.title.clone(), project: a.project.clone(), phase: a.phase }));
    }

    rows
}

fn status_height(rows: &[StatusRow]) -> f32 {
    rows.iter().map(StatusRow::height).sum()
}

pub fn agents_size(st: &State, ctx: Ctx) -> (f32, f32) {
    let rows = status_rows(st);
    let body = status_height(&rows).clamp(STATUS_HEAD, STATUS_BODY_MAX);
    let h = 2.0 * LIST_PAD + LIST_HEAD + 8.0 + body;
    (LIST_W.min(ctx.w - 24.0), ctx.fit(h, 24.0))
}

pub fn agents_draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(LIST_PAD, LIST_PAD);
    let head = a.cut_top(LIST_HEAD);
    let mint = c.near(MINT);
    ui.p.circle(head.x + 9.0, head.cy(), 9.0, soft(&c, mint, 0.18));
    ui.p.circle(head.x + 9.0, head.cy(), 3.6, mint);
    ui.text(tr("Live status"), rect(head.x + 24.0, head.y, 260.0, head.h), 16.0, 600, c.text);
    ui.icon_button(rect(head.right() - 26.0, head.cy() - 13.0, 26.0, 26.0), g::CLOSE, tr("Close"), Act::Close);
    a.cut_top(8.0);
    let rows = status_rows(st);
    ui.out.body = Some((a, status_height(&rows)));
}

pub fn agents_body(ui: &mut Ui) {
    let (st, c, w) = (ui.st, ui.c, ui.p.area().w);
    let rows = status_rows(st);
    let mut y = 0.0;
    for row in &rows {
        let h = row.height();
        let r = rect(0.0, y, w, h);
        match row {
            StatusRow::Head(title, note) => {
                ui.text(tr(title), rect(r.x + 4.0, r.y, r.w * 0.4, r.h), 11.5, 600, c.dim);
                if !note.is_empty() {
                    ui.right(note, rect(r.x, r.y, r.w - 4.0, r.h), 10.5, 400, c.faint);
                }
            }
            StatusRow::Empty(text) => {
                ui.text(text, rect(r.x + 4.0, r.y, r.w - 8.0, r.h), 11.5, 400, c.faint);
            }
            StatusRow::Perm { glyph, tone, title, detail, badge } => {
                let tone = c.near(*tone);
                let p = rect(r.x, r.y + 2.0, r.w, r.h - 4.0);
                ui.plate(p, 12.0, c.well);
                let tile = rect(p.x + 10.0, p.cy() - 15.0, 30.0, 30.0);
                ui.p.fill(tile, 9.0, soft(&c, tone, 0.18));
                ui.p.icon(*glyph, tile, 16.0, tone);
                let bw = ui.p.measure(badge, 10.5, 600) + 12.0;
                let br = rect(p.right() - 10.0 - bw, p.cy() - 10.0, bw, 20.0);
                ui.p.fill(br, 6.0, soft(&c, tone, 0.18));
                ui.center(badge, br, 10.5, 600, tone);
                let tx = tile.right() + 10.0;
                let tw = (br.x - 6.0 - tx).max(0.0);
                ui.text(title, rect(tx, p.y + 7.0, tw, 17.0), 13.0, 600, c.text);
                if !detail.is_empty() {
                    ui.text(detail, rect(tx, p.y + 26.0, tw, 15.0), 11.0, 400, c.dim);
                }
                let label = if detail.is_empty() { title.clone() } else { pair(title, detail) };
                let s = ui.spot(r, &label, 12.0, Act::Open(What::Settings(Page::Privacy)));
                s.tip = Some(format!("{} · {}", tr("Privacy"), tr("Open settings")));
            }
            StatusRow::Agent { id, by, title, project, phase } => {
                let grp = phase_group(*phase);
                let tone = phase_tone(&c, grp);
                let p = rect(r.x, r.y + 2.0, r.w, r.h - 4.0);
                ui.plate(p, 12.0, c.well);
                let tile = rect(p.x + 9.0, p.cy() - 16.0, 32.0, 32.0);
                ui.p.fill(tile, 10.0, soft(&c, tone, 0.18));
                marks::draw(ui.p, by.name(), rect(tile.cx() - 10.0, tile.cy() - 10.0, 20.0, 20.0), tone);
                let badge = phase_text(grp);
                let bw = ui.p.measure(badge, 10.5, 600) + 12.0;
                let br = rect(p.right() - 10.0 - bw, p.y + 5.0, bw, 18.0);
                ui.p.fill(br, 6.0, soft(&c, tone, 0.18));
                ui.center(badge, br, 10.5, 600, tone);
                let tx = tile.right() + 10.0;
                let tw = (p.right() - 12.0 - tx).max(0.0);
                ui.text(by.name(), rect(tx, p.y + 6.0, tw, 14.0), 10.5, 600, c.dim);
                let title = if title.trim().is_empty() { by.name() } else { title.trim() };
                ui.text(title, rect(tx, p.y + 22.0, tw, 17.0), 13.0, 600, c.text);
                let detail = [super::bar::doing(*phase), project.trim()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ");
                if !detail.is_empty() {
                    ui.text(&detail, rect(tx, p.y + 40.0, tw, 14.0), 11.0, 400, c.dim);
                }
                let label = format!("{} {} · {}", by.name(), title, badge);
                let s = ui.spot(r, &label, 12.0, Act::Agent(id.clone()));
                s.tip = Some(tr("Open in {}").replace("{}", by.name()));
            }
        }
        y += h;
    }
}

// --------------------------------------------------------------------------
// Now playing: 2 × 1
// --------------------------------------------------------------------------
fn draw_now(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    // A quiet violet wash of Monet, colour in the album art and small accents; words stay on neutral contrast.
    ui.plate(r, NOW_R, c.card);
    let tint = c.accent;
    let a = r.inset(TILE_PAD, TILE_PAD);
    let Some(t) = &st.track else {
        let s = a.h.min(96.0).max(56.0);
        let cover = rect(a.x, a.cy() - s / 2.0, s, s);
        ui.plate(cover, 14.0, c.track);
        ui.p.icon(g::PLAY, cover.center(30.0, 30.0), 26.0, c.dim);
        let tx = cover.right() + 14.0;
        ui.text(tr("Nothing is playing"), rect(tx, a.cy() - 12.0, (a.right() - tx).max(0.0), 24.0), 16.0, 600, c.text);
        return;
    };
    let mut a = a;
    let progress = a.cut_bottom(24.0);
    let main = a;
    let art = main.h.clamp(56.0, 96.0);
    let cover = rect(main.x, main.cy() - art / 2.0, art, art);
    match &st.cover {
        Some(k) => ui.p.image(&k.1, cover, 13.0, 1.0),
        None => {
            ui.plate(cover, 13.0, c.track);
            ui.picture(&IconRef::App(t.app.clone()), cover.center(art * 0.46, art * 0.46));
        }
    }
    let open = player_target(st, &t.app).map(|act| match act {
        Act::App(id) => Act::Playing(id),
        other => other,
    });
    if let Some(act) = &open {
        let s = ui.spot(cover, tr("Open"), 13.0, act.clone());
        s.detail = t.title.clone();
        s.tip = Some(t.title.clone());
    }
    let info_x = cover.right() + 14.0;
    let mut info = rect(info_x, main.y, (main.right() - info_x).max(0.0), main.h);
    let mut head = info.cut_top(22.0);
    // Four small bars stand for the sound, tinted by the song.
    let mut bx = head.x;
    for h in [5.0_f32, 10.0, 6.5, 8.5] {
        ui.p.fill(rect(bx, head.cy() + 5.0 - h, 2.2, h), 1.1, tint);
        bx += 4.0;
    }
    if has_lyrics(st) {
        let on = st.tab == Tab::Lyrics;
        let br = rect(head.right() - 24.0, head.cy() - 12.0, 24.0, 24.0);
        if on {
            ui.p.fill(br, 12.0, soft(&c, tint, 0.22));
        }
        let s = ui.icon_button(br, g::TEXT, tr("Lyrics"), Act::Tab(if on { hub_home_tab(st) } else { Tab::Lyrics }));
        s.role = Role::Toggle(on);
        head.cut_right(26.0);
    }
    if t.sources > 1 {
        use smooth_platform::media::Cmd;
        let br = rect(head.right() - 24.0, head.cy() - 12.0, 24.0, 24.0);
        ui.icon_button(br, g::CAST, tr("Another player"), Act::Media(Cmd::Source(t.source.map_or(0, |i| (i + 1) % t.sources))));
        head.cut_right(26.0);
    }
    let _ = head;

    if has_lyrics(st) && st.tab == Tab::Lyrics {
        let lines = st.lyrics.as_deref();
        let current = st.line();
        match lines.filter(|l| !l.is_empty()) {
            Some(list) => {
                let now_i = current.unwrap_or(0).min(list.len() - 1);
                let start = now_i.saturating_sub(1).min(list.len().saturating_sub(3));
                let rows = list.len().saturating_sub(start).min(3);
                let block = rows as f32 * 19.0;
                let top = info.y + ((info.h - block) / 2.0).max(0.0);
                for (k, l) in list.iter().enumerate().skip(start).take(3) {
                    let y = top + (k - start) as f32 * 19.0;
                    let cur = k == now_i;
                    let text = if l.text.is_empty() { "♪" } else { l.text.as_str() };
                    ui.text(text, rect(info.x, y, info.w, 18.0), if cur { 13.5 } else { 12.5 }, if cur { 600 } else { 400 }, if cur { c.text } else { c.dim });
                }
            }
            None => ui.empty(info, g::TEXT, tr("No lyrics for this song"), tr("They come from lrclib.net")),
        }
    } else {
        let ctl = info.cut_bottom(34.0);
        ui.text(&t.title, rect(info.x, info.y + 2.0, info.w, 24.0), 19.5, 600, c.text);
        let artist = if t.artist.is_empty() { tr("Unknown artist") } else { &t.artist };
        ui.text(artist, rect(info.x, info.y + 25.0, info.w, 16.0), 11.5, 400, c.dim);
        if let Some(act) = open.clone() {
            let tw = ui.p.measure(&t.title, 19.5, 600).max(ui.p.measure(artist, 11.5, 400));
            let hit = rect(info.x - 2.0, info.y, (tw + 4.0).min(info.w + 2.0), 42.0);
            let s = ui.spot(hit, tr("Open"), 8.0, act);
            s.detail = t.title.clone();
        }
        use smooth_platform::media::Cmd;
        let keys = rect(ctl.x, ctl.y, 128.0_f32.min(ctl.w), ctl.h);
        transport_keys(ui, keys, t.playing, t.can_prev.then_some(Cmd::Prev), Some(Cmd::Toggle), t.can_next.then_some(Cmd::Next));
    }

    let now = t.now();
    if t.duration > 0.0 {
        let mut ends = [now, t.duration].map(|s| countdown(s as i64));
        let w = ui.p.measure(&ends[1], 11.0, 400) + 8.0;
        if st.rtl {
            ends.reverse();
        }
        let mut row = rect(progress.x, progress.y + 4.0, progress.w, 16.0);
        ui.text(&ends[0], row.cut_left(w), 11.0, 400, c.faint);
        ui.right(&ends[1], row.cut_right(w), 11.0, 400, c.faint);
        let bar = rect(row.x, row.cy() - 2.0, row.w, 4.0);
        let v = (now / t.duration).clamp(0.0, 1.0) as f32;
        ui.p.fill(bar, 2.0, c.track);
        ui.p.fill(ui.fixed(rect(bar.x, bar.y, (bar.w * v).max(4.0), 4.0), bar), 2.0, tint);
        if t.can_seek {
            ui.p.circle(bar.x + bar.w * v, bar.cy(), 5.0, c.text);
            let s = ui.spot(rect(progress.x, progress.y, progress.w, progress.h), tr("Position"), 0.0, Act::Slide(Slide::Seek));
            s.role = Role::Slider;
            s.glow = None;
            s.value = v;
        }
    }
}

// --------------------------------------------------------------------------
// Focus: 1 × 1
// --------------------------------------------------------------------------
fn draw_focus(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let mut a = r.inset(TILE_PAD, TILE_PAD);
    let mint = c.near(MINT);
    let cool = c.near(COOL);
    let head = a.cut_top(22.0);
    ui.p.icon(g::FOCUS, rect(head.x, head.cy() - 8.0, 16.0, 16.0), 15.5, mint);
    ui.text(tr("Focus"), rect(head.x + 21.0, head.y, 70.0, 22.0), 13.0, 600, c.text);
    let badge = format!("{} {}", st.cfg.home.focus_minutes, tr("min"));
    let bw = ui.p.measure(&badge, 10.5, 600) + 14.0;
    let br = rect(head.right() - bw, head.cy() - 10.0, bw, 20.0);
    ui.p.fill(br, 6.0, soft(&c, mint, 0.16));
    ui.center(&badge, br, 10.5, 600, c.text);
    a.cut_top(4.0);

    let ring_s = a.h.min(a.w * 0.40).clamp(58.0, 84.0);
    let ring = rect(a.x, a.cy() - ring_s / 2.0, ring_s, ring_s);
    let (time, full, tone, sub) = if let Some(t) = &st.timer {
        let (shown, full) = t.shown();
        let (tone, sub) = if t.focus {
            (mint, tr("Focus"))
        } else if t.counts_up() {
            (cool, tr("Stopwatch"))
        } else if t.total == break_seconds(st) {
            (cool, tr("Break"))
        } else {
            (cool, tr("Timer"))
        };
        (shown, full, tone, sub)
    } else {
        (format!("{}:00", st.cfg.home.focus_minutes), 0.0, mint, tr("Focus"))
    };
    let rad = (ring_s / 2.0 - 4.0).max(10.0);
    ui.p.ring(ring.cx(), ring.cy(), rad, 5.0, full, tone, c.track);
    let size = if ui.p.measure(&time, 17.0, 600) <= ring.w - 24.0 { 17.0 } else { 13.5 };
    ui.center(&time, rect(ring.x, ring.cy() - 12.0, ring.w, 20.0), size, 600, c.text);
    ui.center(sub, rect(ring.x, ring.cy() + 6.0, ring.w, 13.0), 9.5, 400, c.dim);

    let mut side = rect(ring.right() + 8.0, a.y, (a.right() - ring.right() - 8.0).max(0.0), a.h);
    let seg_h = 26.0_f32;
    let actions_h = 28.0_f32;
    let total_h = seg_h + 5.0 + actions_h;
    let top = side.y + ((side.h - total_h) / 2.0).max(0.0);
    side = rect(side.x, top, side.w, total_h);
    let seg = rect(side.x, side.y, side.w, seg_h);
    ui.plate(seg, 10.0, c.well);
    let half = ((seg.w - 4.0) / 2.0).max(0.0);
    let focus_btn = rect(seg.x + 2.0, seg.y + 2.0, half, seg.h - 4.0);
    let break_btn = rect(focus_btn.right(), seg.y + 2.0, half, seg.h - 4.0);
    let active_focus = st.timer.as_ref().is_some_and(|t| t.focus);
    let active_break = st.timer.as_ref().is_some_and(|t| !t.focus && !t.counts_up() && t.total == break_seconds(st));
    if active_focus {
        ui.p.fill(focus_btn, 8.0, c.accent);
    }
    if active_break {
        ui.p.fill(break_btn, 8.0, c.accent);
    }
    ui.center(tr("Focus"), focus_btn, 10.5, 600, if active_focus { c.on_accent } else { c.dim });
    ui.center(tr("Break"), break_btn, 10.5, 600, if active_break { c.on_accent } else { c.dim });
    let s = ui.spot(focus_btn, tr("Focus"), 8.0, Act::Focus);
    s.role = Role::Radio(active_focus);
    s.tip = Some(format!("{} · {} {}", tr("Focus"), st.cfg.home.focus_minutes, tr("min")));
    let s = ui.spot(break_btn, tr("Break"), 8.0, Act::Timer(break_seconds(st)));
    s.role = Role::Radio(active_break);
    s.tip = Some(format!("{} · {} {}", tr("Break"), break_seconds(st) / 60, tr("min")));

    let actions = rect(side.x, seg.bottom() + 5.0, side.w, actions_h);
    if let Some(t) = &st.timer {
        let paused = t.paused.is_some();
        let (glyph, label) = if paused { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
        let primary = rect(actions.x, actions.y, (actions.w - 31.0).max(0.0), actions.h);
        pill_button(ui, primary, glyph, label, Act::TimerPause);
        let end = rect(actions.right() - 28.0, actions.y, 28.0, actions.h);
        ui.icon_button(end, g::CLOSE, tr("End"), Act::TimerStop);
    } else {
        pill_button(ui, actions, g::PLAY, tr("Start"), Act::Focus);
    }
}

fn break_seconds(st: &State) -> i64 {
    if st.cfg.home.break_minutes > 0 {
        st.cfg.home.break_minutes * 60
    } else {
        300
    }
}

fn pill_button(ui: &mut Ui, r: Rect, glyph: char, label: &str, act: Act) {
    let c = ui.c;
    let lw = ui.p.measure(label, 11.0, 600);
    let (iw, gap) = (10.0_f32, 3.0_f32);
    let total = iw + gap + lw;
    let x = r.cx() - total / 2.0;
    ui.p.fill(r, r.h / 2.0, c.accent);
    ui.p.icon(glyph, rect(x, r.cy() - 6.0, 12.0, 12.0), 10.0, c.on_accent);
    ui.text(label, rect(x + iw + gap, r.y, lw + 2.0, r.h), 11.0, 600, c.on_accent);
    let s = ui.spot(r, label, r.h / 2.0, act);
    s.tip = Some(label.into());
}

// --------------------------------------------------------------------------
// Weather: 1 × 1, with the two-tone Fluent weather icon for the actual sky
// --------------------------------------------------------------------------
fn draw_weather_tile(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.plate(r, CARD_R, c.card);
    let mut a = r.inset(TILE_PAD, TILE_PAD);
    let w = st.weather.as_ref();
    let sky = w.map_or(Sky::Clear, |w| w.sky);
    let day = w.map_or(true, |w| w.day);
    let tone = weather_tone(&c, sky, day);
    let mut top = a.cut_top(44.0);
    let icon = rect(top.right() - 44.0, top.y, 44.0, 44.0);
    ui.p.fill(icon, 13.0, soft(&c, tone, 0.18));
    draw_weather(ui.p, rect(icon.cx() - 17.0, icon.cy() - 17.0, 34.0, 34.0), sky, day, &c);
    let town = st.cfg.weather.town.as_ref().map_or(tr("Weather"), |t| t.name.as_str());
    let town_w = (top.w - 50.0).max(0.0);
    ui.text(town, rect(top.x, top.y + 2.0, town_w, 20.0), 13.0, 600, c.text);
    top.cut_right(50.0);
    let mut b = a;
    let feels = b.cut_bottom(15.0);
    b.cut_bottom(2.0);
    let desc = b.cut_bottom(17.0);
    b.cut_bottom(2.0);
    if let Some(w) = w {
        let temp = degrees(st, w.temp);
        ui.text(&temp, rect(b.x, b.bottom() - 40.0, b.w, 40.0), 38.0, 600, c.text);
        ui.text(sky_name(w.sky), desc, 12.0, 600, c.text);
        ui.text(&format!("{} {}", tr("Feels like"), degrees(st, w.feels)), feels, 11.0, 400, c.dim);
    } else {
        ui.text("--", rect(b.x, b.bottom() - 40.0, b.w, 40.0), 38.0, 600, c.dim);
        ui.text(tr("No weather yet"), desc, 11.5, 600, c.dim);
    }
    let s = ui.spot(r, tr("Weather"), CARD_R, Act::Open(What::Weather));
    s.tip = Some(tr("Weather").into());
}

// --------------------------------------------------------------------------
// Day: 2 × 1 — week strip on the left, scrolled agenda on the right
// --------------------------------------------------------------------------
fn draw_day(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let cool = c.near(COOL);
    ui.card(r);
    let mut a = r.inset(TILE_PAD, TILE_PAD);
    let head = a.cut_top(24.0);
    draw_art(ui.p, rect(head.x, head.cy() - 8.0, 16.0, 16.0), Art::Calendar, cool, cool.mix(c.text, 0.45));
    let title = st.date_pattern(st.day).unwrap_or_else(|| capital(&st.long_date(st.day)));
    let right_reserve = 92.0_f32.min(head.w * 0.42);
    let title_r = rect(head.x + 22.0, head.y, (head.w - 22.0 - right_reserve).max(0.0), head.h);
    ui.text(&title, title_r, 13.0, 600, c.text);
    let ts = ui.spot(title_r, &title, 8.0, Act::Open(What::Calendar));
    ts.tip = Some(tr("Calendar").into());

    let next = rect(head.right() - 24.0, head.cy() - 12.0, 24.0, 24.0);
    ui.icon_button(next, g::RIGHT, tr("Later"), Act::Day(st.leaf(1, false)));
    let today_txt = tr("Today");
    let tw = ui.p.measure(&today_txt, 11.0, 600) + 14.0;
    let today = rect(next.x - 2.0 - tw, head.cy() - 12.0, tw, 24.0);
    if st.day != st.today() {
        ui.plate(today, 7.0, c.well);
        ui.center(&today_txt, today, 11.0, 600, c.dim);
        let s = ui.spot(today, &today_txt, 7.0, Act::Day(st.today()));
        s.tip = Some(today_txt.to_string());
    } else {
        ui.center(&today_txt, today, 11.0, 600, c.faint);
    }
    let prev = rect(today.x - 2.0 - 24.0, head.cy() - 12.0, 24.0, 24.0);
    ui.icon_button(prev, g::LEFT, tr("Earlier"), Act::Day(st.leaf(-1, false)));
    a.cut_top(4.0);

    let left_w = (a.w * 0.43).clamp(140.0, 204.0);
    let left = rect(a.x, a.y, left_w - 8.0, a.h);
    let right = rect(left.right() + 8.0, a.y, (a.right() - left.right() - 8.0).max(0.0), a.h);

    let start = st.day.week_start(st.first_day());
    let cell_w = left.w / 7.0;
    let strip_h = 50.0_f32;
    let top = left.cy() - strip_h / 2.0;
    let diam = (cell_w - 2.0).clamp(20.0, 26.0);
    let num_size = if cell_w < 24.0 { 12.0 } else { 13.0 };
    for i in 0..7 {
        let d = start.add(i as i64);
        let cx = left.x + (i as f32 + 0.5) * cell_w;
        let wd = weekday_short(d.weekday());
        ui.center(wd.trim_end_matches('.'), rect(cx - cell_w / 2.0, top, cell_w, 13.0), if cell_w < 24.0 { 8.5 } else { 9.5 }, 500, c.faint);
        let on = d == st.day;
        let is_today = d == st.today();
        let circ = rect(cx - diam / 2.0, top + 16.0 + (26.0 - diam) / 2.0, diam, diam);
        if on {
            ui.p.fill(circ, diam / 2.0, c.accent);
        } else if is_today {
            ui.p.stroke(circ, diam / 2.0, 1.4, c.accent);
        }
        let col = if on {
            c.on_accent
        } else if is_today {
            c.accent
        } else {
            c.text
        };
        ui.center(&st.day_number(d), circ, num_size, 600, col);
        if st.count(d, 1) > 0 {
            ui.p.circle(cx, top + 47.0, 1.8, if on { c.accent } else { c.near(WARM) });
        }
        let hit = rect(left.x + i as f32 * cell_w, top - 2.0, cell_w, strip_h + 4.0);
        let label = st.date_pattern(d).unwrap_or_else(|| st.long_date(d));
        let s = ui.spot(hit, &label, 10.0, Act::Day(d));
        s.role = Role::Radio(on);
    }

    let n = st.agenda(st.day).len();
    if n == 0 {
        ui.empty(right, g::CALENDAR, tr("Nothing planned"), "");
    } else {
        let visible = n.min(2) as f32 * EVENT;
        let list = rect(right.x, right.cy() - visible / 2.0, right.w, visible);
        ui.out.day = Some((list, n as f32 * EVENT));
    }
}

fn bento_agenda(ui: &mut Ui) {
    let (st, c, w) = (ui.st, ui.c, ui.p.area().w);
    let list = st.agenda(st.day);
    let times: Vec<(bool, String)> = list
        .iter()
        .map(|(start, end, _, _, own, _)| match part(*start, *end, st.day) {
            Part::Whole => (true, tr("All day").into()),
            Part::From(0) if own.is_some() => (true, tr("All day").into()),
            Part::From(m) => (false, st.clock(m)),
            Part::Until(m) => (false, format!("– {}", st.clock(m))),
        })
        .collect();
    let wide = times.iter().map(|t| ui.p.measure(&t.1, 11.0, 600) + 8.0).fold(54.0, f32::max);
    let tones = [c.near(COOL), c.near(MINT), c.near(VIOLET), c.near(PINK), c.near(WARM)];
    for (i, ((_, end, title, place, own, link), (all_day, when))) in list.iter().zip(&times).enumerate() {
        let mut r = day_row(w, i).inset(0.0, 2.0);
        ui.plate(r, 12.0, c.well);
        let past = st.day < st.today() || !all_day && *end < st.now;
        let tone = if past { c.faint } else { tones[i % tones.len()] };
        ui.p.fill(rect(r.x, r.y + 8.0, 3.0, r.h - 16.0), 1.5, tone);
        r.cut_left(11.0);
        ui.text(when, r.cut_left(wide), 11.0, 600, c.dim);
        if let Some(k) = own {
            ui.icon_button(r.cut_right(26.0).center(24.0, 24.0), g::CLOSE, tr("Delete"), Act::EventDelete(*k));
        }
        if let Some(link) = link.as_ref().filter(|_| !past) {
            let bw = ui.p.measure(tr("Join"), 11.0, 600) + 20.0;
            let br = r.cut_right(bw + 4.0).center(bw, 24.0);
            ui.button(br, None, tr("Join"), Kind::Primary, Act::Join(link.clone())).detail = title.clone();
            r.cut_right(4.0);
        }
        ui.text(title, rect(r.x, r.y + 2.0, r.w, 17.0), 12.5, 600, if past { c.dim } else { c.text });
        if !place.is_empty() {
            ui.text(place, rect(r.x, r.y + 18.0, r.w, 14.0), 10.5, 400, c.dim);
        }
    }
}

// --------------------------------------------------------------------------
// Hub: stash + notifications in one 2 × 2 tabbed tile
// --------------------------------------------------------------------------
fn draw_hub(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let mut a = r.inset(TILE_PAD, TILE_PAD);
    let has_stash = st.cfg.home.stash;
    let has_notes = st.cfg.home.notifications;
    let show_notes = hub_notes(st);
    let mut head = a.cut_top(28.0);
    let tabs = draw_hub_tabs(ui, head, has_stash, has_notes, show_notes);
    if show_notes {
        let label = tr("Clear everything");
        let bw = ui.p.measure(label, 11.0, 600) + 16.0;
        if tabs.right() + 6.0 + bw <= head.right() {
            let br = rect(head.right() - bw, head.cy() - 12.0, bw, 24.0);
            if !st.notes.is_empty() {
                ui.plate(br, 8.0, c.well);
                ui.center(label, br, 11.0, 600, c.dim);
                let s = ui.spot(br, label, 8.0, Act::NotesClear);
                s.tip = Some(label.into());
            } else {
                ui.center(label, br, 11.0, 600, c.faint);
            }
        }
    }
    head.cut_right(0.0);
    a.cut_top(6.0);
    if show_notes {
        draw_hub_notes(ui, a);
    } else {
        draw_hub_stash(ui, a);
    }
}

/// Returns the rect of the tab bar.
fn draw_hub_tabs(ui: &mut Ui, head: Rect, has_stash: bool, has_notes: bool, show_notes: bool) -> Rect {
    let (st, c) = (ui.st, ui.c);
    struct Spec {
        tab: Tab,
        label: &'static str,
        art: Art,
        tone: smooth_core::color::Color,
        count: usize,
        w: f32,
    }
    let mut specs: Vec<Spec> = Vec::new();
    let font = 11.5_f32;
    let (pad_l, pad_r, icon_w, inner_gap) = (6.0_f32, 7.0_f32, 14.0_f32, 4.0_f32);
    if has_stash {
        let label = tr("Stash");
        let count = st.stash.items.len();
        let pill = (ui.p.measure(&count.to_string(), 9.5, 600) + 8.0).max(17.0);
        specs.push(Spec { tab: Tab::Stash, label, art: Art::Clipboard, tone: c.near(PINK), count, w: pad_l + icon_w + inner_gap + ui.p.measure(label, font, 600) + inner_gap + pill + pad_r });
    }
    if has_notes {
        let label = tr("Notifications");
        let count = st.notes.len();
        let pill = (ui.p.measure(&count.to_string(), 9.5, 600) + 8.0).max(17.0);
        specs.push(Spec { tab: Tab::Notes, label, art: Art::Bell, tone: c.near(VIOLET), count, w: pad_l + icon_w + inner_gap + ui.p.measure(label, font, 600) + inner_gap + pill + pad_r });
    }
    let gap = if specs.len() > 1 { 2.0 } else { 0.0 };
    let total = 6.0 + specs.iter().map(|s| s.w).sum::<f32>() + gap * (specs.len().saturating_sub(1)) as f32;
    let bar = rect(head.x, head.cy() - 14.0, total, 28.0);
    ui.plate(bar, 12.0, c.well);
    let mut x = bar.x + 3.0;
    for spec in &specs {
        let tab = rect(x, bar.y + 3.0, spec.w, 22.0);
        let on = (spec.tab == Tab::Notes) == show_notes;
        if on {
            ui.p.fill(tab, 9.0, c.raised);
        }
        let mut tx = tab.x + pad_l;
        draw_art(ui.p, rect(tx, tab.cy() - 7.0, icon_w, icon_w), spec.art, spec.tone, spec.tone.mix(c.text, 0.45));
        tx += icon_w + inner_gap;
        let lw = ui.p.measure(spec.label, font, 600);
        ui.text(spec.label, rect(tx, tab.y, lw + 2.0, tab.h), font, 600, if on { c.text } else { c.dim });
        tx += lw + inner_gap;
        let pill = (ui.p.measure(&spec.count.to_string(), 9.5, 600) + 8.0).max(17.0);
        let pr = rect(tx, tab.cy() - 8.5, pill, 17.0);
        ui.p.fill(pr, 6.0, if on { soft(&c, spec.tone, 0.16) } else { c.track });
        ui.center(&spec.count.to_string(), pr, 9.5, 600, if on { c.text } else { c.dim });
        let label = if spec.count > 0 { format!("{} {}", spec.label, spec.count) } else { spec.label.to_string() };
        let s = ui.spot(tab, &label, 9.0, Act::Tab(spec.tab));
        s.role = Role::Radio(on);
        s.tip = Some(spec.label.to_string());
        x += spec.w + 2.0;
    }
    bar
}

const STASH_ROW: f32 = 46.0;

fn draw_hub_stash(ui: &mut Ui, panel: Rect) {
    let st = ui.st;
    let mut panel = panel;
    let foot = panel.cut_bottom(20.0);
    panel.cut_bottom(4.0);
    if st.stash.items.is_empty() {
        ui.empty(panel, g::PASTE, tr("Nothing here yet"), tr("What you copy waits here for you"));
    } else {
        let gap = 4.0_f32;
        // The taller the hub, the more of the list it shows; spare height is shared between rows and the list stays
        // centred instead of leaving a dead block under a couple of cards.
        let capacity = (((panel.h + gap) / (44.0 + gap)).floor() as usize).max(1);
        let shown = st.stash.items.len().min(capacity);
        let row_h = ((panel.h - gap * (shown as f32 - 1.0).max(0.0)) / shown as f32).clamp(38.0, 84.0);
        let grid_h = shown as f32 * row_h + gap * (shown as f32 - 1.0);
        let top = panel.y + ((panel.h - grid_h) / 2.0).max(0.0);
        for (i, item) in st.stash.items.iter().take(shown).enumerate() {
            let r = rect(panel.x, top + i as f32 * (row_h + gap), panel.w, row_h);
            draw_stash_item(ui, r, item);
        }
    }
    // A quiet footer opens the whole clipboard panel instead of an oversized drop zone.
    hub_footer(ui, foot, Act::Open(What::Clips));
}

fn hub_footer(ui: &mut Ui, foot: Rect, act: Act) {
    let label = tr("Show everything");
    let c = ui.c;
    let fw = (ui.p.measure(label, 11.0, 600) + 26.0).min(foot.w);
    let fr = rect(foot.cx() - fw / 2.0, foot.cy() - 9.0, fw, 18.0);
    ui.center(label, fr, 11.0, 600, c.dim);
    let s = ui.spot(fr, label, 7.0, act);
    s.tip = Some(label.into());
}

fn draw_stash_item(ui: &mut Ui, r: Rect, item: &StashItem) {
    let (st, c) = (ui.st, ui.c);
    ui.plate(r, 12.0, c.well);
    let (tone, glyph) = match &item.kind {
        StashKind::Text(_) if item.link().is_some() => (c.near(VIOLET), g::LINK),
        StashKind::Text(_) => (c.near(COOL), g::TEXT),
        StashKind::Code { .. } => (c.near(WARM), g::KEY),
        StashKind::Files(_) => (c.near(MINT), g::FILE),
        StashKind::Image(_) => (c.near(MINT), g::PICTURE),
    };
    // The face of the thing itself: a real picture preview, a file icon, the colour, or the kind's glyph.
    let thumb_s = if item.face().is_some() || item.color().is_some() {
        (r.h - 16.0).clamp(28.0, 52.0)
    } else if matches!(item.kind, StashKind::Files(_)) || item.link().is_some() {
        (r.h - 20.0).clamp(28.0, 40.0)
    } else {
        (r.h - 24.0).clamp(26.0, 34.0)
    };
    let thumb = rect(r.x + 7.0, r.cy() - thumb_s / 2.0, thumb_s, thumb_s);
    let mut drawn = false;
    if let Some(face) = item.face() {
        if let Some(b) = ui.st.icon(&format!("preview:{face}")) {
            ui.p.image(&b, thumb, 8.0, 1.0);
            drawn = true;
        }
    }
    if !drawn {
        if let Some(col) = item.color() {
            ui.p.fill(thumb, 8.0, col);
            drawn = true;
        }
    }
    if !drawn {
        match &item.kind {
            StashKind::Files(f) => {
                ui.p.fill(thumb, 8.0, soft(&c, tone, 0.14));
                if let Some(first) = f.first() {
                    ui.picture(&IconRef::File(first.clone()), thumb.inset(3.0, 3.0));
                } else {
                    ui.p.icon(g::FILE, thumb, 14.0, tone);
                }
            }
            StashKind::Text(t) if item.link().is_some() => {
                ui.p.fill(thumb, 8.0, soft(&c, tone, 0.14));
                ui.picture(&IconRef::Site(t.clone()), thumb.inset(7.0, 7.0));
            }
            _ => {
                ui.p.fill(thumb, 8.0, soft(&c, tone, 0.18));
                ui.p.icon(glyph, thumb, 14.0, tone);
            }
        }
    }
    let copy = rect(r.right() - 23.0, r.cy() - 11.0, 20.0, 22.0);
    let tx = thumb.right() + 8.0;
    let tw = (copy.x - tx - 2.0).max(0.0);
    let mut title = super::clips::title(item);
    if title.trim().is_empty() {
        title = tr("Text").into();
    }
    let about = super::clips::about(item);
    let when = ago(st, item.at);
    let sub = if about.is_empty() { when } else { format!("{about} · {when}") };
    let top = r.cy() - 16.0;
    ui.text(&title, rect(tx, top, tw, 17.0), 13.0, 600, c.text);
    ui.text(&sub, rect(tx, top + 17.0, tw, 14.0), 11.0, 400, c.dim);
    let main = rect(r.x, r.y, (copy.x - r.x).max(0.0), r.h);
    let s = ui.spot(main, &pair(tr("Copy"), &title), 12.0, Act::StashCopy(item.id));
    s.alt = Act::Open(What::Menu(Menu::Stash(item.id)));
    s.take = Some(item.id);
    s.detail = title.clone();
    let s = ui.icon_button(copy, g::COPY, tr("Copy"), Act::StashCopy(item.id));
    s.detail = title;
}

fn draw_hub_notes(ui: &mut Ui, area: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut panel = area;
    let foot = panel.cut_bottom(20.0);
    panel.cut_bottom(4.0);
    if st.notes.is_empty() {
        if st.notes_denied {
            ui.empty(panel, g::BELL, tr("Windows is not sharing notifications"), "");
            let b = rect(panel.cx() - 70.0, panel.bottom() - 34.0, 140.0, 28.0);
            ui.button(b, None, tr("Open settings"), Kind::Normal, Act::Url("ms-settings:privacy-notifications".into()));
        } else {
            ui.empty(panel, g::BELL, tr("No notifications"), tr("Enjoy the quiet"));
        }
    } else {
        let gap = 6.0_f32;
        let capacity = (((panel.h + gap) / (54.0 + gap)).floor() as usize).clamp(1, 6);
        let n = st.notes.len().min(capacity);
        let row_h = ((panel.h - gap * (n as f32 - 1.0)) / n as f32).clamp(48.0, 78.0);
        let total = n as f32 * row_h + gap * (n as f32 - 1.0);
        let top = panel.y + ((panel.h - total) / 2.0).max(0.0);
        let tones = [c.near(VIOLET), c.near(MINT), c.near(WARM), c.near(COOL), c.near(PINK)];
        for (i, note_item) in st.notes.iter().take(n).enumerate() {
            let r = rect(panel.x, top + i as f32 * (row_h + gap), panel.w, row_h);
            draw_note_row(ui, r, note_item, tones[i % tones.len()]);
        }
    }
    hub_footer(ui, foot, Act::Open(What::Notes));
}

fn draw_note_row(ui: &mut Ui, r: Rect, note_item: &smooth_platform::notify::Note, tone: smooth_core::color::Color) {
    let (st, c) = (ui.st, ui.c);
    ui.plate(r, 12.0, c.well);
    let av_s = (r.h - 18.0).clamp(26.0, 34.0);
    let av = rect(r.x + 9.0, r.cy() - av_s / 2.0, av_s, av_s);
    ui.p.fill(av, 9.0, soft(&c, tone, 0.18));
    ui.sender(note_item, av.center((av_s - 6.0).max(16.0), (av_s - 6.0).max(16.0)));
    let dismiss = rect(r.right() - 27.0, r.cy() - 11.0, 22.0, 22.0);
    let tx = av.right() + 9.0;
    let tw = (dismiss.x - tx - 3.0).max(0.0);
    let app = if note_item.app.trim().is_empty() { tr("Notifications") } else { note_item.app.trim() };
    let title = if note_item.title.trim().is_empty() { app } else { note_item.title.trim() };
    let raw = note_item.body.replace('\n', " ");
    let body = raw.trim();
    let block_h = if body.is_empty() { 31.0 } else { 45.0 };
    let y = r.cy() - block_h / 2.0;
    let when = ago(st, note_item.at);
    let ww = ui.p.measure(&when, 10.0, 400);
    ui.text(app, rect(tx, y, (tw - ww - 6.0).max(0.0), 13.0), 10.5, 600, c.dim);
    ui.right(&when, rect(tx, y, tw, 13.0), 10.0, 400, c.faint);
    // A clear headline of its own, with the body below it rather than squeezed beside it.
    ui.text(title, rect(tx, y + 14.0, tw, 17.0), 13.0, 600, c.text);
    if !body.is_empty() {
        ui.text(body, rect(tx, y + 31.0, tw, 14.0), 11.0, 400, c.dim);
    }
    let main = rect(r.x, r.y, (dismiss.x - r.x).max(0.0), r.h);
    let label = pair(&note_item.whole_sender(), format!("{}. {}", note_item.title, note_item.body));
    let s = ui.spot(main, &label, 12.0, Act::NoteOpen(note_item.id));
    s.alt = super::note::about(st, note_item, false).unwrap_or(Act::None);
    let s = ui.icon_button(dismiss, g::CHECK, tr("Dismiss"), Act::NoteDismiss(note_item.id));
    s.tip = Some(tr("Dismiss").into());
}

// --------------------------------------------------------------------------
// To-do: 2 × 1 — the list is the scrolled body so any number of tasks stays reachable
// --------------------------------------------------------------------------
fn draw_todo(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let mint = c.near(MINT);
    let mut a = r.inset(TILE_PAD, TILE_PAD);
    let head = a.cut_top(22.0);
    draw_art(ui.p, rect(head.x, head.cy() - 8.0, 16.0, 16.0), Art::Todo, mint, mint.mix(c.text, 0.45));
    ui.text(tr("To do"), rect(head.x + 21.0, head.y, 120.0, 22.0), 13.0, 600, c.text);
    let done = st.todos.iter().filter(|t| t.done).count();
    let total = st.todos.len();
    let badge = format!("{done} / {total}");
    let bw = ui.p.measure(&badge, 10.5, 600) + 14.0;
    let br = rect(head.right() - bw, head.cy() - 10.0, bw, 20.0);
    ui.p.fill(br, 6.0, soft(&c, mint, 0.16));
    ui.center(&badge, br, 10.5, 600, c.text);
    let all = tr("Show everything");
    let aw = ui.p.measure(all, 10.5, 600) + 14.0;
    if br.x - 6.0 - aw > head.x + 72.0 {
        let ar = rect(br.x - 6.0 - aw, head.cy() - 10.0, aw, 20.0);
        ui.plate(ar, 6.0, c.well);
        ui.center(all, ar, 10.5, 600, c.dim);
        let s = ui.spot(ar, all, 7.0, Act::Open(What::Todos));
        s.tip = Some(all.into());
    }
    a.cut_top(4.0);
    let field = a.cut_bottom(30.0);
    a.cut_bottom(4.0);
    let list = a;
    if total == 0 {
        ui.center(tr("All done"), rect(list.x, list.cy() - 17.0, list.w, 18.0), 12.5, 600, c.dim);
        ui.center(tr("Write down what you must not forget"), rect(list.x, list.cy(), list.w, 16.0), 11.0, 400, c.faint);
    } else {
        let rows = total.div_ceil(2);
        ui.out.body = Some((list, rows as f32 * TODO_ROW));
    }
    ui.field(field, Field::Todo, tr("Add a to-do"), Some(g::ADD), 12.5);
}

fn todo_body(ui: &mut Ui) {
    let (st, c, w) = (ui.st, ui.c, ui.p.area().w);
    let gap = 10.0_f32;
    let col_w = (w - gap) / 2.0;
    let mint = c.near(MINT);
    let ink = ink_on(mint);
    for (i, t) in st.todos.iter().enumerate() {
        let col = i % 2;
        let row = i / 2;
        let r = rect(col as f32 * (col_w + gap), row as f32 * TODO_ROW, col_w, TODO_ROW).inset(0.0, 1.0);
        let s = ui.spot(r, &t.text, 8.0, Act::TodoDone(i));
        s.role = Role::Toggle(t.done);
        let cb = rect(r.x + 3.0, r.cy() - 9.0, 18.0, 18.0);
        if t.done {
            ui.p.fill(cb, 5.0, mint);
            ui.p.icon(g::CHECK, cb, 11.0, ink);
        } else {
            ui.p.stroke(cb, 5.0, 1.5, c.faint);
        }
        let del = rect(r.right() - 24.0, r.cy() - 11.0, 22.0, 22.0);
        let text_r = rect(cb.right() + 8.0, r.y, (del.x - cb.right() - 8.0 - 2.0).max(0.0), r.h);
        ui.text(&t.text, text_r, 12.5, 400, if t.done { c.dim } else { c.text });
        if t.done {
            let tw = ui.p.measure(&t.text, 12.5, 400).min(text_r.w - 2.0);
            ui.p.line(text_r.x, text_r.cy(), text_r.x + tw, text_r.cy(), 1.0, c.faint);
        }
        ui.icon_button(del, g::CLOSE, tr("Delete"), Act::TodoDelete(i));
    }
}

// --------------------------------------------------------------------------
// Show everything: all notifications, and all to-dos, each in its own panel
// --------------------------------------------------------------------------
pub fn notes_size(st: &State, ctx: Ctx) -> (f32, f32) {
    let w = LIST_W.min(ctx.w - 24.0);
    let visible = st.notes.len().clamp(1, NOTE_MOST);
    let body = if st.notes.is_empty() { 96.0 } else { visible as f32 * NOTE_ROW + (visible as f32 - 1.0) * NOTE_GAP };
    let h = 2.0 * LIST_PAD + LIST_HEAD + 8.0 + body;
    (w, ctx.fit(h, 24.0))
}

pub fn notes_draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(LIST_PAD, LIST_PAD);
    let head = a.cut_top(LIST_HEAD);
    let violet = c.near(VIOLET);
    draw_art(ui.p, rect(head.x, head.cy() - 9.0, 18.0, 18.0), Art::Bell, violet, violet.mix(c.text, 0.45));
    let title = tr("Notifications");
    ui.text(title, rect(head.x + 25.0, head.y, 200.0, head.h), 16.0, 600, c.text);
    let tw = ui.p.measure(title, 16.0, 600);
    let badge = st.notes.len().to_string();
    let bw = (ui.p.measure(&badge, 10.5, 600) + 14.0).max(20.0);
    let br = rect(head.x + 25.0 + tw + 8.0, head.cy() - 10.0, bw, 20.0);
    ui.p.fill(br, 6.0, soft(&c, violet, 0.16));
    ui.center(&badge, br, 10.5, 600, c.text);
    if !st.notes.is_empty() {
        let label = tr("Clear everything");
        let cw = ui.p.measure(label, 11.0, 600) + 18.0;
        let cr = rect(head.right() - cw, head.cy() - 12.0, cw, 24.0);
        ui.plate(cr, 8.0, c.well);
        ui.center(label, cr, 11.0, 600, c.dim);
        let s = ui.spot(cr, label, 8.0, Act::NotesClear);
        s.tip = Some(label.into());
    }
    a.cut_top(8.0);
    if st.notes.is_empty() {
        if st.notes_denied {
            ui.empty(a, g::BELL, tr("Windows is not sharing notifications"), "");
            let b = rect(a.cx() - 80.0, a.bottom() - 34.0, 160.0, 28.0);
            ui.button(b, None, tr("Open settings"), Kind::Normal, Act::Url("ms-settings:privacy-notifications".into()));
        } else {
            ui.empty(a, g::BELL, tr("No notifications"), tr("Enjoy the quiet"));
        }
        return;
    }
    let n = st.notes.len() as f32;
    ui.out.body = Some((a, n * NOTE_ROW + (n - 1.0) * NOTE_GAP));
}

pub fn notes_body(ui: &mut Ui) {
    let (st, c, w) = (ui.st, ui.c, ui.p.area().w);
    let tones = [c.near(VIOLET), c.near(MINT), c.near(WARM), c.near(COOL), c.near(PINK)];
    for (i, note_item) in st.notes.iter().enumerate() {
        let r = rect(0.0, i as f32 * NOTE_STEP, w, NOTE_ROW);
        draw_note_row(ui, r, note_item, tones[i % tones.len()]);
    }
}

pub fn todos_size(st: &State, ctx: Ctx) -> (f32, f32) {
    let w = LIST_W.min(ctx.w - 24.0);
    let visible = st.todos.len().clamp(1, TODO_FULL_MOST);
    let body = if st.todos.is_empty() { 64.0 } else { visible as f32 * TODO_FULL_ROW };
    let h = 2.0 * LIST_PAD + LIST_HEAD + 8.0 + body + 8.0 + TODO_FIELD_H;
    (w, ctx.fit(h, 24.0))
}

pub fn todos_draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(LIST_PAD, LIST_PAD);
    let head = a.cut_top(LIST_HEAD);
    let mint = c.near(MINT);
    draw_art(ui.p, rect(head.x, head.cy() - 9.0, 18.0, 18.0), Art::Todo, mint, mint.mix(c.text, 0.45));
    ui.text(tr("To do"), rect(head.x + 25.0, head.y, 200.0, head.h), 16.0, 600, c.text);
    let done = st.todos.iter().filter(|t| t.done).count();
    let total = st.todos.len();
    let badge = format!("{done} / {total}");
    let bw = ui.p.measure(&badge, 10.5, 600) + 14.0;
    let br = rect(head.right() - bw, head.cy() - 10.0, bw, 20.0);
    ui.p.fill(br, 6.0, soft(&c, mint, 0.16));
    ui.center(&badge, br, 10.5, 600, c.text);
    a.cut_top(8.0);
    let field = a.cut_bottom(TODO_FIELD_H);
    a.cut_bottom(8.0);
    if total == 0 {
        ui.empty(a, g::TODO, tr("All done"), tr("Write down what you must not forget"));
    } else {
        ui.out.body = Some((a, total as f32 * TODO_FULL_ROW));
    }
    ui.field(field, Field::Todo, tr("Add a to-do"), Some(g::ADD), 13.0);
}

pub fn todos_body(ui: &mut Ui) {
    let (st, c, w) = (ui.st, ui.c, ui.p.area().w);
    let mint = c.near(MINT);
    let ink = ink_on(mint);
    for (i, t) in st.todos.iter().enumerate() {
        let r = rect(0.0, i as f32 * TODO_FULL_ROW, w, TODO_FULL_ROW).inset(0.0, 2.0);
        ui.plate(r, 10.0, c.well);
        let s = ui.spot(r, &t.text, 8.0, Act::TodoDone(i));
        s.role = Role::Toggle(t.done);
        let cb = rect(r.x + 10.0, r.cy() - 9.0, 18.0, 18.0);
        if t.done {
            ui.p.fill(cb, 5.0, mint);
            ui.p.icon(g::CHECK, cb, 11.0, ink);
        } else {
            ui.p.stroke(cb, 5.0, 1.5, c.faint);
        }
        let del = rect(r.right() - 31.0, r.cy() - 11.0, 22.0, 22.0);
        let text_r = rect(cb.right() + 10.0, r.y, (del.x - cb.right() - 12.0).max(0.0), r.h);
        ui.text(&t.text, text_r, 13.0, 400, if t.done { c.dim } else { c.text });
        if t.done {
            let tw = ui.p.measure(&t.text, 13.0, 400).min(text_r.w - 2.0);
            ui.p.line(text_r.x, text_r.cy(), text_r.x + tw, text_r.cy(), 1.0, c.faint);
        }
        ui.icon_button(del, g::CLOSE, tr("Delete"), Act::TodoDelete(i));
    }
}

// ==========================================================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::tests::{screen, state, Easel};

    fn clickable(out: &Out, pred: impl Fn(&Act) -> bool) -> Vec<Rect> {
        out.spots.iter().filter(|s| pred(&s.act)).map(|s| s.r).collect()
    }

    #[test]
    fn the_default_board_has_strict_two_by_one_one_by_one_and_two_by_two_tiles() {
        let easel = Easel::new();
        let st = state();
        let ctx = screen(1080.0);
        assert!(bento(&st, ctx));
        let (w, h) = size(&st, ctx);
        assert_eq!((w, h), (W, H));
        assert_eq!((w, h), (820.0, 612.0));
        let out = easel.draw(&st, ctx, (w, h), draw);
        let card = |act: &dyn Fn(&Act) -> bool| clickable(&out, act);
        // The four card titles are all there; geometry is checked through the tile spots below.
        let open_weather = card(&|a| matches!(a, Act::Open(What::Weather) | Act::Open(What::Settings(_))));
        assert!(!open_weather.is_empty());
        let mut a = rect(PAD_X, PAD_Y, w - 2.0 * PAD_X, h - 2.0 * PAD_Y);
        let _head = a.cut_top(HEAD_H);
        a.cut_top(GAP);
        let _nav = a.cut_bottom(NAV_H);
        a.cut_bottom(NAV_GAP);
        let grid = a;
        let one = slot(grid, 2, 0, 1, 1);
        let two = slot(grid, 0, 0, 2, 1);
        let big = slot(grid, 0, 1, 2, 2);
        let weather = slot(grid, 3, 0, 1, 1);
        assert!((two.w / one.w - 2.08).abs() < 0.05, "2×1 is twice a 1×1 column");
        assert!((big.h / one.h - 2.08).abs() < 0.1, "2×2 spans two rows");
        assert!(open_weather.iter().any(|r| (r.x - weather.x).abs() < 1.0 && (r.y - weather.y).abs() < 1.0), "weather sits in the top-right 1×1");
    }

    #[test]
    fn with_nothing_playing_the_hub_takes_the_whole_left_side() {
        let easel = Easel::new();
        let (ctx, mut st) = (screen(1080.0), state());
        let idle = easel.draw(&st, ctx, size(&st, ctx), draw);
        let tab_idle = clickable(&idle, |a| matches!(a, Act::Tab(_)));
        assert!(!tab_idle.is_empty());
        assert!(clickable(&idle, |a| matches!(a, Act::Slide(Slide::Seek))).is_empty(), "no player controls without a song");
        let clip_idle = clickable(&idle, |a| matches!(a, Act::Open(What::Clips)));
        assert_eq!(clip_idle.len(), 1);
        st.track = Some(crate::state::tests::track("player", true));
        let playing = easel.draw(&st, ctx, size(&st, ctx), draw);
        let tab_playing = clickable(&playing, |a| matches!(a, Act::Tab(_)));
        assert!(tab_playing[0].y > tab_idle[0].y + 50.0, "without a song the hub starts at the top of the board");
        assert!(!clickable(&playing, |a| matches!(a, Act::Slide(Slide::Seek))).is_empty(), "the player is there with a song");
        let clip_playing = clickable(&playing, |a| matches!(a, Act::Open(What::Clips)));
        assert!((clip_idle[0].y - clip_playing[0].y).abs() < 2.0, "the hub reaches the bottom either way");
    }

    #[test]
    fn switching_sections_off_falls_back_to_the_classic_panel() {
        let mut st = state();
        let ctx = screen(1080.0);
        st.cfg.home.calendar = false;
        assert!(!bento(&st, ctx));
        assert_eq!(size(&st, ctx), classic::size(&st, ctx));
        let mut st = state();
        st.cfg.home.todo = false;
        assert!(!bento(&st, ctx));
        let mut st = state();
        st.cfg.home.stash = false;
        assert!(bento(&st, ctx), "notifications alone still fill the hub");
        let mut st = state();
        st.cfg.home.stash = false;
        st.cfg.home.notifications = false;
        assert!(!bento(&st, ctx));
    }

    #[test]
    fn the_hub_switches_between_stash_and_notifications_and_lists_todos_as_the_scrolled_body() {
        let easel = Easel::new();
        let (ctx, mut st) = (screen(1080.0), state());
        let now = st.now;
        st.todos =
            [("Send the invoice", false), ("Water the plants", false), ("Book train tickets", true)].iter().map(|t| smooth_core::store::Todo { text: t.0.into(), done: t.1, day: st.day }).collect();
        let note = |id, app: &str, title: &str, body: &str, at| smooth_platform::notify::Note {
            id,
            app: app.into(),
            aumid: String::new(),
            title: title.into(),
            body: body.into(),
            at,
            face: None,
            click: None,
            source: None,
            tray: None,
            asks: false,
        };
        st.notes = vec![note(1, "Mail", "Olek Kowal", "Are we still on for tomorrow?", now - 240), note(2, "Calendar", "Design review", "Starts in 15 minutes", now - 3000)];
        let out = easel.draw(&st, ctx, size(&st, ctx), draw);
        assert!(clickable(&out, |a| matches!(a, Act::Tab(Tab::Stash) | Act::Tab(Tab::Notes))).iter().any(|r| r.x < 450.0));
        assert_eq!(clickable(&out, |a| matches!(a, Act::Open(What::Todos))).len(), 1, "the to-do tile opens the full list");
        assert!(out.body.is_some(), "the to-do list is the scrolled body");
        let (area, total) = out.body.unwrap();
        assert!(total >= 2.0 * TODO_ROW, "three demo tasks need two rows in two columns: {total}");
        let body = easel.draw(&st, ctx, (area.w, total), |ui| body(ui, false));
        assert_eq!(clickable(&body, |a| matches!(a, Act::TodoDone(_))).len(), st.todos.len());
        st.tab = Tab::Notes;
        let out = easel.draw(&st, ctx, size(&st, ctx), draw);
        assert!(clickable(&out, |a| matches!(a, Act::NoteOpen(_) | Act::NoteDismiss(_))).len() >= st.notes.len() * 2);
        assert!(clickable(&out, |a| matches!(a, Act::NotesClear)).len() == 1);
        assert_eq!(clickable(&out, |a| matches!(a, Act::Open(What::Notes))).len(), 1, "notifications open their full list");
        // Lyrics show inline in the music tile, so the list under the to-dos is still the to-do list.
        st.tab = Tab::Lyrics;
        let out = easel.draw(&st, ctx, size(&st, ctx), draw);
        let (area, total) = out.body.expect("lyrics in the now tile do not take over the scrolled body");
        assert!(total >= 2.0 * TODO_ROW, "the to-dos still fill the body: {area:?}");
    }

    #[test]
    fn the_day_tile_hands_its_agenda_to_the_scrolled_day_layer() {
        let easel = Easel::new();
        let (ctx, mut st) = (screen(1080.0), state());
        st.own = (8..13).map(|h| smooth_core::store::OwnEvent { title: "Lunch".into(), start: st.day.at(h * 60) }).collect();
        let out = easel.draw(&st, ctx, size(&st, ctx), draw);
        let (area, total) = out.day.expect("agenda is the day layer");
        assert_eq!(total, st.agenda(st.day).len() as f32 * EVENT);
        let day_out = easel.draw(&st, ctx, (area.w, total), day);
        assert_eq!(clickable(&day_out, |a| matches!(a, Act::EventDelete(_))).len(), 5);
    }

    #[test]
    fn the_status_capsule_reflects_real_permissions_and_agents() {
        use crate::ui::tests::screen;
        use smooth_core::agents::{Agent, Maker, Phase};
        use smooth_platform::privacy::InUse;
        let easel = Easel::new();
        let (ctx, mut st) = (screen(1080.0), state());
        let out = easel.draw(&st, ctx, size(&st, ctx), draw);
        assert_eq!(clickable(&out, |a| matches!(a, Act::Open(What::Agents))).len(), 1, "even a quiet capsule opens the live status panel, not a setting");
        assert!(clickable(&out, |a| matches!(a, Act::Open(What::Settings(_)) | Act::Agent(_))).is_empty(), "the capsule never jumps somewhere else on its own");
        st.in_use = InUse { microphone: vec![r"C:\Apps\Meet.exe".into()], camera: vec![r"C:\Apps\Cam.exe".into()] };
        st.agents = Some(vec![
            Agent { id: "a".into(), title: "Write tests".into(), project: "Home".into(), run: "1".into(), phase: Phase::Working, by: Maker::T3, within: vec![] },
            Agent { id: "b".into(), title: "Review".into(), project: "Home".into(), run: "1".into(), phase: Phase::Approval, by: Maker::OpenCode, within: vec![] },
        ]);
        let out = easel.draw(&st, ctx, size(&st, ctx), draw);
        let capsule = clickable(&out, |a| matches!(a, Act::Open(What::Agents)));
        assert_eq!(capsule.len(), 1, "the whole capsule is one target");
        assert!(clickable(&out, |a| matches!(a, Act::Agent(_))).is_empty(), "a chip does not jump into the app any more");
        // One maker with several sessions appears once, and the count beside it says what it counts.
        st.agents = Some(
            (0..7)
                .map(|i| Agent {
                    id: format!("same-{i}"),
                    title: "Work".into(),
                    project: "Home".into(),
                    run: "1".into(),
                    phase: if i == 0 { Phase::Working } else { Phase::Done },
                    by: Maker::OpenCode,
                    within: vec![],
                })
                .collect(),
        );
        let out = easel.draw(&st, ctx, size(&st, ctx), draw);
        let spot = out.spots.iter().rfind(|s| matches!(s.act, Act::Open(What::Agents))).expect("the capsule opens the panel");
        let more = tr("+{} more").replace("{}", "6");
        assert!(spot.label.contains(&more), "the accessible name spells the count out: {}", spot.label);
        assert!(spot.tip.as_deref().is_some_and(|t| t.contains(&more)), "so does the hover tip: {:?}", spot.tip);
        assert!(spot.label.contains(&tr("See live status")) || spot.tip.as_deref().is_some_and(|t| t.contains(&tr("See live status"))), "and says what a click does");
    }

    #[test]
    fn the_live_status_panel_lists_every_agent_and_opens_its_session() {
        use crate::ui::tests::screen;
        use smooth_core::agents::{Agent, Maker, Phase};
        use smooth_platform::privacy::InUse;
        let easel = Easel::new();
        let (ctx, mut st) = (screen(1080.0), state());
        st.in_use = InUse { microphone: vec![r"C:\Apps\Meet.exe".into()], camera: vec![] };
        st.agents = Some(
            (0..12)
                .map(|i| Agent {
                    id: format!("s-{i}"),
                    title: format!("Task {i}"),
                    project: "Home".into(),
                    run: "1".into(),
                    phase: match i {
                        0 => Phase::Approval,
                        1 => Phase::Working,
                        2 => Phase::Failed,
                        _ => Phase::Done,
                    },
                    by: Maker::OpenCode,
                    within: vec![],
                })
                .collect(),
        );
        let (w, h) = agents_size(&st, ctx);
        assert_eq!(w, LIST_W);
        let head = easel.draw(&st, ctx, (w, h), agents_draw);
        let (area, total) = head.body.expect("the rows scroll");
        assert!(total > area.h, "twelve sessions are taller than the clamped panel, so it scrolls");
        let body = easel.draw(&st, ctx, (area.w, total), agents_body);
        let rows: Vec<_> = body.spots.iter().filter(|s| matches!(s.act, Act::Agent(_))).collect();
        assert_eq!(rows.len(), 12, "every session has a row, including the ones the capsule only counted");
        let ids: Vec<&str> = rows
            .iter()
            .map(|s| match &s.act {
                Act::Agent(id) => id.as_str(),
                _ => unreachable!(),
            })
            .collect();
        // The one that waits for the user comes first, then at work, failed, done.
        assert_eq!(&ids[..4], ["s-0", "s-1", "s-2", "s-3"]);
        let open = tr("Open in {}").replace("{}", "OpenCode");
        assert!(rows.iter().all(|s| s.tip.as_deref() == Some(open.as_str())), "a row says where a click takes it");
        assert_eq!(clickable(&body, |a| matches!(a, Act::Open(What::Settings(Page::Privacy)))).len(), 1, "the microphone row leads to the privacy switches");
        assert_eq!(clickable(&head, |a| matches!(a, Act::Close)).len(), 1, "the panel closes with the same cross as the others");
    }

    #[test]
    fn the_all_panels_list_every_note_and_todo() {
        let easel = Easel::new();
        let (ctx, mut st) = (screen(1080.0), state());
        let now = st.now;
        let note = |id, at| smooth_platform::notify::Note {
            id,
            app: "Mail".into(),
            aumid: String::new(),
            title: format!("Title {id}"),
            body: format!("Body {id}"),
            at,
            face: None,
            click: None,
            source: None,
            tray: None,
            asks: false,
        };
        st.notes = (1..=7).map(|i| note(i, now - i as i64 * 60)).collect();
        st.todos = (0..8).map(|i| smooth_core::store::Todo { text: format!("Task {i}"), done: i % 2 == 0, day: st.day }).collect();
        let (w, h) = notes_size(&st, ctx);
        assert!(w <= LIST_W && h < ctx.h);
        let out = easel.draw(&st, ctx, (w, h), notes_draw);
        assert_eq!(clickable(&out, |a| matches!(a, Act::NotesClear)).len(), 1);
        let (area, total) = out.body.expect("the full notifications panel scrolls");
        let body_out = easel.draw(&st, ctx, (area.w, total), notes_body);
        assert_eq!(clickable(&body_out, |a| matches!(a, Act::NoteDismiss(_))).len(), 7);
        assert_eq!(clickable(&body_out, |a| matches!(a, Act::NoteOpen(_))).len(), 7);
        let (w, h) = todos_size(&st, ctx);
        assert!(w <= LIST_W && h < ctx.h);
        let out = easel.draw(&st, ctx, (w, h), todos_draw);
        assert_eq!(clickable(&out, |a| matches!(a, Act::Field(Field::Todo))).len(), 1);
        let (area, total) = out.body.expect("the full to-do panel scrolls");
        assert_eq!(total, 8.0 * TODO_FULL_ROW);
        let body_out = easel.draw(&st, ctx, (area.w, total), todos_body);
        assert_eq!(clickable(&body_out, |a| matches!(a, Act::TodoDone(_))).len(), 8);
        assert_eq!(clickable(&body_out, |a| matches!(a, Act::TodoDelete(_))).len(), 8);
    }

    #[test]
    fn narrow_screens_fall_back_to_the_classic_layout() {
        let st = state();
        let small = Ctx { apps: 10, monitor: 1, w: 640.0, h: 1080.0, keyboard: None };
        assert!(!bento(&st, small));
        assert_eq!(size(&st, small), classic::size(&st, small));
    }
}
