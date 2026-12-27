//! The PowerShell panel: the command at the top, what it printed below, scrolling if it is long.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::rect;

const W: f32 = 640.0;
const PAD: f32 = 18.0;
const FOOT: f32 = 34.0;

pub fn output(st: &State) -> String {
    match st.shell.as_ref().map(|s| &s.state) {
        Some(ShellState::Done(text)) if !text.is_empty() => text.clone(),
        Some(ShellState::Done(_)) => tr("It printed nothing").to_string(),
        Some(ShellState::Failed(why)) => why.clone(),
        _ => String::new(),
    }
}

pub fn size(_st: &State, ctx: Ctx) -> (f32, f32) {
    (W.min(ctx.w - 24.0), ctx.fit(340.0, if ctx.keyboard.is_some() { 24.0 } else { 60.0 }))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(36.0);
    let badge = head.cut_left(30.0).center(28.0, 28.0);
    ui.p.fill(badge, 9.0, c.accent.alpha(0.22));
    ui.p.icon(g::CODE, badge, 15.0, c.accent);
    let mut title = head;
    title.cut_left(10.0);
    let Some(s) = st.shell.as_ref() else {
        ui.text(tr("PowerShell"), title, 15.0, 600, c.text);
        return;
    };
    let status = match &s.state {
        ShellState::Running => tr("Running…"),
        ShellState::Done(_) => tr("Done"),
        ShellState::Failed(_) => tr("Failed"),
    };
    ui.right(status, title.cut_right(120.0), 11.5, 400, if matches!(s.state, ShellState::Failed(_)) { c.bad } else { c.faint });
    ui.text(tr("PowerShell"), title, 15.0, 600, c.text);
    a.cut_top(8.0);
    // The command, as it would be typed in a terminal.
    let cmd_r = a.cut_top(40.0);
    ui.p.fill(cmd_r, 12.0, c.well);
    let mut cmd = cmd_r.inset(12.0, 0.0);
    let pipe = "PS> ";
    let w = ui.p.measure(pipe, 13.0, 600);
    ui.text(pipe, cmd.cut_left(w), 13.0, 600, c.accent);
    ui.text(&s.cmd, cmd, 13.0, 600, c.text);
    let copy = rect(cmd_r.right() - 34.0, cmd_r.y + 4.0, 30.0, 32.0);
    ui.p.icon(g::COPY, copy.center(20.0, 20.0), 13.0, c.dim);
    ui.spot(copy, tr("Copy the command"), 8.0, Act::Copy(s.cmd.clone())).tip = Some(tr("Copy the command").into());
    a.cut_top(10.0);
    let mut foot = a.cut_bottom(FOOT);
    a.cut_bottom(8.0);
    let content = if output(st).is_empty() { 0.0 } else { ui.p.shared().measure(&output(st), 13.0, 400, Some(a.w - 14.0)).1 + 4.0 };
    // Footer: Enter copies what was printed; the same command can be run again.
    let hint = match &s.state {
        ShellState::Running => tr("Running…"),
        ShellState::Failed(_) => tr("Enter copies the message"),
        _ => tr("Enter copies the output"),
    };
    let again = tr("Run again");
    let b = foot.cut_right(36.0).center(34.0, 34.0);
    ui.icon_button(b, g::REFRESH, again, Act::Shell(s.cmd.clone())).tip = Some(again.into());
    foot.cut_right(8.0);
    if matches!(s.state, ShellState::Done(ref t) if !t.is_empty()) {
        let cp = tr("Copy");
        let w = ui.p.measure(cp, 13.0, 600) + 56.0;
        let b = foot.cut_right(w).center(w, 32.0);
        ui.button(b, Some(g::COPY), cp, Kind::Normal, Act::Copy(output(st)));
    }
    ui.text(hint, foot, 11.5, 400, c.faint);
    ui.out.body = Some((a, content.max(a.h)));
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let text = output(st);
    let mut a = ui.p.area();
    let color = match st.shell.as_ref().map(|s| &s.state) {
        Some(ShellState::Failed(_)) => c.bad,
        _ => c.text,
    };
    match st.shell.as_ref().map(|s| &s.state) {
        Some(ShellState::Running) => ui.empty(a, g::TIMER, tr("Running…"), ""),
        _ if text.is_empty() => ui.empty(a, g::CODE, tr("It printed nothing"), ""),
        _ => {
            a.cut_left(2.0);
            ui.para(&text, a, 13.0, color);
        }
    }
}
