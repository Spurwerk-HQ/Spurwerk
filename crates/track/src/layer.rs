// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Layers.

use std::fmt::Display;
use std::fmt::Formatter;

use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::is_storable_text;

/// A colour that the user picked, as red, green and blue in sRGB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colour(pub [u8; 3]);

impl Colour {
    /// The colour that is written as `#` and six hexadecimal digits, or `None` for other text.
    #[must_use]
    pub fn from_hex(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?;
        if digits.len() != 6 || !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        let [_, red, green, blue] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
        Some(Self([red, green, blue]))
    }
}

impl Display for Colour {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        let [red, green, blue] = self.0;
        write!(formatter, "#{red:02X}{green:02X}{blue:02X}")
    }
}

/// A sheet of the plan that is shown, hidden and locked as one (R-TRK-10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    /// The ID of the layer.
    pub id: ObjectId,
    /// The name that the user gave, or an empty one for the first layer of a new plan.
    pub name: String,
    /// Whether the plan shows the layer.
    pub is_visible: bool,
    /// Whether the layer keeps its pieces from being changed.
    pub is_locked: bool,
    /// Whether the layer is a module of its own.
    pub is_module: bool,
    /// The colour of its track, or `None` for the colour of the theme.
    pub colour: Option<Colour>,
}

impl Layer {
    /// A visible, unlocked layer.
    #[must_use]
    pub const fn new(id: ObjectId, name: String) -> Self {
        Self {
            id,
            name,
            is_visible: true,
            is_locked: false,
            is_module: false,
            colour: None,
        }
    }

    /// Whether a file can hold the layer.
    pub(crate) fn is_valid(&self) -> bool {
        is_storable_text(&self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_reads_what_it_writes() {
        let colour = Colour([198, 40, 0]);
        assert_eq!(colour.to_string(), "#C62800");
        assert_eq!(Colour::from_hex("#C62800"), Some(colour));
        assert_eq!(Colour::from_hex("#c62800"), Some(colour));
    }

    #[test]
    fn other_text_is_no_colour() {
        for text in [
            "", "red", "C62800", "#C6280", "#C628000", "#+62800", "#€280",
        ] {
            assert_eq!(Colour::from_hex(text), None, "{text}");
        }
    }
}
