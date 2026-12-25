// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The emergency stop as the windows see it (ADR-0011).

use std::fmt::Debug;

use spwk_emergency_stop::api::LatchState;
use spwk_emergency_stop::api::StopInput;
use spwk_emergency_stop::api::StopNumber;

/// Triggers the emergency stop from any thread, without waiting for anything.
pub trait StopTrigger: Debug + Send + Sync {
    /// Stops the layout; a stop that is active already stays as it is.
    fn trigger(&self, input: StopInput);
}

/// Stops the layout when the windows go for good.
pub trait LastStop: Debug {
    /// Stops a layout that may run on and waits for a few seconds at most until that is confirmed.
    ///
    /// It may be the last thing that the program does: a quit from the Dock of macOS ends the
    /// program without returning to it.
    fn stop_layout(&self);
}

/// The latch outside the window's thread. No call waits.
pub trait StopDesk: Debug {
    /// The newest state that the latch told.
    fn state(&mut self) -> &LatchState;

    /// Releases the stop with this number, which only the user may ask for.
    fn release(&mut self, number: StopNumber);
}
