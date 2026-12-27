//! What OpenCode keeps on this computer for OpenCode Go: its API keys and its Console sign-in.
//! Read-only, from the database OpenCode 2 keeps, or from the `auth.json` of older versions.
use crate::sqlite::Db;
use serde_json::Value;
use std::ffi::CStr;
use std::path::{Path, PathBuf};

/// The usage endpoint of OpenCode Go; the key goes in `Authorization: Bearer …`.
pub const USAGE: &str = "https://opencode.ai/zen/go/v1/usage";
/// Where the Console lives for a browser sign-in (`/api/go/status`).
pub const CONSOLE: &str = "https://opencode.ai/console";

/// One API key OpenCode has for OpenCode Go, with the name of its connection.
#[derive(Clone, PartialEq)]
pub struct Key {
    pub label: String,
    pub key: String,
}
/// The Console sign-in that OpenCode Go shares with OpenCode Zen.
#[derive(Clone, PartialEq)]
pub struct Console {
    pub token: String,
    pub org: String,
    pub server: String,
}
/// What OpenCode Go can be asked with. Neither field is printed anywhere.
#[derive(Clone, Default, PartialEq)]
pub struct Login {
    pub keys: Vec<Key>,
    pub console: Option<Console>,
}

/// The folder OpenCode keeps its state in: `%USERPROFILE%\.local\share\opencode`, unless told otherwise.
pub fn root() -> Option<PathBuf> {
    let data = std::env::var_os("XDG_DATA_HOME").filter(|p| !p.is_empty()).map(PathBuf::from).or_else(|| std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(".local").join("share")))?;
    Some(data.join("opencode"))
}

/// `OPENCODE_DB`, absolute or relative to the data folder, else `opencode.db` there.
fn database(root: &Path) -> Option<PathBuf> {
    let name = std::env::var_os("OPENCODE_DB").filter(|p| !p.is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("opencode.db"));
    if name.as_os_str() == ":memory:" {
        return None;
    }
    Some(if name.is_absolute() { name } else { root.join(name) })
}

/// The connections of OpenCode Go (`opencode-go`) first, then its legacy alias (`opencode`), the active
/// one first and the newest before the rest.
const CREDENTIALS: &CStr = c"
SELECT integration_id, label, value FROM credential
WHERE integration_id IN ('opencode-go', 'opencode')
ORDER BY (integration_id = 'opencode-go') DESC, COALESCE(active, 0) DESC, time_updated DESC";

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn push_key(keys: &mut Vec<Key>, label: &str, key: &str) {
    if !key.is_empty() && !keys.iter().any(|k| k.key == key) {
        keys.push(Key { label: label.to_string(), key: key.to_string() });
    }
}

fn read_console(v: &Value, now_ms: i64) -> Option<Console> {
    let token = text(v, "access");
    if token.is_empty() {
        return None;
    }
    let expires = v.get("expires").or_else(|| v.get("expiresAt")).and_then(|x| x.as_i64().or_else(|| x.as_str()?.parse().ok())).unwrap_or(0);
    // An expired token cannot be refreshed here; OpenCode refreshes it the next time it runs.
    if expires > 0 && expires <= now_ms {
        return None;
    }
    let meta = v.get("metadata");
    let field = |k: &str| meta.and_then(|m| m.get(k)).and_then(Value::as_str).unwrap_or_default().to_string();
    Some(Console { token: token.to_string(), org: field("orgID"), server: field("server") })
}

/// The API keys and sign-in OpenCode keeps for OpenCode Go. `None` when it has neither or is not here.
pub fn login() -> Option<Login> {
    let root = root()?;
    let now_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    let mut out = Login::default();
    let mut alias: Vec<Key> = vec![];
    let rows = database(&root).and_then(|p| Db::open(&p)).and_then(|db| db.rows(CREDENTIALS, 0)).unwrap_or_default();
    for row in rows {
        let Ok([integration, label, raw]) = <[String; 3]>::try_from(row) else { continue };
        let Ok(v) = serde_json::from_str::<Value>(&raw) else { continue };
        match (integration.as_str(), text(&v, "type")) {
            ("opencode-go", "key" | "api") => push_key(&mut out.keys, &label, text(&v, "key")),
            ("opencode", "key" | "api") => push_key(&mut alias, &label, text(&v, "key")),
            ("opencode", "oauth") if out.console.is_none() => out.console = read_console(&v, now_ms),
            _ => {}
        }
    }
    // OpenCode lists `opencode-go` only for an account with Go; the alias's key covers Go too.
    if out.keys.is_empty() {
        out.keys = alias;
    }
    // Versions before OpenCode 2 kept the same logins in `auth.json`.
    if out.keys.is_empty() && out.console.is_none() {
        if let Ok(raw) = std::fs::read_to_string(root.join("auth.json")) {
            if let Ok(v) = serde_json::from_str::<Value>(&raw) {
                for name in ["opencode-go", "opencode"] {
                    let Some(entry) = v.get(name) else { continue };
                    match text(entry, "type") {
                        "api" | "key" if out.keys.is_empty() => push_key(&mut out.keys, text(entry, "label"), text(entry, "key")),
                        "oauth" if out.console.is_none() => out.console = read_console(entry, now_ms),
                        _ => {}
                    }
                }
            }
        }
    }
    (!out.keys.is_empty() || out.console.is_some()).then_some(out)
}
