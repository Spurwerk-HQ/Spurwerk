// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::cp1252;

/// Number of layers every plan has.
pub const LAYER_COUNT: u8 = 99;

/// Offset of the format version text in the settings block.
const FORMAT_VERSION_OFFSET: usize = 10;

/// Object flag of a piece that lies hidden, such as in a tunnel or a staging yard.
const HIDDEN_FLAG: u8 = 0b0000_0001;

/// The complete content of a plan file.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// Black-and-white picture of the plan.
    pub preview: Preview,
    /// Everything placed on the plan; an object's [`ObjectNumber`] is its position plus one.
    pub objects: Vec<PlacedObject>,
    /// Undecoded view state between the objects and the layers.
    pub view_state: [u8; 5],
    /// The layers, always [`LAYER_COUNT`].
    pub layers: Vec<Layer>,
    /// Undecoded program settings stored with the plan.
    pub settings: Vec<u8>,
    /// Articles that exist only in this plan, such as cut flex track, lines and labels.
    pub definitions: Vec<Definition>,
}

impl Plan {
    /// The object with the given number.
    #[must_use]
    pub fn object(&self, number: ObjectNumber) -> Option<&PlacedObject> {
        self.objects.get(number.index())
    }

    /// The plan's own definition of an article, absent for articles of the program's library.
    #[must_use]
    pub fn definition(&self, article: ArticleId) -> Option<&Definition> {
        self.definitions
            .iter()
            .find(|definition| definition.article == article)
    }

    /// The format version the settings name, such as `7.1`.
    #[must_use]
    pub fn format_version(&self) -> Option<String> {
        let (length, text) = self.settings.get(FORMAT_VERSION_OFFSET..)?.split_first()?;
        let version = cp1252::decode(text.get(..usize::from(*length))?);
        let is_version = version.chars().all(|c| c.is_ascii_digit() || c == '.');
        (is_version && !version.is_empty()).then_some(version)
    }
}

/// A picture with one bit per pixel in a square frame, rows top to bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    /// Used width in pixels.
    pub width: u8,
    /// Used height in pixels.
    pub height: u8,
    /// The rows of the whole frame, most significant bit left; a set bit is black.
    pub bits: Vec<u8>,
}

/// One-based number of an object within its plan.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ObjectNumber(u16);

impl ObjectNumber {
    /// The number `number`, or `None` for 0, which means "no object".
    #[must_use]
    pub fn new(number: u16) -> Option<Self> {
        (number != 0).then_some(Self(number))
    }

    /// The number itself.
    #[must_use]
    pub fn get(self) -> u16 {
        self.0
    }

    /// Position of the object in [`Plan::objects`].
    #[must_use]
    pub fn index(self) -> usize {
        usize::from(self.0) - 1
    }
}

/// Number of an article in the program's library or in the plan's own definitions.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ArticleId(pub u16);

/// An article placed on the plan.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedObject {
    /// The placed article.
    pub article: ArticleId,
    /// Horizontal position of the anchor in millimetres.
    pub x: f32,
    /// Vertical position of the anchor in millimetres, upwards.
    pub y: f32,
    /// Direction from the anchor into the article in radians, counter-clockwise.
    pub heading: f32,
    /// Endpoint that lies at the position; 0 for objects without endpoints.
    pub anchor: u8,
    /// Zero-based layer.
    pub layer: u8,
    /// Flags, of which only the hidden flag is decoded.
    pub flags: u8,
    /// Height in millimetres, for track that of endpoint 0.
    pub height: i16,
    /// For two-ended track the height of endpoint 1 in millimetres; for track with more endpoints
    /// the grade from endpoint 0 in per mille; otherwise without known meaning.
    pub far_height_or_grade: i16,
    /// Undecoded byte after the flags and undecoded bytes after the heights.
    pub undecoded: (u8, [u8; 14]),
    /// Per endpoint the object connected there; empty for objects that are not track.
    pub connections: Vec<Option<ObjectNumber>>,
}

impl PlacedObject {
    /// Whether the piece lies hidden, such as in a tunnel.
    #[must_use]
    pub fn is_hidden(&self) -> bool {
        self.flags & HIDDEN_FLAG != 0
    }
}

/// A layer of the plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// Whether the plan shows the layer.
    pub visible: bool,
    /// Undecoded bytes, probably the colour.
    pub undecoded: [u8; 4],
    /// Name of the layer.
    pub name: String,
}

/// An article defined by the plan itself.
#[derive(Clone, Debug, PartialEq)]
pub struct Definition {
    /// Number the objects refer to.
    pub article: ArticleId,
    /// Short name, such as the article a piece of flex track was cut from.
    pub name: String,
    /// Manufacturer's article number, empty for lines and labels.
    pub article_number: String,
    /// Undecoded third name.
    pub undecoded_name: String,
    /// Undecoded kind.
    pub undecoded_kind: [u8; 2],
    /// Undecoded value before the length, zero in every known plan.
    pub undecoded_before_length: f32,
    /// Track length in millimetres, 0 for articles that are not track.
    pub track_length: f32,
    /// Undecoded value after the length.
    pub undecoded_after_length: f32,
    /// Description for the reader, with its line break.
    pub description: String,
    /// Drawing instructions, with their line break.
    pub drawing: String,
    /// Number of endpoints.
    pub endpoint_count: u8,
}
