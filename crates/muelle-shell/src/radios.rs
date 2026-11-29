//! Turning the Wi-Fi and Bluetooth radios on and off, as macOS's Control
//! Center does. Windows asks nothing for this: radio control is open to
//! desktop apps, like the toggles in Windows' own quick settings.
//!
//! Each change runs on a short-lived worker: the WinRT calls are
//! asynchronous and the UI thread never waits on them. The menu bar learns
//! the outcome from the network and Bluetooth notifications it already has.

use std::thread;

use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    WiFi,
    Bluetooth,
}

impl Kind {
    fn radio_kind(self) -> RadioKind {
        match self {
            Self::WiFi => RadioKind::WiFi,
            Self::Bluetooth => RadioKind::Bluetooth,
        }
    }
}

/// Turns every radio of `kind` on or off, in the background.
pub fn set(kind: Kind, on: bool) {
    let started = thread::Builder::new()
        .name("muelle-radio".into())
        .spawn(move || {
            if let Err(error) = set_now(kind, on) {
                crate::log::line(&format!("radio {kind:?}: {error}"));
            }
        });
    if let Err(error) = started {
        crate::log::line(&format!("radio {kind:?}: {error}"));
    }
}

fn set_now(kind: Kind, on: bool) -> windows::core::Result<()> {
    if Radio::RequestAccessAsync()?.join()? != RadioAccessStatus::Allowed {
        return Err(windows::core::Error::from_hresult(
            windows::Win32::Foundation::E_ACCESSDENIED,
        ));
    }
    let state = if on { RadioState::On } else { RadioState::Off };
    for radio in Radio::GetRadiosAsync()?.join()? {
        if radio.Kind()? == kind.radio_kind() {
            radio.SetStateAsync(state)?.join()?;
        }
    }
    Ok(())
}
