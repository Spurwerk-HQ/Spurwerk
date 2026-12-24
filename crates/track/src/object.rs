// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a plan holds on its layers.

use std::sync::Arc;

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

    /// Whether it is known where it lies: a piece of a missing article has no shape.
    #[must_use]
    pub fn has_shape(self) -> bool {
        match self {
            Self::Piece(piece) => piece.geometry.is_some(),
            Self::Drawing(_) => true,
        }
    }
}
