// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The patterns of lines that the user chooses for a drawing (design system 03 §8).

/// The pattern of a line, on the screen and on paper.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LinePattern {
    /// Without a gap.
    #[default]
    Solid,
    /// `pattern.dash`.
    Dashed,
    /// Dots.
    Dotted,
    /// A dash and a dot in turn.
    DashDot,
    /// A dash and two dots in turn.
    DashDotDot,
    /// A long and a short dash in turn.
    Centre,
    /// A long and two short dashes in turn.
    Phantom,
}

impl LinePattern {
    /// Dashes and gaps in turn as multiples of the width of the line; none for a solid line.
    #[must_use]
    pub const fn dashes(self) -> &'static [f64] {
        match self {
            Self::Solid => &[],
            Self::Dashed => &[3.0, 2.0],
            Self::Dotted => &[1.0, 3.0],
            Self::DashDot => &[8.0, 3.0, 1.0, 3.0],
            Self::DashDotDot => &[8.0, 3.0, 1.0, 3.0, 1.0, 3.0],
            Self::Centre => &[14.0, 3.0, 4.0, 3.0],
            Self::Phantom => &[14.0, 3.0, 4.0, 3.0, 4.0, 3.0],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dash_has_its_gap() {
        for pattern in [
            LinePattern::Solid,
            LinePattern::Dashed,
            LinePattern::Dotted,
            LinePattern::DashDot,
            LinePattern::DashDotDot,
            LinePattern::Centre,
            LinePattern::Phantom,
        ] {
            let dashes = pattern.dashes();
            assert!(dashes.len().is_multiple_of(2), "{pattern:?}");
            assert!(dashes.iter().all(|length| *length > 0.0), "{pattern:?}");
        }
    }
}
