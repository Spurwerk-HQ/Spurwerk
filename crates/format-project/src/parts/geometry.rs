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

use crate::parts::Invalid;
use crate::parts::list::List;
use crate::parts::tagged::deserialize_tagged;
use crate::parts::values::Millimetres;
use crate::parts::values::Number;
use crate::parts::values::Text;

/// A point in millimetres, x to the right and y up.
pub(crate) type Point = [Millimetres; 2];

/// The endpoints of track and the ways between them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct GeometryValue {
    /// The endpoints, which look away from the track.
    endpoints: List<PoseValue, { TrackGeometry::MOST_ENDPOINTS }>,
    /// The positions of the moving parts; track without any has one.
    positions: List<PositionValue, { TrackGeometry::MOST_POSITIONS }>,
}

/// A place and a direction.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct PoseValue {
    /// The place in millimetres, x to the right and y up.
    at: Point,
    /// The direction in radians against the clock from the x axis.
    direction: Number,
}

/// The ways that are open in one position of the moving parts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PositionValue {
    /// The name of the position, which may be empty.
    name: Text,
    /// Each way as its curves in their order. The end of one lies at the start of the next.
    ways: List<WayValue, { TrackGeometry::MOST_ROUTES }>,
}

type WayValue = List<CurveValue, { TrackGeometry::MOST_CURVES }>;

/// A curve of the centre line.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum CurveValue {
    /// A curve whose curvature changes evenly along its length: a straight with none, an arc with
    /// the same at both ends, otherwise a clothoid.
    Sweep {
        /// The start, looking along the curve.
        start: PoseValue,
        /// The length in millimetres.
        length: Millimetres,
        /// The curvature at both ends in radians per millimetre, positive to the left.
        curvature: [Number; 2],
    },
    /// A cubic Bézier.
    Bezier {
        /// The start, the two handles and the end in millimetres.
        points: [Point; 4],
    },
}

deserialize_tagged! {
    CurveValue by kind {
        start: PoseValue,
        length: Millimetres,
        curvature: [Number; 2],
        points: [Point; 4],
    }
    Sweep { start, length, curvature }
    Bezier { points }
}

impl From<Pose> for PoseValue {
    fn from(pose: Pose) -> Self {
        Self {
            at: point(pose.position),
            direction: pose.direction.into(),
        }
    }
}

impl From<PoseValue> for Pose {
    fn from(pose: PoseValue) -> Self {
        Self::new(vector(pose.at), pose.direction.angle())
    }
}

pub(crate) fn point(vector: DVec2) -> Point {
    [vector.x, vector.y].map(|value| Length::from_millimetres(value).into())
}

pub(crate) const fn vector([x, y]: Point) -> DVec2 {
    DVec2::new(x.length().millimetres(), y.length().millimetres())
}

impl From<&Curve> for CurveValue {
    fn from(curve: &Curve) -> Self {
        if let Shape::Bezier(Bezier(points)) = curve.shape() {
            return Self::Bezier {
                points: points.map(point),
            };
        }
        let [from, to] = curve.end_curvatures();
        Self::Sweep {
            start: curve.start().into(),
            length: curve.length().into(),
            curvature: [from, to].map(|value| Number(value.radians_per_millimetre())),
        }
    }
}

impl TryFrom<CurveValue> for Curve {
    type Error = Invalid;

    fn try_from(curve: CurveValue) -> Result<Self, Invalid> {
        match curve {
            CurveValue::Bezier { points } => Self::bezier(Bezier(points.map(vector))),
            CurveValue::Sweep {
                start,
                length,
                curvature,
            } => {
                let [from, to] = curvature.map(|value| Curvature::per_millimetre(value.0));
                Self::clothoid(start.into(), length.length(), from, to)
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
        let ways = value.positions.iter().flat_map(|one| one.ways.iter());
        if !Self::takes_ways(ways.map(List::len)) {
            return Err(Invalid);
        }
        let endpoints = value.endpoints.into_iter().map(Pose::from).collect();
        let positions = value
            .positions
            .into_iter()
            .map(|position| Ok((position.name.0, curves(position.ways)?)))
            .collect::<Result<Vec<_>, Invalid>>()?;
        Self::new(endpoints, positions).or(Err(Invalid))
    }
}

fn curves(ways: impl IntoIterator<Item = WayValue>) -> Result<Vec<Vec<Curve>>, Invalid> {
    ways.into_iter()
        .map(|way| way.into_iter().map(Curve::try_from).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use serde::de::DeserializeOwned;

    use super::*;
    use crate::parts::articles::UseValue;
    use crate::parts::measures::MeasureValue;
    use crate::parts::measures::MeasuresValue;

    fn error_of<T: DeserializeOwned>(json: &str) -> String {
        let read = serde_json::from_str::<T>(json);
        read.err().expect("the JSON is refused").to_string()
    }

    #[test]
    fn an_unknown_member_is_refused_before_it_is_read() {
        const JSON: &str = r#"{"spare":[0,0"#;
        for error in [
            error_of::<CurveValue>(JSON),
            error_of::<MeasuresValue>(JSON),
            error_of::<MeasureValue<Number>>(JSON),
            error_of::<UseValue>(JSON),
        ] {
            assert!(error.contains("unknown field `spare`"), "{error}");
        }
    }

    #[test]
    fn the_lists_of_a_shape_end_at_their_limits() {
        let end = r#"{"at":[0,0],"direction":0},"#;
        let position = r#"{"name":"","ways":[]},"#;
        let endpoints = end.repeat(TrackGeometry::MOST_ENDPOINTS + 1);
        let positions = position.repeat(TrackGeometry::MOST_POSITIONS + 1);
        let ways = "[],".repeat(TrackGeometry::MOST_ROUTES + 1);
        for json in [
            format!(r#"{{"endpoints":[{endpoints}"#),
            format!(r#"{{"positions":[{positions}"#),
            format!(r#"{{"positions":[{{"name":"","ways":[{ways}"#),
        ] {
            let error = error_of::<GeometryValue>(&json);
            assert!(error.contains("more than 1000 entries"), "{error}");
        }
    }
}
