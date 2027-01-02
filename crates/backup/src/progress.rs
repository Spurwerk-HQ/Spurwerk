// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How far the work on a backup is, shared between who works and who waits.

use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use crate::error::BackupError;

const WHOLE: u64 = 100;

/// Tells how far one piece of work is, and ends it before its next file on request.
///
/// The values are for people and order nothing else, so they need no ordering among themselves.
#[derive(Debug, Default)]
pub struct Progress {
    is_cancelled: AtomicBool,
    /// Bytes of the files.
    total: AtomicU64,
    done: AtomicU64,
}

impl Progress {
    /// Asks the work to end.
    pub fn cancel(&self) {
        self.is_cancelled.store(true, Ordering::Relaxed);
    }

    /// How much is done, in per cent.
    #[must_use]
    pub fn percent(&self) -> u8 {
        let total = self.total.load(Ordering::Relaxed);
        let done = self.done.load(Ordering::Relaxed).min(total);
        let percent = done.saturating_mul(WHOLE).checked_div(total);
        percent.map_or(0, |percent| u8::try_from(percent).unwrap_or(u8::MAX))
    }

    /// Begins work on so many bytes.
    pub(crate) fn begin(&self, total: u64) {
        self.done.store(0, Ordering::Relaxed);
        self.total.store(total, Ordering::Relaxed);
    }

    /// Notes that so many bytes are done.
    pub(crate) fn add(&self, bytes: u64) {
        self.done.fetch_add(bytes, Ordering::Relaxed);
    }

    /// Whether the work goes on.
    pub(crate) fn check(&self) -> Result<(), BackupError> {
        if self.is_cancelled.load(Ordering::Relaxed) {
            Err(BackupError::Cancelled)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_share_of_the_bytes_is_told() {
        let progress = Progress::default();
        assert_eq!(progress.percent(), 0);
        progress.begin(300);
        progress.add(100);
        assert_eq!(progress.percent(), 33);
        progress.add(400);
        assert_eq!(progress.percent(), 100);
        assert_eq!(progress.check(), Ok(()));
        progress.cancel();
        assert_eq!(progress.check(), Err(BackupError::Cancelled));
    }
}
