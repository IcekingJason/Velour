//! Plug-in modules. Each lives in its own file under `plugins/`: its words, its triggers, and what it fetches.
//!
//! The host only knows `smooth_core::plug::Panel`: a title, chips, rows and a note. To add a module, write its
//! `load` function and add one line to `PLUGINS`; nothing else in the shell has to know it exists.
//!
//! **No module ships with the fork.** Content that comes from a service such as uAPI (a quote, a hot list, a picture
//! of the day) is not built into the program: it belongs in a module somebody adds deliberately, with the uAPI client
//! in `smooth_core::uapi` and `smooth_platform::uapi` (`[uapi] key` in the config). This registry is the place it
//! plugs into.

use smooth_core::plug::{Panel, Request, Tone};

pub struct Plugin {
    /// Stable id, also written into `Panel::module`.
    pub id: &'static str,
    /// Glyph shown beside its name.
    pub glyph: char,
    /// First words that open it from Start or Search, lowercase (CJK is its own case). The rest of the line is the request.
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

/// Nothing is built in; a module somebody adds is one line here.
pub static PLUGINS: &[Plugin] = &[];

pub fn by_id(id: &str) -> Option<&'static Plugin> {
    PLUGINS.iter().find(|p| p.id == id)
}

/// The module a line typed in Start or Search asks for: the first word is one of its triggers.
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

/// Tests that the registry is empty on purpose and that words without a module open nothing.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_module_is_built_in() {
        assert!(PLUGINS.is_empty());
        assert!(by_id("saying").is_none() && by_id("hotboard").is_none());
        for typed in ["一言", "hitokoto", "/一言", "热榜 微博", "hello", ""] {
            assert!(trigger(typed).is_none(), "{typed}");
        }
        assert!(load("saying", &Request::default(), "").is_err());
    }
}
