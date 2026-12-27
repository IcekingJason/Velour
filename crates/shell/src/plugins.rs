//! Plug-in modules. Each lives in its own file under `plugins/`: its words, its triggers, and what it fetches.
//!
//! The host only knows `smooth_core::plug::Panel`: a title, chips, rows and a note. To add a module, write its
//! `load` function and add one line to `PLUGINS`; nothing else in the shell has to know it exists.
pub mod saying;

use smooth_core::plug::{Panel, Request, Tone};

pub struct Plugin {
    /// Stable id, also written into `Panel::module`.
    pub id: &'static str,
    /// Glyph shown beside its name.
    pub glyph: char,
    /// First words that open it from Start, lowercase (CJK is its own case). The rest of the line is the request.
    pub triggers: &'static [&'static str],
    /// English key of its name.
    pub name: &'static str,
    /// English key of what its input line says when empty.
    pub placeholder: &'static str,
    /// English key of what Enter does; shown in the panel's foot.
    pub hint: &'static str,
    pub tone: Tone,
    /// Runs on a worker thread. `key` is the uAPI key from the settings, possibly empty.
    pub load: fn(&Request, &str) -> Result<Panel, String>,
}

pub static PLUGINS: &[Plugin] = &[saying::PLUGIN];

pub fn by_id(id: &str) -> Option<&'static Plugin> {
    PLUGINS.iter().find(|p| p.id == id)
}

/// The module a line typed in Start asks for: the first word is one of its triggers.
/// `Some((plugin, rest))`, where `rest` is what follows the trigger word.
pub fn trigger(typed: &str) -> Option<(&'static Plugin, String)> {
    let q = typed.trim();
    if q.is_empty() {
        return None;
    }
    let end = q.find(char::is_whitespace).unwrap_or(q.len());
    let (first, rest) = q.split_at(end);
    let rest = rest.trim_start();
    PLUGINS.iter().find(|p| p.triggers.iter().any(|t| t.eq_ignore_ascii_case(first))).map(|p| (p, rest.to_string()))
}

/// Runs one module's fetch. Called on a worker thread.
pub fn load(id: &str, request: &Request, key: &str) -> Result<Panel, String> {
    match by_id(id) {
        Some(p) => (p.load)(request, key),
        None => Err(format!("No module called {id}")),
    }
}

/// A test that every module's words are there and its triggers make sense.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn triggers_take_the_first_word() {
        let (p, rest) = trigger("一言").unwrap();
        assert_eq!((p.id, rest.as_str()), ("saying", ""));
        let (_, rest) = trigger("  hitokoto   something ").unwrap();
        assert_eq!(rest, "something");
        assert!(trigger("一言不发").is_none());
        assert!(trigger("hello").is_none());
        assert!(trigger("").is_none());
        assert!(by_id("saying").is_some() && by_id("nope").is_none());
    }
}
