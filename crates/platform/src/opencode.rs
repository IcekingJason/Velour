//! What OpenCode keeps on this computer for OpenCode Go: its API keys and its Console sign-in.
//! Read-only, from the database OpenCode 2 keeps, or from the `auth.json` of older versions.
use crate::sqlite::Db;
use serde_json::Value;
use smooth_core::agents::{Agent, Phase, Source};
use std::ffi::CStr;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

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
    /// The stored token has run out. It is still kept so the account can stay on screen with its last reading.
    pub expired: bool,
}
/// What OpenCode Go can be asked with. Neither field is printed anywhere.
#[derive(Clone, Default, PartialEq)]
pub struct Login {
    pub keys: Vec<Key>,
    pub console: Option<Console>,
}

/// The session database of OpenCode, when it is on this computer.
fn agent_database() -> Option<PathBuf> {
    database(&root()?)
}

/// Changes whenever OpenCode writes something: cheap enough to ask every two seconds.
pub fn agent_stamp() -> Option<(u64, SystemTime)> {
    let db = agent_database()?;
    let m = std::fs::File::open(db.with_extension("db-wal")).or_else(|_| std::fs::File::open(&db)).ok()?.metadata().ok()?;
    Some((m.len(), m.modified().ok()?))
}

/// Sessions updated in the last two days; old runs must not keep the pill busy forever.
const AGENT_SESSIONS: &CStr = c"
SELECT id, COALESCE(title, ''), directory, COALESCE(time_idle, 0), COALESCE(time_busy, 0),
       COALESCE(idle_outcome, ''), time_updated
FROM session_v2
WHERE time_updated > ?1 AND (parent_id IS NULL OR parent_id = '') AND time_archived IS NULL
ORDER BY time_updated DESC LIMIT 80";

/// Tool name and state of the newest assistant message of one session, newest first. Only those two short strings
/// leave SQLite: tool inputs and outputs can be large, and they are not needed to know what the session is doing.
const AGENT_TOOLS: &CStr = c"
SELECT COALESCE(json_extract(data, '$.name'), ''), COALESCE(json_extract(data, '$.state.status'), '')
FROM session_part
WHERE session_id = ?1 AND type = 'tool'
  AND message_id = (SELECT id FROM session_message WHERE session_id = ?1 AND type = 'assistant' ORDER BY seq DESC LIMIT 1)
ORDER BY ordinal DESC LIMIT 12";

/// A whole day and a little, in milliseconds.
const AGENT_WINDOW_MS: i64 = 2 * 86_400_000;
/// An active session that has not written anything for this long is taken for one whose program went away.
const AGENT_STALE_MS: i64 = 15 * 60_000;

fn phase_of(name: &str, status: &str) -> Option<Phase> {
    if status != "running" && status != "pending" {
        return None;
    }
    Some(match (status, name) {
        (_, "question") => Phase::Question,
        ("pending", _) => Phase::Approval,
        _ => Phase::Working,
    })
}

#[cfg(test)]
fn tool_phase(data: &str) -> Option<Phase> {
    let v: Value = serde_json::from_str(data).ok()?;
    phase_of(v.get("name").and_then(Value::as_str).unwrap_or_default(), v.pointer("/state/status").and_then(Value::as_str)?)
}

fn project_of(directory: &str) -> String {
    directory.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or_default().trim().to_string()
}

fn opencode_phase(db: &Db, row: &SessionRow, now_ms: i64) -> Phase {
    if row.idle > 0 {
        return match row.outcome.as_str() {
            "succeeded" => Phase::Done,
            "failed" => Phase::Failed,
            _ => Phase::Idle,
        };
    }
    if row.busy == 0 {
        return Phase::Idle;
    }
    let fresh = now_ms.saturating_sub(row.updated) <= AGENT_STALE_MS;
    // The newest assistant message is still waiting on a tool: a question or a permission prompt. A question can
    // wait for the user much longer than the usual busy gap, so it stays waiting for as long as the session is in
    // the recent window; a plain running tool counts only while the session is still writing.
    if let Some(phase) = latest_tool_phase(db, &row.id) {
        if matches!(phase, Phase::Question | Phase::Approval) || fresh {
            return phase;
        }
    }
    if fresh {
        Phase::Working
    } else {
        Phase::Idle
    }
}

struct SessionRow {
    id: String,
    title: String,
    directory: String,
    idle: i64,
    busy: i64,
    outcome: String,
    updated: i64,
}

fn latest_tool_phase(db: &Db, id: &str) -> Option<Phase> {
    let parts = db.rows_text(AGENT_TOOLS, id)?;
    parts.iter().find_map(|row| match row.as_slice() {
        [name, status] => phase_of(name, status),
        _ => None,
    })
}

/// The top-level OpenCode sessions of the last two days as agents, with what each is doing now. `None` when
/// OpenCode's session database is not there at all.
pub fn agents() -> Option<Vec<Agent>> {
    let path = agent_database()?;
    let db = Db::open(&path)?;
    let now_ms = SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    let rows = db.rows(AGENT_SESSIONS, now_ms.saturating_sub(AGENT_WINDOW_MS))?;
    let mut out = vec![];
    for r in rows {
        let Ok([id, title, directory, idle, busy, outcome, updated]) = <[String; 7]>::try_from(r) else { continue };
        let row = SessionRow { id, title, directory, idle: idle.parse().unwrap_or(0), busy: busy.parse().unwrap_or(0), outcome, updated: updated.parse().unwrap_or(0) };
        let project = project_of(&row.directory);
        let clean = row.title.trim().replace(['\r', '\n'], " ");
        let name = if clean.is_empty() {
            if project.is_empty() {
                "OpenCode"
            } else {
                &project
            }
        } else {
            &clean
        };
        let phase = opencode_phase(&db, &row, now_ms);
        out.push(Agent { id: row.id, title: name.to_string(), project, run: row.busy.to_string(), phase, source: Source::OpenCode });
    }
    Some(out)
}

/// The address that opens an OpenCode session in the desktop app.
pub fn link(id: &str) -> Option<String> {
    let ok = id.len() <= 256 && id.strip_prefix("ses_").is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-')));
    ok.then(|| format!("opencode://session/{id}"))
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
    // An expired token cannot be refreshed here; OpenCode refreshes it the next time it runs. Keep it known so a
    // failed refresh keeps the last good numbers instead of looking like the account was removed.
    let expired = expires > 0 && expires <= now_ms;
    let meta = v.get("metadata");
    let field = |k: &str| meta.and_then(|m| m.get(k)).and_then(Value::as_str).unwrap_or_default().to_string();
    Some(Console { token: token.to_string(), org: field("orgID"), server: field("server"), expired })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_states_say_what_an_opencode_session_waits_for() {
        let tool = |name: &str, status: &str| format!(r#"{{"type":"tool","name":"{name}","state":{{"status":"{status}"}}}}"#);
        assert_eq!(tool_phase(&tool("shell", "running")), Some(Phase::Working));
        assert_eq!(tool_phase(&tool("question", "running")), Some(Phase::Question));
        assert_eq!(tool_phase(&tool("edit", "pending")), Some(Phase::Approval));
        assert_eq!(tool_phase(&tool("shell", "completed")), None);
        assert_eq!(tool_phase("not json"), None);
    }

    #[test]
    fn expired_console_tokens_stay_known_as_expired() {
        let entry = serde_json::json!({"access": "tok", "expires": 1000, "metadata": {"orgID": "org", "server": ""}});
        let c = read_console(&entry, 2000).unwrap();
        assert!(c.expired);
        assert_eq!((c.token.as_str(), c.org.as_str()), ("tok", "org"));
        assert!(!read_console(&entry, 500).unwrap().expired);
        assert!(read_console(&serde_json::json!({"access": ""}), 0).is_none());
    }

    #[test]
    fn session_links_and_project_names_are_clean() {
        assert_eq!(link("ses_d48a42ffaffdM1HkZdZiIhmQ6W").as_deref(), Some("opencode://session/ses_d48a42ffaffdM1HkZdZiIhmQ6W"));
        for bad in ["", "msg_1", "ses_", "ses_a/b", "ses_a?b", &"x".repeat(300)] {
            assert_eq!(link(bad), None, "{bad}");
        }
        assert_eq!(project_of(r"D:\DEV\smooth launcher\"), "smooth launcher");
        assert_eq!(project_of("D:/DEV/smooth launcher"), "smooth launcher");
        assert_eq!(project_of(""), "");
    }
}
