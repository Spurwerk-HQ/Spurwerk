// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How the program and a command station notice that they have lost each other (ADR-0011 rules 7
//! and 11).

use std::time::Duration;

/// How often the program gives a sign of life to a command station that waits for it (O-45).
pub const HEARTBEAT_PAUSE: Duration = Duration::from_millis(200);

/// After how long without a sign of life a command station stops the layout, where the program sets
/// it (O-45).
pub const HEARTBEAT_LIMIT: Duration = Duration::from_secs(1);

/// After how long without any answer of its peer a connection counts as lost (O-45). A backend asks
/// a peer that has nothing to say often enough to keep to it.
pub const CONNECTION_LIMIT: Duration = Duration::from_secs(3);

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
