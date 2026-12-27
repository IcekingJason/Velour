//! Plug-in modules: self-contained features that open from a trigger word and draw one shared kind of panel.
//!
//! A module owns its triggers, its words, the request that fetches its content and that content itself. The host
//! only knows this shape: a title and a tone, a line of chips to choose from, a list of things, and one note at
//! the bottom. Nothing here touches the network or Windows; `shell::plugins` holds the modules and
//! `platform::uapi` makes their requests.

/// Where a panel's colour leans, so a quote does not look like a hot list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Neutral,
    /// Sun yellow.
    Warm,
    /// Sky blue.
    Cool,
    /// Coral pink.
    Pink,
    /// Mint green.
    Mint,
}

/// How far along the fetch is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Status {
    /// Nothing asked for yet: the module waits for a word.
    #[default]
    Idle,
    Loading,
    Ready,
    Failed(String),
}

/// What the module wants for one fetch: the words typed after its trigger, and the chip chosen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Request {
    pub rest: String,
    pub choice: String,
}

/// A choice at the top of the panel, such as a hot list's platform.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chip {
    pub id: String,
    pub label: String,
    pub active: bool,
}

/// One row. Enter opens `open` when it is an address, otherwise copies `copy`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item {
    pub title: String,
    pub sub: String,
    pub badge: String,
    pub open: String,
    pub copy: String,
}

/// Everything a module panel shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Panel {
    /// The module that made it.
    pub module: String,
    /// Head line: the module's name, which may include what is shown (`热榜 · 微博`).
    pub title: String,
    pub tone: Tone,
    pub status: Status,
    pub chips: Vec<Chip>,
    pub items: Vec<Item>,
    /// The line under the panel, e.g. what Enter does. English key or empty.
    pub note: String,
}

impl Panel {
    pub fn loading(module: &str, title: &str, tone: Tone, note: &str) -> Panel {
        Panel { module: module.into(), title: title.into(), tone, status: Status::Loading, note: note.into(), ..Default::default() }
    }
    /// The chip that is active now, if any.
    pub fn choice(&self) -> &str {
        self.chips.iter().find(|c| c.active).map_or("", |c| c.id.as_str())
    }
    pub fn failed(module: &str, title: &str, tone: Tone, why: &str) -> Panel {
        Panel { module: module.into(), title: title.into(), tone, status: Status::Failed(why.into()), ..Default::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_panel_knows_its_choice() {
        let mut p = Panel::loading("hotboard", "Hot lists", Tone::Cool, "Enter opens");
        assert_eq!(p.status, Status::Loading);
        assert_eq!(p.choice(), "");
        p.chips = vec![Chip { id: "weibo".into(), label: "Weibo".into(), active: false }, Chip { id: "zhihu".into(), label: "Zhihu".into(), active: true }];
        assert_eq!(p.choice(), "zhihu");
    }
}
