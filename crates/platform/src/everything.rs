//! Finding files through Everything (voidtools), when it is installed: its DLL first, its `es.exe` second.
//!
//! The DLL is asked over Everything's own message channel and answers in UTF-16, so nothing is lost on the way.
//! `es.exe` writes UTF-8 to a file, which also keeps the code page out of it. When neither answers, the caller
//! falls back to the index Windows keeps.
use crate::files::Hit;
use crate::web::decode_text;
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::core::{PCSTR, PCWSTR};
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

/// What came of asking Everything.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Everything answered, and found these.
    Hits(Vec<Hit>),
    /// Everything answered, and there is nothing. No need to ask the Windows index.
    None,
    /// Not installed, not running, or too slow to answer.
    Unavailable,
}

const REQUEST_FULL_PATH_AND_FILE_NAME: u32 = 0x0000_0004;
const REQUEST_ATTRIBUTES: u32 = 0x0000_0100;
/// FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM.
const HIDDEN_OR_SYSTEM: u32 = 0x6;
/// How long `es.exe` may take before it is killed. It hangs when Everything is not running.
const ES_TIMEOUT: Duration = Duration::from_millis(800);

#[allow(non_snake_case)]
struct Api {
    SetSearchW: unsafe extern "system" fn(PCWSTR),
    SetMax: unsafe extern "system" fn(u32),
    SetRequestFlags: unsafe extern "system" fn(u32),
    QueryW: unsafe extern "system" fn(i32) -> i32,
    GetNumResults: unsafe extern "system" fn() -> u32,
    IsFolderResult: unsafe extern "system" fn(u32) -> i32,
    GetResultAttributes: unsafe extern "system" fn(u32) -> u32,
    GetResultFullPathNameW: unsafe extern "system" fn(u32, *mut u16, u32) -> u32,
    GetLastError: unsafe extern "system" fn() -> u32,
    CleanUp: unsafe extern "system" fn(),
}

static API: OnceLock<Option<Api>> = OnceLock::new();
/// The SDK keeps one query in its shared state, so two searches at once would mix their words.
static QUERY: Mutex<()> = Mutex::new(());

fn utf16(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// One exported function, taken as the type the table declares for it.
unsafe fn export<T: Copy>(h: HMODULE, name: &str) -> Option<T> {
    let mut bytes = name.as_bytes().to_vec();
    bytes.push(0);
    let addr = GetProcAddress(h, PCSTR(bytes.as_ptr()))? as *mut c_void;
    // SAFETY: every caller names a function with the signature `T` it declares in `Api`.
    Some(unsafe { std::mem::transmute_copy::<*mut c_void, T>(&addr) })
}

unsafe fn resolve(h: HMODULE) -> Option<Api> {
    Some(Api {
        SetSearchW: export(h, "Everything_SetSearchW")?,
        SetMax: export(h, "Everything_SetMax")?,
        SetRequestFlags: export(h, "Everything_SetRequestFlags")?,
        QueryW: export(h, "Everything_QueryW")?,
        GetNumResults: export(h, "Everything_GetNumResults")?,
        IsFolderResult: export(h, "Everything_IsFolderResult")?,
        GetResultAttributes: export(h, "Everything_GetResultAttributes")?,
        GetResultFullPathNameW: export(h, "Everything_GetResultFullPathNameW")?,
        GetLastError: export(h, "Everything_GetLastError")?,
        CleanUp: export(h, "Everything_CleanUp")?,
    })
}

/// Loads `Everything64.dll` once: from beside the program, or from where Everything installs it.
fn api() -> Option<&'static Api> {
    API.get_or_init(|| {
        let mut names: Vec<PathBuf> = vec![PathBuf::from(r"C:\Program Files\Everything\Everything64.dll"), PathBuf::from(r"C:\Program Files (x86)\Everything\Everything64.dll")];
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                names.insert(0, dir.join("Everything64.dll"));
                names.insert(1, dir.join(r"vendor\everything-sdk\Everything64.dll"));
            }
        }
        // A bare name goes through the usual search order, which includes the folder of the program.
        names.push(PathBuf::from("Everything64.dll"));
        for name in names {
            let wide = utf16(&name.to_string_lossy());
            if let Ok(h) = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) } {
                if let Some(a) = unsafe { resolve(h) } {
                    return Some(a);
                }
            }
        }
        None
    })
    .as_ref()
}

fn sdk(query: &str, max: usize, include_hidden: bool) -> Outcome {
    let Ok(_guard) = QUERY.lock() else { return Outcome::Unavailable };
    let Some(api) = api() else { return Outcome::Unavailable };
    unsafe {
        (api.SetMax)(max.min(u32::MAX as usize) as u32);
        (api.SetRequestFlags)(REQUEST_FULL_PATH_AND_FILE_NAME | REQUEST_ATTRIBUTES);
        let wq = utf16(query);
        (api.SetSearchW)(PCWSTR(wq.as_ptr()));
        // TRUE: wait for Everything's answer. It returns 0 at once when Everything is not running.
        if (api.QueryW)(1) == 0 {
            let _ = (api.GetLastError)();
            (api.CleanUp)();
            return Outcome::Unavailable;
        }
        let n = (api.GetNumResults)();
        let mut hits = vec![];
        let mut buf: Vec<u16> = vec![0; 1024];
        for i in 0..n {
            let mut len = (api.GetResultFullPathNameW)(i, buf.as_mut_ptr(), buf.len() as u32);
            if len as usize > buf.len() {
                buf.resize(len as usize + 1, 0);
                len = (api.GetResultFullPathNameW)(i, buf.as_mut_ptr(), buf.len() as u32);
            }
            if len == 0 {
                continue;
            }
            let path = wide_to_string(&buf[..len as usize]);
            if excluded(&path) || !include_hidden && (api.GetResultAttributes)(i) & HIDDEN_OR_SYSTEM != 0 {
                continue;
            }
            let folder = (api.IsFolderResult)(i) != 0 || std::fs::metadata(&path).map(|m| m.is_dir()).unwrap_or(false);
            hits.push(Hit { name: base_name(&path), path, folder });
            if hits.len() >= max {
                break;
            }
        }
        (api.CleanUp)();
        if hits.is_empty() {
            Outcome::None
        } else {
            Outcome::Hits(hits)
        }
    }
}

/// What programs keep to themselves, and the system: no use in a list of files somebody typed a few letters for.
fn excluded(path: &str) -> bool {
    let l = path.to_lowercase().replace('/', "\\");
    const PREFIXES: [&str; 4] = [r"c:\windows\", r"c:\windows.old\", r"c:\program files\windowsapps\", r"c:\programdata\microsoft\windows\"];
    const PARTS: [&str; 3] = [r"\appdata\", r"\$recycle.bin\", r"\system volume information\"];
    PREFIXES.iter().any(|p| l.starts_with(p)) || PARTS.iter().any(|p| l.contains(p))
}

fn base_name(path: &str) -> String {
    path.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or(path).to_string()
}

fn find_es() -> Option<PathBuf> {
    for c in [r"C:\Program Files\Everything\es.exe", r"C:\Program Files (x86)\Everything\es.exe"] {
        let p = PathBuf::from(c);
        if p.is_file() {
            return Some(p);
        }
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join("es.exe")).find(|p| p.is_file())
}

/// `es.exe` with a file for its output, killed if it takes longer than `ES_TIMEOUT`.
fn es_query(es: &Path, query: &str, max: usize, include_hidden: bool) -> Result<Vec<Hit>, ()> {
    static SERIAL: Mutex<()> = Mutex::new(());
    let _guard = SERIAL.lock().map_err(|_| ())?;
    let out_path = std::env::temp_dir().join(format!("smooth-es-{}-{}.txt", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)));
    let mut child = std::process::Command::new(es)
        .args(["-n", &max.to_string(), "-export-txt"])
        .arg(&out_path)
        .args(["-utf8-bom", query])
        .creation_flags(CREATE_NO_WINDOW.0)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|_| ())?;
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) if start.elapsed() > ES_TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_file(&out_path);
                return Err(());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(15)),
            Err(_) => {
                let _ = child.kill();
                let _ = std::fs::remove_file(&out_path);
                return Err(());
            }
        }
    };
    if !status.success() {
        let _ = std::fs::remove_file(&out_path);
        return Err(());
    }
    let bytes = std::fs::read(&out_path).unwrap_or_default();
    let _ = std::fs::remove_file(&out_path);
    Ok(hits_from_lines(&decode_text(&bytes), max, include_hidden))
}

fn hits_from_lines(text: &str, max: usize, include_hidden: bool) -> Vec<Hit> {
    let mut hits = vec![];
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if excluded(line) {
            continue;
        }
        use std::os::windows::fs::MetadataExt;
        let meta = std::fs::metadata(line).ok();
        if !include_hidden && meta.as_ref().is_some_and(|m| m.file_attributes() & HIDDEN_OR_SYSTEM != 0) {
            continue;
        }
        hits.push(Hit { name: base_name(line), path: line.to_string(), folder: meta.is_some_and(|m| m.is_dir()) });
        if hits.len() >= max {
            break;
        }
    }
    hits
}

fn es(query: &str, max: usize, include_hidden: bool) -> Outcome {
    let Some(es) = find_es() else { return Outcome::Unavailable };
    let q = query.to_lowercase();
    let Ok(hits) = es_query(&es, &q, max, include_hidden) else { return Outcome::Unavailable };
    if !hits.is_empty() {
        return Outcome::Hits(hits);
    }
    // Missing letters or a letter too many: every letter in order with anything between.
    let loose: String = q.chars().map(|c| format!("{c}*")).collect();
    if let Ok(hits) = es_query(&es, &loose, max, include_hidden) {
        if !hits.is_empty() {
            return Outcome::Hits(hits);
        }
    }
    // Two neighbours swapped: the usual kind of typo that keeping the order cannot forgive.
    let chars: Vec<char> = q.chars().collect();
    if (3..=16).contains(&chars.len()) {
        for i in 0..chars.len() - 1 {
            let mut v = chars.clone();
            v.swap(i, i + 1);
            if let Ok(hits) = es_query(&es, &v.into_iter().collect::<String>(), max, include_hidden) {
                if !hits.is_empty() {
                    return Outcome::Hits(hits);
                }
            }
        }
    }
    Outcome::None
}

/// Everything's answer for `query`: its DLL when it is there, `es.exe` when it is not.
pub fn search(query: &str, max: usize, include_hidden: bool) -> Outcome {
    match sdk(query, max, include_hidden) {
        Outcome::Unavailable => es(query, max, include_hidden),
        answer => answer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn system_places_are_left_out() {
        assert!(excluded(r"C:\Windows\System32\notepad.exe"));
        assert!(excluded(r"C:\Users\me\AppData\Roaming\x.txt"));
        assert!(excluded(r"D:\$Recycle.Bin\1.txt"));
        assert!(!excluded(r"C:\Users\me\Documents\report.txt"));
        assert_eq!(base_name(r"C:\Users\me\Folder\"), "Folder");
        assert_eq!(base_name("D:/a/b.txt"), "b.txt");
    }
    #[test]
    fn es_output_is_filtered_and_counted() {
        let text = "C:\\Windows\\win.ini\nC:\\Users\\me\\a.txt\nC:\\Users\\me\\b.txt\n";
        let hits = hits_from_lines(text, 1, true);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].name, "a.txt");
    }
}
