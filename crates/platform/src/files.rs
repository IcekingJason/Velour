//! Finding files through an index that is there already. Nothing is indexed here.
mod everything;
pub use everything::search as everything;

use crate::indexer::{FileIndexer, Outcome};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::Arc;
use windows::core::*;
use windows::Storage::Search::*;
use windows::Storage::*;
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::Storage::FileSystem::{FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification, FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE};
use windows::Win32::System::Threading::{CreateEventW, SetEvent, WaitForMultipleObjects, INFINITE};

/// Somebody watches a folder for as long as this is kept.
pub struct Watch(Arc<OwnedHandle>);
impl Drop for Watch {
    fn drop(&mut self) {
        unsafe {
            let _ = SetEvent(HANDLE(self.0.as_raw_handle()));
        }
    }
}
/// Reports whenever something in a folder is written, renamed or deleted; sleeps in between.
pub fn watch(dir: &std::path::Path, mut post: impl FnMut() + Send + 'static) -> Option<Watch> {
    let end = Arc::new(unsafe { OwnedHandle::from_raw_handle(CreateEventW(None, true, false, None).ok()?.0) });
    let (dir, kept) = (HSTRING::from(dir.as_os_str()), Watch(end.clone()));
    crate::util::thread("files-watch", move || unsafe {
        let Ok(h) = FindFirstChangeNotificationW(&dir, false, FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_LAST_WRITE) else { return };
        while WaitForMultipleObjects(&[HANDLE(end.as_raw_handle()), h], false, INFINITE).0 == WAIT_OBJECT_0.0 + 1 {
            // Asked for again first, so that nothing is missed in between.
            let more = FindNextChangeNotification(h).is_ok();
            post();
            if !more {
                break;
            }
        }
        let _ = FindCloseChangeNotification(h);
    });
    Some(kept)
}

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
        let mut hits = match search(query, max) {
            Ok(h) => h,
            Err(_) => return Outcome::Unavailable,
        };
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
        let mut hits = match search(query, max) {
            Ok(h) => h,
            // The Windows Search service is stopped, disabled or unreachable: the caller falls back to a direct scan.
            Err(_) => return Outcome::Unavailable,
        };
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
const OF_NO_USE: [&str; 5] = [r"\appdata\", r"\start menu\", r"\node_modules\", r"\.git\", r"\__pycache__\"];
fn of_use(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    !path.is_empty() && !OF_NO_USE.iter().any(|p| path.contains(p))
}

fn home() -> Option<String> {
    std::env::var("USERPROFILE").ok().filter(|h| !h.is_empty())
}
/// What was typed, without the signs that mean something in a question.
fn words(query: &str) -> impl Iterator<Item = String> + '_ {
    query.split_whitespace().map(|w| w.replace(['"', '*', '(', ')', ':', '\0'], "")).filter(|w| !w.is_empty())
}
/// The question to the index: every word somewhere in the name.
fn names(query: &str) -> Option<String> {
    let names = words(query).map(|w| format!("System.FileName:~=\"{w}\"")).collect::<Vec<_>>().join(" AND ");
    (!names.is_empty()).then_some(names)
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
    // More than needed, as the folders of programs can fill the first ones.
    let items = dir.CreateItemQueryWithOptions(&o)?.GetItemsAsync(0, 4 * max as u32)?.join()?;
    Ok(items
        .into_iter()
        .filter_map(|i| Some(Hit { name: i.Name().ok()?.to_string(), path: i.Path().ok()?.to_string(), folder: i.IsOfType(StorageItemTypes::Folder).unwrap_or(false) }))
        .filter(|h| of_use(&h.path))
        .take(max)
        .collect())
}

/// Last resort when neither a chosen indexer nor the Windows Search service answers: look through the user's own
/// folders for names that contain every word, without an index. Bounded in time and number of entries so the Search
/// panel stays responsive.
pub fn local(query: &str, max: usize) -> Vec<Hit> {
    use std::collections::VecDeque;
    let words: Vec<String> = words(query).map(|w| w.to_lowercase()).collect();
    if words.is_empty() || max == 0 {
        return vec![];
    }
    let Some(home) = home() else { return vec![] };
    let roots = ["Desktop", "Documents", "Downloads", "Pictures", "Music", "Videos"].map(|d| std::path::Path::new(&home).join(d));
    let mut queue: VecDeque<std::path::PathBuf> = roots.into_iter().filter(|p| p.is_dir()).collect();
    let mut hits = vec![];
    let start = std::time::Instant::now();
    let mut seen = 0usize;
    while let Some(dir) = queue.pop_front() {
        if hits.len() >= max || seen >= 40_000 || start.elapsed() > std::time::Duration::from_millis(600) {
            break;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            seen += 1;
            if seen > 40_000 || start.elapsed() > std::time::Duration::from_millis(600) {
                break;
            }
            let path = entry.path();
            let Ok(ft) = entry.file_type() else { continue };
            if ft.is_symlink() {
                continue;
            }
            let path_text = path.to_string_lossy();
            if excluded(&path_text) || !of_use(&path_text) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let low = name.to_lowercase();
            if ft.is_dir() {
                // Hidden folders and build trees are noise in a fallback scan.
                if !name.starts_with('.') && name != "node_modules" {
                    queue.push_back(path.clone());
                }
            }
            if words.iter().all(|w| low.contains(w)) {
                hits.push(Hit { name, path: path_text.into_owned(), folder: ft.is_dir() });
                if hits.len() >= max {
                    break;
                }
            }
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    #[test]
    fn watches_a_folder_until_nobody_wants_to_know() {
        use std::sync::mpsc::{channel, RecvTimeoutError};
        let dir = std::env::temp_dir().join(format!("smooth-watch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (tx, rx) = channel();
        let watch = super::watch(&dir, move || tx.send(()).unwrap_or_default());
        // It takes a moment until somebody looks.
        let heard = (0..100).any(|i| {
            std::fs::write(dir.join("a.json"), i.to_string()).unwrap();
            rx.recv_timeout(std::time::Duration::from_millis(100)).is_ok()
        });
        assert!(heard);
        drop(watch);
        // The thread has gone, and what it had to tell with it.
        let end = std::iter::repeat_with(|| rx.recv_timeout(std::time::Duration::from_secs(20))).find_map(|r| r.err());
        assert_eq!(end, Some(RecvTimeoutError::Disconnected));
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn leaves_out_what_programs_keep_for_themselves() {
        for p in [r"D:\app\node_modules\.bin\tsc.cmd", r"C:\Users\me\AppData\Local\Temp\x.txt", r"C:\repo\.git\HEAD", r"C:\py\__pycache__\a.pyc", ""] {
            assert!(!super::of_use(p), "{p}");
        }
        assert!([r"C:\Users\me\Desktop\.gitignore", r"C:\Users\me\Documents\node_modules.txt"].iter().all(|p| super::of_use(p)));
    }
}
