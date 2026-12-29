//! Ranking for Start and Alt+Tab: accent-blind, forgiving, and fast enough to run on every key.

pub fn fold(c: char) -> char {
    match c.to_lowercase().next().unwrap_or(c) {
        'ą' | 'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ă' => 'a',
        'ć' | 'ç' | 'č' => 'c',
        'ď' | 'đ' => 'd',
        'ę' | 'é' | 'è' | 'ê' | 'ë' | 'ě' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ł' | 'ľ' | 'ĺ' => 'l',
        'ń' | 'ñ' | 'ň' => 'n',
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ő' => 'o',
        'ř' | 'ŕ' => 'r',
        'ś' | 'š' | 'ß' | 'ș' | 'ş' => 's',
        'ť' | 'ț' | 'ţ' => 't',
        'ú' | 'ù' | 'û' | 'ü' | 'ů' | 'ű' => 'u',
        'ź' | 'ż' | 'ž' => 'z',
        'ý' | 'ÿ' => 'y',
        c => c,
    }
}

/// Higher is better; `None` when `query` does not match. Every query word must match somewhere.
pub fn score(query: &str, name: &str) -> Option<i32> {
    let name: Vec<char> = name.chars().collect();
    let low: Vec<char> = name.iter().map(|&c| fold(c)).collect();
    let start = |i: usize| i == 0 || !low[i - 1].is_alphanumeric() || (name[i].is_uppercase() && name[i - 1].is_lowercase()) || (low[i].is_ascii_digit() && !low[i - 1].is_ascii_digit());
    let mut total = 0;
    let mut any = false;
    for word in query.split_whitespace() {
        any = true;
        let q: Vec<char> = word.chars().map(fold).collect();
        total += word_score(&q, &low, &start)?;
    }
    any.then_some(total - (low.len() as i32) / 4)
}

fn word_score(q: &[char], low: &[char], start: &dyn Fn(usize) -> bool) -> Option<i32> {
    let n = q.len();
    if n > low.len() {
        return None;
    }
    let mut best: Option<i32> = None;
    for i in 0..=low.len() - n {
        if low[i..i + n] == *q {
            let s = if i == 0 && n == low.len() {
                1000
            } else if i == 0 {
                800
            } else if start(i) {
                600
            } else {
                300 - i.min(40) as i32
            };
            best = best.max(Some(s + n as i32 * 4));
        }
    }
    if best.is_some() {
        return best;
    }
    // Initials: "vsc" finds Visual Studio Code.
    let initials: Vec<char> = (0..low.len()).filter(|&i| low[i].is_alphanumeric() && start(i)).map(|i| low[i]).collect();
    if n >= 2 && initials.starts_with(q) {
        return Some(500 + n as i32 * 4);
    }
    // Letters in order, starting at a word, without big holes.
    if n < 3 {
        return None;
    }
    (0..low.len())
        .filter(|&i| low[i] == q[0] && start(i))
        .filter_map(|s| {
            let (mut at, mut gaps) = (s, 0i32);
            for &c in &q[1..] {
                let next = low[at + 1..].iter().position(|&x| x == c)?;
                gaps += next as i32;
                at += next + 1;
            }
            (gaps <= n as i32).then_some(200 - gaps * 15)
        })
        .max()
}

/// One web search the user set up in Settings: a keyword (`gh`, `哔哩哔哩`) and the address to open, with the
/// words put where `{query}` (or `%s`) stands. Nothing is built in: the list comes from `[search] engines`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct WebEngine {
    /// The first word typed; matched without case.
    pub keyword: String,
    /// Shown on the row. Empty uses the keyword.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// `https://github.com/search?q={query}`: `{query}`, `{q}` or `%s` is replaced by the encoded words;
    /// without one they are added at the end.
    pub url: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineError {
    /// Empty, more than one word, or starting with a sign search keeps for its own modes.
    Keyword,
    /// Not an http(s) address, or it holds spaces.
    Address,
}

impl WebEngine {
    /// Checks what was typed in Settings and tidies it.
    pub fn build(keyword: &str, name: &str, url: &str) -> Result<WebEngine, EngineError> {
        let keyword = keyword.trim();
        if keyword.is_empty()
            || keyword.chars().count() > 24
            || keyword.chars().any(|c| c.is_whitespace() || c.is_control())
            || keyword.starts_with(['+', '＋', ':', '：', '>', '＞', '=', '＝', '@', '＠'])
        {
            return Err(EngineError::Keyword);
        }
        let url = url.trim();
        let low = url.to_ascii_lowercase();
        if !(low.starts_with("https://") || low.starts_with("http://")) || url.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(EngineError::Address);
        }
        Ok(WebEngine { keyword: keyword.to_string(), name: name.trim().chars().take(40).collect(), url: url.to_string() })
    }

    /// What the row says: the name, or the keyword when there is no name.
    pub fn title(&self) -> &str {
        if self.name.trim().is_empty() {
            self.keyword.trim()
        } else {
            self.name.trim()
        }
    }

    /// The address for `words`: every `{query}`, `{q}` or `%s` replaced by the encoded words, or the words added at
    /// the end when there is none. `None` when the format is not an http(s) address.
    pub fn link(&self, words: &str) -> Option<String> {
        let template = self.url.trim();
        let low = template.to_ascii_lowercase();
        if !(low.starts_with("https://") || low.starts_with("http://")) {
            return None;
        }
        let encoded = encode(words.trim());
        let mut out = String::with_capacity(template.len() + encoded.len());
        let mut rest = template;
        let mut replaced = false;
        while let Some(at) = rest.find(['{', '%']) {
            out.push_str(&rest[..at]);
            let tail = &rest[at..];
            let token = ["{query}", "{q}"]
                .into_iter()
                .find(|t| tail.get(..t.len()).is_some_and(|s| s.eq_ignore_ascii_case(t)))
                .map(str::len)
                .or_else(|| tail.get(..2).filter(|s| s.eq_ignore_ascii_case("%s")).map(|_| 2));
            match token {
                Some(n) => {
                    out.push_str(&encoded);
                    rest = &tail[n..];
                    replaced = true;
                }
                None => {
                    let c = tail.chars().next()?;
                    out.push(c);
                    rest = &tail[c.len_utf8()..];
                }
            }
        }
        out.push_str(rest);
        if !replaced {
            out.push_str(&encoded);
        }
        Some(out)
    }
}

/// How many searches are kept, and how many of them the empty Search page offers.
pub const HISTORY_MAX: usize = 50;
pub const HISTORY_SHOWN: usize = 6;

/// `<keyword> <words>`: the engine the user set up under that keyword, with its name and the address to open.
pub fn engine(query: &str, engines: &[WebEngine]) -> Option<(String, String)> {
    let (word, rest) = query.trim().split_once(char::is_whitespace)?;
    let rest = rest.trim();
    if word.is_empty() || rest.is_empty() {
        return None;
    }
    let word = word.to_lowercase();
    let e = engines.iter().find(|e| e.keyword.trim().to_lowercase() == word)?;
    Some((e.title().to_string(), e.link(rest)?))
}

/// `+report` asks for files only, from the first letter on. The part after the sign, trimmed.
pub fn file_only(q: &str) -> Option<&str> {
    let q = q.trim();
    let rest = q.strip_prefix('+').or_else(|| q.strip_prefix('＋'))?;
    Some(rest.trim())
}

/// `:words` (or `：words`) asks the web what people type next. `Some("")` for the sign alone.
pub fn suggestions(q: &str) -> Option<&str> {
    let q = q.trim();
    let rest = q.strip_prefix(':').or_else(|| q.strip_prefix('：'))?;
    Some(rest.trim())
}

/// `>command` runs it in PowerShell and shows what it printed.
pub fn shell_command(q: &str) -> Option<&str> {
    let rest = q.trim().strip_prefix('>').or_else(|| q.trim().strip_prefix('＞'))?.trim();
    (!rest.is_empty()).then_some(rest)
}

/// `=2+2*3` asks the calculator on purpose, the way SuperDuperUltraLauncher's `=` mode does. The expression after the
/// sign, trimmed; `None` when there is none.
pub fn calculator(q: &str) -> Option<&str> {
    let rest = q.trim().strip_prefix('=').or_else(|| q.trim().strip_prefix('＝'))?.trim();
    (!rest.is_empty()).then_some(rest)
}

pub fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// `example.com/x` typed into search is an address, `file.txt` is not.
pub fn as_url(q: &str) -> Option<String> {
    let q = q.trim();
    if q.contains(char::is_whitespace) {
        return None;
    }
    if ["https://", "http://"].iter().any(|s| q.get(..s.len()).is_some_and(|b| b.eq_ignore_ascii_case(s))) {
        return (q.len() > 10).then(|| q.to_string());
    }
    let host = q.split(['/', '?', '#']).next()?;
    let (host, port) = host.split_once(':').unwrap_or((host, "443"));
    let tld = host.rsplit('.').next()?.to_ascii_lowercase();
    let known = ["com", "org", "net", "io", "dev", "pl", "eu", "de", "uk", "app", "ai", "gg", "tv", "me", "co", "gov", "edu", "xyz", "rs"];
    (host.contains('.') && !host.starts_with('.') && !host.contains('@') && port.parse::<u16>().is_ok() && known.contains(&tld.as_str())).then(|| format!("https://{q}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn best<'a>(q: &str, names: &[&'a str]) -> Option<&'a str> {
        names.iter().filter_map(|n| score(q, n).map(|s| (s, *n))).max_by_key(|x| x.0).map(|x| x.1)
    }
    #[test]
    fn ranks() {
        let apps = ["Visual Studio Code", "Discord", "Disk Cleanup", "Microsoft Edge", "Settings", "Źródło", "Paint 3D", "Notepad++", "Steam"];
        assert_eq!(best("disc", &apps), Some("Discord"));
        assert_eq!(best("vsc", &apps), Some("Visual Studio Code"));
        assert_eq!(best("code", &apps), Some("Visual Studio Code"));
        assert_eq!(best("zrodlo", &apps), Some("Źródło"));
        assert_eq!(best("edge mic", &apps), Some("Microsoft Edge"));
        assert_eq!(best("dscrd", &apps), Some("Discord"));
        assert_eq!(best("qqq", &apps), None);
        assert_eq!(best("", &apps), None);
        assert!(score("steam", "Steam") > score("steam", "Steam Support Center"));
    }
    #[test]
    fn accents_need_not_be_typed() {
        for (typed, name) in
            [("priklad", "Příklad"), ("tazky", "Ťažký"), ("dabel", "Ďábel"), ("lubica", "Ľubica"), ("erzsebet furdo", "Erzsébet Fürdő"), ("stiri tari", "Știri Țări"), ("dorde", "Đorđe")]
        {
            assert!(score(typed, name).is_some(), "{typed}");
            assert_eq!(score(typed, name), score(name, name), "{typed}");
        }
    }
    #[test]
    fn urls_and_shortcuts() {
        assert_eq!(as_url("github.com/x").as_deref(), Some("https://github.com/x"));
        assert_eq!(as_url("notes.txt"), None);
        assert_eq!(as_url("hello world.com"), None);
        for q in ["GITHUB.COM", "example.com:8443/x", "example.com?q=a.b", "example.com#top"] {
            assert_eq!(as_url(q), Some(format!("https://{q}")));
        }
        assert_eq!(as_url("HTTPS://Example.com").as_deref(), Some("HTTPS://Example.com"));
        for q in ["ola@example.com", "example.com:x", "example.com:", "example.com:99999", "notes.txt?a.com", ".com:80", "https://"] {
            assert_eq!(as_url(q), None, "{q}");
        }
        assert_eq!(encode("zażółć"), "za%C5%BC%C3%B3%C5%82%C4%87");
    }
    #[test]
    fn own_web_engines_are_read_from_the_settings() {
        let gh = WebEngine::build("gh", "GitHub", "https://github.com/search?q={query}").unwrap();
        let bili = WebEngine::build("哔哩哔哩", "", "https://search.bilibili.com/all?keyword=%s").unwrap();
        let engines = vec![gh, bili];
        // Nothing is built in: with no engines configured no keyword is a shortcut.
        assert_eq!(engine("gh rust", &[]), None);
        assert_eq!(engine("gh rust", &engines), Some(("GitHub".into(), "https://github.com/search?q=rust".into())));
        assert_eq!(engine("rust gh", &engines), None);
        assert_eq!(engine("gh", &engines), None);
        assert_eq!(engine("GH rust", &engines), Some(("GitHub".into(), "https://github.com/search?q=rust".into())));
        assert_eq!(engine("gha rust", &engines), None);
        // Keywords of any script, an empty name falls back to the keyword, and `%s` works like `{query}`.
        assert_eq!(engine("哔哩哔哩 原神 视频", &engines), Some(("哔哩哔哩".into(), "https://search.bilibili.com/all?keyword=%E5%8E%9F%E7%A5%9E%20%E8%A7%86%E9%A2%91".into())));
        // `{q}`, any case, several places, or no place at all (the words are added at the end).
        let odd = WebEngine::build("x", "X", "https://example.com/{Q}/{query}?q=%s").unwrap();
        assert_eq!(odd.link("a b"), Some("https://example.com/a%20b/a%20b?q=a%20b".into()));
        let tail = WebEngine::build("y", "", "https://example.com/search?q=").unwrap();
        assert_eq!(tail.link("rust"), Some("https://example.com/search?q=rust".into()));
        // What cannot be used is refused rather than saved broken.
        assert_eq!(WebEngine::build("", "A", "https://a.com/?q={query}").unwrap_err(), EngineError::Keyword);
        assert_eq!(WebEngine::build("two words", "A", "https://a.com/?q={query}").unwrap_err(), EngineError::Keyword);
        assert_eq!(WebEngine::build(":x", "A", "https://a.com/?q={query}").unwrap_err(), EngineError::Keyword);
        assert_eq!(WebEngine::build("@x", "A", "https://a.com/?q={query}").unwrap_err(), EngineError::Keyword);
        assert_eq!(WebEngine::build("gh", "A", "github.com/search?q={query}").unwrap_err(), EngineError::Address);
        assert_eq!(WebEngine::build("gh", "A", "javascript:alert(1)").unwrap_err(), EngineError::Address);
        assert_eq!(WebEngine::build("gh", "A", "https://a.com/?q={query} x").unwrap_err(), EngineError::Address);
        assert_eq!(WebEngine { keyword: "bad".into(), name: String::new(), url: "file:///x".into() }.link("a"), None);
        let long = WebEngine::build("gh", &"n".repeat(80), "https://github.com/search?q={query}").unwrap();
        assert_eq!(long.name.chars().count(), 40);
    }
    #[test]
    fn signs_lead_to_their_own_modes() {
        assert_eq!(file_only("+report 2026"), Some("report 2026"));
        assert_eq!(file_only("＋report"), Some("report"));
        assert_eq!(file_only("+"), Some(""));
        assert_eq!(file_only("report+"), None);
        assert_eq!(suggestions(": rust"), Some("rust"));
        assert_eq!(suggestions("：中文"), Some("中文"));
        assert_eq!(suggestions(":"), Some(""));
        assert_eq!(suggestions("rust: lang"), None);
        assert_eq!(shell_command("> Get-Date"), Some("Get-Date"));
        assert_eq!(shell_command(">"), None);
        assert_eq!(shell_command("a > b"), None);
        assert_eq!(calculator("=2+2*3"), Some("2+2*3"));
        assert_eq!(calculator(" ＝ sqrt(16) "), Some("sqrt(16)"));
        assert_eq!(calculator("="), None);
        assert_eq!(calculator("2+2=4"), None);
    }
}
