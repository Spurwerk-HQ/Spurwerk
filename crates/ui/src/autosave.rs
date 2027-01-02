// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How the program keeps earlier versions of Projects by itself (R-NF-7).

/// How the program keeps earlier versions of Projects by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Autosave {
    /// Whether it does.
    pub switch: AutosaveSwitch,
    /// The time between two versions.
    pub interval: AutosaveInterval,
    /// How many versions it keeps of each Project.
    pub versions: VersionCount,
}

/// Whether the program keeps earlier versions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutosaveSwitch {
    /// It keeps them.
    #[default]
    On,
    /// It writes nothing by itself, so a crash loses all changes since the last save.
    Off,
}

/// The time between two versions, in minutes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AutosaveInterval(u8);

impl AutosaveInterval {
    const LONGEST: u8 = 120;

    /// The interval unless the user chooses another.
    pub const DEFAULT: Self = Self(10);

    /// The intervals that the settings offer.
    pub(crate) const STEPS: [Self; 7] = [
        Self(1),
        Self(2),
        Self(5),
        Self(10),
        Self(20),
        Self(30),
        Self(60),
    ];

    /// An interval from 1 to 120 minutes, or `None` for another number.
    #[must_use]
    pub fn from_minutes(minutes: u16) -> Option<Self> {
        let minutes = u8::try_from(minutes).ok()?;
        (1..=Self::LONGEST)
            .contains(&minutes)
            .then_some(Self(minutes))
    }

    /// The interval in minutes.
    #[must_use]
    pub const fn minutes(self) -> u8 {
        self.0
    }
}

impl Default for AutosaveInterval {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// How many versions the program keeps of each Project.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VersionCount(u8);

impl VersionCount {
    const LARGEST: u8 = 100;

    /// The number unless the user chooses another.
    pub const DEFAULT: Self = Self(5);

    /// The numbers that the settings offer.
    pub(crate) const STEPS: [Self; 6] = [Self(1), Self(3), Self(5), Self(10), Self(20), Self(50)];

    /// A number from 1 to 100, or `None` for another one.
    #[must_use]
    pub fn new(count: u16) -> Option<Self> {
        let count = u8::try_from(count).ok()?;
        (1..=Self::LARGEST).contains(&count).then_some(Self(count))
    }

    /// The number of versions.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}

impl Default for VersionCount {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_stay_in_their_ranges_and_the_defaults_are_on_offer() {
        for (value, is_interval, is_count) in [
            (0, false, false),
            (1, true, true),
            (100, true, true),
            (120, true, false),
            (121, false, false),
            (257, false, false),
        ] {
            assert_eq!(AutosaveInterval::from_minutes(value).is_some(), is_interval);
            assert_eq!(VersionCount::new(value).is_some(), is_count);
        }
        assert!(AutosaveInterval::STEPS.contains(&AutosaveInterval::default()));
        assert!(VersionCount::STEPS.contains(&VersionCount::default()));
    }
}
