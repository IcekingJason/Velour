//! Sites people type by name: aliases, tags, domains and forgiving spelling.
//!
//! Everything here is decided without Windows and tested; the shell turns the matches into hits.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Site {
    pub name: &'static str,
    pub url: &'static str,
    /// Other names it goes by, in any language people type.
    pub aliases: &'static [&'static str],
    /// What it is about: "video", "视频", "开发".
    pub tags: &'static [&'static str],
}

/// The shelf. Order breaks ties between equal scores.
pub const SITES: &[Site] = &[
    Site { name: "YouTube", url: "https://www.youtube.com", aliases: &["youtube", "yt", "油管", "视频"], tags: &["视频", "看视频", "video"] },
    Site { name: "Bilibili", url: "https://www.bilibili.com", aliases: &["b站", "bilibili", "bili", "哔哩", "哔哩哔哩"], tags: &["视频", "弹幕", "动漫", "video"] },
    Site { name: "GitHub", url: "https://github.com", aliases: &["github", "gh", "代码仓库"], tags: &["开发", "代码", "开源", "code"] },
    Site { name: "Wikipedia", url: "https://zh.wikipedia.org", aliases: &["维基百科", "wiki", "wikipedia", "维基"], tags: &["百科", "知识", "词典"] },
    Site { name: "知乎", url: "https://www.zhihu.com", aliases: &["zhihu", "zhi hu"], tags: &["问答", "社区"] },
    Site { name: "Reddit", url: "https://www.reddit.com", aliases: &["reddit", "red"], tags: &["论坛", "社区"] },
    Site { name: "X", url: "https://x.com", aliases: &["x", "twitter", "推特"], tags: &["社交", "新闻"] },
    Site { name: "网易云音乐", url: "https://music.163.com", aliases: &["网易云", "netease music", "云音乐", "netease", "music"], tags: &["音乐", "music"] },
    Site { name: "百度", url: "https://www.baidu.com", aliases: &["baidu"], tags: &["搜索", "搜索引擎"] },
    Site { name: "Google", url: "https://www.google.com", aliases: &["google", "谷歌", "gg"], tags: &["搜索", "搜索引擎"] },
    Site { name: "Figma", url: "https://www.figma.com", aliases: &["figma", "fig"], tags: &["设计", "原型", "design"] },
    Site { name: "Stack Overflow", url: "https://stackoverflow.com", aliases: &["stackoverflow", "so", "栈溢出"], tags: &["开发", "问答", "code"] },
];

/// `https://www.youtube.com/watch?v=1` → `youtube.com`.
pub fn host_of(url: &str) -> String {
    let s = url.trim();
    let s = s.strip_prefix("https://").or_else(|| s.strip_prefix("http://")).unwrap_or(s);
    let s = s.strip_prefix("www.").unwrap_or(s);
    s.split(['/', '?', '#']).next().unwrap_or("").to_lowercase()
}

/// The origin of an http(s) address in lower case: `https://host[:port]`, with `http` upgraded to `https` and any
/// path, query or fragment dropped. `None` for anything that is not an http(s) address.
pub fn origin_of(url: &str) -> Option<String> {
    let s = url.trim();
    let rest = s.strip_prefix("https://").or_else(|| s.strip_prefix("http://"))?;
    let host = rest.split(['/', '?', '#']).next()?.trim();
    if host.is_empty() || host.chars().any(char::is_whitespace) {
        return None;
    }
    Some(format!("https://{}", host.to_ascii_lowercase()))
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Damerau-Levenshtein distance: swapping two neighbours counts as one edit, like a typo.
pub fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            d[i][j] = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[a.len()][b.len()]
}

/// Forgiving enough for a typo, strict enough not to match whatever is typed. Letters, so `b站` is not split.
fn fuzzy(input: &str, candidate: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (input.chars().collect(), candidate.chars().collect());
    let n = a.len();
    // Two or three letters with one edit allowed would match half the shelf (`gh` is one edit from `gm` and `go`).
    if n < 4 || b.is_empty() {
        return false;
    }
    let max = (n / 5).max(1);
    if b.len().abs_diff(n) <= max && edit_distance(input, candidate) <= max {
        return true;
    }
    // Any stretch of the candidate as long as what was typed: `bilibi` in `bilibili`. A shorter stretch would let
    // two letters match any name that happens to contain them one at a time.
    if b.len() < n {
        return false;
    }
    (0..=b.len() - n).any(|start| {
        let window: String = b[start..start + n].iter().collect();
        edit_distance(input, &window) <= max
    })
}

/// How well a site fits what was typed; `None` when it does not. Higher is better.
///
/// Exact name 985, prefix 880, domain 860, contained 780, a typo away 700, a tag 500.
pub fn score(q: &str, s: &Site) -> Option<i32> {
    let q = norm(q);
    if q.is_empty() {
        return None;
    }
    let names = std::iter::once(s.name).chain(s.aliases.iter().copied()).map(norm).collect::<Vec<_>>();
    let mut best: Option<i32> = None;
    let mut raise = |v: i32| best = Some(best.map_or(v, |b: i32| b.max(v)));
    if names.contains(&q) {
        raise(985);
    } else if names.iter().any(|n| n.starts_with(&q)) {
        raise(880);
    } else if names.iter().any(|n| n.contains(&q)) {
        raise(780);
    } else if names.iter().any(|n| fuzzy(&q, n)) {
        raise(700);
    }
    if host_of(s.url).starts_with(&q) {
        raise(860);
    }
    if q.chars().count() >= 2 && s.tags.iter().any(|t| norm(t).contains(&q) || q.contains(&norm(t))) {
        raise(500);
    }
    // A long name typed in full but with a letter too many still counts as a match for the site.
    best
}

/// The best sites for `q`, at most `max`, best first; ties keep the order of the shelf.
pub fn matches(q: &str, max: usize) -> Vec<(usize, i32)> {
    let mut v: Vec<(usize, i32)> = SITES.iter().enumerate().filter_map(|(i, s)| score(q, s).map(|sc| (i, sc))).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.truncate(max);
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    fn names(q: &str) -> Vec<&'static str> {
        matches(q, 4).into_iter().map(|(i, _)| SITES[i].name).collect()
    }
    #[test]
    fn names_aliases_and_tags_find_sites() {
        assert_eq!(names("b站").first(), Some(&"Bilibili"));
        // Two letters find the site they name and not every name with a `g` or an `h` somewhere.
        assert_eq!(names("gh"), vec!["GitHub"]);
        assert_eq!(names("fig").first(), Some(&"Figma"));
        assert_eq!(names("知乎").first(), Some(&"知乎"));
        assert_eq!(names("wiki").first(), Some(&"Wikipedia"));
        assert_eq!(names("yt").first(), Some(&"YouTube"));
        assert!(names("视频").contains(&"Bilibili") && names("视频").contains(&"YouTube"));
        assert!(names("zzzzqqq").is_empty());
        assert!(matches("", 4).is_empty());
    }
    #[test]
    fn typos_still_land() {
        assert_eq!(names("youutbe").first(), Some(&"YouTube"));
        assert_eq!(names("githbu").first(), Some(&"GitHub"));
        assert_eq!(names("bilibi").first(), Some(&"Bilibili"));
        assert_eq!(edit_distance("youutbe", "youtube"), 1);
        assert_eq!(edit_distance("githbu", "github"), 1);
    }
    #[test]
    fn domains_and_ranking() {
        assert_eq!(host_of("https://www.youtube.com/watch?v=1"), "youtube.com");
        assert_eq!(host_of("github.com/x"), "github.com");
        assert_eq!(origin_of("https://www.YouTube.com/watch?v=1").as_deref(), Some("https://www.youtube.com"));
        assert_eq!(origin_of("http://example.com/a/b?q=1").as_deref(), Some("https://example.com"));
        assert_eq!(origin_of("ms-settings:display"), None);
        assert_eq!(origin_of("C:\\Windows\\notepad.exe"), None);
        assert_eq!(origin_of(""), None);
        assert_eq!(names("github.com").first(), Some(&"GitHub"));
        // An exact name beats a mere prefix, which beats a tag.
        let exact = score("github", &SITES[2]).unwrap();
        let prefix = score("git", &SITES[2]).unwrap();
        let tag = score("开源", &SITES[2]).unwrap();
        assert!(exact > prefix && prefix > tag);
        // Single letters do not fuzzy-match everything.
        assert!(score("q", &SITES[0]).is_none());
    }
}
