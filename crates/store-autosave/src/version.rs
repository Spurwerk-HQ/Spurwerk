// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One kept version and its name on the disk.

use std::time::Duration;
use std::time::SystemTime;

/// Between the number of a version and its time in the name of its file.
const SEPARATOR: char = '-';
const ENDING: &str = ".spwk";

/// Tells the ring of one Project from the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RingId(pub(crate) u64);

impl RingId {
    /// The ring with this number.
    #[must_use]
    pub const fn new(number: u64) -> Self {
        Self(number)
    }

    /// The number of the ring.
    #[must_use]
    pub const fn number(self) -> u64 {
        self.0
    }
}

/// Tells a version from all others.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VersionId {
    /// The ring of the Project.
    pub ring: RingId,
    /// The number of the version in its ring; a newer one has a greater number.
    pub number: u64,
}

/// An earlier version of a Project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    /// Tells it from the others.
    pub id: VersionId,
    /// The name of the Project.
    pub name: String,
    /// When it was kept.
    pub time: SystemTime,
    /// Whether it holds changes that were neither saved nor given up.
    pub is_unsaved: bool,
}

/// A version as its file is named.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Entry {
    pub(crate) number: u64,
    /// Whole seconds since the start of 1970, UTC.
    seconds: u64,
}

impl Entry {
    pub(crate) fn new(number: u64, time: SystemTime) -> Self {
        let since = time.duration_since(SystemTime::UNIX_EPOCH);
        Self {
            number,
            seconds: since.unwrap_or_default().as_secs(),
        }
    }

    /// The version that a file called `name` holds, if it holds one.
    pub(crate) fn from_file_name(name: &str) -> Option<Self> {
        let (number, seconds) = name.strip_suffix(ENDING)?.split_once(SEPARATOR)?;
        let entry = Self {
            number: number.parse().ok()?,
            seconds: seconds.parse().ok()?,
        };
        (entry.file_name() == name).then_some(entry)
    }

    pub(crate) fn file_name(self) -> String {
        format!("{}{SEPARATOR}{}{ENDING}", self.number, self.seconds)
    }

    pub(crate) fn time(self) -> SystemTime {
        let since = Duration::from_secs(self.seconds);
        let time = SystemTime::UNIX_EPOCH.checked_add(since);
        time.unwrap_or(SystemTime::UNIX_EPOCH)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_returns_from_the_name_of_its_file() {
        let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_766_570_000);
        let entry = Entry::new(12, time);
        assert_eq!(entry.file_name(), "12-1766570000.spwk");
        assert_eq!(Entry::from_file_name("12-1766570000.spwk"), Some(entry));
        assert_eq!(entry.time(), time);
        for other in [
            "ring.toml",
            "12.spwk",
            "+12-5.spwk",
            "012-5.spwk",
            "1-2.spwk.tmp",
        ] {
            assert_eq!(Entry::from_file_name(other), None, "{other}");
        }
    }

    #[test]
    fn a_time_out_of_range_does_no_harm() {
        let entry = Entry::from_file_name("1-18446744073709551615.spwk").unwrap();
        let _any = entry.time();
        let before = SystemTime::UNIX_EPOCH - Duration::from_secs(1);
        assert_eq!(Entry::new(1, before).time(), SystemTime::UNIX_EPOCH);
    }
}
