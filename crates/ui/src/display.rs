// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The way to the desktop on Linux (ADR-0040 rule 3).
//!
//! winit creates one event loop in a process, so the choice is final once the loop is built.

#[cfg(target_os = "linux")]
use std::env;

#[cfg(target_os = "linux")]
use eframe::EventLoopBuilderHook;
#[cfg(target_os = "linux")]
use winit::error::EventLoopError;
#[cfg(target_os = "linux")]
use winit::event_loop::EventLoop;
#[cfg(target_os = "linux")]
use winit::platform::x11::EventLoopBuilderExtX11 as _;

use crate::preferences::DisplayPath;

/// What the program does with the choice of the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Display {
    /// The program is a client of the Wayland session.
    Wayland,
    /// The session has no Wayland.
    X11Session,
    /// The event loop is built for X11 in a Wayland session.
    X11,
    /// The user chose X11, but it does not work.
    NoX11,
}

/// The session that the program was started in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Session {
    Wayland,
    Other,
}

impl Display {
    /// Follows `wish` where this process runs in a Wayland session.
    #[cfg(target_os = "linux")]
    pub(crate) fn for_process(wish: DisplayPath, has_x11: fn() -> bool) -> Self {
        // The same variables, in the same way, as winit.
        let is_set = |name| env::var(name).is_ok_and(|value| !value.is_empty());
        let session = if is_set("WAYLAND_DISPLAY") || is_set("WAYLAND_SOCKET") {
            Session::Wayland
        } else {
            Session::Other
        };
        Self::choose(wish, session, has_x11)
    }

    /// `has_x11` takes time and is asked only when needed.
    fn choose(wish: DisplayPath, session: Session, has_x11: impl FnOnce() -> bool) -> Self {
        match (wish, session) {
            (_, Session::Other) => Self::X11Session,
            (DisplayPath::Native, Session::Wayland) => Self::Wayland,
            (DisplayPath::XWayland, Session::Wayland) if has_x11() => Self::X11,
            (DisplayPath::XWayland, Session::Wayland) => Self::NoX11,
        }
    }

    /// What builds the event loop, where the platform does not decide.
    #[cfg(target_os = "linux")]
    pub(crate) fn event_loop_builder(self) -> Option<EventLoopBuilderHook> {
        (self == Self::X11).then(|| -> EventLoopBuilderHook {
            Box::new(|builder| {
                builder.with_x11();
            })
        })
    }
}

/// Builds an event loop for X11 and drops it, after which this process can build no other one.
#[cfg(target_os = "linux")]
pub(crate) fn try_x11() -> Result<(), EventLoopError> {
    EventLoop::builder().with_x11().build().map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x11_needs_the_wish_a_wayland_session_and_a_working_x11() {
        for (wish, session, has_x11, expected) in [
            (DisplayPath::XWayland, Session::Wayland, true, Display::X11),
            (
                DisplayPath::XWayland,
                Session::Wayland,
                false,
                Display::NoX11,
            ),
            (
                DisplayPath::XWayland,
                Session::Other,
                true,
                Display::X11Session,
            ),
            (
                DisplayPath::Native,
                Session::Wayland,
                true,
                Display::Wayland,
            ),
        ] {
            let display = Display::choose(wish, session, || has_x11);
            assert_eq!(display, expected, "{wish:?} {session:?} {has_x11}");
        }
    }

    #[test]
    fn nobody_waits_for_x11_that_is_not_wanted() {
        let refuse = || panic!("asked for X11");
        Display::choose(DisplayPath::Native, Session::Wayland, refuse);
        Display::choose(DisplayPath::XWayland, Session::Other, refuse);
    }
}
