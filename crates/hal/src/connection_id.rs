// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What tells connections apart.

/// Tells the connections of a session apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConnectionId(u16);

impl ConnectionId {
    /// The ID with this number.
    #[must_use]
    pub const fn new(number: u16) -> Self {
        Self(number)
    }
}
