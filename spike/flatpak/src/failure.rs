// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Why a command of the spike failed.

use std::fmt;
use std::io;

/// A failed command, with the step it failed at.
#[derive(Debug)]
pub enum Failure {
    /// The command line was wrong.
    Usage(&'static str),
    /// A portal call failed or was cancelled.
    Portal(ashpd::Error),
    /// A D-Bus call outside the portals failed.
    Bus(&'static str, ashpd::zbus::Error),
    /// A file operation failed at the named step.
    Io(&'static str, io::Error),
    /// The window could not be run.
    Window(String),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(text) => write!(f, "usage: {text}"),
            Self::Portal(e) => write!(f, "portal error: {e}"),
            Self::Bus(step, e) => write!(f, "bus error at {step}: {e}"),
            Self::Io(step, e) => write!(f, "io error at {step}: {e} (kind {:?})", e.kind()),
            Self::Window(e) => write!(f, "window error: {e}"),
        }
    }
}

impl From<ashpd::Error> for Failure {
    fn from(e: ashpd::Error) -> Self {
        Self::Portal(e)
    }
}
