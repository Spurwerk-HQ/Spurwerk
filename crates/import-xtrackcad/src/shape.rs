// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The shape and the measures of an entry.

use spwk_catalogue::api::Measures;
use spwk_catalogue::api::TrackGeometry;
use spwk_catalogue::api::TrackGeometryError;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Shape;

use crate::entry::Entry;

/// The shape of the track of `entry`.
///
/// # Errors
///
/// The error says why no track comes of it.
pub(crate) fn geometry(entry: &Entry) -> Result<TrackGeometry, TrackGeometryError> {
    let positions = entry.paths.iter().map(|path| {
        let ways = path.ways.iter().map(|way| joined(way, &entry.parts));
        let ways = ways.collect::<Option<Vec<_>>>()?;
        Some((path.name.clone(), ways))
    });
    let positions = positions.collect::<Option<Vec<_>>>();
    let positions = positions.ok_or(TrackGeometryError::NoRoute)?;
    TrackGeometry::new(entry.endpoints.clone(), positions)
}

/// The track with these numbers, each turned so that it goes on where the one before ends.
fn joined(way: &[isize], parts: &[Option<Curve>]) -> Option<Vec<Curve>> {
    let numbered = way.iter().map(|number| {
        let part = parts.get(number.unsigned_abs().checked_sub(1)?)?;
        part.map(|curve| if *number < 0 { curve.reversed() } else { curve })
    });
    let mut joined = numbered.collect::<Option<Vec<_>>>()?;
    // The first curve ends where the second one begins or ends.
    if let [first, second, ..] = joined.as_mut_slice() {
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
    let mut end = joined.first()?.end().position;
    for curve in joined.iter_mut().skip(1) {
        let turned = curve.reversed();
        let is_backwards =
            turned.start().position.distance(end) < curve.start().position.distance(end);
        if is_backwards {
            *curve = turned;
        }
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
