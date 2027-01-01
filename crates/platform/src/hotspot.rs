//! The mobile hotspot Windows shares over Wi-Fi, through the WinRT NetworkOperatorTetheringManager.
//!
//! A computer without a Wi-Fi adapter that can host a hotspot, or whose operator or policy turns it off, says
//! `Unavailable`; the quick settings tile then opens the Windows page instead.
use windows::Networking::Connectivity::{ConnectionProfile, NetworkInformation};
use windows::Networking::NetworkOperators::{NetworkOperatorTetheringManager, TetheringCapability, TetheringOperationStatus, TetheringOperationalState};

pub const PAGE: &str = "ms-settings:network-mobilehotspot";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    /// No connection profile or no Wi-Fi adapater able to share the connection.
    #[default]
    Unavailable,
    Off,
    /// On, with the connected client count and the adapter's maximum when Windows tells them.
    On {
        clients: Option<u32>,
        max: Option<u32>,
    },
    /// Windows is turning it on or off.
    Busy,
}

/// The manager for the internet connection profile, or the first profile Windows has when offline.
fn manager() -> Option<NetworkOperatorTetheringManager> {
    let mut profiles: Vec<ConnectionProfile> = vec![];
    if let Ok(p) = NetworkInformation::GetInternetConnectionProfile() {
        profiles.push(p);
    }
    if let Ok(list) = NetworkInformation::GetConnectionProfiles() {
        for p in list {
            profiles.push(p);
        }
    }
    for p in profiles {
        let Ok(cap) = NetworkOperatorTetheringManager::GetTetheringCapabilityFromConnectionProfile(&p) else { continue };
        if cap != TetheringCapability::Enabled {
            continue;
        }
        if let Ok(m) = NetworkOperatorTetheringManager::CreateFromConnectionProfile(&p) {
            return Some(m);
        }
    }
    None
}

pub fn status() -> Status {
    let Some(m) = manager() else { return Status::Unavailable };
    match m.TetheringOperationalState() {
        Ok(s) if s == TetheringOperationalState::On => Status::On { clients: m.ClientCount().ok(), max: m.MaxClientCount().ok() },
        Ok(s) if s == TetheringOperationalState::Off => Status::Off,
        Ok(s) if s == TetheringOperationalState::InTransition => Status::Busy,
        _ => Status::Unavailable,
    }
}

/// Turns the hotspot on or off. Blocks until Windows reports the result; call from a worker thread.
pub fn set(on: bool) -> bool {
    let Some(m) = manager() else { return false };
    let result = if on { m.StartTetheringAsync().and_then(|a| a.join()) } else { m.StopTetheringAsync().and_then(|a| a.join()) };
    match result {
        Ok(r) => r.Status().is_ok_and(|s| s == TetheringOperationStatus::Success || s == TetheringOperationStatus::AlreadyOn),
        Err(_) => false,
    }
}

/// `None` when it cannot be used here, for example without a connection to share.
pub fn get() -> Option<bool> {
    match status() {
        Status::Off => Some(false),
        Status::On { .. } | Status::Busy => Some(true),
        Status::Unavailable => None,
    }
}

/// Whether that worked. It takes a few seconds.
pub fn switch(on: bool) -> bool {
    set(on)
}
