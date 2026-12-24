// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The print style: one value per token, which no theme changes (design system 17).

use crate::colour::Colour;
use crate::value::Typeface;
use crate::value::Weight;

/// The colours on paper (design system 17 §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PrintColour {
    /// `print.paper`: the page.
    Paper,
    /// `print.ink`: text, track, outlines and symbols.
    Ink,
    /// `print.ink-secondary`: supporting text, dimension lines and benchwork.
    InkSecondary,
    /// `print.grid`: the grid and cutting aids.
    Grid,
}

impl PrintColour {
    /// The value of the token.
    #[must_use]
    pub const fn colour(self) -> Colour {
        match self {
            Self::Paper => Colour::opaque(0xFF, 0xFF, 0xFF),
            Self::Ink => Colour::opaque(0x00, 0x00, 0x00),
            Self::InkSecondary => Colour::opaque(0x55, 0x55, 0x55),
            Self::Grid => Colour::opaque(0xC8, 0xC8, 0xC8),
        }
    }
}

/// How a text is set on paper (design system 17 §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PrintText {
    /// The title of the document.
    Title,
    /// The heading of a section.
    Heading,
    /// Running text.
    Body,
    /// The header row of a table.
    TableHeading,
    /// Numbers in columns.
    Number,
    /// Labels on plans and the title block.
    Label,
}

impl PrintText {
    /// The face and the weight.
    #[must_use]
    pub const fn font(self) -> (Typeface, Weight) {
        match self {
            Self::Title | Self::Heading | Self::TableHeading => (Typeface::Sans, Weight::SemiBold),
            Self::Body | Self::Label => (Typeface::Sans, Weight::Regular),
            Self::Number => (Typeface::Mono, Weight::Regular),
        }
    }

    /// The size in points.
    #[must_use]
    pub const fn points(self) -> f64 {
        match self {
            Self::Title => 14.0,
            Self::Heading => 12.0,
            Self::Body | Self::TableHeading | Self::Number => 10.0,
            Self::Label => 8.0,
        }
    }

    /// The distance between two baselines as a multiple of the size.
    #[must_use]
    pub const fn line_height(self) -> f64 {
        1.4
    }
}

/// The widths of lines on paper in millimetres (design system 17 §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PrintLine {
    /// The thinnest line that every printer shows.
    Fine,
    /// Track.
    Track,
}

impl PrintLine {
    /// The width in millimetres.
    #[must_use]
    pub const fn millimetres(self) -> f64 {
        match self {
            Self::Fine => 0.25,
            Self::Track => 0.5,
        }
    }
}

/// The dash and the gap of `pattern.dash` on paper as multiples of the width of the line.
pub const PRINT_DASH: [f64; 2] = [3.0, 2.0];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_readable_on_paper() {
        let paper = PrintColour::Paper.colour();
        for ink in [PrintColour::Ink, PrintColour::InkSecondary] {
            assert!(ink.colour().contrast_on(paper) >= 4.5, "{ink:?}");
        }
    }
}
