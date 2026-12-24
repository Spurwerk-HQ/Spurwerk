// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::geometry::Segment;

/// A colour in sRGB.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Colour {
    /// The red part.
    pub red: u8,
    /// The green part.
    pub green: u8,
    /// The blue part.
    pub blue: u8,
}

/// How wide a line is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum LineWidth {
    /// As thin as the screen or the printer allows.
    #[default]
    Hairline,
    /// A width on the layout.
    Millimetres(f64),
    /// A heavy line whose width on the screen does not depend on the zoom.
    Heavy,
}

/// The pattern of a line.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LineType {
    /// Without gaps.
    #[default]
    Solid,
    /// Dashes.
    Dashed,
    /// Dots.
    Dotted,
    /// A dash and a dot in turn.
    DashDot,
    /// A dash and two dots in turn.
    DashDotDot,
    /// The pattern of a centre line.
    Centre,
    /// The pattern of a phantom line.
    Phantom,
}

/// How a shape is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShapeStyle {
    /// The colour of the line, or of the area of a filled shape.
    pub colour: Colour,
    /// The width of the line; without meaning for a filled shape.
    pub width: LineWidth,
    /// The pattern of the line; without meaning for a filled shape.
    pub line_type: LineType,
    /// Whether the area within the curves is filled.
    pub is_filled: bool,
}

/// How a text is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    /// The colour.
    pub colour: Colour,
    /// The font size on the layout.
    pub height_mm: f64,
    /// The direction of the text, counter-clockwise from the x axis, from 0 to below 360.
    pub rotation_deg: f64,
    /// Whether a frame surrounds it.
    pub is_framed: bool,
}

/// The cross-section of a piece of benchwork.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimberProfile {
    /// A plain board or batten.
    Rectangular,
    /// Two boards joined to an L.
    LGirder,
    /// Two boards joined to a T.
    TGirder,
}

/// The timber of a piece of benchwork.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Timber {
    /// The cross-section.
    pub profile: TimberProfile,
    /// The nominal width in inches, by which the trade names the timber; the real measure is less.
    pub width_in: u8,
    /// The nominal height in inches.
    pub height_in: u8,
    /// How it lies: 0 on edge and 1 flat for a rectangular profile; for a girder the number in the
    /// file, whose meaning is not documented.
    pub position: u8,
}

/// Curves that are drawn in one style.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    /// The curves; those of a filled shape close their area.
    pub segments: Vec<Segment>,
    /// How they are drawn.
    pub style: ShapeStyle,
    /// The timber of a piece of benchwork, where the file names one.
    pub timber: Option<Timber>,
}
