// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Wakes the threads of the emergency stop.

use std::sync::OnceLock;
use std::thread;
use std::thread::Thread;

/// Wakes a thread that registered itself.
#[derive(Debug, Default)]
pub(crate) struct Waker(OnceLock<Thread>);

impl Waker {
    /// Makes this the thread that is woken. It looks at its slots before it first waits.
    pub(super) fn register(&self) {
        // Every thread registers once, at its start.
        let _is_first = self.0.set(thread::current()).is_ok();
    }

    pub(super) fn wake(&self) {
        if let Some(thread) = self.0.get() {
            thread.unpark();
        }
    }
}
