// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Pixels as an image stores them.

/// The opacity of a pixel through which nothing shines.
pub(crate) const OPAQUE: u8 = u8::MAX;

/// An image as stored, whatever its orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pixels {
    /// The number of columns.
    pub width: usize,
    /// The number of rows.
    pub height: usize,
    /// What a pixel in `colour` holds.
    pub channels: Channels,
    /// The rows from the top, with a byte for each channel of a pixel.
    pub colour: Vec<u8>,
    /// How opaque each pixel is, unless all are.
    pub opacity: Option<Vec<u8>>,
    /// The ICC profile of `colour`; without one it is sRGB.
    pub profile: Option<Vec<u8>>,
}

/// The channels of a pixel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channels {
    /// Its lightness.
    Grey,
    /// Red, green and blue.
    Rgb,
}

impl Channels {
    /// The number of bytes of a pixel.
    #[must_use]
    pub const fn count(self) -> usize {
        match self {
            Self::Grey => 1,
            Self::Rgb => 3,
        }
    }
}
