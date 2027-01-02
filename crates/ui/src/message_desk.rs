// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The messages on the connections as the protocol monitor gets them (R-HW-20).

use std::fmt::Debug;

use spwk_hal::api::ConnectionId;
use spwk_hal::api::MessageDirection;
use spwk_shared_kernel::api::Timestamp;

/// Keeps the messages of the backends until the window takes them. No call waits.
pub trait MessageDesk: Debug {
    /// Says whether messages are kept from now on; without it they are not.
    fn watch(&mut self, watching: Watching);

    /// Takes what was kept since the last call, in its order.
    fn take(&mut self) -> Vec<MonitorEntry>;
}

/// Whether the messages of the backends are kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Watching {
    /// They are not.
    #[default]
    Off,
    /// They are.
    On,
}

/// Something in the record of the protocol monitor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MonitorEntry {
    /// A message.
    Message(NotedMessage),
    /// This many messages found no room about here.
    Missed(u64),
}

/// A message between a backend and its peer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotedMessage {
    /// The connection that it is from.
    pub connection: ConnectionId,
    /// When it was sent or received.
    pub at: Timestamp,
    /// Which way it went.
    pub direction: MessageDirection,
    /// The message in the terms of its protocol.
    pub text: String,
}
