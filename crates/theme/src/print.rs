// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fixed document palettes and technical inks, independent of user themes (design system 17).

use flieder_design::Mode;
use flieder_design::Palette;
use flieder_design::Rgb;

use crate::colour::Colour;
use crate::value::Typeface;
use crate::value::Weight;

/// Inks for the words and furniture surrounding a technical plate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PrintPalette {
    /// The full page background.
    pub paper: Colour,
    /// The title and section headings on the page.
    pub heading: Colour,
    /// Running text, labels and table cells.
    pub ink: Colour,
    /// Ink on a table header.
    pub table_heading: Colour,
    /// Surface behind the column headings.
    pub table_header: Colour,
    /// Horizontal divider between data rows.
    pub divider: Colour,
    mode: Mode,
    /// Supporting text and pagination.
    pub secondary: Colour,
}

impl PrintPalette {
    /// Returns the background of a zero-based data row across all pages.
    #[must_use]
    pub fn row(self, index: usize) -> Colour {
        let rgb = self.mode.document_table().row(index);
        Colour::opaque(rgb.red, rgb.green, rgb.blue)
    }

    /// Resolves the edition without personal accents or platform overrides.
    #[must_use]
    pub fn new(mode: Mode) -> Self {
        let palette = Palette::brand(mode);
        let table = mode.document_table();
        let colour = |rgb: Rgb| Colour::opaque(rgb.red, rgb.green, rgb.blue);
        Self {
            paper: if mode.is_dark() {
                colour(palette.canvas)
            } else {
                PrintColour::Paper.colour()
            },
            heading: colour(mode.document_heading()),
            table_heading: colour(table.heading),
            table_header: colour(table.header),
            divider: colour(table.divider),
            mode,
            ink: colour(palette.text),
            secondary: colour(palette.secondary),
        }
    }
}

/// The technical inks on white (design system 17 §2).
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
            Self::Title => 20.0,
            Self::Heading => 16.0,
            Self::Body | Self::TableHeading | Self::Number => 12.0,
            Self::Label => 8.0,
        }
    }

    /// The distance between two baselines as a multiple of the size.
    #[must_use]
    pub const fn line_height(self) -> f64 {
        match self {
            Self::Label => 1.4,
            Self::Body | Self::TableHeading | Self::Number | Self::Heading | Self::Title => 1.5,
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_editions_meet_their_text_floor() {
        for mode in Mode::ALL {
            let palette = PrintPalette::new(mode);
            for ink in [palette.heading, palette.ink, palette.secondary] {
                assert!(
                    ink.contrast_on(palette.paper) >= mode.text_minimum(),
                    "{mode:?}"
                );
            }
            assert!(palette.table_heading.contrast_on(palette.table_header) >= mode.text_minimum());
            assert!(palette.ink.contrast_on(palette.row(1)) >= mode.text_minimum());
            if !mode.is_dark() {
                assert_eq!(palette.paper, PrintColour::Paper.colour());
            }
        }
        let body = PrintText::Body;
        assert!((body.points() - 12.0).abs() < f64::EPSILON);
        assert!((body.points() * body.line_height() - 18.0).abs() < f64::EPSILON);
    }

    #[test]
    fn text_is_readable_on_paper() {
        let paper = PrintColour::Paper.colour();
        for ink in [PrintColour::Ink, PrintColour::InkSecondary] {
            assert!(ink.colour().contrast_on(paper) >= 4.5, "{ink:?}");
        }
    }
}
