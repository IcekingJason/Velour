//! Input methods and keyboard layouts: the layouts the user has installed, which one the window in front uses, its
//! IME conversion mode (native language against plain letters), switching layouts, and opening the touch keyboard.
use std::ffi::c_void;
use std::path::Path;
use windows::core::*;
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use windows::Win32::UI::Input::Ime::{ImmGetDefaultIMEWnd, IMC_SETCONVERSIONMODE};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, LoadKeyboardLayoutW, KLF_NOTELLSHELL};
use windows::Win32::UI::Shell::{FrameworkInputPane, IFrameworkInputPane, SHLoadIndirectString};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetDesktopWindow, GetForegroundWindow, GetWindowThreadProcessId, IsWindow, IsWindowVisible, PostMessageW, SendMessageTimeoutW, SMTO_ABORTIFHUNG, WM_IME_CONTROL,
    WM_INPUTLANGCHANGEREQUEST,
};

/// One installed keyboard layout or input method.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    /// The HKL handle, as an integer so the state can keep and compare it.
    pub hkl: isize,
    /// Its name in the user's Windows language, e.g. "Chinese (Simplified) - US Keyboard" or "Japanese".
    pub name: String,
}

/// What is installed and what the window in front is using.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Input {
    pub layouts: Vec<Layout>,
    /// The HKL the target window's thread has now.
    pub active: isize,
    /// Whether that layout is an IME with a conversion mode Windows can read.
    pub has_ime: bool,
    /// True while the IME is in its native mode (Chinese, Japanese, Korean input); false for plain letters.
    pub native: bool,
    /// True when the IME is in full-width mode, false for half-width.
    pub full_shape: bool,
    /// True when the IME uses native (Chinese) punctuation, false for plain punctuation.
    pub symbol: bool,
}

/// Conversion mode bits of `IMC_GETCONVERSIONMODE` / `IMC_SETCONVERSIONMODE` (`IME_CMODE_*`).
const CMODE_NATIVE: u32 = 0x0001;
const CMODE_FULLSHAPE: u32 = 0x0008;
const CMODE_SYMBOL: u32 = 0x0400;
const IMC_GETCONVERSIONMODE: usize = 1;

/// The window to ask about: the one Velour came from while a panel is open, otherwise the foreground window.
fn hwnd_of(h: isize) -> HWND {
    HWND(h as *mut c_void)
}

fn target_hwnd(target: isize) -> isize {
    if target != 0 && unsafe { IsWindow(Some(hwnd_of(target))).as_bool() } {
        target
    } else {
        unsafe { GetForegroundWindow().0 as isize }
    }
}

fn active_hkl(hwnd: isize) -> isize {
    unsafe {
        let tid = GetWindowThreadProcessId(hwnd_of(hwnd), None);
        GetKeyboardLayout(tid).0 as isize
    }
}

/// The conversion mode bits of the target window's IME, or `None` when it has no IME window.
fn conversion_mode(hwnd: isize) -> Option<u32> {
    unsafe {
        let ime = ImmGetDefaultIMEWnd(hwnd_of(hwnd));
        if ime.0.is_null() {
            return None;
        }
        let mut out = 0usize;
        let ok = SendMessageTimeoutW(ime, WM_IME_CONTROL, WPARAM(IMC_GETCONVERSIONMODE), LPARAM(0), SMTO_ABORTIFHUNG, 200, Some(&mut out));
        (ok.0 != 0).then_some(out as u32)
    }
}

/// The display name Windows gives a layout: its `Layout Display Name` indirect string, or `Layout Text`.
fn layout_name(klid: &str) -> String {
    let key = format!(r"SYSTEM\CurrentControlSet\Control\Keyboard Layouts\{klid}");
    if let Some(source) = crate::util::reg_text(HKEY_LOCAL_MACHINE, &key, "Layout Display Name") {
        if let Some(name) = indirect(&source) {
            return name;
        }
    }
    crate::util::reg_text(HKEY_LOCAL_MACHINE, &key, "Layout Text").unwrap_or_else(|| klid.to_string())
}

fn indirect(source: &str) -> Option<String> {
    let src: Vec<u16> = source.encode_utf16().chain(std::iter::once(0)).collect();
    let mut buf = [0u16; 512];
    unsafe { SHLoadIndirectString(PCWSTR(src.as_ptr()), &mut buf, None).ok()? };
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let text = String::from_utf16_lossy(&buf[..end]);
    (!text.is_empty()).then_some(text)
}

/// The installed layouts in the user's order, from `HKCU\Keyboard Layout\Preload`.
fn installed() -> Vec<Layout> {
    let mut out = vec![];
    for i in 1..=64 {
        let Some(klid) = crate::util::reg_text(HKEY_CURRENT_USER, r"Keyboard Layout\Preload", &i.to_string()) else { break };
        let klid = klid.trim().to_ascii_uppercase();
        if klid.is_empty() {
            continue;
        }
        let wide: Vec<u16> = klid.encode_utf16().chain(std::iter::once(0)).collect();
        let Ok(hkl) = (unsafe { LoadKeyboardLayoutW(PCWSTR(wide.as_ptr()), KLF_NOTELLSHELL) }) else { continue };
        let hkl = hkl.0 as isize;
        if out.iter().any(|l: &Layout| l.hkl == hkl) {
            continue;
        }
        out.push(Layout { hkl, name: layout_name(&klid) });
    }
    out
}

/// What the target window (or the foreground window when `target` is 0) uses now, and all installed layouts.
pub fn snapshot(target: isize) -> Input {
    let hwnd = target_hwnd(target);
    let mode = conversion_mode(hwnd);
    let bit = |mask: u32| mode.is_some_and(|m| m & mask != 0);
    Input { layouts: installed(), active: active_hkl(hwnd), has_ime: mode.is_some(), native: bit(CMODE_NATIVE), full_shape: bit(CMODE_FULLSHAPE), symbol: bit(CMODE_SYMBOL) }
}

/// Asks the target window's thread to switch to `hkl`; Windows activates it for that window's thread.
pub fn switch_layout(target: isize, hkl: isize) -> bool {
    let hwnd = target_hwnd(target);
    if hwnd == 0 || hkl == 0 {
        return false;
    }
    unsafe { PostMessageW(Some(hwnd_of(hwnd)), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(hkl)).is_ok() }
}

/// Turns one conversion-mode bit of the target window's IME on or off, keeping the other bits as they are.
pub fn set_ime_flag(target: isize, mask: u32, on: bool) -> bool {
    let hwnd = target_hwnd(target);
    let Some(mode) = conversion_mode(hwnd) else { return false };
    unsafe {
        let ime = ImmGetDefaultIMEWnd(hwnd_of(hwnd));
        let next = if on { mode | mask } else { mode & !mask };
        SendMessageTimeoutW(ime, WM_IME_CONTROL, WPARAM(IMC_SETCONVERSIONMODE as usize), LPARAM(next as isize), SMTO_ABORTIFHUNG, 300, None).0 != 0
    }
}

/// Turns the IME conversion mode of the target window on (native input) or off (plain letters).
pub fn set_ime_mode(target: isize, native: bool) -> bool {
    set_ime_flag(target, CMODE_NATIVE, native)
}

/// Switches the IME between full-width and half-width characters.
pub fn set_ime_full_shape(target: isize, full: bool) -> bool {
    set_ime_flag(target, CMODE_FULLSHAPE, full)
}

/// Switches the IME between Chinese/native punctuation and plain punctuation.
pub fn set_ime_symbol(target: isize, symbol: bool) -> bool {
    set_ime_flag(target, CMODE_SYMBOL, symbol)
}

/// The place the Windows touch / on-screen keyboard takes on the desktop, in physical screen pixels:
/// `(left, top, right, bottom)`. `None` while it is not showing.
pub fn keyboard_bounds() -> Option<(i32, i32, i32, i32)> {
    let pane = input_pane()?;
    let r: RECT = unsafe { pane.Location() }.ok()?;
    (r.right > r.left && r.bottom > r.top).then_some((r.left, r.top, r.right, r.bottom))
}

thread_local! {
    /// One framework input pane per thread that asks about the keyboard.
    static PANE: std::cell::RefCell<Option<IFrameworkInputPane>> = const { std::cell::RefCell::new(None) };
}

fn input_pane() -> Option<IFrameworkInputPane> {
    PANE.with(|cell| {
        let mut pane = cell.borrow_mut();
        if pane.is_none() {
            *pane = unsafe { CoCreateInstance(&FrameworkInputPane, None, CLSCTX_ALL) }.ok();
        }
        pane.clone()
    })
}

/// Whether the Windows touch keyboard is on screen, so tapping another text box does not start a second copy.
pub fn touch_keyboard_open() -> bool {
    if keyboard_bounds().is_some() {
        return true;
    }
    unsafe { FindWindowW(w!("IPTip_Main_Window"), None).is_ok_and(|h| IsWindowVisible(h).as_bool()) }
}

#[interface("37c994e7-432b-4834-a2f7-dce1f13b834b")]
unsafe trait ITipInvocation: IUnknown {
    fn toggle(&self, hwnd: HWND) -> HRESULT;
}
const UIHOST_NO_LAUNCH: GUID = GUID::from_u128(0x4ce576fa_83dc_4f88_951c_9d0782b4e376);

/// Shows the touch keyboard: the one Windows 11 keeps for touch, toggled the same way its taskbar button does,
/// otherwise the classic TabTip or the on-screen keyboard.
pub fn touch_keyboard() -> bool {
    if let Ok(tip) = unsafe { CoCreateInstance::<_, ITipInvocation>(&UIHOST_NO_LAUNCH, None, CLSCTX_ALL) } {
        if unsafe { tip.toggle(GetDesktopWindow()) }.is_ok() {
            return true;
        }
    }
    let tabtip = Path::new(r"C:\Program Files\Common Files\microsoft shared\ink\TabTip.exe");
    if tabtip.is_file() && crate::util::run(&tabtip.to_string_lossy(), "", false) {
        return true;
    }
    crate::util::run("osk.exe", "", false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_layouts_have_names_and_handles() {
        let layouts = installed();
        assert!(!layouts.is_empty(), "Windows always has at least one keyboard layout");
        assert!(layouts.iter().all(|l| l.hkl != 0 && !l.name.is_empty()));
        // The foreground snapshot's active handle is one of the installed layouts (or a valid handle Windows knows).
        let snap = snapshot(0);
        assert_eq!(snap.layouts, layouts);
        assert!(snap.active != 0);
    }

    #[test]
    fn keyboard_bounds_are_sane() {
        if let Some((l, t, r, b)) = keyboard_bounds() {
            assert!(r > l && b > t);
        }
    }

    #[test]
    #[ignore = "opens and closes the real Windows touch keyboard"]
    fn touch_keyboard_toggles() {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
        }
        assert!(keyboard_bounds().is_none(), "the keyboard starts hidden");
        assert!(touch_keyboard(), "the keyboard can be asked to show");
        let mut shown = false;
        for _ in 0..40 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if keyboard_bounds().is_some() {
                shown = true;
                break;
            }
        }
        assert!(shown, "the touch keyboard shows");
        assert!(touch_keyboard(), "the keyboard can be asked to hide");
        let mut hidden = false;
        for _ in 0..40 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if keyboard_bounds().is_none() {
                hidden = true;
                break;
            }
        }
        assert!(hidden, "the touch keyboard hides");
    }
}
