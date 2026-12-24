// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a plan holds on its layers.

use std::sync::Arc;

use spwk_geometry::api::Bounds;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::ObjectId;

use crate::drawing_object::DrawingObject;
use crate::piece::Piece;

/// An object on a layer of a plan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Object<'a> {
    /// A piece of track.
    Piece(&'a Arc<Piece>),
    /// A drawing object.
    Drawing(&'a Arc<DrawingObject>),
}

impl Object<'_> {
    /// The ID.
    #[must_use]
    pub fn id(self) -> ObjectId {
        match self {
            Self::Piece(piece) => piece.id,
            Self::Drawing(drawing) => drawing.id,
        }
    }

    /// The layer it lies on.
    #[must_use]
    pub fn layer(self) -> ObjectId {
        match self {
            Self::Piece(piece) => piece.layer,
            Self::Drawing(drawing) => drawing.layer,
        }
    }

    /// Whether it is locked against changes itself, whatever its layer is.
    #[must_use]
    pub fn is_locked(self) -> bool {
        match self {
            Self::Piece(piece) => piece.is_locked,
            Self::Drawing(drawing) => drawing.is_locked,
        }
    }

    /// The rectangle around it, or `None` for a piece without a known shape.
    #[must_use]
    pub fn bounds(self) -> Option<Bounds> {
        match self {
            Self::Piece(piece) => {
                let curves = piece.curves().into_iter();
                curves.map(|curve| curve.bounds()).reduce(Bounds::union)
            }
            Self::Drawing(drawing) => Some(drawing.shape.bounds()),
        }
    }

    /// Where it begins and in which direction.
    #[must_use]
    pub fn start(self) -> Pose {
        match self {
            Self::Piece(piece) => piece.start(),
            Self::Drawing(drawing) => drawing.shape.start(),
        }
    }

    /// Whether it is known where it lies: a piece of a missing article has no shape.
    #[must_use]
    pub fn has_shape(self) -> bool {
        match self {
            Self::Piece(piece) => piece.geometry.is_some(),
            Self::Drawing(_) => true,
        }
    }
}
