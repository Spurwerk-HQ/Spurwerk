// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Changes that can be undone.

use std::sync::Arc;

use spwk_catalogue::api::TrackGeometry;
use spwk_shared_kernel::api::ObjectId;

use crate::connection::Connection;
use crate::drawing_object::DrawingObject;
use crate::layer::Layer;
use crate::piece::Piece;
use crate::piece::Source;

/// One change of a plan with the state on both sides of it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Change {
    /// A piece came, went or changed.
    Piece {
        /// The piece.
        id: ObjectId,
        /// The piece before, or `None` if it is new.
        before: Option<Arc<Piece>>,
        /// The piece after, or `None` if it is gone.
        after: Option<Arc<Piece>>,
    },
    /// A drawing object came, went or changed.
    Drawing {
        /// The object.
        id: ObjectId,
        /// The object before, or `None` if it is new.
        before: Option<Arc<DrawingObject>>,
        /// The object after, or `None` if it is gone.
        after: Option<Arc<DrawingObject>>,
    },
    /// Two endpoints were joined.
    Joined(Connection),
    /// Two endpoints were parted.
    Parted(Connection),
    /// A layer came, went or changed.
    Layer {
        /// The place of the layer in the order, counted from the lowest.
        place: usize,
        /// The layer before, or `None` if it is new.
        before: Option<Layer>,
        /// The layer after, or `None` if it is gone.
        after: Option<Layer>,
    },
}

impl Change {
    fn reversed(self) -> Self {
        match self {
            Self::Piece { id, before, after } => Self::Piece {
                id,
                before: after,
                after: before,
            },
            Self::Drawing { id, before, after } => Self::Drawing {
                id,
                before: after,
                after: before,
            },
            Self::Joined(connection) => Self::Parted(connection),
            Self::Parted(connection) => Self::Joined(connection),
            Self::Layer {
                place,
                before,
                after,
            } => Self::Layer {
                place,
                before: after,
                after: before,
            },
        }
    }
}

/// The changes that one command makes, in their order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Edit {
    changes: Vec<Change>,
}

impl Edit {
    /// The changes in their order.
    #[must_use]
    pub fn changes(&self) -> &[Change] {
        &self.changes
    }

    /// Whether the command changed nothing.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    /// Whether everything that it puts into the plan lies within reach and has a text that can be
    /// stored, so that a file can hold it.
    #[must_use]
    pub fn is_within_reach(&self) -> bool {
        self.changes.iter().all(|change| match change {
            Change::Piece { after, .. } => after.as_deref().is_none_or(Piece::is_within_reach),
            Change::Drawing { after, .. } => after.as_deref().is_none_or(DrawingObject::is_valid),
            Change::Layer { after, .. } => after.as_ref().is_none_or(Layer::is_valid),
            Change::Joined(_) | Change::Parted(_) => true,
        })
    }

    /// The edit that undoes this one.
    #[must_use]
    pub fn reversed(self) -> Self {
        Self {
            changes: self
                .changes
                .into_iter()
                .rev()
                .map(Change::reversed)
                .collect(),
        }
    }

    /// The edit in which every piece without a shape has the one that is known for it, `earlier`
    /// for the state before the edit and `later` for the state after it.
    #[must_use]
    pub fn with_shapes<F>(mut self, earlier: &F, later: &F) -> Self
    where
        F: Fn(Source) -> Option<Arc<TrackGeometry>>,
    {
        for change in &mut self.changes {
            if let Change::Piece { before, after, .. } = change {
                for (piece, shape) in [(before, earlier), (after, later)] {
                    if let Some(piece) = piece {
                        give_shape(piece, shape);
                    }
                }
            }
        }
        self
    }

    /// Lets `next`, which was made for the plan after this edit, follow it.
    pub(crate) fn append(&mut self, next: Self) {
        self.changes.extend(next.changes);
    }

    pub(crate) fn push(&mut self, change: Change) {
        self.changes.push(change);
    }
}

/// Gives a piece without a shape the one that `shape` knows for it.
pub(crate) fn give_shape(
    piece: &mut Arc<Piece>,
    shape: &impl Fn(Source) -> Option<Arc<TrackGeometry>>,
) {
    if piece.geometry.is_none()
        && let Some(geometry) = shape(piece.source)
    {
        Arc::make_mut(piece).take_shape(geometry);
    }
}
