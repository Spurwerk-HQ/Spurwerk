// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a backend tells the protocol monitor (R-HW-20).

use std::fmt::Arguments;
use std::fmt::Debug;

use spwk_shared_kernel::api::Timestamp;

/// Takes the messages of one connection for the protocol monitor.
///
/// A priority lane never uses it, because nothing beside the stop may be on its way (ADR-0011). The
/// backend holds neither a lock nor the mark of a frame while it calls it.
pub trait MessageSink: Debug + Send {
    /// Notes `message` without waiting. While nobody watches, its text is not even written.
    fn note(&self, message: Message<'_>);
}

/// A message on the connection between a backend and its peer.
#[derive(Clone, Copy, Debug)]
pub struct Message<'a> {
    /// When it was sent or received.
    pub at: Timestamp,
    /// Which way it went.
    pub direction: MessageDirection,
    /// The message in the terms of its protocol, decoded as far as the backend knows it.
    ///
    /// It never holds a secret, such as a password or a key: the user may pass it on.
    pub text: Arguments<'a>,
}

/// Which way a message went.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MessageDirection {
    /// From the program to its peer.
    Sent,
    /// From the peer to the program.
    Received,
}
