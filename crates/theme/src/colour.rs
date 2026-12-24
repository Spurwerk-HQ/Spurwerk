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

/// The contrast of words that can be read (WCAG 2.2, 1.4.3).
const LEGIBLE: f64 = 4.5;
/// In how many steps ink is mixed into a colour that cannot.
const MIXING_STEPS: u16 = 10;
/// The share of its colour in a filled area, as parts of a whole.
const TINT: [u16; 2] = [3, 10];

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

    /// The contrast ratio after WCAG 2.2, from 1 to 21, of this colour drawn on `ground`.
    ///
    /// The ratio is 1 on a ground that is not opaque, because what lies below it is not known.
    #[must_use]
    pub fn contrast_on(self, ground: Self) -> f64 {
        if ground.alpha != u8::MAX {
            return 1.0;
        }
        let (first, second) = (self.over(ground).luminance(), ground.luminance());
        (first.max(second) + FLARE) / (first.min(second) + FLARE)
    }

    /// The colour that comes closest to this one, which the user chose, and can be read on `ground`:
    /// as much of `ink` is mixed in as it needs.
    #[must_use]
    pub fn legible_on(self, ground: Self, ink: Self) -> Self {
        let mut mixed = (0..=MIXING_STEPS).map(|step| self.mixed(ink, step, MIXING_STEPS));
        let legible = mixed.find(|colour| colour.contrast_on(ground) >= LEGIBLE);
        legible.unwrap_or(ink)
    }

    /// The colour of an area that the user filled with this one, light enough on `ground` that
    /// lines and words over it can be read.
    #[must_use]
    pub fn tint_on(self, ground: Self) -> Self {
        let [part, whole] = TINT;
        ground.mixed(self, part, whole)
    }

    /// This colour with `part` of `whole` parts of `other`.
    fn mixed(self, other: Self, part: u16, whole: u16) -> Self {
        let mix = |own: u8, other: u8| {
            let sum = u16::from(own) * (whole - part) + u16::from(other) * part;
            u8::try_from((sum + whole / 2) / whole).unwrap_or(u8::MAX)
        };
        Self::opaque(
            mix(self.red, other.red),
            mix(self.green, other.green),
            mix(self.blue, other.blue),
        )
    }

    /// The colour that shows where this one is drawn on an opaque `ground`.
    fn over(self, ground: Self) -> Self {
        let blend = |above: u8, below: u8| {
            let [above, below, alpha] = [above, below, self.alpha].map(u16::from);
            let full = u16::from(u8::MAX);
            let sum = above * alpha + below * (full - alpha);
            u8::try_from((sum + full / 2) / full).unwrap_or(u8::MAX)
        };
        Self::opaque(
            blend(self.red, ground.red),
            blend(self.green, ground.green),
            blend(self.blue, ground.blue),
        )
    }

    /// The relative luminance after WCAG 2.2, from 0 to 1, without regard to alpha.
    pub(crate) fn luminance(self) -> f64 {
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
    fn a_colour_of_the_user_can_be_read_on_every_ground() {
        let [black, white] = [0, u8::MAX].map(|grey| Colour::opaque(grey, grey, grey));
        let dark = Colour::opaque(30, 30, 34);
        let red = Colour::opaque(200, 0, 0);
        assert_eq!(red.legible_on(white, black), red);
        for (ground, ink) in [(white, black), (dark, white)] {
            for colour in [black, white, red, Colour::opaque(0, 0, 255)] {
                let seen = colour.legible_on(ground, ink);
                assert!(seen.contrast_on(ground) >= LEGIBLE, "{colour} on {ground}");
                let area = colour.tint_on(ground);
                assert!(ink.contrast_on(area) >= LEGIBLE, "{colour} on {ground}");
            }
        }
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
        assert!((black.contrast_on(white) - 21.0).abs() < 1e-9);
        assert!((white.contrast_on(white) - 1.0).abs() < 1e-9);
        let grey = Colour::opaque(0x77, 0x77, 0x77);
        assert!((grey.contrast_on(white) - 4.478).abs() < 1e-3);
    }

    #[test]
    fn a_translucent_colour_contrasts_less() {
        let black = Colour::opaque(0, 0, 0);
        let white = Colour::opaque(255, 255, 255);
        let half = Colour {
            alpha: 128,
            ..black
        };
        let mixed = Colour::opaque(127, 127, 127);
        assert!((half.contrast_on(white) - mixed.contrast_on(white)).abs() < 1e-9);
        let none = Colour { alpha: 0, ..black };
        assert!((none.contrast_on(white) - 1.0).abs() < 1e-9);
        assert!(
            (black.contrast_on(Colour {
                alpha: 254,
                ..white
            }) - 1.0)
                .abs()
                < 1e-9
        );
    }
}
