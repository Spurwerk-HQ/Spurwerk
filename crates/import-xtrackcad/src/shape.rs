// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The shape and the measures of an entry.

use spwk_catalogue::api::Measures;
use spwk_catalogue::api::TrackGeometry;
use spwk_catalogue::api::TrackGeometryError;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Shape;
use spwk_shared_kernel::api::Length;

use crate::track_body::Part;
use crate::track_body::TrackBody;

/// How far XTrackCAD lets the parts of a way and joined ends lie apart.
pub(crate) const REACH: Length = Length::from_inches(0.1);
/// How far an end may lie from its track and still be where the file says, in millimetres.
const EXACT: f64 = 0.05;

/// The curves of each way in each position.
pub(crate) type Ways = Vec<(String, Vec<Vec<Curve>>)>;

/// The shape of `track`.
///
/// # Errors
///
/// The error says why no track comes of it.
pub(crate) fn geometry(track: &TrackBody) -> Result<TrackGeometry, TrackGeometryError> {
    let ways = ways(track).ok_or(TrackGeometryError::NoRoute)?;
    if let Some(geometry) = fitted(&track.endpoints, ways.clone()) {
        return Ok(geometry);
    }
    TrackGeometry::new(track.endpoints.clone(), ways)
}

/// The ways of `track`; `None` if a path names something that is no track.
pub(crate) fn ways(track: &TrackBody) -> Option<Ways> {
    let positions = track.paths.iter().map(|path| {
        let ways = path.ways.iter().map(|way| joined(way, &track.parts));
        let ways = ways.collect::<Option<Vec<_>>>()?;
        Some((path.name.clone(), ways))
    });
    positions.collect()
}

/// The shape with these ways, if each leads to an end and each end has one. Ends that only lie
/// near to their way move there.
pub(crate) fn fitted(ends: &[Pose], ways: Ways) -> Option<TrackGeometry> {
    let curves = ways.iter().flat_map(|(_, ways)| ways);
    let outer = |way: &Vec<Curve>| Some([way.first()?.start(), way.last()?.end()]);
    let tips: Vec<_> = curves.filter_map(outer).flatten().collect();
    let mut fitted = ends.to_vec();
    for end in &mut fitted {
        let gap = |tip: &Pose| tip.position.distance(end.position);
        let nearest = tips
            .iter()
            .min_by(|one, other| gap(one).total_cmp(&gap(other)))?;
        let distance = gap(nearest);
        if distance > REACH.millimetres() {
            return None;
        }
        if distance > EXACT {
            end.position = nearest.position;
        }
    }
    let shape = TrackGeometry::new(fitted, ways).ok()?;
    let has_loose_way = shape
        .routes()
        .any(|way| way.from().is_none() && way.to().is_none());
    (!has_loose_way).then_some(shape)
}

/// The track with these numbers, each turned so that it goes on where the one before ends. A short
/// straight closes a gap within [`REACH`].
fn joined(way: &[isize], parts: &[Part]) -> Option<Vec<Curve>> {
    let mut curves = Vec::new();
    for number in way {
        match parts.get(number.unsigned_abs().checked_sub(1)?)? {
            Part::Track(curve) if *number < 0 => curves.push(curve.reversed()),
            Part::Track(curve) => curves.push(*curve),
            Part::Point => {}
            Part::Drawing => return None,
        }
    }
    // The first curve ends where the second one begins or ends.
    if let [first, second, ..] = curves.as_mut_slice() {
        let gap = |curve: &Curve| {
            let end = curve.end().position;
            let ends = [second.start().position, second.end().position];
            end.distance(ends[0]).min(end.distance(ends[1]))
        };
        let turned = first.reversed();
        if gap(&turned) < gap(first) {
            *first = turned;
        }
    }
    let mut curves = curves.into_iter();
    let first = curves.next()?;
    let mut end = first.end().position;
    let mut joined = vec![first];
    for curve in curves {
        let turned = curve.reversed();
        let is_backwards =
            turned.start().position.distance(end) < curve.start().position.distance(end);
        let curve = if is_backwards { turned } else { curve };
        let start = curve.start().position;
        let gap = Length::from_millimetres(end.distance(start));
        if gap > TrackGeometry::LARGEST_GAP && gap <= REACH {
            joined.push(Curve::between(end, start).ok()?);
        }
        joined.push(curve);
        end = curve.end().position;
    }
    Some(joined)
}
/// The measures that the shape itself shows.
pub(crate) fn measures(geometry: &TrackGeometry) -> Measures {
    let curves = geometry.curves();
    let ([curve], [_, _]) = (curves.as_slice(), geometry.endpoints()) else {
        return Measures::Other;
    };
    match curve.shape() {
        Shape::Straight => Measures::Straight {
            length: Value::plain(curve.length()),
        },
        Shape::Arc { radius, angle, .. } => Measures::Curve {
            radius: Value::plain(radius),
            angle: Value::plain(angle),
        },
        Shape::Clothoid { .. } | Shape::Bezier(_) => Measures::Other,
    }
}
