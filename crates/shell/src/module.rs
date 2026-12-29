//! Plug-in panels, the PowerShell panel, and what the quick-launch tiles do to the settings.
use crate::acts::At;
use crate::app::App;
use crate::jobs;
use crate::plugins::{self, Plugin};
use crate::state::*;
use crate::views::topic;
use smooth_core::config::{StartPin, Tile};
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::plug::{Panel, Request, Status};

impl App {
    /// Makes this order of the quick-launch tiles the settings'.
    pub fn save_tiles(&mut self, tiles: Vec<Tile>) {
        let pins: Vec<StartPin> = tiles.into_iter().map(StartPin::Tile).collect();
        self.set(|c| c.bar.start_pins = Some(pins));
        self.dirty |= topic::SEARCH | topic::VIEW;
        self.prefetch_favicons();
    }

    /// Finishes a Start tile drag once its settling animation is over: saves the dropped order, or leaves the
    /// settings alone after a cancel, and puts the ordinary painted grid back.
    pub fn finish_tile_drag(&mut self) {
        if let Some(d) = self.st.tile_drag.take() {
            if d.settling && !d.cancel {
                if let Some(result) = d.result {
                    self.save_tiles(result);
                }
            }
            self.dirty |= topic::SEARCH | topic::VIEW;
        }
    }

    /// Opens a module from what was typed in Start: `rest` is what followed the trigger word.
    pub fn open_module(&mut self, plugin: &'static Plugin, rest: String) {
        let monitor = self.shown.panel.as_ref().map(|p| p.monitor).filter(|m| self.screen(*m).is_some()).or_else(|| Some(self.here()));
        self.st.drafts.insert(Field::Module, TextBox::new(&rest));
        self.st.module = Some(Panel::loading(plugin.id, tr(plugin.name), plugin.tone, plugin.hint));
        self.st.module_sel = 0;
        self.open(What::Plugin, monitor, None);
        self.module_fetch();
    }

    /// Asks the open module for its content for the words in its line and the chip chosen.
    pub fn module_fetch(&mut self) {
        let Some(panel) = self.st.module.clone() else { return };
        let Some(plugin) = plugins::by_id(&panel.module) else { return };
        self.st.module_token = self.st.module_token.wrapping_add(1);
        let token = self.st.module_token;
        let request = Request { rest: self.st.draft(Field::Module).trim().to_string(), choice: panel.choice().to_string() };
        if let Some(p) = self.st.module.as_mut() {
            p.status = Status::Loading;
        }
        let key = self.st.cfg.uapi.key.clone();
        jobs::plugin(&self.link, plugin.id.to_string(), request, key, token);
        self.dirty |= topic::VIEW;
    }

    /// Enter on a row of the module panel: opens its address, or copies its text.
    pub fn module_item(&mut self, i: usize, at: At) {
        let Some(panel) = self.st.module.clone() else { return };
        if matches!(panel.status, Status::Idle | Status::Failed(_)) {
            self.module_fetch();
            return;
        }
        let Some(item) = panel.items.get(i).cloned() else { return };
        if !item.open.is_empty() {
            self.act(Act::Url(item.open), at);
        } else if !item.copy.is_empty() {
            self.act(Act::Copy(item.copy), at);
        }
    }

    /// A chip was clicked: it becomes the choice and the module fetches for it.
    pub fn module_chip(&mut self, i: usize) {
        let Some(panel) = self.st.module.as_mut() else { return };
        if i >= panel.chips.len() {
            return;
        }
        for (k, c) in panel.chips.iter_mut().enumerate() {
            c.active = k == i;
        }
        self.st.module_sel = 0;
        self.module_fetch();
    }

    /// Starts a PowerShell command in its panel.
    pub fn run_shell(&mut self, cmd: String, monitor: isize) {
        self.st.shell_token = self.st.shell_token.wrapping_add(1);
        let token = self.st.shell_token;
        self.st.shell = Some(ShellOut { cmd: cmd.clone(), token, state: ShellState::Running });
        self.open(What::Shell, Some(monitor), None);
        jobs::powershell(&self.link, cmd, token);
        self.dirty |= topic::VIEW | topic::SEARCH;
    }
}
