//! Reading just enough of a page to say what it is (title, description, icon), and reading Bing's suggestions.
//!
//! Pure text work: the platform fetches, `core` decides what the bytes mean.

/// What a page says about itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Preview {
    pub title: String,
    pub description: String,
    /// Absolute address of the icon the page names, or `""` when it names none.
    pub icon: String,
}

/// How a page introduces itself. `url` is the address it was fetched from, to make an icon's address whole.
pub fn preview(html: &str, url: &str) -> Preview {
    let host = crate::sites::host_of(url);
    Preview {
        title: tag_text(html, "title").unwrap_or(host),
        description: meta_content(html, "description").or_else(|| meta_content(html, "og:description")).unwrap_or_default(),
        icon: icon_href(html, url).unwrap_or_default(),
    }
}

fn clean_html_text(s: &str) -> String {
    let mut out = s.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&apos;", "'").replace("&nbsp;", " ");
    out = out.chars().map(|c| if c.is_whitespace() { ' ' } else { c }).collect();
    while out.contains("  ") {
        out = out.replace("  ", " ");
    }
    out.trim().to_string()
}

/// Text between `<tag …>` and `</tag>`, without tags inside it.
fn tag_text(html: &str, tag: &str) -> Option<String> {
    let lc = html.to_lowercase();
    let open = format!("<{tag}");
    let i = lc.find(&open)?;
    let gt = lc[i..].find('>')? + i + 1;
    let end = lc[gt..].find(&format!("</{tag}"))? + gt;
    let inner = strip_tags(&html[gt..end]);
    let text = clean_html_text(&inner);
    (!text.is_empty()).then_some(text)
}

fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut inside = false;
    for c in s.chars() {
        match c {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(c),
            _ => {}
        }
    }
    out
}

/// `<meta name="description" content="…">`, also when it is `property="og:description"` or the attributes come the other way.
fn meta_content(html: &str, name: &str) -> Option<String> {
    let lc = html.to_lowercase();
    for needle in [format!("name=\"{name}\""), format!("property=\"{name}\""), format!("name='{name}'"), format!("property='{name}'")] {
        let Some(at) = lc.find(&needle) else { continue };
        // The tag ends at the next `>`. `content` may stand before the name, so look at the whole tag.
        let start = lc[..at].rfind("<meta").unwrap_or(at);
        let stop = lc[at..].find('>').map_or(lc.len(), |i| at + i);
        let tag = &html[start..stop];
        if let Some(v) = attr(tag, "content") {
            let t = clean_html_text(&v);
            if !t.is_empty() {
                return Some(t);
            }
        }
    }
    None
}

/// A quoted attribute in a tag, either kind of quote.
fn attr(tag: &str, name: &str) -> Option<String> {
    let lc = tag.to_lowercase();
    let mut from = 0;
    while let Some(i) = lc[from..].find(name) {
        let at = from + i;
        from = at + name.len();
        let before_ok = at == 0 || !lc.as_bytes()[at - 1].is_ascii_alphanumeric() && lc.as_bytes()[at - 1] != b'-';
        let rest = lc[from..].trim_start();
        if !before_ok || !rest.starts_with('=') {
            continue;
        }
        let skip = from + (lc[from..].len() - rest.len()) + 1;
        let rest = tag[skip..].trim_start();
        let quote = rest.chars().next()?;
        if quote != '"' && quote != '\'' {
            // An unquoted value runs to the next space.
            return rest.split_whitespace().next().map(str::to_owned);
        }
        let inner = &rest[1..];
        let end = inner.find(quote)?;
        return Some(inner[..end].to_string());
    }
    None
}

/// Where the page keeps its icon, made absolute against the page's own origin.
fn icon_href(html: &str, page_url: &str) -> Option<String> {
    let lc = html.to_lowercase();
    let origin = page_url.split("://").nth(1).map_or(page_url, |_| page_url);
    let origin = origin.split('/').take(3).collect::<Vec<_>>().join("/");
    let mut from = 0;
    while let Some(i) = lc[from..].find("<link") {
        let start = from + i;
        let stop = lc[start..].find('>').map_or(lc.len(), |k| start + k);
        let tag = &html[start..stop];
        from = stop.max(start + 1);
        let rel = attr(tag, "rel").unwrap_or_default().to_lowercase();
        let is_icon = rel.split_whitespace().any(|w| w == "icon") || rel.contains("apple-touch-icon");
        if let Some(href) = attr(tag, "href").filter(|_| is_icon) {
            let href = href.trim();
            if href.starts_with("http://") || href.starts_with("https://") {
                return Some(href.to_string());
            }
            if href.starts_with("//") {
                return Some(format!("https:{href}"));
            }
            if let Some(rest) = href.strip_prefix('/') {
                return Some(format!("{origin}/{rest}"));
            }
            if href.starts_with("data:") {
                return Some(href.to_string());
            }
            return Some(format!("{origin}/{href}"));
        }
    }
    None
}

/// Bing's suggestions from the `qsonhs` answer, which is JSON wrapped in a callback: `if(…) cb({…});`.
pub fn bing_suggestions(answer: &str, max: usize) -> Vec<String> {
    let Some(v) = json_in(answer) else { return vec![] };
    let Some(results) = v.get("AS").and_then(|a| a.get("Results")).and_then(|r| r.as_array()) else { return vec![] };
    let mut out: Vec<String> = vec![];
    for r in results {
        for s in r.get("Suggests").and_then(|s| s.as_array()).into_iter().flatten() {
            if let Some(t) = s.get("Txt").and_then(|t| t.as_str()) {
                let t = t.trim();
                if !t.is_empty() && !out.iter().any(|o| o == t) {
                    out.push(t.to_string());
                }
                if out.len() >= max {
                    return out;
                }
            }
        }
    }
    out
}

/// The first complete JSON object in a script: braces are counted, strings and escapes respected, so a callback
/// wrapped in `if (…) { … }` still gives up what it holds.
fn json_in(text: &str) -> Option<serde_json::Value> {
    for (open, _) in text.match_indices('{') {
        let (mut depth, mut in_str, mut esc) = (0i32, false, false);
        for (i, c) in text[open..].char_indices() {
            if in_str {
                if esc {
                    esc = false;
                } else if c == '\\' {
                    esc = true;
                } else if c == '"' {
                    in_str = false;
                }
                continue;
            }
            match c {
                '"' => in_str = true,
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        if let Ok(v) = serde_json::from_str(&text[open..open + i + 1]) {
                            return Some(v);
                        }
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_page_tells_its_name_and_face() {
        let html = r#"<html><head><title> Rust &amp; Windows </title>
            <meta property="og:description" content="Fast, lightweight tools">
            <link rel="icon" href="/favicon.ico"></head><body><h1>Hi</h1></body></html>"#;
        let p = preview(html, "https://example.com/a/b");
        assert_eq!(p.title, "Rust & Windows");
        assert_eq!(p.description, "Fast, lightweight tools");
        assert_eq!(p.icon, "https://example.com/favicon.ico");
        // Attributes in another order and single quotes still read.
        let odd = r#"<head><meta content='Other order' name='description'><link href='//cdn.example.com/i.png' rel='shortcut icon'></head>"#;
        let p = preview(odd, "https://example.com/");
        assert_eq!(p.description, "Other order");
        assert_eq!(p.icon, "https://cdn.example.com/i.png");
        let bare = preview("<html></html>", "https://example.com/x");
        assert_eq!((bare.title.as_str(), bare.description.as_str(), bare.icon.as_str()), ("example.com", "", ""));
    }
    #[test]
    fn bing_wraps_its_suggestions_in_a_callback() {
        let answer = r#"if(typeof window.bing.sug==='function'){window.bing.sug({"AS":{"Results":[{"Suggests":[{"Txt":"rust "},{"Txt":"rust lang"}]},{"Suggests":[{"Txt":"rust book"}]}]}});}"#;
        assert_eq!(bing_suggestions(answer, 6), ["rust", "rust lang", "rust book"]);
        assert_eq!(bing_suggestions(answer, 2), ["rust", "rust lang"]);
        assert!(bing_suggestions("oops", 6).is_empty());
        assert!(bing_suggestions(r#"{"AS":{"Results":[]}}"#, 6).is_empty());
    }
}
