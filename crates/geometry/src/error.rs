// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Curves that cannot be.

/// Why a curve cannot be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum GeometryError {
    /// A coordinate, length or angle is infinite or undefined.
    #[error("a value is infinite or undefined")]
    NotFinite,
    /// The curve begins beyond the farthest place of a model or is longer than the greatest length.
    #[error("the curve lies too far away or is too long")]
    OutOfReach,
    /// The curve has no length.
    #[error("the curve has no length")]
    NoLength,
    /// The radius is not above zero.
    #[error("the radius is not above zero")]
    NoRadius,
    /// The curve turns more often than any track piece.
    #[error("the curve turns too often")]
    TooManyTurns,
    /// The parallel lies beyond the centre of the curve.
    #[error("the parallel lies beyond the centre of the curve")]
    BeyondCentre,
    /// The curves differ too little or are too short for an easement between them.
    #[error("no easement fits between the curves")]
    NoEasement,
    /// The points lie further apart than the circle is wide.
    #[error("the radius is too small for the distance of the points")]
    RadiusTooSmall,
    /// The curve leads another way than any curve of the wanted kind.
    #[error("no curve of this kind leads the same way")]
    OtherShape,
    /// The place lies outside the curve.
    #[error("the place lies outside the curve")]
    OutsideCurve,
}
