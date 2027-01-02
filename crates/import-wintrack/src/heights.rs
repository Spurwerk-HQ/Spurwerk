// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The heights of the ends of track.

use std::collections::BTreeMap;

use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportedEnd;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_shared_kernel::api::Length;

use crate::plan::PlacedObject;

/// The largest difference of two joined ends that comes from the whole millimetres of the file.
const ROUNDING: Length = Length::from_millimetres(1.5);
const PER_MILLE: f64 = 1000.0;

/// The heights of the known ones among `ends`, by their number among these. An end is left out if
/// the file tells its height by a grade and not where the grade begins.
pub(crate) fn of_ends(object: &PlacedObject, ends: &[Option<Pose>]) -> BTreeMap<usize, Length> {
    let first = f64::from(object.height);
    let far = f64::from(object.far_height_or_grade);
    let start = ends.first().copied().flatten();
    let height = |number: usize, end: Pose| match ends.len() {
        0..=2 if number > 0 => Some(far),
        _ if number == 0 || object.far_height_or_grade == 0 => Some(first),
        _ => {
            let start = start?.reversed();
            let along = (end.position - start.position).dot(start.tangent());
            Some(first + far / PER_MILLE * along)
        }
    };
    let known = ends.iter().enumerate();
    let known = known.filter_map(|(number, end)| Some((number, (*end)?)));
    let heights = known.map(|(number, end)| height(number, end));
    let heights = (0..).zip(heights);
    heights
        .filter_map(|(place, height)| Some((place, Length::from_millimetres(height?))))
        .collect()
}

/// Lets two joined ends whose heights differ by no more than the rounding of the file have one.
pub(crate) fn level(pieces: &mut [ImportedPiece], ends: [ImportedEnd; 2]) {
    let height = |end: ImportedEnd| pieces.get(end.piece)?.heights.get(&end.end).copied();
    let [Some(one), Some(other)] = ends.map(height) else {
        return;
    };
    if (one - other).abs() > ROUNDING {
        return;
    }
    let middle = (one + other) * 0.5;
    for end in ends {
        if let Some(piece) = pieces.get_mut(end.piece) {
            piece.heights.insert(end.end, middle);
        }
    }
}
