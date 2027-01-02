// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The version that decides which folder the program uses.

/// The program's version, as Cargo names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgramVersion(&'static str);

impl ProgramVersion {
    /// Takes a Semantic Versioning number such as `env!("CARGO_PKG_VERSION")`.
    #[must_use]
    pub const fn new(version: &'static str) -> Self {
        Self(version)
    }

    pub(crate) const fn as_str(self) -> &'static str {
        self.0
    }

    /// Whether the version comes before 1.0.0 and so keeps its data apart (O-70).
    pub(crate) fn is_before_first_release(self) -> bool {
        self.0.starts_with("0.") || self.0.starts_with("1.0.0-")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_before_the_first_release_are_told_apart() {
        for version in ["0.0.0", "0.9.1", "1.0.0-rc.1"] {
            assert!(ProgramVersion::new(version).is_before_first_release());
        }
        for version in ["1.0.0", "1.0.1", "2.0.0-beta.1", "10.0.0"] {
            assert!(!ProgramVersion::new(version).is_before_first_release());
        }
    }
}
