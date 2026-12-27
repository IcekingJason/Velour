//! Colour profiles of a display: the display ICC profiles installed on the PC, which one is the display's default for
//! standard (SDR) or advanced colour (HDR) right now, and switching it. Uses the `ColorProfile*` functions of mscms —
//! the ones Windows 11's own *Settings → Display → Colour profile* page uses — with per-user association, so no
//! administrator rights are needed.
use std::mem::size_of;
use windows::core::PCWSTR;
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::{ERROR_SUCCESS, HLOCAL, LocalFree, LUID};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITORINFOEXW};
use windows::Win32::UI::ColorSystem::*;

/// One active display path, as DisplayConfig and the colour profile APIs name it.
#[derive(Clone, Debug)]
struct Screen {
    /// Adapter LUID and source id: what the colour profile APIs take.
    adapter: LUID,
    source: u32,
    /// Adapter LUID and target id: what DisplayConfig's per-target queries take.
    target_adapter: LUID,
    target_id: u32,
    /// The monitor's friendly name, e.g. `LQ144P1JX01`.
    name: String,
    /// The GDI device name (`\\.\DISPLAY1`), for matching a monitor handle.
    gdi: String,
}

fn text(wide: &[u16]) -> String {
    let end = wide.iter().position(|&c| c == 0).unwrap_or(wide.len());
    String::from_utf16_lossy(&wide[..end])
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn active_screens() -> Vec<Screen> {
    unsafe {
        let (mut paths_n, mut modes_n) = (0u32, 0u32);
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut paths_n, &mut modes_n) != ERROR_SUCCESS || paths_n == 0 {
            return vec![];
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); paths_n as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); modes_n as usize];
        if QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut paths_n, paths.as_mut_ptr(), &mut modes_n, modes.as_mut_ptr(), None) != ERROR_SUCCESS {
            return vec![];
        }
        let mut out = vec![];
        for path in paths.iter().take(paths_n as usize) {
            let target = &path.targetInfo;
            if !target.targetAvailable.as_bool() {
                continue;
            }
            let mut name = DISPLAYCONFIG_TARGET_DEVICE_NAME::default();
            name.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME;
            name.header.size = size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32;
            name.header.adapterId = target.adapterId;
            name.header.id = target.id;
            let friendly = if DisplayConfigGetDeviceInfo(&mut name.header) == 0 { text(&name.monitorFriendlyDeviceName) } else { String::new() };
            let mut source = DISPLAYCONFIG_SOURCE_DEVICE_NAME::default();
            source.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME;
            source.header.size = size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32;
            source.header.adapterId = path.sourceInfo.adapterId;
            source.header.id = path.sourceInfo.id;
            let gdi = if DisplayConfigGetDeviceInfo(&mut source.header) == 0 { text(&source.viewGdiDeviceName) } else { String::new() };
            out.push(Screen {
                adapter: target.adapterId,
                source: path.sourceInfo.id,
                target_adapter: target.adapterId,
                target_id: target.id,
                name: friendly,
                gdi,
            });
        }
        out
    }
}

/// The monitor's GDI device name (`\\.\DISPLAY1`), or `None` when the handle is unknown.
fn monitor_gdi(monitor: isize) -> Option<String> {
    if monitor == 0 {
        return None;
    }
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    let ok = unsafe { GetMonitorInfoW(HMONITOR(monitor as _), &mut info as *mut _ as _).as_bool() };
    ok.then(|| text(&info.szDevice))
}

/// The active display under `monitor`, or the first active display when it cannot be told (0, unknown handle).
fn pick(monitor: isize) -> Option<Screen> {
    let all = active_screens();
    if let Some(gdi) = monitor_gdi(monitor) {
        if let Some(found) = all.iter().find(|s| s.gdi.eq_ignore_ascii_case(&gdi)) {
            return Some(found.clone());
        }
    }
    all.into_iter().next()
}

/// The scope the current user's profile choice lives in. Choosing always writes the current user's scope, which
/// needs no administrator rights; reading falls back to the system-wide profile when the user has none yet.
fn scope_of(screen: &Screen) -> WCS_PROFILE_MANAGEMENT_SCOPE {
    unsafe { ColorProfileGetDisplayUserScope(screen.adapter, screen.source) }.unwrap_or(WCS_PROFILE_MANAGEMENT_SCOPE_CURRENT_USER)
}

fn read_in(scope: WCS_PROFILE_MANAGEMENT_SCOPE, screen: &Screen, subtype: COLORPROFILESUBTYPE) -> Option<String> {
    unsafe {
        let p = ColorProfileGetDisplayDefault(scope, screen.adapter, screen.source, CPT_ICC, subtype).ok()?;
        if p.is_null() {
            return None;
        }
        let name = p.to_string().ok();
        let _ = LocalFree(Some(HLOCAL(p.0 as _)));
        name.filter(|s| !s.is_empty())
    }
}

fn read_default(screen: &Screen, subtype: COLORPROFILESUBTYPE) -> Option<String> {
    read_in(WCS_PROFILE_MANAGEMENT_SCOPE_CURRENT_USER, screen, subtype)
        .or_else(|| read_in(WCS_PROFILE_MANAGEMENT_SCOPE_SYSTEM_WIDE, screen, subtype))
}

/// Which profile subtype applies now: advanced colour (`CPST_EXTENDED_DISPLAY_COLOR_MODE`) while HDR is on, standard
/// (`CPST_STANDARD_DISPLAY_COLOR_MODE`) otherwise.
fn subtype(screen: &Screen) -> COLORPROFILESUBTYPE {
    if crate::display::target_hdr(screen.target_adapter, screen.target_id) {
        CPST_EXTENDED_DISPLAY_COLOR_MODE
    } else {
        CPST_STANDARD_DISPLAY_COLOR_MODE
    }
}

/// Whether a file name is one of Windows' GUID-named virtual display profiles (`{…}.icm`), which would only clutter
/// a list of the profiles people choose by name.
fn generated(name: &str) -> bool {
    name.starts_with('{') && name.contains('}')
}

/// Installed ICC profiles fit for displays (class `mntr`, colour space `RGB`), current default first, then by name.
/// GUID-named virtual profiles are left out unless they are the current default.
fn installed(current: &str) -> Vec<String> {
    let mut dir = vec![0u16; 260];
    let mut size = dir.len() as u32;
    let ok = unsafe { GetColorDirectoryW(None, Some(windows::core::PWSTR(dir.as_mut_ptr())), &mut size) }.as_bool();
    if !ok {
        return vec![];
    }
    let end = dir.iter().position(|&c| c == 0).unwrap_or(dir.len());
    let dir = std::path::PathBuf::from(String::from_utf16_lossy(&dir[..end]));
    let mut names: Vec<String> = vec![];
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let ext = path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase());
            if !matches!(ext.as_deref(), Some("icc" | "icm")) {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()).map(|n| n.to_string()) else { continue };
            if generated(&name) && !name.eq_ignore_ascii_case(current) {
                continue;
            }
            let Ok(bytes) = std::fs::read(&path) else { continue };
            // ICC header: bytes 12..16 are the device class ("mntr" = display), 16..20 the data colour space.
            if bytes.len() < 128 || &bytes[12..16] != b"mntr" || &bytes[16..20] != b"RGB " {
                continue;
            }
            if !names.iter().any(|n| n.eq_ignore_ascii_case(&name)) {
                names.push(name);
            }
        }
    }
    names.sort_by_key(|n| n.to_lowercase());
    if !current.is_empty() {
        if let Some(at) = names.iter().position(|n| n.eq_ignore_ascii_case(current)) {
            let cur = names.remove(at);
            names.insert(0, cur);
        } else {
            names.insert(0, current.to_string());
        }
    }
    names
}

/// What the colour profile page shows: the display, the mode it is in, its current default for that mode, the
/// default of the other mode, and the installed display profiles to choose from (current one first).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Profiles {
    /// Friendly name of the display, e.g. `LQ144P1JX01`; empty when no active display was found.
    pub display: String,
    /// True while the display is in advanced colour (HDR) mode, so choosing sets the HDR profile.
    pub advanced: bool,
    /// File name of the profile in effect now for this mode; empty when there is none.
    pub current: String,
    /// File name of the default for the other mode (SDR when HDR is on, HDR when it is off); empty when none.
    pub other: String,
    /// Installed display profiles; the current one first when it is known.
    pub profiles: Vec<String>,
}

/// Reads the colour profiles of the display under `monitor` (0 for the first active display).
pub fn snapshot(monitor: isize) -> Profiles {
    let Some(screen) = pick(monitor) else { return Profiles::default() };
    let now = subtype(&screen);
    let advanced = now == CPST_EXTENDED_DISPLAY_COLOR_MODE;
    let (current, other) = if advanced {
        (read_default(&screen, CPST_EXTENDED_DISPLAY_COLOR_MODE), read_default(&screen, CPST_STANDARD_DISPLAY_COLOR_MODE))
    } else {
        (read_default(&screen, CPST_STANDARD_DISPLAY_COLOR_MODE), read_default(&screen, CPST_EXTENDED_DISPLAY_COLOR_MODE))
    };
    let (current, other) = (current.unwrap_or_default(), other.unwrap_or_default());
    let profiles = installed(&current);
    Profiles { display: screen.name, advanced, current, other, profiles }
}

/// Makes `profile` (a file name in the colour directory) the default colour profile of the display under `monitor`
/// for the mode it is in now (HDR when HDR is on, standard otherwise), for the current user. The change is applied
/// at once; true when Windows accepted it.
pub fn choose(monitor: isize, profile: &str) -> bool {
    let Some(screen) = pick(monitor) else { return false };
    let now = subtype(&screen);
    let advanced = now == CPST_EXTENDED_DISPLAY_COLOR_MODE;
    let name = wide(profile);
    let ptr = PCWSTR(name.as_ptr());
    let set = |scope| unsafe { ColorProfileSetDisplayDefaultAssociation(scope, ptr, CPT_ICC, now, screen.adapter, screen.source) };
    if set(WCS_PROFILE_MANAGEMENT_SCOPE_CURRENT_USER).is_ok() {
        return true;
    }
    // A profile not yet associated with this display: associate it as the default for this mode, then try again.
    let added = unsafe {
        ColorProfileAddDisplayAssociation(WCS_PROFILE_MANAGEMENT_SCOPE_CURRENT_USER, ptr, screen.adapter, screen.source, true, advanced)
    };
    if added.is_ok() && set(WCS_PROFILE_MANAGEMENT_SCOPE_CURRENT_USER).is_ok() {
        return true;
    }
    // Machines whose profile choice is system-wide: try that scope as well.
    let scope = scope_of(&screen);
    if scope == WCS_PROFILE_MANAGEMENT_SCOPE_SYSTEM_WIDE {
        return set(scope).is_ok();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_display_has_installed_profiles_and_a_default() {
        let snap = snapshot(0);
        assert!(snap.display.is_empty() || !snap.profiles.is_empty(), "profiles are listed for an active display: {snap:?}");
        if !snap.profiles.is_empty() {
            if !snap.current.is_empty() {
                assert!(snap.profiles[0].eq_ignore_ascii_case(&snap.current), "the current default comes first: {snap:?}");
            }
            assert!(snap.profiles.iter().all(|p| !p.is_empty()), "{snap:?}");
            assert!(snap.profiles.iter().filter(|p| generated(p)).count() <= 1, "GUID-named virtual profiles are left out: {snap:?}");
        }
    }
}
