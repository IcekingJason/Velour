//! uAPI (https://uapis.cn): the one place for its address, quota header and shared answers.
//!
//! Guests get a monthly allowance by address; a key gives more. The shell keeps the key in the settings and
//! `platform::uapi` makes the requests. Modules built on top (a quote, a hot list, a picture of the day) only
//! parse JSON and draw what this returns.

pub const BASE: &str = "https://uapis.cn";

/// Points left, as every answer's `Ratelimit` header tells them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Quota {
    /// Resource pack points left; only with a key.
    pub billing_quota: Option<u64>,
    /// Account balance in fen; only with a key.
    pub billing_balance: Option<u64>,
    /// Guest points left this month.
    pub visitor_quota: Option<u64>,
}

impl Quota {
    pub fn any(&self) -> bool {
        self.billing_quota.is_some() || self.billing_balance.is_some() || self.visitor_quota.is_some()
    }
}

/// The `Ratelimit` header: buckets separated by commas, each `"name";r=<left>;…` (`t=` optional).
pub fn parse_rate_limit(value: &str) -> Quota {
    let mut q = Quota::default();
    for bucket in value.split(',') {
        let bucket = bucket.trim();
        let Some(rest) = bucket.strip_prefix('"') else { continue };
        let Some((name, rest)) = rest.split_once('"') else { continue };
        let left = rest.split(';').filter_map(|kv| kv.trim().strip_prefix("r=")).find_map(|n| n.trim().parse::<u64>().ok());
        match name {
            "billing-quota" => q.billing_quota = left,
            "billing-balance" => q.billing_balance = left,
            "visitor-quota" => q.visitor_quota = left,
            _ => {}
        }
    }
    q
}

/// `BASE + path` with query parameters encoded.
pub fn url(path: &str, params: &[(&str, &str)]) -> String {
    let mut out = format!("{BASE}{path}");
    for (i, (k, v)) in params.iter().enumerate() {
        out.push(if i == 0 { '?' } else { '&' });
        out.push_str(k);
        out.push('=');
        out.push_str(&crate::search::encode(v));
    }
    out
}

/// One quote from `/api/v1/saying` (the free one: `{ "text": … }`) or the advanced endpoints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saying {
    pub text: String,
    pub source: String,
    pub author: String,
}

fn text(v: &serde_json::Value) -> Option<String> {
    v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned)
}

/// Reads a saying whatever way the endpoint wraps it: `{text}`, `{content}`, or `{data:{item:{content}}}`.
pub fn parse_saying(json: &str) -> Option<Saying> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let item = v.get("data").and_then(|d| d.get("item")).unwrap_or(&v);
    let body = ["text", "content", "hitokoto"].iter().find_map(|k| item.get(*k).and_then(text))?;
    let field = |names: &[&str]| names.iter().find_map(|k| item.get(*k).and_then(text)).unwrap_or_default();
    Some(Saying { text: body, source: field(&["source", "from"]), author: field(&["author", "from_who"]) })
}

/// What went wrong, from the body of a refused request: uAPI's own `message`, or the status alone.
pub fn error_message(body: &str, status: u32) -> String {
    let msg = serde_json::from_str::<serde_json::Value>(body).ok().and_then(|v| v.get("message").and_then(|m| m.as_str()).map(str::to_owned));
    match msg {
        Some(m) if !m.trim().is_empty() => format!("HTTP {status}: {m}"),
        _ => format!("HTTP {status}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quota_header_buckets() {
        let h = r#""billing-quota";r=42;uapi-unit="points";t=60, "visitor-quota";r=987;uapi-unit="points""#;
        let q = parse_rate_limit(h);
        assert_eq!((q.billing_quota, q.visitor_quota, q.billing_balance), (Some(42), Some(987), None));
        assert!(q.any());
        assert!(!parse_rate_limit("").any());
        assert!(!parse_rate_limit("garbage").any());
        assert_eq!(parse_rate_limit(r#""billing-balance";r=7"#).billing_balance, Some(7));
    }
    #[test]
    fn addresses() {
        assert_eq!(url("/api/v1/saying", &[]), "https://uapis.cn/api/v1/saying");
        assert_eq!(url("/api/v1/translate/text", &[("to_lang", "zh-CN")]), "https://uapis.cn/api/v1/translate/text?to_lang=zh-CN");
        assert_eq!(url("/api/v1/x", &[("q", "a b")]), "https://uapis.cn/api/v1/x?q=a%20b");
    }
    #[test]
    fn refusals_explain_themselves() {
        assert_eq!(error_message(r#"{"message":"invalid key"}"#, 401), "HTTP 401: invalid key");
        assert_eq!(error_message("not json", 500), "HTTP 500");
        assert_eq!(error_message(r#"{"message":" "}"#, 403), "HTTP 403");
    }
    #[test]
    fn sayings_in_their_several_shapes() {
        assert_eq!(parse_saying(r#"{"text":"Hello","source":"Book","author":"Ann"}"#), Some(Saying { text: "Hello".into(), source: "Book".into(), author: "Ann".into() }));
        assert_eq!(parse_saying(r#"{"data":{"item":{"content":"Hi","from":"Web"}}}"#).unwrap().text, "Hi");
        assert_eq!(parse_saying(r#"{"text":"  "}"#), None);
        assert_eq!(parse_saying("not json"), None);
    }
}
