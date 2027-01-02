// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The kinds of value that a token has, colours aside.

/// A length in device-independent pixels, before the UI scale.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Dip(f32);

impl Dip {
    /// A length of `value` device-independent pixels.
    #[must_use]
    pub const fn new(value: f32) -> Self {
        Self(value)
    }

    /// The length as a number.
    #[must_use]
    pub const fn get(self) -> f32 {
        self.0
    }
}

/// How a text is set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    /// The face.
    pub face: Typeface,
    /// The weight.
    pub weight: Weight,
    /// The font size.
    pub size: Dip,
    /// The distance between two baselines.
    pub line_height: Dip,
}

impl TextStyle {
    /// The smallest size of text (design system 04 §5).
    pub(crate) const FLOOR: Dip = Dip::new(crate::limit::MIN_TEXT_SIZE);

    /// The style with its size and line height `factor` times as large. No size gets below the
    /// floor, unless the style itself is below it.
    pub(crate) fn scaled(self, factor: f32) -> Self {
        let size = self.size.get();
        let floor = size.min(Self::FLOOR.get());
        let scaled = (size * factor).max(floor);
        Self {
            size: Dip::new(scaled),
            line_height: Dip::new(self.line_height.get() * scaled / size),
            ..self
        }
    }
}

/// A bundled face by its use (design system 04 §1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Typeface {
    /// Running text and labels.
    Sans,
    /// Numbers that change in place or stand in columns, IDs and codes.
    Mono,
}

impl Typeface {
    /// Every bundled face.
    pub const ALL: [Self; 2] = [Self::Sans, Self::Mono];
}

/// A bundled weight (design system 04 §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weight {
    /// 400.
    Regular,
    /// 600.
    SemiBold,
}

impl Weight {
    /// Every bundled weight.
    pub const ALL: [Self; 2] = [Self::Regular, Self::SemiBold];
}

/// How a motion runs from its start (0, 0) to its end (1, 1): a cubic Bézier curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Easing {
    /// The inner control point near the start.
    pub first: ControlPoint,
    /// The inner control point near the end.
    pub second: ControlPoint,
}

/// A point that shapes an [`Easing`]; both coordinates run from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControlPoint {
    /// The part of the duration.
    pub time: f32,
    /// The part of the way.
    pub progress: f32,
}

/// A line that alternates between drawn and blank.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DashPattern {
    /// Length of a drawn part.
    pub dash: Dip,
    /// Length of a blank part.
    pub gap: Dip,
}
