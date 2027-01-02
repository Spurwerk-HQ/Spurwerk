// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The layers of a layout file.

use spwk_ports_interchange::api::ImportedLayer;
use spwk_ports_interchange::api::LeftOut;
use spwk_track::api::Colour;

use crate::format_version::FormatVersion;
use crate::words::Words;

/// The palette of old files, which goes on with [`GREYS`].
const PALETTE: [[u8; 3]; 40] = [
    [255, 255, 255],
    [0, 0, 0],
    [255, 0, 0],
    [0, 255, 0],
    [0, 0, 255],
    [255, 255, 0],
    [255, 0, 255],
    [0, 255, 255],
    [128, 0, 0],
    [0, 128, 0],
    [0, 0, 128],
    [128, 128, 0],
    [128, 0, 128],
    [0, 128, 128],
    [65, 105, 225],
    [0, 191, 255],
    [125, 206, 250],
    [70, 130, 180],
    [176, 224, 230],
    [127, 255, 212],
    [46, 139, 87],
    [152, 251, 152],
    [124, 252, 0],
    [50, 205, 50],
    [34, 139, 34],
    [255, 215, 0],
    [188, 143, 143],
    [139, 69, 19],
    [245, 245, 220],
    [210, 180, 140],
    [210, 105, 30],
    [165, 42, 42],
    [255, 165, 0],
    [255, 127, 80],
    [255, 99, 71],
    [255, 105, 180],
    [255, 192, 203],
    [176, 48, 96],
    [238, 130, 238],
    [160, 32, 240],
];
/// How many greys follow the palette, each this much lighter than the one before.
const GREYS: usize = 15;
const GREY_STEP: usize = 16;

/// What a line about layers says.
#[derive(Debug, PartialEq)]
pub(super) enum LayerLine {
    /// The layer with this number, and what of it is left out.
    Layer(u32, ImportedLayer, Vec<LeftOut>),
    /// A setting that is left out.
    Setting,
}

impl LayerLine {
    /// Reads what follows the keyword; `None` if it cannot be read.
    pub(super) fn read(mut words: Words<'_>, version: FormatVersion) -> Option<Self> {
        let first = words.word()?;
        if ["CURRENT", "LINK", "SET"].contains(&first) {
            return Some(Self::Setting);
        }
        let number = first.parse().ok()?;
        let is_visible = words.flags()? != 0;
        let is_locked = words.flags()? != 0;
        let is_on_map = words.flags()? != 0;
        let colour = words.index()?;
        let colour = if version.has_true_colours() {
            self::colour(colour)
        } else {
            of_palette(colour)
        };
        let is_module = words.flags()? != 0;
        let has_own_colour = words.flags()? == 0;
        let has_colour_flags = words.flags()? != 0;
        let has_no_button = words.flags()? != 0;
        let name = words.escaped_text()?;
        // From program version 5.3 on, the layer says whether the settings of the layout hold.
        let has_settings = words.flags().is_some_and(|inherits| inherits == 0);
        let mut left_out = Vec::new();
        if !is_on_map {
            left_out.push(LeftOut::View);
        }
        if has_colour_flags || has_no_button || has_settings {
            left_out.push(LeftOut::LayerSettings);
        }
        let layer = ImportedLayer {
            name,
            is_visible,
            is_locked,
            is_module,
            colour: has_own_colour.then_some(colour),
        };
        Some(Self::Layer(number, layer, left_out))
    }
}

/// A layer that objects lie on although the file does not describe it.
pub(super) const fn undescribed() -> ImportedLayer {
    ImportedLayer {
        name: String::new(),
        is_visible: true,
        is_locked: false,
        is_module: false,
        colour: None,
    }
}

/// The colour in the lower three bytes; the highest has no meaning.
pub(super) fn colour(number: u32) -> Colour {
    let [_, red, green, blue] = number.to_be_bytes();
    Colour([red, green, blue])
}

/// The colour with this number in the palette of old files; black if it has none.
fn of_palette(number: u32) -> Colour {
    let place = usize::try_from(number).unwrap_or(usize::MAX);
    let grey = place
        .checked_sub(PALETTE.len())
        .filter(|grey| *grey < GREYS);
    let grey = grey.and_then(|grey| u8::try_from((grey + 1) * GREY_STEP).ok());
    let parts = PALETTE.get(place).copied();
    Colour(parts.or(grey.map(|grey| [grey; 3])).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Option<LayerLine> {
        LayerLine::read(Words::new(line), FormatVersion::NEWEST)
    }

    #[test]
    fn a_layer_says_how_it_looks() {
        let line = r#"3 0 1 0 16711935 1 0 0 0 "Yard ""A""" 0 0 12.0 2.5 0.6 0.1 0.2"#;
        let expected = ImportedLayer {
            name: "Yard \"A\"".to_owned(),
            is_visible: false,
            is_locked: true,
            is_module: true,
            colour: Some(Colour([255, 0, 255])),
        };
        let left_out = vec![LeftOut::View, LeftOut::LayerSettings];
        assert_eq!(read(line), Some(LayerLine::Layer(3, expected, left_out)));
        let plain = read(r#"0 1 0 1 255 0 1 0 0 """#);
        assert_eq!(plain, Some(LayerLine::Layer(0, undescribed(), Vec::new())));
    }

    #[test]
    fn the_palette_ends_with_greys_and_black() {
        for (number, expected) in [(0, 255), (40, 16), (54, 240), (55, 0), (56, 0)] {
            assert_eq!(of_palette(number), Colour([expected; 3]), "{number}");
        }
    }

    #[test]
    fn settings_are_told_and_damage_is_found() {
        assert_eq!(read("CURRENT 2"), Some(LayerLine::Setting));
        assert_eq!(read("LINK 0 \"2;5\""), Some(LayerLine::Setting));
        for line in ["", "x", "0 1 0 1 255 0 0 0 0", "0 1 0 1 -1 0 0 0 0 \"\""] {
            assert_eq!(read(line), None, "{line}");
        }
    }
}
