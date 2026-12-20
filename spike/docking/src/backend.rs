// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The windowing backend on Linux: native (Wayland where the session offers it) or an X11 client
//! under XWayland, as ADR-0040 rule 3 asks, with the probe its fallback needs.

use eframe::EventLoopBuilderHook;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// How the spike chooses its windowing backend.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// winit's choice: Wayland when `WAYLAND_DISPLAY` is set, else X11.
    Native,
    /// X11 after a successful probe of the X server, else native.
    X11,
    /// X11 without a probe; a failure is answered by a second `run_native` in the process.
    X11Unprobed,
}

/// The event-loop hook for the backend, with the lines to log about the choice.
pub fn hook(backend: Backend, notes: &mut Vec<String>) -> Option<EventLoopBuilderHook> {
    notes.push(format!(
        "environment: XDG_SESSION_TYPE={:?} WAYLAND_DISPLAY={:?} DISPLAY={:?}",
        std::env::var("XDG_SESSION_TYPE").ok(),
        std::env::var("WAYLAND_DISPLAY").ok(),
        std::env::var("DISPLAY").ok()
    ));
    match backend {
        Backend::Native => None,
        Backend::X11 => match probe() {
            Ok(text) => {
                notes.push(format!("X11 probe: {text}; event loop built for X11"));
                Some(x11_hook())
            }
            Err(text) => {
                notes.push(format!("X11 probe failed: {text}; starting natively"));
                None
            }
        },
        Backend::X11Unprobed => {
            notes.push(String::from("X11 without probe; event loop built for X11"));
            Some(x11_hook())
        }
    }
}

#[cfg(target_os = "linux")]
fn x11_hook() -> EventLoopBuilderHook {
    use winit::platform::x11::EventLoopBuilderExtX11 as _;
    Box::new(|builder| {
        builder.with_x11();
    })
}

#[cfg(not(target_os = "linux"))]
fn x11_hook() -> EventLoopBuilderHook {
    Box::new(|_| {})
}

/// Opens and closes one connection to the X server named by `DISPLAY`, authentication included.
#[cfg(target_os = "linux")]
fn probe() -> Result<String, String> {
    match x11rb::connect(None) {
        Ok((_connection, screen)) => Ok(format!("connected, default screen {screen}")),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(not(target_os = "linux"))]
fn probe() -> Result<String, String> {
    Err(String::from("no X11 on this platform"))
}

/// The kind of native window the main window got, from its raw window handle.
pub fn describe(handle: &impl HasWindowHandle) -> String {
    match handle.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Wayland(_)) => String::from("Wayland"),
        Ok(RawWindowHandle::Xlib(_)) => String::from("X11 (Xlib)"),
        Ok(RawWindowHandle::Xcb(_)) => String::from("X11 (XCB)"),
        Ok(RawWindowHandle::Win32(_)) => String::from("Win32"),
        Ok(RawWindowHandle::AppKit(_)) => String::from("AppKit"),
        Ok(other) => format!("{other:?}"),
        Err(e) => format!("unknown ({e})"),
    }
}
