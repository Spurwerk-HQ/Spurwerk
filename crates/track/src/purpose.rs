// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a drawing object stands for on the layout (R-TRK-13).

use spwk_shared_kernel::api::Length;

use crate::drawing_object::DrawingShape;

/// What a drawing object stands for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Purpose {
    /// It only explains the plan.
    #[default]
    Sketch,
    /// An edge of the table.
    TableEdge,
    /// A piece of benchwork along a line, of this timber if it is known.
    Benchwork(Option<Timber>),
    /// The outline of a building or of another object beside the track.
    Building,
}

/// The timber of a piece of benchwork.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timber {
    /// The form of its cross-section.
    pub profile: Profile,
    /// The nominal width of the cross-section, the shorter side, above 0.
    pub width: Length,
    /// The nominal height of the cross-section, the longer side, above 0.
    pub height: Length,
    /// The side that it lies on.
    pub laid: Laid,
}

/// The form of a cross-section.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Profile {
    /// A single board.
    #[default]
    Rectangular,
    /// Two boards in the form of an L.
    LGirder,
    /// Two boards in the form of a T.
    TGirder,
}

/// The side that a piece of timber lies on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Laid {
    /// The narrow one.
    #[default]
    OnEdge,
    /// The wide one.
    Flat,
}

impl Purpose {
    /// Whether an object with this shape can stand for it.
    #[must_use]
    pub const fn fits(&self, shape: &DrawingShape) -> bool {
        match self {
            Self::Sketch => true,
            Self::Benchwork(_) => matches!(shape, DrawingShape::Line(_)),
            Self::TableEdge | Self::Building => match shape {
                DrawingShape::Line(_)
                | DrawingShape::Rectangle(_)
                | DrawingShape::Ellipse(_)
                | DrawingShape::Path(_)
                | DrawingShape::Group(_) => true,
                DrawingShape::Dimension(_)
                | DrawingShape::Text(_)
                | DrawingShape::Note(_)
                | DrawingShape::Marker(_) => false,
            },
        }
    }

    /// Whether it is a part of what carries the layout.
    #[must_use]
    pub const fn is_benchwork(&self) -> bool {
        match self {
            Self::TableEdge | Self::Benchwork(_) => true,
            Self::Sketch | Self::Building => false,
        }
    }

    /// Whether every measure makes sense.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        match self {
            Self::Benchwork(Some(timber)) => timber.is_valid(),
            Self::Sketch | Self::TableEdge | Self::Benchwork(None) | Self::Building => true,
        }
    }
}

impl Timber {
    fn is_valid(&self) -> bool {
        let sizes = [self.width, self.height];
        sizes
            .iter()
            .all(|size| size.is_finite() && *size > Length::ZERO)
    }
}

impl Profile {
    /// Every form.
    pub const ALL: [Self; 3] = [Self::Rectangular, Self::LGirder, Self::TGirder];
}

impl Laid {
    /// Every side.
    pub const ALL: [Self; 2] = [Self::OnEdge, Self::Flat];
}

#[cfg(test)]
mod tests {
    use glam::DVec2;

    use super::*;
    use crate::drawing_object::Frame;

    #[test]
    fn timber_runs_along_a_line_and_has_a_size() {
        let line = DrawingShape::Line([DVec2::ZERO, DVec2::X]);
        let area = DrawingShape::Rectangle(Frame::between(DVec2::ZERO, DVec2::ONE));
        let timber = |width: f64| {
            Purpose::Benchwork(Some(Timber {
                profile: Profile::Rectangular,
                width: Length::from_millimetres(width),
                height: Length::from_millimetres(50.0),
                laid: Laid::Flat,
            }))
        };
        assert!(timber(20.0).fits(&line));
        assert!(!timber(20.0).fits(&area));
        assert!(Purpose::Building.fits(&area));
        assert!(timber(20.0).is_valid());
        for width in [0.0, -1.0, f64::NAN] {
            assert!(!timber(width).is_valid(), "{width}");
        }
    }
}
