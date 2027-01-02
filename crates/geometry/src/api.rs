// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::bounds::Bounds;
pub use crate::conversion::ShapeKind;
pub use crate::curvature::Curvature;
pub use crate::curvature::Side;
pub use crate::curve::Bezier;
pub use crate::curve::Curve;
pub use crate::curve::Nearest;
pub use crate::curve::Shape;
pub use crate::curve_key::CurveKey;
pub use crate::easement::Easement;
pub use crate::error::GeometryError;
pub use crate::intersection::Crossing;
pub use crate::intersection::crossings;
pub use crate::intersection::crossings_while;
pub use crate::placement::Placement;
pub use crate::pose::Pose;
pub use crate::reach::FARTHEST;
pub use crate::reach::is_distance;
pub use crate::reach::is_place;
pub use crate::reach::is_size;
