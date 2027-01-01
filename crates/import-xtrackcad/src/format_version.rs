// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The versions of the format.

use spwk_shared_kernel::api::quoted;

/// The version of a layout file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct FormatVersion(u32);

impl FormatVersion {
    /// The newest version that is known, which XTrackCAD 5.4 writes.
    pub(crate) const NEWEST: Self = Self(13);
    /// The oldest version, whose files may not tell it.
    pub(crate) const OLDEST: Self = Self(1);

    /// The version with this number, or `None` if it is not known.
    pub(crate) fn new(number: u32) -> Option<Self> {
        let version = Self(number);
        (Self::OLDEST..=Self::NEWEST)
            .contains(&version)
            .then_some(version)
    }

    /// Whether objects lie on layers and have options.
    pub(crate) const fn has_layers(self) -> bool {
        self.0 >= 3
    }

    /// Whether a building has options and a pattern of its lines.
    pub(crate) const fn has_options_of_buildings(self) -> bool {
        self.0 >= 6
    }

    /// Whether the file describes its layers.
    pub(crate) const fn describes_layers(self) -> bool {
        self.0 >= 7
    }

    /// Whether the option of an end also tells about a gap in the rail.
    pub(crate) const fn has_gaps(self) -> bool {
        self.0 >= 7
    }

    /// Whether a height follows the place of an object.
    pub(crate) const fn has_heights(self) -> bool {
        self.0 >= 9
    }

    /// Whether the colour of a layer tells its parts, and not its number in a palette.
    pub(crate) const fn has_true_colours(self) -> bool {
        self.0 >= 9
    }

    /// Whether the text of a note stands in one line with it.
    pub(crate) const fn has_quoted_notes(self) -> bool {
        self.0 >= 12
    }
}

/// What a message shows of a word of a file that may hold anything.
pub(crate) fn shown(word: &str) -> String {
    const LONGEST: usize = 20;
    quoted(word, LONGEST)
}
