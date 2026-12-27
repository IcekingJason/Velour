//! Talks to uAPI. One place adds the key and reads what is left of the allowance.
use smooth_core::uapi::{self, Quota};

/// What a successful request brought back.
pub struct Answer {
    pub body: String,
    pub quota: Quota,
}

/// Why a request did not succeed.
pub enum Failure {
    /// The server said no; `message` is what it wrote, with the status.
    Refused(String),
    /// It could not be reached at all.
    Network,
}

impl Failure {
    pub fn message(&self) -> String {
        match self {
            Failure::Refused(m) => m.clone(),
            Failure::Network => "Could not connect".into(),
        }
    }
}

fn call(method: &str, url: &str, key: &str, json: Option<&str>, timeout_ms: u32) -> Result<Answer, Failure> {
    let key = key.trim();
    let auth = (!key.is_empty()).then(|| format!("Bearer {key}"));
    let mut headers: Vec<(&str, &str)> = vec![("Accept", "application/json")];
    if let Some(a) = &auth {
        headers.push(("Authorization", a));
    }
    if json.is_some() {
        headers.push(("Content-Type", "application/json"));
    }
    let r = crate::web::request(method, url, &headers, json.map(str::as_bytes), 1 << 20, &["Ratelimit"], timeout_ms, timeout_ms.saturating_mul(2), |_| {});
    let Ok(r) = r else { return Err(Failure::Network) };
    let quota = r.header("Ratelimit").map(uapi::parse_rate_limit).unwrap_or_default();
    let body = r.text();
    if (200..300).contains(&r.status) {
        Ok(Answer { body, quota })
    } else {
        Err(Failure::Refused(uapi::error_message(&body, r.status)))
    }
}

/// A `GET`; `key` may be empty for what guests get.
pub fn get(url: &str, key: &str, timeout_ms: u32) -> Result<Answer, Failure> {
    call("GET", url, key, None, timeout_ms)
}

/// A `POST` with a JSON body.
pub fn post_json(url: &str, key: &str, body: &str, timeout_ms: u32) -> Result<Answer, Failure> {
    call("POST", url, key, Some(body), timeout_ms)
}
