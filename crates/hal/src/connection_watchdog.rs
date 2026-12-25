// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The watchdog with which a command station stops the layout when it loses the program (ADR-0011
//! rule 7).

use std::time::Duration;

/// How often the program gives a sign of life to a command station that waits for it (O-45).
pub const HEARTBEAT_PAUSE: Duration = Duration::from_millis(200);

/// After how long without a sign of life a command station stops the layout, where the program sets
/// it (O-45).
pub const HEARTBEAT_LIMIT: Duration = Duration::from_secs(1);

/// What a command station offers as a watchdog over its connection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ConnectionWatchdog {
    /// It goes on when the program is gone.
    #[default]
    None,
    /// It decides itself when the program is gone.
    OfTheStation,
    /// It stops the layout after [`HEARTBEAT_LIMIT`] without a heartbeat of the priority lane.
    WithHeartbeat,
}

/// Whether a command station watches over its connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WatchdogState {
    /// It stops the layout when the program is gone.
    On,
    /// It goes on when the program is gone.
    Off,
}
