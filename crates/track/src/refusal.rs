// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Commands that a plan does not take.

use spwk_geometry::api::GeometryError;

/// Why a command changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Refusal {
    /// The plan has no such piece, or no such object where drawing objects are meant too.
    #[error("the plan has no such object")]
    UnknownPiece,
    /// The plan has no such layer.
    #[error("the plan has no such layer")]
    UnknownLayer,
    /// The piece has no such endpoint.
    #[error("the piece has no such endpoint")]
    UnknownEndpoint,
    /// The pieces are no straight track that can be laid anew.
    #[error("there is no straight track to lay anew")]
    NotStraight,
    /// The straight track is too short.
    #[error("the straight track is too short")]
    NoRoom,
    /// Track would come apart because it leads back to itself.
    #[error("the track is part of a loop that would open")]
    ClosedLoop,
    /// The article of the piece is missing, so its shape is not known.
    #[error("the shape of the piece is not known")]
    UnknownShape,
    /// The piece or its layer is locked.
    #[error("the piece or its layer is locked")]
    Locked,
    /// The endpoint is connected already.
    #[error("the endpoint is connected already")]
    Connected,
    /// The endpoints do not meet within the tolerance.
    #[error("the endpoints do not meet")]
    Apart,
    /// The piece has a fixed shape, or several ways.
    #[error("an article cannot be cut or joined")]
    FixedShape,
    /// All track that could close the gap is tighter than the minimum radius.
    #[error("the track would be tighter than the minimum radius")]
    TooTight,
    /// No article is known that looks like the mirror image of this one.
    #[error("the article has no mirrored counterpart")]
    NoCounterpart,
    /// The layer still holds objects, or it is the last one.
    #[error("the layer is in use")]
    LayerInUse,
    /// The value is infinite, undefined or out of range.
    #[error("the value is out of range")]
    OutOfRange,
    /// The plan has given out every ID, or its track would have too many curves.
    #[error("the plan is full")]
    Full,
    /// The curve cannot be made.
    #[error(transparent)]
    Curve(#[from] GeometryError),
}
