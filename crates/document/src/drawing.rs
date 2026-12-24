// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Vector drawings.
//!
//! Coordinates are millimetres on the paper from the top left corner of the drawing, with y
//! pointing down.

use glam::DVec2;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::text::Text;

/// The usual size of a label, below which none is easy to read (design system 17 §3).
pub const LABEL_SIZE: Length = Length::from_inches(8.0 / 72.0);

/// Lines and labels on an area of paper.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    /// Width and height.
    pub size: DVec2,
    /// What is drawn, the lowest first.
    pub shapes: Vec<Shape>,
}

impl Drawing {
    /// An empty drawing with this width and height.
    #[must_use]
    pub const fn new(size: DVec2) -> Self {
        Self {
            size,
            shapes: Vec::new(),
        }
    }
}

/// Something in a drawing.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// A line.
    Stroke(Stroke),
    /// A filled area.
    Area(Area),
    /// A text on one line.
    Label(Label),
    /// Shapes of which only what lies in an area is seen.
    Cutout(Cutout),
}

/// Shapes that end at the edges of an area.
#[derive(Clone, Debug, PartialEq)]
pub struct Cutout {
    /// The top left corner of the area.
    pub corner: DVec2,
    /// Width and height of the area.
    pub size: DVec2,
    /// What is drawn in the coordinates of the drawing, the lowest first.
    pub shapes: Vec<Shape>,
}

/// A line along a path.
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    /// Its course.
    pub path: Path,
    /// Its colour.
    pub ink: Ink,
    /// Its width.
    pub weight: LineWeight,
    /// Its pattern.
    pub kind: LineKind,
}

/// The area within a path, which is filled with a tint of its colour, so that what lies over it can
/// be read.
#[derive(Clone, Debug, PartialEq)]
pub struct Area {
    /// Its edge; a line from its end closes it.
    pub edge: Path,
    /// The colour that the tint is made of.
    pub ink: Ink,
}

/// A course of straight and curved pieces without a gap.
#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    /// Where it begins.
    pub start: DVec2,
    /// Its pieces, each from the end of the one before.
    pub segments: Vec<Segment>,
}

/// A piece of a path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    /// A straight line to this point.
    Line(DVec2),
    /// A cubic Bézier curve with two control points and its end.
    Cubic([DVec2; 3]),
}

/// A text in a drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    /// Where its baseline is held.
    pub at: DVec2,
    /// Which end of the baseline is held there.
    pub anchor: Anchor,
    /// The words.
    pub text: Text,
    /// Its colour.
    pub ink: Ink,
    /// The size of the font on paper.
    pub size: Length,
    /// How far the baseline is turned to the left from running to the right.
    pub turn: Angle,
}

impl Label {
    /// A level text in the usual size.
    #[must_use]
    pub const fn new(at: DVec2, anchor: Anchor, text: Text, ink: Ink) -> Self {
        Self {
            at,
            anchor,
            text,
            ink,
            size: LABEL_SIZE,
            turn: Angle::ZERO,
        }
    }
}

/// The point of a text that stands at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// The left end.
    Left,
    /// The middle.
    Middle,
    /// The right end.
    Right,
}

/// The colours of the print style (design system 17 §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// Text, track, outlines and symbols.
    Primary,
    /// Supporting text, dimension lines and benchwork.
    Secondary,
    /// The grid and cutting aids.
    Grid,
    /// The colour that the user gave a layer, as red, green and blue in sRGB.
    Layer([u8; 3]),
    /// The colour of a drawing of the user, of which as much is left as can be read on paper.
    Own([u8; 3]),
}

/// The widths of lines in the print style (design system 17 §3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineWeight {
    /// The thinnest line that every printer shows.
    Fine,
    /// Track, and lines that stand out.
    Track,
    /// This width on paper, but never thinner than a fine line.
    Width(Length),
}

/// The patterns of lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// Without a gap.
    Solid,
    /// In dashes.
    Dashed,
    /// In dots.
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
