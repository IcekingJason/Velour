//! Bookmarks already on this PC, for Search: Chromium-based browsers (Edge, Chrome, Brave, Chromium, Vivaldi,
//! Opera), Firefox and a few forks. Each source is read only after the user explicitly switches that browser on;
//! nothing leaves the computer.
use smooth_core::sites::{SiteLink, BOOKMARK_SOURCES};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// How many bookmarks Search keeps. Enough for every everyday favorite without making matching slow.
pub const MAX: usize = 800;

/// Bookmarks that can be opened over http(s), from only the browser sources named in `sources`. Empty `sources`
/// reads nothing at all.
pub fn load(sources: &[String]) -> Vec<SiteLink> {
    let mut out = Vec::new();
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let roam = std::env::var_os("APPDATA").map(PathBuf::from);
    for (id, _) in BOOKMARK_SOURCES {
        if !sources.iter().any(|s| s.as_str() == *id) {
            continue;
        }
        match *id {
            "edge" => read_chromium(&local, r"Microsoft\Edge\User Data", &mut out),
            "chrome" => read_chromium(&local, r"Google\Chrome\User Data", &mut out),
            "brave" => read_chromium(&local, r"BraveSoftware\Brave-Browser\User Data", &mut out),
            "chromium" => read_chromium(&local, r"Chromium\User Data", &mut out),
            "vivaldi" => read_chromium(&local, r"Vivaldi\User Data", &mut out),
            "opera" => read_chromium(&roam, r"Opera Software\Opera Stable", &mut out),
            "opera-gx" => read_chromium(&roam, r"Opera Software\Opera GX Stable", &mut out),
            "firefox" => read_firefox(&roam, r"Mozilla\Firefox\Profiles", &mut out),
            "librewolf" => read_firefox(&roam, r"LibreWolf\Profiles", &mut out),
            "waterfox" => read_firefox(&roam, r"Waterfox\Profiles", &mut out),
            _ => {}
        }
    }
    tidy(out)
}

fn read_chromium(root: &Option<PathBuf>, rel: &str, out: &mut Vec<SiteLink>) {
    let Some(root) = root else { return };
    for path in chromium_files(&root.join(rel)) {
        if let Ok(text) = std::fs::read_to_string(&path) {
            let _ = chromium(&text, out);
        }
    }
}

fn read_firefox(root: &Option<PathBuf>, rel: &str, out: &mut Vec<SiteLink>) {
    let Some(root) = root else { return };
    for path in firefox_files(&root.join(rel)) {
        out.extend(firefox(&path));
    }
}

fn make(name: String, url: String) -> Option<SiteLink> {
    let mut link = SiteLink { name, url, aliases: vec![], tags: vec![] };
    link.tidy().then_some(link)
}

fn tidy(links: Vec<SiteLink>) -> Vec<SiteLink> {
    let mut seen = HashSet::new();
    links
        .into_iter()
        .filter_map(|mut link| {
            if !link.tidy() || !seen.insert(link.url.to_ascii_lowercase()) {
                return None;
            }
            Some(link)
        })
        .take(MAX)
        .collect()
}

/// Chromium browsers keep their favorites in `User Data\<profile>\Bookmarks`; Opera keeps them in its profile folder.
fn chromium_files(base: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let direct = base.join("Bookmarks");
    if direct.is_file() {
        files.push(direct);
    }
    let Ok(entries) = std::fs::read_dir(base) else { return files };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name != "Default" && !name.starts_with("Profile ") {
            continue;
        }
        let path = entry.path().join("Bookmarks");
        if path.is_file() {
            files.push(path);
        }
    }
    files
}

fn firefox_files(profiles: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let Ok(entries) = std::fs::read_dir(profiles) else { return files };
    for entry in entries.flatten() {
        let path = entry.path().join("places.sqlite");
        if path.is_file() {
            files.push(path);
        }
    }
    files
}

/// Walks a Chromium `Bookmarks` file: `roots` holds the bookmark bar, other bookmarks and synced folders, each a
/// folder with children. Every `type: url` entry becomes a link; folders are searched in turn.
fn chromium(text: &str, out: &mut Vec<SiteLink>) -> Result<(), serde_json::Error> {
    let doc: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))?;
    let Some(roots) = doc.get("roots") else { return Ok(()) };
    if let Some(map) = roots.as_object() {
        for node in map.values() {
            walk(node, out);
        }
    } else {
        walk(roots, out);
    }
    Ok(())
}

fn walk(node: &serde_json::Value, out: &mut Vec<SiteLink>) {
    if let Some(url) = node.get("url").and_then(|v| v.as_str()) {
        let name = node.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if let Some(link) = make(name, url.to_string()) {
            out.push(link);
        }
    }
    if let Some(children) = node.get("children").and_then(|v| v.as_array()) {
        for child in children {
            walk(child, out);
        }
    }
}

/// Reads Firefox's `places.sqlite`: bookmarks are rows of `moz_bookmarks` whose `fk` names a place.
fn firefox(path: &Path) -> Vec<SiteLink> {
    let Some(db) = crate::sqlite::Db::open(path) else { return vec![] };
    let sql = c"SELECT COALESCE(b.title, ''), p.url FROM moz_bookmarks b JOIN moz_places p ON p.id = b.fk WHERE b.type = 1 AND (p.url LIKE 'http://%' OR p.url LIKE 'https://%')";
    let Some(rows) = db.rows(sql, 0) else { return vec![] };
    rows.into_iter()
        .filter_map(|row| {
            let name = row.first().cloned().unwrap_or_default();
            let url = row.get(1).cloned()?;
            make(name, url)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chromium_bookmarks_are_read_recursively_and_filtered() {
        let json = r#"{
            "roots": {
                "bookmark_bar": {
                    "type": "folder", "name": "Bar",
                    "children": [
                        {"type": "url", "name": "Rust", "url": "https://www.rust-lang.org/"},
                        {"type": "folder", "name": "Tools", "children": [
                            {"type": "url", "name": "", "url": "https://docs.rs"},
                            {"type": "url", "name": "Script", "url": "javascript:alert(1)"},
                            {"type": "url", "name": "Local", "url": "file:///C:/x.txt"}
                        ]}
                    ]
                },
                "other": {"type": "folder", "name": "Other", "children": [
                    {"type": "url", "name": "Rust again", "url": "https://www.rust-lang.org/"}
                ]}
            }
        }"#;
        let mut out = Vec::new();
        chromium(json, &mut out).unwrap();
        let out = tidy(out);
        assert_eq!(out.len(), 2);
        assert_eq!((out[0].name.as_str(), out[0].url.as_str()), ("Rust", "https://www.rust-lang.org/"));
        assert_eq!((out[1].name.as_str(), out[1].url.as_str()), ("docs.rs", "https://docs.rs"));
    }

    #[test]
    fn no_source_reads_nothing_and_every_source_is_known() {
        assert!(load(&[]).is_empty());
        let ids: Vec<&str> = BOOKMARK_SOURCES.iter().map(|s| s.0).collect();
        for want in ["edge", "chrome", "firefox", "brave", "chromium", "vivaldi", "opera", "opera-gx", "librewolf", "waterfox"] {
            assert!(ids.contains(&want), "{want}");
        }
    }

    #[test]
    fn bookmarks_cap_out_and_ignore_junk() {
        let mut links: Vec<SiteLink> = (0..MAX + 10).map(|i| SiteLink { name: format!("Site {i}"), url: format!("https://example.com/{i}"), aliases: vec![], tags: vec![] }).collect();
        links.push(SiteLink { name: "Bad".into(), url: "not a url".into(), aliases: vec![], tags: vec![] });
        assert_eq!(tidy(links).len(), MAX);
    }
}
