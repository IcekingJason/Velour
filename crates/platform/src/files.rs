//! Finding files through the index Windows already keeps. Nothing is indexed here.
use crate::indexer::{FileIndexer, Outcome};
use windows::core::*;
use windows::Storage::Search::*;
use windows::Storage::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub name: String,
    pub path: String,
    pub folder: bool,
}

/// What programs keep to themselves, and the system: no use in a list of files somebody typed a few letters for.
pub(crate) fn excluded(path: &str) -> bool {
    let l = path.to_lowercase().replace('/', "\\");
    const PREFIXES: [&str; 4] = [r"c:\windows\", r"c:\windows.old\", r"c:\program files\windowsapps\", r"c:\programdata\microsoft\windows\"];
    const PARTS: [&str; 3] = [r"\appdata\", r"\$recycle.bin\", r"\system volume information\"];
    PREFIXES.iter().any(|p| l.starts_with(p)) || PARTS.iter().any(|p| l.contains(p))
}

pub(crate) fn base_name(path: &str) -> String {
    path.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or(path).to_string()
}

/// The built-in indexer: Windows Search. First the user's own folder, then the other fixed disks for those who
/// let Windows index more, so the first rows can show before the disks have answered.
pub struct Windows;

impl FileIndexer for Windows {
    fn id(&self) -> &'static str {
        "windows"
    }
    fn name(&self) -> &'static str {
        "Windows Search"
    }
    fn available(&self) -> bool {
        true
    }
    fn search(&self, query: &str, max: usize) -> Outcome {
        let mut hits = search(query, max).unwrap_or_default();
        if hits.len() < max {
            hits.extend(elsewhere(query, max - hits.len()));
        }
        if hits.is_empty() {
            Outcome::None
        } else {
            Outcome::Hits(hits)
        }
    }
    fn stream(&self, query: &str, max: usize, emit: &mut dyn FnMut(Vec<Hit>)) -> Outcome {
        let mut hits = search(query, max).unwrap_or_default();
        // What the user's own folder has, at once; the other disks may take a moment longer.
        emit(hits.clone());
        if hits.len() < max {
            let more = elsewhere(query, max - hits.len());
            if !more.is_empty() {
                hits.extend(more);
                emit(hits.clone());
            }
        }
        if hits.is_empty() {
            Outcome::None
        } else {
            Outcome::Hits(hits)
        }
    }
}

/// Files and folders under the user's profile whose name contains every word of `query`.
pub fn search(query: &str, max: usize) -> Result<Vec<Hit>> {
    let Some((home, names)) = home().zip(names(query)) else { return Ok(vec![]) };
    find(&home, &names, max)
}
/// The same everywhere else, for those who let Windows index more than their own folders. A disk it does not index has
/// nothing to say, and says so at once.
pub fn elsewhere(query: &str, max: usize) -> Vec<Hit> {
    let Some((home, names)) = home().zip(names(query)) else { return vec![] };
    let filter = format!("{names} AND NOT System.ItemPathDisplay:~<\"{home}\\\"");
    let mut out = vec![];
    for disk in crate::stats::fixed() {
        if out.len() < max {
            out.extend(find(&format!("{disk}:\\"), &filter, max - out.len()).unwrap_or_default());
        }
    }
    out
}

/// What programs keep for themselves, and shortcuts to apps, which are found as apps.
const OF_NO_USE: [&str; 2] = [r"\AppData\", r"\Start Menu\"];

fn home() -> Option<String> {
    std::env::var("USERPROFILE").ok().filter(|h| !h.is_empty())
}
/// The question to the index: every word somewhere in the name.
fn names(query: &str) -> Option<String> {
    let words: Vec<String> = query.split_whitespace().map(|w| w.replace(['"', '*', '(', ')', ':'], "")).filter(|w| !w.is_empty()).collect();
    (!words.is_empty()).then(|| words.iter().map(|w| format!("System.FileName:~=\"{w}\"")).collect::<Vec<_>>().join(" AND "))
}
fn find(dir: &str, filter: &str, max: usize) -> Result<Vec<Hit>> {
    let o = QueryOptions::new()?;
    o.SetFolderDepth(FolderDepth::Deep)?;
    o.SetIndexerOption(IndexerOption::OnlyUseIndexer)?;
    o.SetUserSearchFilter(&HSTRING::from(filter))?;
    let sort = o.SortOrder()?;
    sort.Clear()?;
    sort.Append(&SortEntry { PropertyName: h!("System.DateModified").clone(), AscendingOrder: false })?;
    let dir = StorageFolder::GetFolderFromPathAsync(&HSTRING::from(dir))?.join()?;
    let items = dir.CreateItemQueryWithOptions(&o)?.GetItemsAsync(0, max as u32)?.join()?;
    Ok(items
        .into_iter()
        .filter_map(|i| Some(Hit { name: i.Name().ok()?.to_string(), path: i.Path().ok()?.to_string(), folder: i.IsOfType(StorageItemTypes::Folder).unwrap_or(false) }))
        .filter(|h| !h.path.is_empty() && !OF_NO_USE.iter().any(|p| h.path.contains(p)))
        .collect())
}
