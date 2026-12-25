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

/// The latch outside the window's thread. No call waits.
pub trait StopDesk: Debug {
    /// The newest state that the latch told.
    fn state(&mut self) -> &LatchState;

    /// Releases the stop with this number, which only the user may ask for.
    fn release(&mut self, number: StopNumber);
}
