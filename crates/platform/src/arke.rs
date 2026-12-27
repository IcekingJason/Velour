//! Finding files through Arke's integration API: `arke.exe --api -` with a `search` request.
//!
//! Arke is a file explorer (Koimsurai/Arke) whose whole-computer search answers from the index it keeps while it
//! runs. The request goes in on standard input as one JSON line; the reply comes back on standard output as one
//! JSON line: `{"v":1,"hits":[{"path":"...","is_dir":false,"size":12}],"more":false,"total":1}`, or
//! `{"v":1,"error":{"code":"unavailable",...}}`. Only a running Arke with whole-computer search switched on and its
//! first index built answers; anything else (not running, search off, too slow) is [`Outcome::Unavailable`], and
//! the caller falls back to the Windows index.
use crate::files::{base_name, excluded, Hit};
use crate::indexer::{FileIndexer, Outcome};
use serde::Deserialize;
use std::ffi::OsStr;
use std::io::{Read, Write};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

/// How long one query may take, process start included. Arke gives its own search 2 s; this leaves room for the
/// single-instance pipe and for starting `arke.exe`.
const TIMEOUT: Duration = Duration::from_millis(4_000);
/// The most hits one Arke `search` reply returns.
const MAX_LIMIT: usize = 1_000;

/// The indexer that asks Arke.
pub struct Arke;

impl FileIndexer for Arke {
    fn id(&self) -> &'static str {
        "arke"
    }
    fn name(&self) -> &'static str {
        "Arke"
    }
    /// Whether `arke.exe` is somewhere we look: `ARKE_EXE`, beside Smooth, the usual install folders, `PATH`.
    /// Whether Arke is running with its computer index on is only known when a query is sent.
    fn available(&self) -> bool {
        exe().is_some()
    }
    fn search(&self, query: &str, max: usize) -> Outcome {
        match ask(query, max) {
            Ok(hits) if hits.is_empty() => Outcome::None,
            Ok(hits) => Outcome::Hits(hits),
            Err(()) => Outcome::Unavailable,
        }
    }
}

/// Where `arke.exe` may be. `ARKE_EXE` names it outright; otherwise beside this program, `vendor\arke`, the
/// installer's two folders, or `PATH`.
pub fn exe() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("ARKE_EXE").map(PathBuf::from).filter(|p| p.is_file()) {
        return Some(p);
    }
    let mut names: Vec<PathBuf> = Vec::new();
    if let Ok(me) = std::env::current_exe() {
        if let Some(dir) = me.parent() {
            names.push(dir.join("arke.exe"));
            names.push(dir.join(r"vendor\arke\arke.exe"));
        }
    }
    names.push(PathBuf::from(r"C:\Program Files\Arke\arke.exe"));
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        // The installer's default for a per-user install.
        names.push(PathBuf::from(local).join(r"Programs\Arke\arke.exe"));
    }
    if let Some(path) = std::env::var_os("PATH") {
        names.extend(std::env::split_paths(&path).map(|d| d.join("arke.exe")));
    }
    names.into_iter().find(|p| p.is_file())
}

/// The request line sent to `arke.exe --api -`.
fn request(query: &str, max: usize) -> String {
    let limit = max.clamp(1, MAX_LIMIT);
    serde_json::json!({ "v": 1, "cmd": "search", "query": query, "limit": limit }).to_string()
}

/// Sends one `search` to the running Arke and brings back its hits, or `Err` when Arke is not there, did not
/// answer in time, or refused (error reply, bad output).
fn ask(query: &str, max: usize) -> Result<Vec<Hit>, ()> {
    let exe = exe().ok_or(())?;
    let mut child = Command::new(exe)
        .arg("--api")
        .arg(OsStr::new("-"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW.0)
        .spawn()
        .map_err(|_| ())?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(request(query, max).as_bytes());
        // Dropping it closes the pipe, so Arke sees the end of the request.
    }
    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(());
    };
    // Drain the pipe while Arke answers: a reply of a thousand paths is larger than the pipe buffer, and a full
    // pipe would hold Arke up until the timeout.
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.read_to_end(&mut buf);
        buf
    });
    let start = Instant::now();
    let ok = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if start.elapsed() > TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                break false;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break false;
            }
        }
    };
    let bytes = reader.join().unwrap_or_default();
    if !ok {
        return Err(());
    }
    parse(&String::from_utf8_lossy(&bytes), max)
}

#[derive(Deserialize)]
struct Reply {
    /// Only version 1 is documented; anything else is not ours to read.
    v: u8,
    #[serde(default)]
    hits: Vec<ApiHit>,
    /// Present on an error reply (`unavailable`, `bad_request`...).
    #[serde(default)]
    error: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct ApiHit {
    path: String,
    #[serde(default)]
    is_dir: bool,
}

/// Reads Arke's reply line: its hits, filtered like Everything's, or `Err` for an error reply (`unavailable`,
/// `bad_request`...) or output that is not the documented JSON.
fn parse(text: &str, max: usize) -> Result<Vec<Hit>, ()> {
    let reply: Reply = serde_json::from_str(text.trim()).map_err(|_| ())?;
    if reply.v != 1 {
        return Err(());
    }
    if reply.error.is_some() {
        return Err(());
    }
    let mut hits = Vec::new();
    for h in reply.hits {
        if hits.len() >= max {
            break;
        }
        if h.path.is_empty() || excluded(&h.path) {
            continue;
        }
        hits.push(Hit { name: base_name(&h.path), path: h.path, folder: h.is_dir });
    }
    Ok(hits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_request_is_the_documented_search_json() {
        let r: serde_json::Value = serde_json::from_str(&request("report ext:pdf", 8)).unwrap();
        assert_eq!(r["v"], 1);
        assert_eq!(r["cmd"], "search");
        assert_eq!(r["query"], "report ext:pdf");
        assert_eq!(r["limit"], 8);
        // Arke caps a reply at 1000; limit 0 would be a bad_request there.
        assert_eq!(serde_json::from_str::<serde_json::Value>(&request("x", 0)).unwrap()["limit"], 1);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&request("x", 5000)).unwrap()["limit"], 1000);
        // Quotes and non-ASCII stay JSON, not broken text.
        let r: serde_json::Value = serde_json::from_str(&request("测试 \"a\"", 8)).unwrap();
        assert_eq!(r["query"], "测试 \"a\"");
    }

    #[test]
    fn replies_become_hits_and_system_places_are_left_out() {
        let text = r#"{"v":1,"hits":[{"path":"C:\\docs\\report.pdf","is_dir":false,"size":12},{"path":"C:\\Windows\\win.ini","is_dir":false,"size":1},{"path":"C:\\Users\\me\\AppData\\x.txt","is_dir":false,"size":1},{"path":"C:\\docs\\reports","is_dir":true,"size":null}],"more":false,"total":4}"#;
        assert_eq!(
            parse(text, 8).unwrap(),
            vec![
                Hit { name: "report.pdf".into(), path: r"C:\docs\report.pdf".into(), folder: false },
                Hit { name: "reports".into(), path: r"C:\docs\reports".into(), folder: true },
            ]
        );
        assert_eq!(parse(text, 1).unwrap().len(), 1, "never more than asked for");
        // An answer with nothing is still an answer.
        assert_eq!(parse(r#"{"v":1,"hits":[],"more":false,"total":0}"#, 8).unwrap(), vec![]);
        // Error replies of every kind fall back to the Windows index, and so does anything else unexpected.
        for bad in [
            r#"{"v":1,"error":{"code":"unavailable","message":"Arke is not running"}}"#,
            r#"{"v":1,"error":{"code":"bad_request","message":"no"}}"#,
            "",
            "not json",
            r#"{"v":2,"hits":[]}"#,
        ] {
            assert!(parse(bad, 8).is_err(), "{bad}");
        }
    }
}
