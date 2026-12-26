// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Whether geometry agrees with the measures it is stored with.

use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;

use spwk_geometry::api::Curvature;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Shape;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::article::GeometryOrigin;
use crate::article::TrackArticle;
use crate::computed_geometry::MeasuresError;
use crate::measures::Measures;
use crate::measures::SlipKind;
use crate::track_geometry::Route;
use crate::track_geometry::TrackGeometry;
use crate::value::Value;

/// How far a measure without a tolerance of its own may differ, which is how makers round.
const LENGTH_TOLERANCE: Length = Length::from_millimetres(0.1);
const ANGLE_TOLERANCE: Angle = Angle::from_degrees(0.1);
/// How far derived geometry may be from the computed one, which hides the last digits.
const ROUNDING: f64 = 1e-5;

/// A measure of an article.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MeasureField {
    /// The length.
    Length,
    /// The length of the crossing track.
    CrossingLength,
    /// The radius.
    Radius,
    /// The radius of the inner track.
    InnerRadius,
    /// The radius of the outer track.
    OuterRadius,
    /// The angle.
    Angle,
    /// The turn of the inner track.
    InnerAngle,
    /// The turn of the outer track.
    OuterAngle,
    /// The way to the start of the curve.
    Lead,
    /// The side.
    Side,
    /// The diameter.
    Diameter,
    /// The angle between neighbouring exits.
    Division,
    /// The distance between neighbouring tracks.
    Spacing,
    /// The number of tracks.
    Tracks,
}

/// Why the geometry of an article is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum GeometryFault {
    /// The geometry is marked as derived, but the measures give none.
    #[error("the geometry cannot be derived: {0}")]
    NotDerivable(#[from] MeasuresError),
    /// The geometry is marked as derived, but the measures give another.
    #[error("the geometry is not the one that the measures give")]
    NotDerived,
    /// The ways through the geometry do not fit the kind of article.
    #[error("the geometry does not belong to this kind of article")]
    Kind,
    /// The geometry contradicts a measure beyond its tolerance.
    #[error("the geometry contradicts {0}")]
    Contradiction(MeasureField),
}

impl Display for MeasureField {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Length => "the length",
            Self::CrossingLength => "the length of the crossing track",
            Self::Radius => "the radius",
            Self::InnerRadius => "the inner radius",
            Self::OuterRadius => "the outer radius",
            Self::Angle => "the angle",
            Self::InnerAngle => "the inner angle",
            Self::OuterAngle => "the outer angle",
            Self::Lead => "the lead",
            Self::Side => "the side",
            Self::Diameter => "the diameter",
            Self::Division => "the division",
            Self::Spacing => "the track spacing",
            Self::Tracks => "the number of tracks",
        })
    }
}

impl TrackArticle {
    /// Checks the geometry against the measures, each within its tolerance (ADR-0054 rule 7).
    ///
    /// # Errors
    ///
    /// The error says what does not agree.
    pub fn check(&self) -> Result<(), GeometryFault> {
        if self.geometry_origin == GeometryOrigin::Derived {
            let computed = self.measures.geometry()?;
            return if is_same(&computed, &self.geometry) {
                Ok(())
            } else {
                Err(GeometryFault::NotDerived)
            };
        }
        check(&self.measures, &self.geometry)
    }
}

fn is_same(one: &TrackGeometry, other: &TrackGeometry) -> bool {
    let is_near = |one: Pose, other: Pose| {
        one.position.abs_diff_eq(other.position, ROUNDING)
            && (one.direction - other.direction)
                .normalised()
                .abs()
                .radians()
                < ROUNDING
    };
    let is_same_curve = |one: &Curve, other: &Curve| {
        is_near(one.start(), other.start())
            && is_near(one.end(), other.end())
            && (one.length() - other.length()).abs().millimetres() < ROUNDING
    };
    let ends = one.endpoints().iter().zip(other.endpoints());
    let positions = one.positions().iter().zip(other.positions());
    one.endpoints().len() == other.endpoints().len()
        && one.positions().len() == other.positions().len()
        && ends.into_iter().all(|(one, other)| is_near(*one, *other))
        && positions.into_iter().all(|(one, other)| {
            one.name == other.name
                && one.routes.len() == other.routes.len()
                && one.routes.iter().zip(&other.routes).all(|(one, other)| {
                    let curves = one.curves().iter().zip(other.curves());
                    one.curves().len() == other.curves().len()
                        && curves
                            .into_iter()
                            .all(|(one, other)| is_same_curve(one, other))
                })
        })
}

fn check(measures: &Measures, geometry: &TrackGeometry) -> Result<(), GeometryFault> {
    let ways: Vec<&Route> = geometry.routes().collect();
    match (measures, ways.as_slice()) {
        (Measures::Other, _) => Ok(()),
        (Measures::Straight { length } | Measures::Flex { length }, [way]) => {
            has_length(length, way.length(), MeasureField::Length)
        }
        (Measures::Curve { radius, angle }, [way]) => {
            has_length(radius, tightest(way), MeasureField::Radius)?;
            has_angle(angle, turn(way).abs(), MeasureField::Angle)
        }
        (Measures::Turnout { .. } | Measures::CurvedTurnout { .. }, _) => {
            check_turnout(measures, &ways)
        }
        (Measures::Crossing { .. } | Measures::Slip { .. }, _) => check_crossing(measures, &ways),
        (Measures::Turntable { .. } | Measures::TransferTable { .. }, _) => {
            check_table(measures, &ways)
        }
        _ => Err(GeometryFault::Kind),
    }
}

fn check_turnout(measures: &Measures, ways: &[&Route]) -> Result<(), GeometryFault> {
    match (measures, ways) {
        (
            Measures::Turnout {
                length,
                lead,
                radius,
                angle,
                side,
            },
            [main, diverging],
        ) => {
            has_length(length, main.length(), MeasureField::Length)?;
            has_length(lead, straight_start(diverging), MeasureField::Lead)?;
            has_length(radius, tightest(diverging), MeasureField::Radius)?;
            has_angle(angle, turn(diverging).abs(), MeasureField::Angle)?;
            turns_to(*side, turn(diverging))
        }
        (
            Measures::CurvedTurnout {
                inner_radius,
                inner_angle,
                lead,
                outer_radius,
                outer_angle,
                side,
            },
            [outer, inner],
        ) => {
            has_length(outer_radius, tightest(outer), MeasureField::OuterRadius)?;
            has_angle(outer_angle, turn(outer).abs(), MeasureField::OuterAngle)?;
            has_length(lead, straight_start(outer), MeasureField::Lead)?;
            has_length(inner_radius, tightest(inner), MeasureField::InnerRadius)?;
            has_angle(inner_angle, turn(inner).abs(), MeasureField::InnerAngle)?;
            turns_to(*side, turn(outer))?;
            turns_to(*side, turn(inner))
        }
        _ => Err(GeometryFault::Kind),
    }
}

fn check_crossing(measures: &Measures, ways: &[&Route]) -> Result<(), GeometryFault> {
    match (measures, ways) {
        (
            Measures::Crossing {
                length,
                crossing_length,
                angle,
                side,
            },
            [main, other],
        ) => {
            has_length(length, main.length(), MeasureField::Length)?;
            let crossing = other.length();
            has_length(crossing_length, crossing, MeasureField::CrossingLength)?;
            let between = between(main, other);
            has_angle(angle, between.abs(), MeasureField::Angle)?;
            turns_to(*side, between)
        }
        (
            Measures::Slip {
                kind,
                length,
                angle,
                radius,
            },
            [main, other, slips @ ..],
        ) if slips.len() == slip_count(*kind) => {
            for way in [main, other] {
                has_length(length, way.length(), MeasureField::Length)?;
            }
            has_angle(angle, between(main, other).abs(), MeasureField::Angle)?;
            for curve in slips {
                has_length(radius, tightest(curve), MeasureField::Radius)?;
            }
            Ok(())
        }
        _ => Err(GeometryFault::Kind),
    }
}

fn check_table(measures: &Measures, ways: &[&Route]) -> Result<(), GeometryFault> {
    match (measures, ways) {
        (Measures::Turntable { diameter, division }, [first, rest @ ..]) => {
            for way in ways {
                has_length(diameter, way.length(), MeasureField::Diameter)?;
            }
            // A bridge with one place has two exits, half a circle apart.
            let between = rest.first().map_or(Angle::from_degrees(180.0), |second| {
                between(first, second).abs()
            });
            has_angle(division, between, MeasureField::Division)
        }
        (
            Measures::TransferTable {
                length,
                spacing,
                tracks,
            },
            [_, ..],
        ) => {
            let is_count = |tracks: &u16| usize::from(*tracks) == ways.len();
            if !tracks.known().is_none_or(is_count) {
                return Err(GeometryFault::Contradiction(MeasureField::Tracks));
            }
            for way in ways {
                has_length(length, way.length(), MeasureField::Length)?;
            }
            for pair in ways.windows(2) {
                let [one, other] = pair else { continue };
                let gap =
                    Length::from_millimetres(start(one).position.distance(start(other).position));
                has_length(spacing, gap, MeasureField::Spacing)?;
            }
            Ok(())
        }
        _ => Err(GeometryFault::Kind),
    }
}

const fn slip_count(kind: SlipKind) -> usize {
    match kind {
        SlipKind::Single => 1,
        SlipKind::Double => 2,
    }
}

fn has_length(
    value: &Value<Length>,
    measured: Length,
    field: MeasureField,
) -> Result<(), GeometryFault> {
    let Value::Known {
        value, tolerance, ..
    } = value
    else {
        return Ok(());
    };
    let difference = (*value - measured).abs();
    if difference <= tolerance.unwrap_or(LENGTH_TOLERANCE) {
        Ok(())
    } else {
        Err(GeometryFault::Contradiction(field))
    }
}

fn has_angle(
    value: &Value<Angle>,
    measured: Angle,
    field: MeasureField,
) -> Result<(), GeometryFault> {
    let Value::Known {
        value, tolerance, ..
    } = value
    else {
        return Ok(());
    };
    let difference = (*value - measured).abs();
    if difference <= tolerance.unwrap_or(ANGLE_TOLERANCE) {
        Ok(())
    } else {
        Err(GeometryFault::Contradiction(field))
    }
}

fn turns_to(side: Side, turn: Angle) -> Result<(), GeometryFault> {
    let is_left = turn > Angle::ZERO;
    if is_left == (side == Side::Left) {
        Ok(())
    } else {
        Err(GeometryFault::Contradiction(MeasureField::Side))
    }
}

fn start(way: &Route) -> Pose {
    way.curves()
        .first()
        .map_or_else(Pose::default, Curve::start)
}

/// The angle from one way to the other, between a quarter turn to either side.
fn between(one: &Route, other: &Route) -> Angle {
    let half_turn = Angle::from_degrees(180.0);
    let angle = (start(other).direction - start(one).direction).normalised();
    if angle.abs() <= half_turn * 0.5 {
        angle
    } else {
        (angle + half_turn).normalised()
    }
}

/// The turn along the whole way, positive to the left.
fn turn(way: &Route) -> Angle {
    let turns = way.curves().iter().map(|curve| match curve.shape() {
        Shape::Bezier(_) => (curve.end().direction - curve.start().direction).normalised(),
        Shape::Straight | Shape::Arc { .. } | Shape::Clothoid { .. } => {
            let [from, to] = curve
                .end_curvatures()
                .map(Curvature::radians_per_millimetre);
            Angle::from_radians(from.midpoint(to) * curve.length().millimetres())
        }
    });
    turns.fold(Angle::ZERO, |sum, turn| sum + turn)
}

/// The smallest radius along the way, which is infinite for a straight one.
fn tightest(way: &Route) -> Length {
    way.curves()
        .iter()
        .filter_map(|curve| curve.tightest().radius())
        .min_by(Length::total_cmp)
        .unwrap_or(Length::from_millimetres(f64::INFINITY))
}

/// The length of the straights before the first curve.
fn straight_start(way: &Route) -> Length {
    way.curves()
        .iter()
        .take_while(|curve| matches!(curve.shape(), Shape::Straight))
        .map(Curve::length)
        .sum()
}

#[cfg(test)]
mod tests;
