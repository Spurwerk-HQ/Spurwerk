// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The measures by which makers describe track.

use spwk_geometry::api::Curve;
use spwk_geometry::api::GeometryError;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::track_geometry::TrackGeometry;
use crate::track_geometry::TrackGeometryError;
use crate::value::Value;

/// The measures of a track article by its kind. They serve display and parts lists; the plan is
/// drawn from the geometry (ADR-0054 rule 7).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Measures {
    /// A straight.
    Straight {
        /// The length along the centre line.
        length: Value<Length>,
    },
    /// A curve.
    Curve {
        /// The radius of the centre line.
        radius: Value<Length>,
        /// The turn from end to end.
        angle: Value<Angle>,
    },
    /// A turnout with a straight main track.
    Turnout {
        /// The length of the main track.
        length: Value<Length>,
        /// The way along the main track to the start of the curve.
        lead: Value<Length>,
        /// The radius of the diverging track.
        radius: Value<Length>,
        /// The turn of the diverging track.
        angle: Value<Angle>,
        /// The side to which the track diverges.
        side: Side,
    },
    /// Track that is bent and cut on the layout.
    Flex {
        /// The length as sold.
        length: Value<Length>,
    },
    /// Track that no other kind describes, such as a slip or a turntable.
    Other,
}

/// Why measures give no geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum MeasuresError {
    /// A measure is unknown, or the kind has none that fix the geometry.
    #[error("the measures do not fix the geometry")]
    Open,
    /// A measure makes no curve.
    #[error(transparent)]
    Curve(#[from] GeometryError),
    /// The parts do not join.
    #[error(transparent)]
    Track(#[from] TrackGeometryError),
}

/// The names of the two positions of a computed turnout.
const STRAIGHT_ON: &str = "straight";
const DIVERGING: &str = "diverging";

impl Measures {
    /// The geometry that the measures fix, starting at the origin along the x axis.
    ///
    /// # Errors
    ///
    /// The error says why the measures give no geometry.
    pub fn geometry(&self) -> Result<TrackGeometry, MeasuresError> {
        let start = Pose::default();
        match self {
            Self::Straight { length } | Self::Flex { length } => {
                let curve = Curve::straight(start, known(length)?)?;
                Ok(TrackGeometry::of_curve(curve))
            }
            Self::Curve { radius, angle } => {
                let curve = Curve::arc(start, known(radius)?, Side::Left, known(angle)?)?;
                Ok(TrackGeometry::of_curve(curve))
            }
            Self::Turnout {
                length,
                lead,
                radius,
                angle,
                side,
            } => {
                let main = Curve::straight(start, known(length)?)?;
                let lead = known(lead)?;
                let mut diverging = Vec::new();
                if lead > Length::ZERO {
                    diverging.push(Curve::straight(start, lead)?);
                }
                let frog = main.pose_at(lead);
                let branch = Curve::arc(frog, known(radius)?, *side, known(angle)?)?;
                diverging.push(branch);
                Ok(TrackGeometry::new(
                    vec![start.reversed(), main.end(), branch.end()],
                    [
                        (STRAIGHT_ON.to_owned(), vec![vec![main]]),
                        (DIVERGING.to_owned(), vec![diverging]),
                    ],
                )?)
            }
            Self::Other => Err(MeasuresError::Open),
        }
    }
}

fn known<T: Copy>(value: &Value<T>) -> Result<T, MeasuresError> {
    value.known().copied().ok_or(MeasuresError::Open)
}

#[cfg(test)]
mod tests {
    use glam::DVec2;

    use super::*;

    fn mm(value: f64) -> Value<Length> {
        Value::plain(Length::from_millimetres(value))
    }

    #[test]
    fn a_turnout_has_two_ways_from_one_end() {
        let turnout = Measures::Turnout {
            length: mm(200.0),
            lead: mm(10.0),
            radius: mm(500.0),
            angle: Value::plain(Angle::from_degrees(20.0)),
            side: Side::Right,
        };
        let geometry = turnout.geometry().unwrap();
        let names: Vec<_> = geometry
            .positions()
            .iter()
            .map(|position| position.name.as_str())
            .collect();
        assert_eq!(names, [STRAIGHT_ON, DIVERGING]);
        let ends: Vec<_> = geometry
            .routes()
            .map(|way| (way.from(), way.to()))
            .collect();
        let end = |index| Some(crate::track_geometry::EndpointIndex(index));
        assert_eq!(ends, [(end(0), end(1)), (end(0), end(2))]);
        let branch = geometry.endpoints()[2];
        let (sine, cosine) = 20.0_f64.to_radians().sin_cos();
        let expected = DVec2::new(500.0_f64.mul_add(sine, 10.0), -500.0 * (1.0 - cosine));
        assert!(branch.position.abs_diff_eq(expected, 1e-9));
        assert!((branch.direction.degrees() + 20.0).abs() < 1e-9);
    }

    #[test]
    fn an_unknown_measure_gives_no_geometry() {
        let curve = Measures::Curve {
            radius: mm(360.0),
            angle: Value::Unknown,
        };
        assert_eq!(curve.geometry(), Err(MeasuresError::Open));
    }
}
