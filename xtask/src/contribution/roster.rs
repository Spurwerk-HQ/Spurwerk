// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The signatures of the contributor licence agreement.

use std::collections::BTreeSet;

/// The heading above the table of the individual signatures.
const HEADING: &str = "## Individual signatures";
/// The column titles and the line below them.
const HEADER_ROWS: usize = 2;

/// A version of the contributor licence agreement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Version {
    major: u32,
    minor: u32,
}

/// The first version whose signatures count (O-56).
const FIRST_VALID: Version = Version { major: 1, minor: 1 };

/// Why the roster could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum RosterError {
    #[error("the section \"Individual signatures\" is missing")]
    MissingSection,
    #[error("line {line} is no signature with five columns and a version such as 1.1")]
    Row { line: usize },
}

/// The commit addresses of everyone who signed a version that counts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Roster {
    addresses: BTreeSet<String>,
}

impl Roster {
    /// Reads the table of individual signatures.
    pub(crate) fn parse(text: &str) -> Result<Self, RosterError> {
        let mut lines = (1..).zip(text.lines());
        if !lines.any(|(_, line)| line == HEADING) {
            return Err(RosterError::MissingSection);
        }
        let section = lines.take_while(|(_, line)| !line.starts_with('#'));
        let table = section.filter(|(_, line)| line.starts_with('|'));
        let mut addresses = BTreeSet::new();
        for (line, row) in table.skip(HEADER_ROWS) {
            let (address, version) = signature(row).ok_or(RosterError::Row { line })?;
            if version >= FIRST_VALID {
                addresses.insert(address.to_lowercase());
            }
        }
        Ok(Self { addresses })
    }

    /// Whether the owner of `address` signed; letter case makes no difference.
    pub(crate) fn holds(&self, address: &str) -> bool {
        self.addresses.contains(&address.to_lowercase())
    }
}

/// The commit address and the version of the agreement in a row of the table.
fn signature(row: &str) -> Option<(&str, Version)> {
    let cells: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
    let &[_name, _handle, address, _date, version] = cells.as_slice() else {
        return None;
    };
    let (major, minor) = version.split_once('.')?;
    let version = Version {
        major: major.parse().ok()?,
        minor: minor.parse().ok()?,
    };
    Some((address, version))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roster(rows: &str) -> Result<Roster, RosterError> {
        Roster::parse(&format!(
            "# Roster\n\n## Individual signatures\n\n| Name | Handle | Email | On | Version |\n\
             |:--|:--|:--|:--|:--|\n{rows}\n## Entity signatures\n\n| x |\n"
        ))
    }

    #[test]
    fn holds_signatures_of_the_first_valid_version_or_later() {
        let roster = roster(
            "| A | a | a@example.org | 2026-12-07 | 1.0 |\n\
             | B | b | B@example.org | 2026-12-09 | 1.1 |\n\
             | C | c | c@example.org | 2027-01-01 | 1.10 |\n\
             | D | d | d@example.org | 2028-01-01 | 2.0 |\n",
        )
        .unwrap();
        assert!(!roster.holds("a@example.org"));
        for address in ["b@example.org", "C@example.org", "d@example.org"] {
            assert!(roster.holds(address), "{address}");
        }
    }

    #[test]
    fn refuses_a_broken_table() {
        assert_eq!(
            Roster::parse("# Roster\n"),
            Err(RosterError::MissingSection)
        );
        for row in ["| A | a@example.org | 1.1 |\n", "| A | a | b | c | one |\n"] {
            assert_eq!(roster(row), Err(RosterError::Row { line: 7 }), "{row}");
        }
    }
}
