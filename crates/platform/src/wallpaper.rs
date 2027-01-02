//! The desktop picture: which it is, what it looks like, changing it, and hearing when it changes.
use crate::image::{self, Pixels};
use crate::util::{reg_text, take};
use crate::Post;
use std::cell::RefCell;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::{FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification, FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE};
use windows::Win32::System::Com::*;
use windows::Win32::System::Environment::ExpandEnvironmentStringsW;
use windows::Win32::System::Registry::{RegCloseKey, RegNotifyChangeKeyValue, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_NOTIFY, KEY_READ, REG_NOTIFY_CHANGE_LAST_SET};
use windows::Win32::System::Threading::{CreateEventW, WaitForMultipleObjects, INFINITE};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, EVENT_SYSTEM_DESKTOPSWITCH, MSG, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS};

fn desktop() -> Result<IDesktopWallpaper> {
    unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL) }
}

fn expand(s: &str) -> String {
    if !s.contains('%') {
        return s.to_string();
    }
    let mut buf = [0u16; 1024];
    let n = unsafe { ExpandEnvironmentStringsW(&HSTRING::from(s), Some(&mut buf)) } as usize;
    if n == 0 || n > buf.len() {
        s.to_string()
    } else {
        String::from_utf16_lossy(&buf[..n.saturating_sub(1)])
    }
}

/// The screen at a point of the desktop, by the name this interface has for it.
fn monitor(d: &IDesktopWallpaper, x: i32, y: i32) -> Option<HSTRING> {
    unsafe {
        let all: Vec<HSTRING> = (0..d.GetMonitorDevicePathCount().ok()?).filter_map(|i| Some(HSTRING::from(take(d.GetMonitorDevicePathAt(i).ok()?)))).collect();
        let rects: Vec<RECT> = all.iter().map(|m| d.GetMonitorRECT(m).unwrap_or_default()).collect();
        rects.iter().position(|r| holds(r, x, y)).map(|i| all[i].clone())
    }
}
fn holds(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

/// The picture shown at a point of the desktop, or a plain colour if there is none.
pub enum Picture {
    File(String),
    Colour(u8, u8, u8),
}
pub fn current(x: i32, y: i32) -> Picture {
    let read = || -> Result<Picture> {
        unsafe {
            let d = desktop()?;
            let mut path = monitor(&d, x, y).and_then(|m| d.GetWallpaper(&m).ok()).map(take).unwrap_or_default();
            if path.is_empty() {
                path = d.GetWallpaper(PCWSTR::null()).map(take).unwrap_or_default();
            }
            // A virtual desktop with a background of its own may leave the per-monitor query empty; the current
            // desktop's recorded picture is the next best answer.
            if path.is_empty() {
                if let Some(p) = reg_text(HKEY_CURRENT_USER, r"Control Panel\Desktop", "Wallpaper") {
                    let p = expand(&p);
                    if !p.is_empty() && std::path::Path::new(&p).is_file() {
                        path = p;
                    }
                }
            }
            if !path.is_empty() && std::path::Path::new(&path).is_file() {
                return Ok(Picture::File(path));
            }
            // Live wallpapers leave a copy of a frame here, and so does Windows itself.
            if let Some(a) = std::env::var_os("APPDATA") {
                let p = std::path::Path::new(&a).join(r"Microsoft\Windows\Themes\TranscodedWallpaper");
                if !path.is_empty() && p.is_file() {
                    return Ok(Picture::File(p.to_string_lossy().into_owned()));
                }
            }
            let c = d.GetBackgroundColor()?.0;
            Ok(Picture::Colour(c as u8, (c >> 8) as u8, (c >> 16) as u8))
        }
    };
    read().unwrap_or(Picture::Colour(20, 22, 30))
}

/// The picture desktops share when they have none of their own: the one Windows' personalisation names, or else
/// what the main screen shows now.
pub fn shared() -> Picture {
    if let Some(p) = reg_text(HKEY_CURRENT_USER, r"Control Panel\Desktop", "Wallpaper") {
        let p = expand(&p);
        if !p.is_empty() && std::path::Path::new(&p).is_file() {
            return Picture::File(p);
        }
    }
    current(0, 0)
}

/// A virtual desktop's own picture, or the shared one when it has none of its own, at `w`×`h`.
pub fn card(path: &str, fallback: &Picture, w: u32, h: u32) -> Pixels {
    if !path.is_empty() && std::path::Path::new(path).is_file() {
        return pixels(&Picture::File(path.to_string()), w, h);
    }
    pixels(fallback, w, h)
}

/// The desktop at `w`×`h`, cropped the way Windows fills the screen.
pub fn pixels(p: &Picture, w: u32, h: u32) -> Pixels {
    let plain = |r: u8, g: u8, b: u8| Pixels { w, h, bgra: [b, g, r, 255].repeat((w * h) as usize) };
    match p {
        Picture::Colour(r, g, b) => plain(*r, *g, *b),
        Picture::File(f) => match image::load(f, w.max(h) * 2) {
            Ok(i) => crop(&i, w, h),
            Err(_) => plain(20, 22, 30),
        },
    }
}
fn crop(i: &Pixels, w: u32, h: u32) -> Pixels {
    let k = (w as f32 / i.w as f32).max(h as f32 / i.h as f32);
    let (sw, sh) = ((w as f32 / k) as u32, (h as f32 / k) as u32);
    let (x, y) = ((i.w - sw.min(i.w)) / 2, (i.h - sh.min(i.h)) / 2);
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for r in 0..h {
        let sy = (y + (r as f32 / k) as u32).min(i.h - 1);
        for c in 0..w {
            let sx = (x + (c as f32 / k) as u32).min(i.w - 1);
            let at = ((sy * i.w + sx) * 4) as usize;
            out.extend_from_slice(&i.bgra[at..at + 4]);
        }
    }
    Pixels { w, h, bgra: out }
}

/// Change the picture of the screen at that point only.
pub fn set(path: &str, x: i32, y: i32) -> bool {
    let change = |d: IDesktopWallpaper| match monitor(&d, x, y) {
        Some(m) => unsafe { d.SetWallpaper(&m, &HSTRING::from(path)) },
        None => unsafe { d.SetWallpaper(PCWSTR::null(), &HSTRING::from(path)) },
    };
    desktop().and_then(change).is_ok()
}

/// Pictures to choose from: next to the current one, in Pictures\Wallpapers, and the ones that come with Windows.
pub fn choices(max: usize) -> Vec<String> {
    let mut dirs = vec![];
    if let Picture::File(f) = current(0, 0) {
        dirs.extend(std::path::Path::new(&f).parent().filter(|p| !p.ends_with("Themes")).map(|p| p.to_path_buf()));
    }
    if let Some(h) = std::env::var_os("USERPROFILE") {
        dirs.push(std::path::Path::new(&h).join(r"Pictures\Wallpapers"));
    }
    if let Some(w) = std::env::var_os("WINDIR") {
        let web = std::path::Path::new(&w).join(r"Web\Wallpaper");
        dirs.extend(std::fs::read_dir(web).into_iter().flatten().flatten().map(|d| d.path()));
    }
    let mut out: Vec<String> = vec![];
    for d in dirs {
        let mut v: Vec<_> = std::fs::read_dir(d)
            .into_iter()
            .flatten()
            .flatten()
            .map(|f| f.path())
            .filter(|p| p.extension().is_some_and(|e| ["jpg", "jpeg", "png", "bmp", "webp", "jxl"].contains(&e.to_string_lossy().to_lowercase().as_str())))
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        v.sort();
        for p in v {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out.truncate(max);
    out
}

/// What tells us a wallpaper may have changed: a registry setting, or a folder whose files changed.
struct Source {
    handle: HANDLE,
    key: Option<HKEY>,
    dir: bool,
}
impl Source {
    fn key(path: &str) -> Option<Source> {
        unsafe {
            let mut k = HKEY::default();
            RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(path), None, KEY_NOTIFY | KEY_READ, &mut k).ok().ok()?;
            let Ok(event) = CreateEventW(None, false, false, None) else {
                let _ = RegCloseKey(k);
                return None;
            };
            let s = Source { handle: event, key: Some(k), dir: false };
            if RegNotifyChangeKeyValue(k, false, REG_NOTIFY_CHANGE_LAST_SET, Some(event), true).is_ok() {
                Some(s)
            } else {
                None
            }
        }
    }
    fn dir(path: &std::path::Path) -> Option<Source> {
        unsafe {
            let h = FindFirstChangeNotificationW(&HSTRING::from(path.as_os_str()), false, FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_LAST_WRITE).ok()?;
            (!h.is_invalid()).then_some(Source { handle: h, key: None, dir: true })
        }
    }
    fn arm(&self) -> bool {
        unsafe {
            if self.dir {
                FindNextChangeNotification(self.handle).is_ok()
            } else {
                RegNotifyChangeKeyValue(self.key.unwrap_or_default(), false, REG_NOTIFY_CHANGE_LAST_SET, Some(self.handle), true).is_ok()
            }
        }
    }
}
impl Drop for Source {
    fn drop(&mut self) {
        unsafe {
            if self.dir {
                let _ = FindCloseChangeNotification(self.handle);
            } else {
                if let Some(k) = self.key {
                    let _ = RegCloseKey(k);
                }
                let _ = CloseHandle(self.handle);
            }
        }
    }
}

thread_local! {
    static DESKTOP_POST: RefCell<Option<Post<()>>> = const { RefCell::new(None) };
}

/// Reports whenever the desktop picture may have changed. Windows 11's Settings app does not broadcast
/// `WM_SETTINGCHANGE` for a wallpaper, and switching virtual desktops swaps a per-desktop picture without one; so this
/// listens to the settings that name it, the themes folder Windows writes the rendered copy into, and the shell's own
/// virtual desktop switch event. Nothing runs while none of them changes.
pub fn watch(post: Post<()>) {
    let notify = post.clone();
    crate::util::thread("wallpaper-watch", move || unsafe {
        let mut sources = vec![];
        for path in [r"Control Panel\Desktop", r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", r"Software\Microsoft\Windows\DWM"] {
            sources.extend(Source::key(path));
        }
        if let Some(a) = std::env::var_os("APPDATA") {
            let themes = std::path::Path::new(&a).join(r"Microsoft\Windows\Themes");
            if themes.is_dir() {
                sources.extend(Source::dir(&themes));
            }
        }
        while !sources.is_empty() {
            let handles: Vec<HANDLE> = sources.iter().map(|s| s.handle).collect();
            let r = WaitForMultipleObjects(&handles, false, INFINITE);
            if r == WAIT_FAILED {
                break;
            }
            let i = r.0.wrapping_sub(WAIT_OBJECT_0.0) as usize;
            if i >= sources.len() {
                break;
            }
            if !sources[i].arm() {
                sources.swap_remove(i);
            }
            notify(());
        }
    });

    crate::util::thread("desktop-watch", move || unsafe {
        DESKTOP_POST.set(Some(post));
        unsafe extern "system" fn hook(_: HWINEVENTHOOK, ev: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
            if ev == EVENT_SYSTEM_DESKTOPSWITCH {
                DESKTOP_POST.with_borrow(|p| {
                    if let Some(p) = p {
                        p(())
                    }
                });
            }
        }
        let hook = SetWinEventHook(EVENT_SYSTEM_DESKTOPSWITCH, EVENT_SYSTEM_DESKTOPSWITCH, None, Some(hook), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = DispatchMessageW(&m);
        }
        let _ = UnhookWinEvent(hook);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_belongs_to_one_screen() {
        // A main screen above two others, as Windows numbers the desktop.
        let screens = [(0, 0, 2560, 1440), (-640, 1440, 1280, 2520), (1280, 1440, 3200, 2520)].map(|(left, top, right, bottom)| RECT { left, top, right, bottom });
        let at = |x, y| screens.iter().enumerate().filter(|(_, r)| holds(r, x, y)).map(|(n, _)| n).collect::<Vec<_>>();
        assert_eq!([at(1280, 720), at(320, 1980), at(2240, 1980)], [[0], [1], [2]]);
        assert_eq!((at(1279, 1440), at(1280, 1440)), (vec![1], vec![2]), "the edge between two screens");
        assert!(at(-700, 0).is_empty());
    }
}
