// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The kinds of drawing objects that the user can add.

use glam::DVec2;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_track::api::Dimension;
use spwk_track::api::DrawingShape;
use spwk_track::api::Frame;
use spwk_track::api::Label;
use spwk_track::api::Note;

/// How far a new dimension line runs beside what it measures.
const DIMENSION_OFFSET: Length = Length::from_millimetres(50.0);

/// A kind of drawing object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Figure {
    /// A line.
    Line,
    /// A dimension line.
    Dimension,
    /// A rectangle.
    Rectangle,
    /// An ellipse or a circle.
    Ellipse,
    /// Text on the plan.
    Text,
    /// A note at a point.
    Note,
}

impl Figure {
    /// Every kind.
    pub const ALL: [Self; 6] = [
        Self::Line,
        Self::Dimension,
        Self::Rectangle,
        Self::Ellipse,
        Self::Text,
        Self::Note,
    ];

    /// The kind of `shape`, or `None` for a path, a marker or a group, which only
    /// come with an imported layout.
    #[must_use]
    pub const fn of(shape: &DrawingShape) -> Option<Self> {
        Some(match shape {
            DrawingShape::Line(_) => Self::Line,
            DrawingShape::Dimension(_) => Self::Dimension,
            DrawingShape::Rectangle(_) => Self::Rectangle,
            DrawingShape::Ellipse(_) => Self::Ellipse,
            DrawingShape::Text(_) => Self::Text,
            DrawingShape::Note(_) => Self::Note,
            DrawingShape::Path(_) | DrawingShape::Marker(_) | DrawingShape::Group(_) => {
                return None;
            }
        })
    }

    /// Whether the user gives its place and size with a drag, and not with a click.
    pub(crate) const fn is_drawn(self) -> bool {
        match self {
            Self::Line | Self::Dimension | Self::Rectangle | Self::Ellipse => true,
            Self::Text | Self::Note => false,
        }
    }

    /// The new shape of this kind from one point to another; a text and a note only begin at the
    /// first one and are empty.
    #[must_use]
    pub fn shape(self, from: DVec2, to: DVec2) -> DrawingShape {
        match self {
            Self::Line => DrawingShape::Line([from, to]),
            Self::Dimension => DrawingShape::Dimension(Dimension {
                ends: [from, to],
                anchors: [None; 2],
                offset: DIMENSION_OFFSET,
                text_size: Dimension::USUAL_TEXT_SIZE,
            }),
            Self::Rectangle => DrawingShape::Rectangle(Frame::between(from, to)),
            Self::Ellipse => DrawingShape::Ellipse(Frame::between(from, to)),
            Self::Text => DrawingShape::Text(Label {
                start: Pose::new(from, Angle::ZERO),
                text_size: Dimension::USUAL_TEXT_SIZE,
                text: String::new(),
            }),
            Self::Note => DrawingShape::Note(Note {
                at: from,
                text: String::new(),
                link: None,
                files: Vec::new(),
            }),
        }
    }
}
