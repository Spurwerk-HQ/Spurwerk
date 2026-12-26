// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The signs of life of one watched thread.

use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use spwk_emergency_stop::api::Life;
use spwk_emergency_stop::api::Pulse;
use spwk_emergency_stop::api::Watched;
use spwk_shared_kernel::api::TimeSlot;
use spwk_shared_kernel::api::Timestamp;

/// Keeps the last sign of life and whether one came too late, until the latch has seen it.
#[derive(Debug)]
pub(super) struct LifeSlot {
    thread: Watched,
    last_at: TimeSlot,
    is_missed: AtomicBool,
}

/// Whether the latch has to look at a sign of life at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum News {
    None,
    /// The thread is watched from now on.
    Begun,
    /// It was silent for too long.
    Late,
}

impl LifeSlot {
    pub(super) fn new(thread: Watched) -> Self {
        Self {
            thread,
            last_at: TimeSlot::default(),
            is_missed: AtomicBool::new(false),
        }
    }

    pub(super) const fn thread(&self) -> Watched {
        self.thread
    }

    /// Notes a sign of life. Only the thread itself gives one.
    pub(super) fn beat(&self, at: Timestamp) -> News {
        let Some(earlier) = self.last_at.replace(Some(at)) else {
            return News::Begun;
        };
        match Pulse::between(self.thread, earlier, at) {
            Pulse::Steady => News::None,
            Pulse::Missed => {
                self.is_missed.store(true, Ordering::SeqCst);
                News::Late
            }
        }
    }

    /// Takes what is known of the thread, or `None` before its first sign of life.
    pub(super) fn take(&self) -> Option<Life> {
        let last_at = self.last_at.get()?;
        let pulse = if self.is_missed.swap(false, Ordering::SeqCst) {
            Pulse::Missed
        } else {
            Pulse::Steady
        };
        Some(Life { last_at, pulse })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_sign_of_life_that_came_too_late_is_told_once() {
        let slot = LifeSlot::new(Watched::Runtime);
        assert_eq!(slot.take(), None);
        let start = Timestamp::default();
        assert_eq!(slot.beat(start), News::Begun, "watched from now on");
        let in_time = start.after(Duration::from_millis(999));
        assert_eq!(slot.beat(in_time), News::None);
        let late = in_time.after(Duration::from_millis(1001));
        assert_eq!(slot.beat(late), News::Late);
        let last_at = late.after(Duration::from_millis(1));
        assert_eq!(slot.beat(last_at), News::None);
        for pulse in [Pulse::Missed, Pulse::Steady] {
            assert_eq!(slot.take(), Some(Life { last_at, pulse }));
        }
    }
}
