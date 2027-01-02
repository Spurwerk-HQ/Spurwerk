// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The geometry that measures fix (ADR-0054 rule 7).

use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_geometry::api::GeometryError;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::measures::Measures;
use crate::measures::SlipKind;
use crate::track_geometry::TrackGeometry;
use crate::track_geometry::TrackGeometryError;
use crate::value::Value;

/// Why measures give no geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum MeasuresError {
    /// A measure is unknown, or the kind has none that fix the geometry.
    #[error("the measures do not fix the geometry")]
    Open,
    /// The measures cannot belong to one article.
    #[error("the measures contradict each other")]
    Contradiction,
    /// A measure makes no curve.
    #[error(transparent)]
    Curve(#[from] GeometryError),
    /// The parts do not join.
    #[error(transparent)]
    Track(#[from] TrackGeometryError),
}

/// The names of the positions of computed turnouts and slips.
const STRAIGHT_ON: &str = "straight";
const DIVERGING: &str = "diverging";
const OUTER: &str = "outer";
const INNER: &str = "inner";
const CROSSING: &str = "crossing";
const SLIPPING: &str = "slip";

/// Computed places are multiples of a millionth of a millimetre, which hides the last digits in
/// which the sines of two platforms may differ.
const STEPS_PER_MILLIMETRE: f64 = 1e6;
/// Computed directions are multiples of a billionth of a degree, which a file keeps.
const STEPS_PER_DEGREE: f64 = 1e9;

/// The most places of the bridge of a turntable or transfer table.
const MOST_PLACES: u16 = 360;
/// How far half a circle may be from a whole number of divisions.
const DIVISION_ERROR: f64 = 1e-6;

/// The sine of the angle below which two straights do not cross.
const PARALLEL: f64 = 1e-6;

type Ways = Vec<Vec<Curve>>;

impl Measures {
    /// The geometry that the measures fix, starting at the origin along the x axis. It is the same
    /// on every platform.
    ///
    /// # Errors
    ///
    /// The error says why the measures give no geometry.
    pub fn geometry(&self) -> Result<TrackGeometry, MeasuresError> {
        match self {
            Self::Straight { length } | Self::Flex { length } => {
                let curve = Curve::straight(Pose::default(), known(length)?)?;
                Ok(plain(curve)?)
            }
            Self::Curve { radius, angle } => {
                let (radius, angle) = (known(radius)?, known(angle)?);
                let curve = Curve::arc(Pose::default(), radius, Side::Left, angle)?;
                Ok(plain(curve)?)
            }
            Self::Turnout {
                length,
                lead,
                radius,
                angle,
                side,
            } => {
                let main = Curve::straight(Pose::default(), known(length)?)?;
                let diverging = led_arc(known(lead)?, known(radius)?, known(angle)?, *side)?;
                turnout([(STRAIGHT_ON, vec![main]), (DIVERGING, diverging)])
            }
            Self::CurvedTurnout {
                inner_radius,
                inner_angle,
                lead,
                outer_radius,
                outer_angle,
                side,
            } => {
                let outer = led_arc(
                    known(lead)?,
                    known(outer_radius)?,
                    known(outer_angle)?,
                    *side,
                )?;
                let (radius, angle) = (known(inner_radius)?, known(inner_angle)?);
                let inner = led_arc(Length::ZERO, radius, angle, *side)?;
                turnout([(OUTER, outer), (INNER, inner)])
            }
            Self::Crossing {
                length,
                crossing_length,
                angle,
                side,
            } => {
                let angle = match side {
                    Side::Left => known(angle)?,
                    Side::Right => -known(angle)?,
                };
                let tracks = crossing(known(length)?, known(crossing_length)?, angle)?;
                let ways = tracks.map(|track| vec![track]).to_vec();
                fixed(ends(&tracks), vec![(String::new(), ways)])
            }
            Self::Slip {
                kind,
                length,
                angle,
                radius,
            } => slip(*kind, known(length)?, known(angle)?, known(radius)?),
            Self::Turntable { diameter, division } => turntable(known(diameter)?, known(division)?),
            Self::TransferTable {
                length,
                spacing,
                tracks,
            } => transfer_table(known(length)?, known(spacing)?, known(tracks)?),
            Self::Other => Err(MeasuresError::Open),
        }
    }
}

fn known<T: Copy>(value: &Value<T>) -> Result<T, MeasuresError> {
    value.known().copied().ok_or(MeasuresError::Open)
}

/// The multiple of a step next to `value`.
fn round(value: f64, steps: f64) -> f64 {
    // Adding zero turns a negative zero into a plain one.
    (value * steps).round() / steps + 0.0
}

fn rounded_length(length: Length) -> Length {
    Length::from_millimetres(round(length.millimetres(), STEPS_PER_MILLIMETRE))
}

fn rounded(pose: Pose) -> Pose {
    let round_place = |millimetres| round(millimetres, STEPS_PER_MILLIMETRE);
    let DVec2 { x, y } = pose.position;
    let direction = round(pose.direction.degrees(), STEPS_PER_DEGREE);
    Pose::new(
        DVec2::new(round_place(x), round_place(y)),
        Angle::from_degrees(direction),
    )
}

/// The way of `distance` in `direction`.
fn step(direction: Angle, distance: Length) -> DVec2 {
    DVec2::from_angle(direction.radians()) * distance.millimetres()
}

fn plain(curve: Curve) -> Result<TrackGeometry, TrackGeometryError> {
    let ends = vec![curve.start().reversed(), rounded(curve.end())];
    TrackGeometry::new(ends, [(String::new(), vec![vec![curve]])])
}

fn fixed(ends: Vec<Pose>, positions: Vec<(String, Ways)>) -> Result<TrackGeometry, MeasuresError> {
    Ok(TrackGeometry::new(ends, positions)?)
}

/// A straight of the length `lead`, if it has any, and then an arc.
fn led_arc(
    lead: Length,
    radius: Length,
    angle: Angle,
    side: Side,
) -> Result<Vec<Curve>, MeasuresError> {
    let mut way = Vec::new();
    let mut start = Pose::default();
    if lead > Length::ZERO {
        let straight = Curve::straight(start, lead)?;
        start = straight.end();
        way.push(straight);
    }
    way.push(Curve::arc(start, radius, side, angle)?);
    Ok(way)
}

/// Two ways from one end, each in a position of its own.
fn turnout(ways: [(&str, Vec<Curve>); 2]) -> Result<TrackGeometry, MeasuresError> {
    let mut ends = vec![Pose::default().reversed()];
    ends.extend(
        ways.iter()
            .filter_map(|(_, way)| way.last())
            .map(|curve| rounded(curve.end())),
    );
    let positions = ways.map(|(name, way)| (name.to_owned(), vec![way]));
    fixed(ends, positions.to_vec())
}

/// Two straights that cross at their middles, the second one turned by `angle`.
fn crossing(
    length: Length,
    crossing_length: Length,
    angle: Angle,
) -> Result<[Curve; 2], MeasuresError> {
    if angle.radians().sin().abs() < PARALLEL {
        return Err(MeasuresError::Contradiction);
    }
    let main = Curve::straight(Pose::default(), length)?;
    let middle = main.pose_at(length * 0.5).position;
    let start = middle - step(angle, crossing_length * 0.5);
    let start = rounded(Pose::new(start, angle));
    Ok([main, Curve::straight(start, crossing_length)?])
}

/// The start and the end of each track.
fn ends(tracks: &[Curve]) -> Vec<Pose> {
    tracks
        .iter()
        .flat_map(|track| [track.start().reversed(), track.end()].map(rounded))
        .collect()
}

fn slip(
    kind: SlipKind,
    length: Length,
    angle: Angle,
    radius: Length,
) -> Result<TrackGeometry, MeasuresError> {
    let tracks = crossing(length, length, angle)?;
    let [main, other] = tracks;
    // The arc touches both straights this far from their crossing.
    let tangent = radius * (angle.radians() * 0.5).tan();
    let rest = rounded_length(length * 0.5 - tangent);
    if rest < Length::ZERO || tangent <= Length::ZERO {
        return Err(MeasuresError::Contradiction);
    }
    let curve = |from: &Curve, to: &Curve, side| -> Result<Vec<Curve>, MeasuresError> {
        let arc = Curve::arc(rounded(from.pose_at(rest)), radius, side, angle)?;
        if rest == Length::ZERO {
            return Ok(vec![arc]);
        }
        let start = rounded(to.pose_at(length - rest));
        Ok(vec![
            Curve::straight(from.start(), rest)?,
            arc,
            Curve::straight(start, rest)?,
        ])
    };
    let mut slips = vec![curve(&main, &other, Side::Left)?];
    if kind == SlipKind::Double {
        slips.push(curve(&other, &main, Side::Right)?);
    }
    let straight = tracks.map(|track| vec![track]).to_vec();
    let positions = vec![
        (CROSSING.to_owned(), straight),
        (SLIPPING.to_owned(), slips),
    ];
    fixed(ends(&tracks), positions)
}

/// The bridge in each of its places, which are numbered from 1.
fn table(bridges: Vec<Curve>) -> Result<TrackGeometry, MeasuresError> {
    let ends = ends(&bridges);
    let bridges = bridges.into_iter().zip(1_usize..);
    let positions = bridges.map(|(bridge, number)| (number.to_string(), vec![vec![bridge]]));
    fixed(ends, positions.collect())
}

fn turntable(diameter: Length, division: Angle) -> Result<TrackGeometry, MeasuresError> {
    let half_turn = Angle::from_degrees(180.0).radians();
    let divisions = half_turn / division.radians();
    let count = (1..=MOST_PLACES)
        .find(|count| (divisions - f64::from(*count)).abs() < DIVISION_ERROR)
        .ok_or(MeasuresError::Contradiction)?;
    let centre = step(Angle::ZERO, diameter * 0.5);
    let bridges = (0..count).map(|place| {
        let direction = division * f64::from(place);
        let start = centre - step(direction, diameter * 0.5);
        Curve::straight(rounded(Pose::new(start, direction)), diameter)
    });
    table(bridges.collect::<Result<_, _>>()?)
}

fn transfer_table(
    length: Length,
    spacing: Length,
    tracks: u16,
) -> Result<TrackGeometry, MeasuresError> {
    if tracks == 0 || tracks > MOST_PLACES || spacing <= Length::ZERO {
        return Err(MeasuresError::Contradiction);
    }
    let bridges = (0..tracks).map(|place| {
        let start = DVec2::Y * (spacing.millimetres() * f64::from(place));
        Curve::straight(rounded(Pose::new(start, Angle::ZERO)), length)
    });
    table(bridges.collect::<Result<_, _>>()?)
}

#[cfg(test)]
mod tests;
