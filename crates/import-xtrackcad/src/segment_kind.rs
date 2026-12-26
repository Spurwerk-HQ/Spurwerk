// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the first word of a line about a part of an object says.

use crate::words::Words;

/// The newest version of these lines.
const NEWEST: u32 = 5;

/// The kind of a line, such as `L3`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SegmentKind {
    pub(crate) letter: char,
    version: u32,
}

impl SegmentKind {
    /// Reads the letter and the version behind it, which the oldest lines do not have; `None` if
    /// the version is not known.
    pub(crate) fn read(words: &mut Words<'_>) -> Option<Self> {
        let letter = words.letter()?;
        let version = if words.is_at_digit() {
            words.index()?
        } else {
            0
        };
        (version <= NEWEST).then_some(Self { letter, version })
    }

    /// Whether a height follows every point.
    pub(crate) const fn has_heights(self) -> bool {
        self.version >= 3
    }

    /// Whether a polygon tells its kind and that of its corners, and an end all its options.
    pub(crate) const fn has_details(self) -> bool {
        self.version >= 4
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_has_a_version() {
        for (line, letter, details) in [("S 3 1", 'S', [false; 2]), ("  L3 0", 'L', [true, false])]
        {
            let kind = SegmentKind::read(&mut Words::new(line)).unwrap();
            assert_eq!(kind.letter, letter);
            assert_eq!([kind.has_heights(), kind.has_details()], details);
        }
        assert_eq!(SegmentKind::read(&mut Words::new("L6 0")), None);
    }
}
