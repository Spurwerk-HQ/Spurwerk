// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Thread priority of the latch and the lane threads.

use thread_priority::{ThreadPriority, WinAPIThreadPriority, set_current_thread_priority};

/// The priority the latch and the lane threads run at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    /// `THREAD_PRIORITY_NORMAL`, as every other thread of the app.
    Normal,
    /// `THREAD_PRIORITY_HIGHEST`, two levels above normal.
    Highest,
    /// `THREAD_PRIORITY_TIME_CRITICAL`, level 15 in the normal priority class.
    TimeCritical,
}

impl Priority {
    /// Sets the calling thread's priority.
    pub fn apply(self) {
        let p = match self {
            Priority::Normal => return,
            Priority::Highest => WinAPIThreadPriority::Highest,
            Priority::TimeCritical => WinAPIThreadPriority::TimeCritical,
        };
        if let Err(e) = set_current_thread_priority(ThreadPriority::Os(p.into())) {
            eprintln!("thread priority {self:?} not set: {e}");
        }
    }

    /// Parses `normal`, `highest` or `time-critical`.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "normal" => Some(Priority::Normal),
            "highest" => Some(Priority::Highest),
            "time-critical" => Some(Priority::TimeCritical),
            _ => None,
        }
    }
}
