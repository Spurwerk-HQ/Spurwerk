// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A sink for tests that are not about the protocol monitor.

use spwk_hal::api::Message;
use spwk_hal::api::MessageSink;

/// Takes every message and forgets it.
#[derive(Clone, Copy, Debug)]
pub struct NoMessages;

impl MessageSink for NoMessages {
    fn note(&self, _message: Message<'_>) {}
}
