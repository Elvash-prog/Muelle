//! The menu bar's system menu, as macOS's Apple menu: sleep, restart, shut
//! down, lock and sign out.
//!
//! Restart, shut down and sign out go through `shutdown.exe`, as the Start
//! menu's own buttons end up doing: apps are asked to close and the dock's
//! guardian sees an ordinary session end.

use std::{io, os::windows::process::CommandExt, process::Command};

use windows::Win32::{
    Foundation::{LPARAM, WPARAM},
    System::{
        Power::{GetPwrCapabilities, SYSTEM_POWER_CAPABILITIES, SetSuspendState},
        Shutdown::LockWorkStation,
    },
    UI::WindowsAndMessaging::{HWND_BROADCAST, PostMessageW, SC_MONITORPOWER, WM_SYSCOMMAND},
};

/// `CREATE_NO_WINDOW`: no console flashes on screen.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Sleep,
    Restart,
    ShutDown,
    Lock,
    SignOut,
}

impl Session {
    /// Whether macOS asks before doing it: everything that closes apps.
    #[must_use]
    pub const fn asks_first(self) -> bool {
        matches!(self, Self::Restart | Self::ShutDown | Self::SignOut)
    }

    /// The `shutdown.exe` arguments, for the actions that use it.
    #[must_use]
    pub const fn shutdown_args(self) -> Option<&'static [&'static str]> {
        match self {
            Self::Restart => Some(&["/r", "/t", "0"]),
            Self::ShutDown => Some(&["/s", "/t", "0"]),
            Self::SignOut => Some(&["/l"]),
            Self::Sleep | Self::Lock => None,
        }
    }

    pub fn run(self) -> io::Result<()> {
        if let Some(args) = self.shutdown_args() {
            Command::new("shutdown.exe")
                .args(args)
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()?;
            return Ok(());
        }
        match self {
            // SAFETY: No pointers; it only locks the current session.
            Self::Lock => unsafe { LockWorkStation() }.map_err(io::Error::other),
            Self::Sleep => sleep(),
            Self::Restart | Self::ShutDown | Self::SignOut => Ok(()),
        }
    }
}

/// Sleep, as the Start menu's button does on this computer.
fn sleep() -> io::Result<()> {
    let mut capabilities = SYSTEM_POWER_CAPABILITIES::default();
    // SAFETY: `capabilities` is a live, writable structure of the right type.
    let modern_standby = unsafe { GetPwrCapabilities(&raw mut capabilities) } && capabilities.AoAc;
    if modern_standby {
        // Modern Standby computers (most recent laptops) ignore or misread
        // SetSuspendState; turning the display off is how their power button
        // enters standby. Posted, so no hung window can block the dock.
        // SAFETY: A broadcast system command with no pointers.
        return unsafe {
            PostMessageW(
                Some(HWND_BROADCAST),
                WM_SYSCOMMAND,
                WPARAM(SC_MONITORPOWER as usize),
                LPARAM(2),
            )
        }
        .map_err(io::Error::other);
    }
    // Sleep, not hibernate; apps are not forced to agree.
    // SAFETY: No pointers; failure is reported, nothing else changes.
    if unsafe { SetSuspendState(false, false, false) } {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_actions_that_close_apps_ask_first_and_use_shutdown_exe() {
        for session in [Session::Restart, Session::ShutDown, Session::SignOut] {
            assert!(session.asks_first());
            assert!(session.shutdown_args().is_some());
        }
        for session in [Session::Sleep, Session::Lock] {
            assert!(!session.asks_first());
            assert!(session.shutdown_args().is_none());
        }
        assert_eq!(
            Session::ShutDown.shutdown_args(),
            Some(&["/s", "/t", "0"][..])
        );
        assert_eq!(
            Session::Restart.shutdown_args(),
            Some(&["/r", "/t", "0"][..])
        );
    }
}
