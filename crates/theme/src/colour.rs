// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Colours and their contrast.

use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;

/// Relative luminance above which the sRGB transfer curve is a power function (WCAG 2.2).
const LINEAR_SEGMENT_END: f64 = 0.040_45;

/// Light that a screen reflects even where it shows black (WCAG 2.2).
const FLARE: f64 = 0.05;

/// An sRGB colour with 8 bits per channel and straight alpha.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Colour {
    /// Red, not linear.
    pub red: u8,
    /// Green, not linear.
    pub green: u8,
    /// Blue, not linear.
    pub blue: u8,
    /// Opacity; 255 is opaque.
    pub alpha: u8,
}

impl Colour {
    /// An opaque colour.
    #[must_use]
    pub const fn opaque(red: u8, green: u8, blue: u8) -> Self {
        Self {
            red,
            green,
            blue,
            alpha: u8::MAX,
        }
    }

    /// Reads `#RRGGBB` or `#RRGGBBAA`; every other form gives `None`.
    #[must_use]
    pub fn from_hex(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?;
        if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let value = u32::from_str_radix(digits, 16).ok()?;
        let rgba = match digits.len() {
            6 => value << 8 | u32::from(u8::MAX),
            8 => value,
            _ => return None,
        };
        let [red, green, blue, alpha] = rgba.to_be_bytes();
        Some(Self {
            red,
            green,
            blue,
            alpha,
        })
    }

    /// The contrast ratio of two opaque colours after WCAG 2.2, from 1 to 21.
    #[must_use]
    pub fn contrast(self, other: Self) -> f64 {
        let (first, second) = (self.luminance(), other.luminance());
        (first.max(second) + FLARE) / (first.min(second) + FLARE)
    }

    /// The relative luminance after WCAG 2.2, from 0 to 1, without regard to alpha.
    fn luminance(self) -> f64 {
        0.2126 * linear(self.red) + 0.7152 * linear(self.green) + 0.0722 * linear(self.blue)
    }
}

impl Display for Colour {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "#{:02X}{:02X}{:02X}",
            self.red, self.green, self.blue
        )?;
        if self.alpha != u8::MAX {
            write!(formatter, "{:02X}", self.alpha)?;
        }
        Ok(())
    }
}

fn linear(channel: u8) -> f64 {
    let value = f64::from(channel) / f64::from(u8::MAX);
    if value <= LINEAR_SEGMENT_END {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_writes_both_forms() {
        for text in ["#3C1F66", "#3C1F6680"] {
            let colour = Colour::from_hex(text).unwrap();
            assert_eq!(colour.to_string(), text);
        }
        assert_eq!(
            Colour::from_hex("#3C1F66"),
            Some(Colour::opaque(0x3C, 0x1F, 0x66))
        );
    }

    #[test]
    fn refuses_every_other_form() {
        for text in [
            "", "#", "3C1F66", "#3C1F6", "#3C1F668", "#3C1F6G", "#+C1F66", "#ä1F66",
        ] {
            assert_eq!(Colour::from_hex(text), None, "{text}");
        }
    }

    #[test]
    fn measures_contrast_as_wcag_defines_it() {
        let black = Colour::opaque(0, 0, 0);
        let white = Colour::opaque(255, 255, 255);
        assert!((black.contrast(white) - 21.0).abs() < 1e-9);
        assert!((white.contrast(white) - 1.0).abs() < 1e-9);
        let grey = Colour::opaque(0x77, 0x77, 0x77);
        assert!((grey.contrast(white) - 4.478).abs() < 1e-3);
    }
}
