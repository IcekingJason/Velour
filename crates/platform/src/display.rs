//! HDR (Windows' advanced colour) of the active displays, through the documented DisplayConfig API.
//!
//! Every active display that says it supports advanced colour is looked at. Turning HDR on or off applies to all of
//! them together; a display that does not support it is left alone.
use std::mem::size_of;
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::{ERROR_SUCCESS, LUID};

/// What the displays say about HDR.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hdr {
    /// No active display supports advanced colour (or Windows could not be asked).
    #[default]
    Unavailable,
    Off,
    /// At least one display has HDR on.
    On,
}

/// The active targets that support advanced colour: adapter, target id, and whether it is on now.
fn targets() -> Vec<(LUID, u32, bool)> {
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
            let t = &path.targetInfo;
            if !t.targetAvailable.as_bool() {
                continue;
            }
            let mut info = DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO::default();
            info.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO;
            info.header.size = size_of::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>() as u32;
            info.header.adapterId = t.adapterId;
            info.header.id = t.id;
            if DisplayConfigGetDeviceInfo(&mut info.header) != ERROR_SUCCESS.0 as i32 {
                continue;
            }
            // Bit 0: advanced colour supported; bit 1: advanced colour (HDR) enabled now.
            let bits = info.Anonymous.value;
            if bits & 1 == 0 {
                continue;
            }
            out.push((t.adapterId, t.id, bits & 2 != 0));
        }
        out
    }
}

/// Whether one active target (its adapter and target id, as DisplayConfig names them) is in advanced colour (HDR)
/// mode now. False when the target does not support it or Windows does not say.
pub fn target_hdr(adapter: LUID, id: u32) -> bool {
    unsafe {
        let mut info = DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO::default();
        info.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO;
        info.header.size = size_of::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>() as u32;
        info.header.adapterId = adapter;
        info.header.id = id;
        // Bit 0: supported; bit 1: enabled now. Both must be set for the target to be in HDR.
        DisplayConfigGetDeviceInfo(&mut info.header) == ERROR_SUCCESS.0 as i32 && (info.Anonymous.value & 3) == 3
    }
}

/// HDR of the active displays: `Unavailable` when none supports it, `On` when any has it on.
pub fn hdr() -> Hdr {
    let t = targets();
    if t.is_empty() {
        Hdr::Unavailable
    } else if t.iter().any(|t| t.2) {
        Hdr::On
    } else {
        Hdr::Off
    }
}

/// Turns HDR on or off on every active display that supports it. `true` when at least one accepted it and none failed.
pub fn set_hdr(on: bool) -> bool {
    let mut changed = false;
    let mut ok = true;
    for (adapter, id, _) in targets() {
        unsafe {
            let mut set = DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE::default();
            set.header.r#type = DISPLAYCONFIG_DEVICE_INFO_SET_ADVANCED_COLOR_STATE;
            set.header.size = size_of::<DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE>() as u32;
            set.header.adapterId = adapter;
            set.header.id = id;
            set.Anonymous.value = u32::from(on);
            if DisplayConfigSetDeviceInfo(&set.header) == ERROR_SUCCESS.0 as i32 {
                changed = true;
            } else {
                ok = false;
            }
        }
    }
    changed && ok
}
