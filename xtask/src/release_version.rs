// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The versions of releases (O-70).

use std::fmt;

/// The version of a release or a pre-release; a later one is greater.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ReleaseVersion {
    core: [u32; 3],
    stage: Stage,
}

/// How far a version is, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Stage {
    PreRelease { kind: Kind, number: u32 },
    Release,
}

/// The kinds of pre-releases in their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Alpha,
    Beta,
    ReleaseCandidate,
}

impl ReleaseVersion {
    /// Reads a version such as `1.0.0-alpha.1`, without the `v` of the tag.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let (core, stage) = match text.split_once('-') {
            Some((core, stage)) => (core, Stage::pre_release(stage)?),
            None => (text, Stage::Release),
        };
        let numbers: Option<Vec<_>> = core.split('.').map(number).collect();
        Some(Self {
            core: numbers?.try_into().ok()?,
            stage,
        })
    }

    pub(crate) const fn is_pre_release(self) -> bool {
        matches!(self.stage, Stage::PreRelease { .. })
    }
}

impl fmt::Display for ReleaseVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [major, minor, patch] = self.core;
        write!(formatter, "{major}.{minor}.{patch}")?;
        match self.stage {
            Stage::PreRelease { kind, number } => {
                write!(formatter, "-{}.{number}", kind.name())
            }
            Stage::Release => Ok(()),
        }
    }
}

impl Stage {
    fn pre_release(text: &str) -> Option<Self> {
        let (name, count) = text.split_once('.')?;
        let kind = Kind::ALL.into_iter().find(|kind| kind.name() == name)?;
        let number = number(count)?;
        Some(Self::PreRelease { kind, number })
    }
}

impl Kind {
    const ALL: [Self; 3] = [Self::Alpha, Self::Beta, Self::ReleaseCandidate];

    const fn name(self) -> &'static str {
        match self {
            Self::Alpha => "alpha",
            Self::Beta => "beta",
            Self::ReleaseCandidate => "rc",
        }
    }
}

/// Reads a number without a sign or a leading zero.
fn number(text: &str) -> Option<u32> {
    let is_plain = text.bytes().all(|byte| byte.is_ascii_digit());
    let has_leading_zero = text.len() > 1 && text.starts_with('0');
    let number = text.parse().ok()?;
    (is_plain && !has_leading_zero).then_some(number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_version_is_greater() {
        let versions = [
            "0.9.10",
            "1.0.0-alpha.2",
            "1.0.0-alpha.10",
            "1.0.0-beta.1",
            "1.0.0-rc.1",
            "1.0.0",
            "1.0.1-alpha.1",
            "1.0.1",
            "1.10.0",
        ];
        let parsed = versions.map(|text| ReleaseVersion::parse(text).unwrap());
        assert!(parsed.is_sorted_by(|one, next| one < next), "{parsed:?}");
        assert_eq!(parsed.map(|version| version.to_string()), versions);
        assert!(parsed[1].is_pre_release());
        assert!(!parsed[5].is_pre_release());
    }

    #[test]
    fn only_versions_of_the_scheme_are_accepted() {
        for version in [
            "",
            "v1.0.0",
            "1.0",
            "1.0.0.0",
            "1.0.0-",
            "1.0.0-alpha",
            "1.0.0-alpha.01",
            "1.0.0-dev.1",
            "1.0.x",
            "1.0.+1",
            "01.0.0",
        ] {
            assert_eq!(ReleaseVersion::parse(version), None, "{version}");
        }
    }
}
