//! The sessions of OpenCode, from the database it keeps on this computer. Nothing is written there.
use crate::sqlite::Db;
use smooth_core::agents::{Agent, Maker, Row};
use std::ffi::{CStr, CString};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Its database, if OpenCode has been used on this computer.
pub fn database() -> Option<PathBuf> {
    let dir = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let data = dir("XDG_DATA_HOME").or_else(|| Some(dir("USERPROFILE")?.join(r".local\share")))?;
    Some(data.join(r"opencode\opencode.db")).filter(|f| f.is_file())
}
/// Changes whenever something was written.
pub fn stamp(db: &Path) -> Option<(u64, SystemTime)> {
    // New entries go to a second file first. The time in the folder lags behind, only an open file tells the real one.
    let m = File::open(db.with_extension("db-wal")).or_else(|_| File::open(db)).ok()?.metadata().ok()?;
    Some((m.len(), m.modified().ok()?))
}

/// Since version 2 a session says itself how it goes. `?1` is now, in thousandths of a second. Whoever crashes says nothing any more, so
/// a run has to have been heard of within half a day.
const SESSIONS: &str = "
s AS (SELECT *, COALESCE(time_busy > COALESCE(time_idle, 0), 0) AND time_updated > ?1 - 43200000 AS busy FROM session_v2
  WHERE time_updated > ?1 - 172800000 AND time_archived IS NULL)
SELECT id, title, directory, parent_id, time_busy,
  CASE WHEN busy THEN 'running' WHEN idle_outcome = 'succeeded' THEN 'completed' WHEN idle_outcome = 'failed' THEN 'failed' END,
  CASE WHEN busy AND EXISTS (SELECT 1 FROM session_part p WHERE p.session_id = s.id AND p.type = 'tool'
    AND json_extract(p.data, '$.name') = 'question' AND json_extract(p.data, '$.state.status') = 'running') THEN 'user_input' END
FROM s";
/// Before that only its last message tells. One that ends with the use of a tool is followed by another. After half an hour without a word
/// nothing goes on any more, but a question can wait for half a day.
const OLDER: &str = "
s AS (SELECT s.*, m.id AS last, m.data, json_extract(m.data, '$.error.name') AS error,
    COALESCE((SELECT MAX(p.time_updated) FROM part p WHERE p.message_id = m.id), m.time_created) AS heard
  FROM session s LEFT JOIN message m ON m.id = (SELECT n.id FROM message n WHERE n.session_id = s.id ORDER BY n.time_created DESC, n.id DESC LIMIT 1)
  WHERE s.time_updated > ?1 - 172800000 AND s.time_archived IS NULL)
SELECT id, title, directory, parent_id, last,
  CASE WHEN error = 'MessageAbortedError' THEN '' WHEN error IS NOT NULL THEN 'failed'
    WHEN json_extract(data, '$.time.completed') IS NOT NULL AND COALESCE(json_extract(data, '$.finish'), '') NOT IN ('tool-calls', 'unknown') THEN 'completed'
    WHEN heard > ?1 - 1800000 THEN 'running' END,
  CASE WHEN heard > ?1 - 43200000 AND EXISTS (SELECT 1 FROM part p WHERE p.message_id = last
    AND json_extract(p.data, '$.tool') = 'question' AND json_extract(p.data, '$.state.status') = 'running') THEN 'user_input' END
FROM s";

/// `None` when there is no such database, or one of a version this does not understand.
pub fn read(db: &Path) -> Option<Vec<Row>> {
    sessions(&Db::open(db)?, "", crate::util::now() * 1000)
}
/// `tables`: takes the place of those in the database.
fn sessions(db: &Db, tables: &str, now: i64) -> Option<Vec<Row>> {
    let ask = |what: &str| db.rows(&CString::new(format!("WITH {tables}{what}")).ok()?, now);
    // After an update both are there, but only one is still written to.
    let rows = ask(SESSIONS).filter(|r| !r.is_empty()).or_else(|| ask(OLDER))?;
    let row = |v: Vec<String>| {
        let [id, title, directory, parent, run, status, request] = <[String; 7]>::try_from(v).ok()?;
        let project = directory.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or_default().to_string();
        let title = if title.trim().is_empty() { "OpenCode".into() } else { title };
        Some(Row { id, title, project, parent, run, status, request, ..Default::default() })
    };
    rows.into_iter().map(row).collect()
}

/// The sessions of OpenCode as agents, or `None` when its database is not here.
pub fn agents() -> Option<Vec<Agent>> {
    let db = database()?;
    let rows = read(&db)?;
    Some(smooth_core::agents::agents(&rows, Maker::OpenCode))
}

/// The address that shows a session in the app of OpenCode, or in OpenChamber.
pub fn link(app: &str, session: &str) -> String {
    let id = smooth_core::search::encode(session);
    if app.starts_with("OpenChamber") {
        format!("openchamber://session/{id}?host=local")
    } else {
        format!("opencode://session/{id}")
    }
}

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

/// The folder OpenCode keeps its state in: `%USERPROFILE%\.local\share\opencode`, unless told otherwise.
pub fn root() -> Option<PathBuf> {
    let data = std::env::var_os("XDG_DATA_HOME").filter(|p| !p.is_empty()).map(PathBuf::from).or_else(|| std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(".local").join("share")))?;
    Some(data.join("opencode"))
}

/// `OPENCODE_DB`, absolute or relative to the data folder, else `opencode.db` there.
fn credential_database(root: &Path) -> Option<PathBuf> {
    let name = std::env::var_os("OPENCODE_DB").filter(|p| !p.is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("opencode.db"));
    if name.as_os_str() == ":memory:" {
        return None;
    }
    Some(if name.is_absolute() { name } else { root.join(name) })
}

/// Changes whenever OpenCode writes something: cheap enough to ask every two seconds.
pub fn agent_stamp() -> Option<(u64, SystemTime)> {
    database().and_then(|db| stamp(&db))
}

/// The connections of OpenCode Go (`opencode-go`) first, then its legacy alias (`opencode`), the active
/// one first and the newest before the rest.
const CREDENTIALS: &CStr = c"
SELECT integration_id, label, value FROM credential
WHERE integration_id IN ('opencode-go', 'opencode')
ORDER BY (integration_id = 'opencode-go') DESC, COALESCE(active, 0) DESC, time_updated DESC";

fn cred_text<'a>(v: &'a serde_json::Value, key: &str) -> &'a str {
    v.get(key).and_then(serde_json::Value::as_str).unwrap_or_default()
}

fn push_key(keys: &mut Vec<Key>, label: &str, key: &str) {
    if !key.is_empty() && !keys.iter().any(|k| k.key == key) {
        keys.push(Key { label: label.to_string(), key: key.to_string() });
    }
}

fn read_console(v: &serde_json::Value, now_ms: i64) -> Option<Console> {
    let token = cred_text(v, "access");
    if token.is_empty() {
        return None;
    }
    let expires = v.get("expires").or_else(|| v.get("expiresAt")).and_then(|x| x.as_i64().or_else(|| x.as_str()?.parse().ok())).unwrap_or(0);
    // An expired token cannot be refreshed here; OpenCode refreshes it the next time it runs. Keep it known so a
    // failed refresh keeps the last good numbers instead of looking like the account was removed.
    let expired = expires > 0 && expires <= now_ms;
    let meta = v.get("metadata");
    let field = |k: &str| meta.and_then(|m| m.get(k)).and_then(serde_json::Value::as_str).unwrap_or_default().to_string();
    Some(Console { token: token.to_string(), org: field("orgID"), server: field("server"), expired })
}

/// The API keys and sign-in OpenCode keeps for OpenCode Go. `None` when it has neither or is not here.
/// Callers must only ask this when the user has explicitly switched OpenCode Go limits on.
pub fn login() -> Option<Login> {
    let root = root()?;
    let now_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    let mut out = Login::default();
    let mut alias: Vec<Key> = vec![];
    let rows = credential_database(&root).and_then(|p| Db::open(&p)).and_then(|db| db.rows(CREDENTIALS, 0)).unwrap_or_default();
    for row in rows {
        let Ok([integration, label, raw]) = <[String; 3]>::try_from(row) else { continue };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) else { continue };
        match (integration.as_str(), cred_text(&v, "type")) {
            ("opencode-go", "key" | "api") => push_key(&mut out.keys, &label, cred_text(&v, "key")),
            ("opencode", "key" | "api") => push_key(&mut alias, &label, cred_text(&v, "key")),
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
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
                for name in ["opencode-go", "opencode"] {
                    let Some(entry) = v.get(name) else { continue };
                    match cred_text(entry, "type") {
                        "api" | "key" if out.keys.is_empty() => push_key(&mut out.keys, cred_text(entry, "label"), cred_text(entry, "key")),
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
mod credential_tests {
    use super::*;

    #[test]
    fn expired_console_tokens_stay_known_as_expired() {
        let entry = serde_json::json!({"access": "tok", "expires": 1000, "metadata": {"orgID": "org", "server": ""}});
        let c = read_console(&entry, 2000).unwrap();
        assert!(c.expired);
        assert_eq!((c.token.as_str(), c.org.as_str()), ("tok", "org"));
        assert!(!read_console(&entry, 500).unwrap().expired);
        assert!(read_console(&serde_json::json!({"access": ""}), 0).is_none());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::agents::{agents, Maker, Phase};
    const NOW: i64 = 1_800_000_000_000;
    const MINUTE: i64 = 60_000;

    fn phases(tables: &str) -> Vec<(String, String, Phase)> {
        let db = Db::open(Path::new(":memory:")).unwrap();
        let rows = sessions(&db, tables, NOW).unwrap();
        agents(&rows, Maker::OpenCode).into_iter().map(|a| (a.id, a.project, a.phase)).collect()
    }
    #[test]
    fn a_session_says_how_it_goes() {
        let s = |id: &str, parent: &str, busy: i64, idle: &str, outcome: &str, ago: i64| format!("('{id}', 'T', 'C:/work/{id}/', {parent}, {}, {idle}, '{outcome}', {}, NULL)", NOW - busy, NOW - ago);
        let sessions = [
            s("done", "NULL", 9, &(NOW - 5).to_string(), "succeeded", 5),
            s("works", "NULL", 5, &(NOW - 9).to_string(), "succeeded", 5),
            s("asks", "NULL", 5, "NULL", "", 5),
            s("crashed", "NULL", 5, "NULL", "", 800 * MINUTE),
            s("stopped", "NULL", 9, &(NOW - 5).to_string(), "interrupted", 5),
            s("helper", "'works'", 5, "NULL", "", 5),
            s("old", "NULL", 5, "NULL", "", 3000 * MINUTE),
        ];
        let part = |of: &str, status: &str| format!("('{of}', 'tool', '{{\"name\":\"question\",\"state\":{{\"status\":\"{status}\"}}}}')");
        let tables = format!(
            "session_v2(id, title, directory, parent_id, time_busy, time_idle, idle_outcome, time_updated, time_archived) AS (VALUES {}),
             session_part(session_id, type, data) AS (VALUES {}, {}),",
            sessions.join(","),
            part("asks", "running"),
            part("works", "completed")
        );
        let want = [("done", Phase::Done), ("works", Phase::Working), ("asks", Phase::Question), ("crashed", Phase::Idle), ("stopped", Phase::Idle)];
        assert_eq!(phases(&tables), want.map(|(id, p)| (id.to_string(), id.to_string(), p)));
    }
    #[test]
    fn older_ones_are_known_by_their_last_message() {
        // What the last message says, what its last part does, and how long ago that was.
        let of = |message: &str, part: &str, ago: i64| {
            let at = NOW - ago * MINUTE;
            let tables = format!(
                "session(id, title, directory, parent_id, time_updated, time_archived) AS (VALUES ('a', '', 'C:\\work', NULL, {at}, NULL)),
                 message(id, session_id, time_created, data) AS (VALUES ('m1', 'a', 1, '{{\"time\":{{\"completed\":1}}}}'), ('m2', 'a', 2, '{message}')),
                 part(message_id, time_updated, data) AS (VALUES ('m2', {at}, '{part}')),"
            );
            phases(&tables)[0].2
        };
        let question = r#"{"type":"tool","tool":"question","state":{"status":"running"}}"#;
        for (message, part, ago, phase) in [
            (r#"{"role":"user"}"#, "{}", 1, Phase::Working),
            (r#"{"role":"assistant","time":{}}"#, "{}", 1, Phase::Working),
            (r#"{"role":"assistant","time":{}}"#, "{}", 31, Phase::Idle),
            (r#"{"role":"assistant","time":{}}"#, question, 31, Phase::Question),
            (r#"{"role":"assistant","time":{}}"#, question, 800, Phase::Idle),
            (r#"{"role":"assistant","time":{"completed":5},"finish":"tool-calls"}"#, "{}", 1, Phase::Working),
            (r#"{"role":"assistant","time":{"completed":5},"finish":"stop"}"#, "{}", 31, Phase::Done),
            (r#"{"role":"assistant","time":{"completed":5},"error":{"name":"MessageAbortedError"}}"#, "{}", 1, Phase::Idle),
            (r#"{"role":"assistant","time":{"completed":5},"error":{"name":"APIError"}}"#, "{}", 1, Phase::Failed),
        ] {
            assert_eq!(of(message, part, ago), phase, "{message} {part} {ago}");
        }
    }
    #[test]
    fn a_database_of_another_kind_is_none() {
        let db = Db::open(Path::new(":memory:")).unwrap();
        assert!(sessions(&db, "", NOW).is_none());
        assert_eq!([link("OpenCode", "ses_a b"), link("OpenChamber", "ses_a")], ["opencode://session/ses_a%20b", "openchamber://session/ses_a?host=local"]);
    }
}
