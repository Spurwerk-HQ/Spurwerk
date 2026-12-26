// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Shapes of track.

use glam::DVec2;
use serde::Deserialize;
use serde::Serialize;
use spwk_catalogue::api::Position;
use spwk_catalogue::api::Route;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Bezier;
use spwk_geometry::api::Curvature;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Shape;
use spwk_shared_kernel::api::Length;

use crate::invalid::Invalid;
use crate::values::Degrees;
use crate::values::Millimetres;
use crate::values::Number;
use crate::values::Text;

/// A point in millimetres, x to the right and y up.
pub type Point = [Millimetres; 2];

/// The endpoints of track and the ways between them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GeometryValue {
    /// The endpoints, which look away from the track.
    endpoints: Vec<PoseValue>,
    /// The positions of the moving parts; track without any has one.
    positions: Vec<PositionValue>,
}

/// A place and a direction.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PoseValue {
    /// The place, x to the right and y up.
    at_mm: Point,
    /// The direction against the clock from the x axis.
    direction_deg: Degrees,
}

/// The ways that are open in one position of the moving parts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PositionValue {
    /// The name of the position, which may be empty.
    name: Text,
    /// Each way as its curves in their order. The end of one lies at the start of the next.
    ways: Vec<Vec<CurveValue>>,
}

/// A curve, such as one of the centre line of track.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum CurveValue {
    /// A curve whose curvature changes evenly along its length: a straight with none, an arc with
    /// the same at both ends, otherwise a clothoid.
    Sweep {
        /// The start, looking along the curve.
        start: PoseValue,
        /// The length.
        length_mm: Millimetres,
        /// The curvature at both ends, positive to the left: one divided by the radius.
        curvature_per_mm: [Number; 2],
    },
    /// A cubic Bézier.
    Bezier {
        /// The start, the two handles and the end.
        points_mm: [Point; 4],
    },
}

impl From<Pose> for PoseValue {
    fn from(pose: Pose) -> Self {
        Self {
            at_mm: point(pose.position),
            direction_deg: pose.direction.into(),
        }
    }
}

impl From<PoseValue> for Pose {
    fn from(pose: PoseValue) -> Self {
        Self::new(vector(pose.at_mm), pose.direction_deg.angle())
    }
}

/// The numbers of a point in millimetres.
#[must_use]
pub fn point(vector: DVec2) -> Point {
    [vector.x, vector.y].map(|value| Length::from_millimetres(value).into())
}

/// The point with these numbers.
#[must_use]
pub const fn vector([x, y]: Point) -> DVec2 {
    DVec2::new(x.length().millimetres(), y.length().millimetres())
}

impl From<&Curve> for CurveValue {
    fn from(curve: &Curve) -> Self {
        if let Shape::Bezier(Bezier(points)) = curve.shape() {
            return Self::Bezier {
                points_mm: points.map(point),
            };
        }
        let [from, to] = curve.end_curvatures();
        Self::Sweep {
            start: curve.start().into(),
            length_mm: curve.length().into(),
            curvature_per_mm: [from, to].map(|value| Number(value.radians_per_millimetre())),
        }
    }
}

impl TryFrom<CurveValue> for Curve {
    type Error = Invalid;

    fn try_from(curve: CurveValue) -> Result<Self, Invalid> {
        match curve {
            CurveValue::Bezier { points_mm } => Self::bezier(Bezier(points_mm.map(vector))),
            CurveValue::Sweep {
                start,
                length_mm,
                curvature_per_mm,
            } => {
                let [from, to] = curvature_per_mm.map(|value| Curvature::per_millimetre(value.0));
                Self::clothoid(start.into(), length_mm.length(), from, to)
            }
        }
        .or(Err(Invalid))
    }
}

impl From<&Position> for PositionValue {
    fn from(position: &Position) -> Self {
        let ways = position.routes.iter().map(Route::curves);
        Self {
            name: position.name.as_str().into(),
            ways: ways
                .map(|curves| curves.iter().map(CurveValue::from).collect())
                .collect(),
        }
    }
}

impl From<&TrackGeometry> for GeometryValue {
    fn from(geometry: &TrackGeometry) -> Self {
        let endpoints = geometry.endpoints().iter().copied();
        Self {
            endpoints: endpoints.map(PoseValue::from).collect(),
            positions: geometry
                .positions()
                .iter()
                .map(PositionValue::from)
                .collect(),
        }
    }
}

impl TryFrom<GeometryValue> for TrackGeometry {
    type Error = Invalid;

    fn try_from(value: GeometryValue) -> Result<Self, Invalid> {
        let endpoints = value.endpoints.into_iter().map(Pose::from).collect();
        let positions = value
            .positions
            .into_iter()
            .map(|position| Ok((position.name.0, ways(position.ways)?)))
            .collect::<Result<Vec<_>, Invalid>>()?;
        Self::new(endpoints, positions).or(Err(Invalid))
    }
}

fn ways(ways: Vec<Vec<CurveValue>>) -> Result<Vec<Vec<Curve>>, Invalid> {
    ways.into_iter()
        .map(|way| way.into_iter().map(Curve::try_from).collect())
        .collect()
}
