// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How a drawing object looks beside its shape.

use spwk_geometry::api::is_size;
use spwk_shared_kernel::api::Length;

use crate::drawing_object::DrawingShape;
use crate::layer::Colour;
use crate::purpose::Purpose;

/// The look of the lines and the area of a drawing object.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DrawingLook {
    /// Its own colour, or `None` for the colour of its layer.
    pub colour: Option<Colour>,
    /// The width of its lines.
    pub width: LineWidth,
    /// The pattern of its lines.
    pub line: LineType,
    /// Whether the area within a closed line is filled.
    pub is_filled: bool,
}

/// The width of a drawn line.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum LineWidth {
    /// The usual width of a drawing, at every zoom.
    #[default]
    Usual,
    /// Heavier than usual, at every zoom.
    Heavy,
    /// A width on the layout, above 0.
    Real(Length),
}

/// The pattern of a drawn line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LineType {
    /// Without a gap.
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
    /// A long and a short dash in turn, as centre lines have.
    Centre,
    /// A long and two short dashes in turn.
    Phantom,
}

impl DrawingLook {
    /// Whether every measure makes sense.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        match self.width {
            LineWidth::Usual | LineWidth::Heavy => true,
            LineWidth::Real(width) => is_size(width),
        }
    }
}

/// What a new drawing object shows and how, or a figure of a group.
#[derive(Clone, Debug, PartialEq)]
pub struct NewDrawing {
    /// What it shows and where.
    pub shape: DrawingShape,
    /// How it looks.
    pub look: DrawingLook,
    /// What it stands for.
    pub purpose: Purpose,
}

impl NewDrawing {
    /// Whether there is something to see and it fits what it stands for.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        is_drawable(&self.shape, &self.look, &self.purpose)
    }
}

/// Whether there is something to see in this look and it can stand for `purpose`.
pub(crate) fn is_drawable(shape: &DrawingShape, look: &DrawingLook, purpose: &Purpose) -> bool {
    shape.is_valid() && look.is_valid() && purpose.is_valid() && purpose.fits(shape)
}

impl From<DrawingShape> for NewDrawing {
    /// The shape in the usual look, which only explains the plan.
    fn from(shape: DrawingShape) -> Self {
        Self {
            shape,
            look: DrawingLook::default(),
            purpose: Purpose::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_has_a_width() {
        let look = |width| DrawingLook {
            width,
            ..DrawingLook::default()
        };
        assert!(DrawingLook::default().is_valid());
        assert!(look(LineWidth::Real(Length::from_millimetres(2.0))).is_valid());
        for width in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let width = LineWidth::Real(Length::from_millimetres(width));
            assert!(!look(width).is_valid(), "{width:?}");
        }
    }
}
