//! Where pictures come from. A key is an app id, a path, or one of these prefixes.
//!
//! Ordinary icons (apps, programs, files, Start menu entries) are kept on disk under
//! `%LOCALAPPDATA%\Velour\icon-cache` once they have been found, so that the next start does not ask the shell for
//! four hundred icons again. The cache costs disk space, not memory: only the icons a panel shows are held in RAM.
use smooth_platform::image::Pixels;
use smooth_platform::{apps, image, util, vault, wins};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};
use std::sync::Once;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Pixels of an app icon; depends on how fine the screens are.
pub static SIZE: AtomicI32 = AtomicI32::new(64);

/// Are they seen on a light ground? Some apps have another picture for it.
pub static LIGHT: AtomicBool = AtomicBool::new(false);

/// Do full squares get round corners?
pub static ROUND: AtomicBool = AtomicBool::new(false);

/// Pictures that came with notifications.
pub const FACE: &str = "face:";

/// Pictures to look at closely: only a few of them are kept.
pub const BIG: &str = "big:";

/// Website icons live under this prefix, followed by the site's origin (`favicon:https://github.com`).
pub const FAVICON: &str = "favicon:";

/// The cache and picture key for a website's favicon: the origin of `url`, so every page of a site shares its icon.
pub fn favicon_key(url: &str) -> String {
    match smooth_core::sites::origin_of(url) {
        Some(origin) => format!("{FAVICON}{origin}"),
        None => format!("{FAVICON}{}", url.trim()),
    }
}

/// How long a cached app icon is trusted before it is read from the source again.
const CACHE_FRESH: Duration = Duration::from_secs(14 * 24 * 60 * 60);
/// Files older than this are swept from the cache when this process first writes to it.
const CACHE_KEEP: Duration = Duration::from_secs(21 * 24 * 60 * 60);
const CACHE_MAGIC: &[u8; 4] = b"SMI1";

/// Slow; runs on a worker thread. `window` is one of the app's, if it has any.
pub fn load(key: &str, window: Option<isize>) -> Option<Pixels> {
    let px = SIZE.load(Relaxed);
    if let Some(origin) = key.strip_prefix(FAVICON) {
        return favicon(key, origin, px);
    }
    // Windows cannot look into the pictures that were copied.
    let ours = |p, max| vault::ours(p).then(|| image::decode(&vault::read(p).ok()?, max).ok()).flatten();
    if let Some(p) = key.strip_prefix("preview:") {
        return ours(p, 256).or_else(|| apps::preview(p, 256));
    }
    if let Some(p) = key.strip_prefix(BIG) {
        let big = crate::jobs::BIG;
        return ours(p, big).or_else(|| image::load(p, big).ok()).or_else(|| apps::preview(p, 256));
    }
    if let Some(p) = key.strip_prefix("wall:") {
        return image::load(p, 280).ok();
    }
    if let Some(p) = key.strip_prefix(FACE) {
        return image::load(p, 128).ok();
    }
    if key.starts_with("tray:") || key.is_empty() {
        return None;
    }
    let round = |p| if ROUND.load(Relaxed) { image::round_off(p) } else { p };
    let ext = std::path::Path::new(key).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    // An icon chosen by the user, or a picture standing for a file: read the picture itself, never cached as an app icon.
    if key.contains(":\\") && ["png", "jpg", "jpeg", "ico", "webp", "bmp"].contains(&ext.as_str()) {
        return image::load(key, SIZE.load(Relaxed).max(96) as u32).ok().map(round);
    }
    if let Some(p) = read_cache(key, px) {
        return Some(round(p));
    }
    // Without an icon in the program Windows would only give a blank one.
    let own = window.filter(|_| matches!(ext.as_str(), "exe" | "lnk") && !apps::has_icon(key)).and_then(wins::icon);
    let mut found = own.or_else(|| apps::icon(key, px, LIGHT.load(Relaxed)));
    if found.is_none() && !key.contains(":\\") {
        // A Start menu entry whose shell icon could not be read: try the program its shortcut starts.
        let target = apps::target(key);
        if !target.is_empty() && !target.eq_ignore_ascii_case(key) {
            found = apps::icon(&target, px, LIGHT.load(Relaxed));
        }
    }
    let found = found.or_else(|| apps::sender_icon(key)).or_else(|| window.and_then(wins::icon));
    if let Some(ref p) = found {
        write_cache(key, px, p);
    }
    found.map(round)
}

/// A website's icon, kept in the icon cache: fresh for two weeks, and even a stale copy still answers when the
/// network is down, so pinned sites keep their faces offline.
fn favicon(key: &str, origin: &str, px: i32) -> Option<Pixels> {
    let path = cache_path(key, px);
    if let Some(path) = &path {
        let fresh = std::fs::metadata(path).ok().and_then(|m| m.modified().ok()).and_then(|t| SystemTime::now().duration_since(t).ok()).is_some_and(|age| age <= CACHE_FRESH);
        if fresh {
            if let Some(p) = std::fs::read(path).ok().and_then(|b| unpack(&b)) {
                return Some(p);
            }
        }
    }
    if let Some(p) = fetch_favicon(origin, px.max(1) as u32) {
        write_cache(key, px, &p);
        return Some(p);
    }
    let stale = path.as_ref().and_then(|p| std::fs::read(p).ok()).and_then(|b| unpack(&b))?;
    write_cache(key, px, &stale);
    Some(stale)
}

fn fetch_favicon(url: &str, max: u32) -> Option<Pixels> {
    let origin = smooth_core::sites::origin_of(url)?;
    let ico = format!("{origin}/favicon.ico");
    if let Some(p) = fetch_icon(&ico, max) {
        return Some(p);
    }
    // No plain favicon.ico (or it was not a picture): read the page's head for the icon it names.
    let page_url = format!("{origin}/");
    if let Some(html) = fetch_bytes(&page_url, "text/html,application/xhtml+xml") {
        let text = smooth_platform::web::decode_text(&html);
        let mut icon = smooth_core::page::preview(&text, &page_url).icon;
        if let Some(rest) = icon.strip_prefix("http://") {
            icon = format!("https://{rest}");
        }
        if icon.starts_with("https://") && icon != ico {
            if let Some(p) = fetch_icon(&icon, max) {
                return Some(p);
            }
        }
    }
    for path in ["/apple-touch-icon.png", "/apple-touch-icon-precomposed.png"] {
        if let Some(p) = fetch_icon(&format!("{origin}{path}"), max) {
            return Some(p);
        }
    }
    None
}

fn fetch_icon(url: &str, max: u32) -> Option<Pixels> {
    let bytes = fetch_bytes(url, "image/png,image/x-icon,image/vnd.microsoft.icon,image/webp,image/*;q=0.8,*/*;q=0.5")?;
    let p = image::decode(&bytes, max).ok()?;
    (p.w > 0 && p.h > 0).then_some(p)
}

/// Fetch a small resource, following up to three `Location` redirects on https.
fn fetch_bytes(url: &str, accept: &str) -> Option<Vec<u8>> {
    let mut current = url.to_string();
    for _ in 0..4 {
        let r = smooth_platform::web::request("GET", &current, &[("Accept", accept)], None, 768 << 10, &["Location"], 2500, 4000, |_| {}).ok()?;
        if (200..300).contains(&r.status) {
            return (!r.body.is_empty()).then_some(r.body);
        }
        if !matches!(r.status, 301 | 302 | 303 | 307 | 308) {
            return None;
        }
        current = resolve_location(&current, r.header("Location")?)?;
    }
    None
}

fn resolve_location(base: &str, location: &str) -> Option<String> {
    let loc = location.trim();
    if loc.is_empty() {
        return None;
    }
    if loc.starts_with("https://") {
        return Some(loc.to_string());
    }
    if let Some(rest) = loc.strip_prefix("//") {
        return Some(format!("https://{rest}"));
    }
    if loc.starts_with("http://") {
        return Some(loc.to_string());
    }
    let origin = smooth_core::sites::origin_of(base)?;
    if loc.starts_with('/') {
        return Some(format!("{origin}{loc}"));
    }
    let path = base.split(['?', '#']).next().unwrap_or(base);
    let dir = path.rfind('/').filter(|i| *i >= "https://".len()).map_or_else(|| format!("{origin}/"), |i| path[..=i].to_string());
    Some(format!("{dir}{loc}"))
}

/// Where the cached picture of `key` at `px` lives, or `None` for keys that are not cached (notification-area icons,
/// previews and large pictures have sources of their own).
fn cache_path(key: &str, px: i32) -> Option<PathBuf> {
    if key.is_empty() || key.starts_with("tray:") {
        return None;
    }
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |bytes: &[u8]| {
        for b in bytes {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100_0000_01b3);
        }
    };
    eat(&px.to_le_bytes());
    eat(key.as_bytes());
    // For a real file, a changed file (an updated program, a new association) gets a new cache entry.
    if let Ok(meta) = std::fs::metadata(key) {
        eat(&meta.len().to_le_bytes());
        if let Ok(t) = meta.modified() {
            if let Ok(d) = t.duration_since(UNIX_EPOCH) {
                eat(&d.as_secs().to_le_bytes());
            }
        }
    }
    Some(util::data_dir().join("icon-cache").join(format!("{px}-{h:016x}.bin")))
}

/// `SMI1`, then width and height as 32-bit little-endian numbers, then the BGRA pixels.
fn pack(p: &Pixels) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + p.bgra.len());
    out.extend_from_slice(CACHE_MAGIC);
    out.extend_from_slice(&p.w.to_le_bytes());
    out.extend_from_slice(&p.h.to_le_bytes());
    out.extend_from_slice(&p.bgra);
    out
}

fn unpack(bytes: &[u8]) -> Option<Pixels> {
    let (head, bgra) = bytes.split_at_checked(12)?;
    if &head[..4] != CACHE_MAGIC {
        return None;
    }
    let w = u32::from_le_bytes(head[4..8].try_into().ok()?);
    let h = u32::from_le_bytes(head[8..12].try_into().ok()?);
    if w == 0 || h == 0 || w > 512 || h > 512 || bgra.len() != w as usize * h as usize * 4 {
        return None;
    }
    Some(Pixels { w, h, bgra: bgra.to_vec() })
}

fn read_cache(key: &str, px: i32) -> Option<Pixels> {
    let path = cache_path(key, px)?;
    let meta = std::fs::metadata(&path).ok()?;
    if meta.modified().ok().and_then(|t| SystemTime::now().duration_since(t).ok()).is_some_and(|age| age > CACHE_FRESH) {
        let _ = std::fs::remove_file(&path);
        return None;
    }
    unpack(&std::fs::read(path).ok()?)
}

fn write_cache(key: &str, px: i32, p: &Pixels) {
    let Some(path) = cache_path(key, px) else { return };
    static SWEEP: Once = Once::new();
    SWEEP.call_once(sweep_cache);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = smooth_core::store::write_atomic(&path, &pack(p));
}

/// Removes cache files that have not been written or read for three weeks, so the folder does not grow forever.
fn sweep_cache() {
    let Some(dir) = cache_path("sweep", 64).and_then(|p| p.parent().map(|d| d.to_path_buf())) else { return };
    let now = SystemTime::now();
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let old = f.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| now.duration_since(t).ok()).is_some_and(|age| age > CACHE_KEEP);
        if old {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cached_picture_round_trips_and_rubbish_is_refused() {
        let p = Pixels { w: 2, h: 1, bgra: vec![1, 2, 3, 255, 5, 6, 7, 0] };
        let bytes = pack(&p);
        assert_eq!(bytes.len(), 12 + 8);
        assert_eq!(unpack(&bytes), Some(p));
        assert_eq!(unpack(&bytes[..8]), None);
        assert_eq!(unpack(b"XXXX\x02\0\0\0\x01\0\0\0"), None);
        // Dimensions that do not match the pixels, or would make an enormous picture, are refused.
        let mut bad = bytes.clone();
        bad[4] = 3;
        assert_eq!(unpack(&bad), None);
        assert_eq!(unpack(b"SMI1\xff\xff\0\0\xff\xff\0\0"), None);
    }

    #[test]
    fn only_ordinary_icons_are_cached() {
        assert!(cache_path("C:\\Windows\\notepad.exe", 64).is_some());
        assert!(cache_path("MSEdge", 64).is_some());
        assert!(cache_path("tray:1", 64).is_none());
        assert!(cache_path("", 64).is_none());
        // A bigger size is a different entry, so a screen at 150% never gets the 64 px picture.
        assert_ne!(cache_path("MSEdge", 64), cache_path("MSEdge", 96));
        // Website icons are cached under their origin, so every page of a site shares one entry.
        assert_eq!(favicon_key("https://www.YouTube.com/watch?v=1"), "favicon:https://www.youtube.com");
        assert_eq!(favicon_key("http://example.com/a"), "favicon:https://example.com");
        assert!(cache_path(&favicon_key("https://github.com"), 64).is_some());
        assert_eq!(resolve_location("https://www.youtube.com/favicon.ico", "/s/desktop/icon.png").as_deref(), Some("https://www.youtube.com/s/desktop/icon.png"));
        assert_eq!(resolve_location("https://github.com/favicon.ico", "//cdn.example.com/i.png").as_deref(), Some("https://cdn.example.com/i.png"));
        assert_eq!(resolve_location("https://example.com/a/b", "i.png").as_deref(), Some("https://example.com/a/i.png"));
    }
}
