//! File-search indexers: a small registry of things that can find files by name, and the one the settings picked.
//!
//! Windows' own index is built in and is the one asked unless the user chooses another. Everything and Arke are
//! registered beside it, each behind [`FileIndexer`]; further ones register with [`register`]. Whatever cannot
//! answer on this computer (not installed, not running, too slow) returns [`Outcome::Unavailable`], and the caller
//! falls back to the Windows index.
use crate::files::Hit;
use std::sync::{OnceLock, RwLock};

/// The id of the built-in Windows index, and what the settings say until another one is chosen.
pub const DEFAULT_ID: &str = "windows";

/// What came of asking one indexer.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// The indexer answered and found these.
    Hits(Vec<Hit>),
    /// The indexer answered and there is nothing. No need to ask another one.
    None,
    /// Not installed, not running, too slow, or refusing this query.
    Unavailable,
}

/// One way of finding files by name. Implementations live in `files` (Windows), `everything` and `arke`.
pub trait FileIndexer: Send + Sync {
    /// Stable id written in `[search] indexer` (`windows`, `everything`, `arke`).
    fn id(&self) -> &'static str;
    /// Product name shown in Settings. Not translated: these are names.
    fn name(&self) -> &'static str;
    /// Whether it can be asked on this computer at all. Quick: called while Settings is drawn.
    fn available(&self) -> bool;
    /// Finds up to `max` items. Blocks; called on a worker thread.
    fn search(&self, query: &str, max: usize) -> Outcome;

    /// The same search, but an indexer that finds things in more than one pass may call `emit` with what it has so
    /// far (each call replaces the last, and an empty list clears the rows). The default emits the answer once.
    fn stream(&self, query: &str, max: usize, emit: &mut dyn FnMut(Vec<Hit>)) -> Outcome {
        let answer = self.search(query, max);
        match &answer {
            Outcome::Hits(hits) => emit(hits.clone()),
            Outcome::None => emit(vec![]),
            Outcome::Unavailable => {}
        }
        answer
    }
}

static REGISTRY: OnceLock<RwLock<Vec<&'static dyn FileIndexer>>> = OnceLock::new();

fn add(list: &mut Vec<&'static dyn FileIndexer>, indexer: &'static dyn FileIndexer) {
    if !list.iter().any(|p| p.id() == indexer.id()) {
        list.push(indexer);
    }
}

fn registry() -> &'static RwLock<Vec<&'static dyn FileIndexer>> {
    REGISTRY.get_or_init(|| {
        let mut list: Vec<&'static dyn FileIndexer> = Vec::new();
        // Order is the order Settings offers them in; the Windows index is the default.
        add(&mut list, &crate::files::Windows);
        add(&mut list, &crate::everything::Everything);
        add(&mut list, &crate::arke::Arke);
        RwLock::new(list)
    })
}

/// Registers an indexer of one's own. Ignored when another with the same id is already registered.
pub fn register(indexer: &'static dyn FileIndexer) {
    let mut list = registry().write().unwrap_or_else(|e| e.into_inner());
    add(&mut list, indexer);
}

/// Every registered indexer, in the order Settings lists them.
pub fn all() -> Vec<&'static dyn FileIndexer> {
    registry().read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The indexer with this id, if one is registered.
pub fn get(id: &str) -> Option<&'static dyn FileIndexer> {
    registry().read().ok()?.iter().copied().find(|p| p.id() == id)
}

/// The built-in Windows index: what unknown ids fall back to and the last resort when another cannot answer.
pub fn windows() -> &'static dyn FileIndexer {
    get(DEFAULT_ID).unwrap_or(&crate::files::Windows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_is_first_and_everything_and_arke_are_registered() {
        let ids: Vec<&str> = all().iter().map(|p| p.id()).collect();
        assert_eq!(ids, ["windows", "everything", "arke"]);
        assert_eq!(windows().id(), DEFAULT_ID);
        assert_eq!(get("everything").unwrap().name(), "Everything");
        assert_eq!(get("arke").unwrap().name(), "Arke");
        assert!(get("nope").is_none());
    }
}
