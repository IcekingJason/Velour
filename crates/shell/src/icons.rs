//! Where pictures come from. A key is an app id, a path, or one of these prefixes.
//!
//! Ordinary icons (apps, programs, files, Start menu entries) are kept on disk under
//! `%LOCALAPPDATA%\Smooth\icon-cache` once they have been found, so that the next start does not ask the shell for
//! four hundred icons again. The cache costs disk space, not memory: only the icons a panel shows are held in RAM.
use smooth_platform::image::Pixels;
use smooth_platform::{apps, image, util, wins};
use std::path::PathBuf;
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};
use std::sync::Once;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Pixels of an app icon; depends on how fine the screens are.
pub static SIZE: AtomicI32 = AtomicI32::new(64);

/// Pictures that came with notifications.
pub const FACE: &str = "face:";

/// Pictures to look at closely: only a few of them are kept.
pub const BIG: &str = "big:";

/// How long a cached app icon is trusted before it is read from the source again.
const CACHE_FRESH: Duration = Duration::from_secs(14 * 24 * 60 * 60);
/// Files older than this are swept from the cache when this process first writes to it.
const CACHE_KEEP: Duration = Duration::from_secs(21 * 24 * 60 * 60);
const CACHE_MAGIC: &[u8; 4] = b"SMI1";

/// Slow; runs on a worker thread. `window` is one of the app's, if it has any.
pub fn load(key: &str, window: Option<isize>) -> Option<Pixels> {
    if let Some(p) = key.strip_prefix("preview:") {
        return apps::preview(p, 256);
    }
    if let Some(p) = key.strip_prefix(BIG) {
        return image::load(p, crate::jobs::BIG).ok().or_else(|| apps::preview(p, 256));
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
    let ext = std::path::Path::new(key).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    // An icon chosen by the user, or a picture standing for a file: read the picture itself, never cached as an app icon.
    if key.contains(":\\") && ["png", "jpg", "jpeg", "ico", "webp", "bmp"].contains(&ext.as_str()) {
        return image::load(key, 96).ok();
    }
    let px = SIZE.load(Relaxed);
    if let Some(p) = read_cache(key, px) {
        return Some(p);
    }
    // Without an icon in the program Windows would only give a blank one.
    let own = window.filter(|_| ext == "exe" && !apps::has_icon(key)).and_then(wins::icon);
    let mut found = own.or_else(|| apps::icon(key, px));
    if found.is_none() && !key.contains(":\\") {
        // A Start menu entry whose shell icon could not be read: try the program its shortcut starts.
        let target = apps::target(key);
        if !target.is_empty() && !target.eq_ignore_ascii_case(key) {
            found = apps::icon(&target, px);
        }
    }
    let found = found.or_else(|| apps::sender_icon(key));
    if let Some(ref p) = found {
        write_cache(key, px, p);
    }
    found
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
    }
}
