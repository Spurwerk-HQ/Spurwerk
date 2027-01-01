// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Finds the ways through a part whose file only tells its lines.

use std::collections::BTreeMap;

use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::budget::Budget;
use crate::budget::Spent;
use crate::way::Way;

/// The largest kink that a vehicle runs over.
const SMOOTH: Angle = Angle::from_degrees(2.0);
/// The most lines of a part whose ways are looked for.
const MOST_LINES: usize = 100;
/// The most steps of the search from one end.
const MOST_STEPS: usize = 1000;

/// How many comparisons of two places the place on a line nearest to another counts for, with the
/// piece of the line that may end there.
const NEAREST: usize = 20;

/// A piece of a line in one of its directions.
struct Piece {
    number: usize,
    curve: Curve,
}

/// A way in the making.
#[derive(Clone)]
struct Walk {
    at: Pose,
    length: Length,
    /// The places of what it runs over, among the pieces.
    taken: Vec<usize>,
}

/// The shortest smooth way between each two of `ends`, and the longest one from an end that leads
/// to no other. Lines and ends that lie no further than `tolerance` apart belong together. The
/// `budget` counts how often two places are compared.
///
/// # Errors
///
/// Returns an error if the budget is spent before every way is found.
pub(crate) fn ways(
    lines: &[Curve],
    ends: &[Pose],
    tolerance: Length,
    budget: &mut Budget,
) -> Result<Vec<Way>, Spent> {
    if lines.len() > MOST_LINES || ends.len() > MOST_LINES {
        return Ok(Vec::new());
    }
    budget.spend(NEAREST * lines.len() * (2 * lines.len() + ends.len()))?;
    let pieces = pieces(lines, ends, tolerance).into_iter().enumerate();
    let pieces = pieces
        .flat_map(|(number, curve)| [curve, curve.reversed()].map(|curve| Piece { number, curve }));
    let pieces: Vec<_> = pieces.collect();
    let mut found: BTreeMap<[usize; 2], Walk> = BTreeMap::new();
    let mut stubs: BTreeMap<usize, Walk> = BTreeMap::new();
    for (from, start) in ends.iter().enumerate() {
        let mut open = vec![Walk {
            at: start.reversed(),
            length: Length::ZERO,
            taken: Vec::new(),
        }];
        for _step in 0..MOST_STEPS {
            let Some(walk) = open.pop() else {
                break;
            };
            budget.spend(ends.len())?;
            let to = ends.iter().position(|end| is_on(walk.at, *end, tolerance));
            if let Some(to) = to.filter(|to| *to != from) {
                let known = found.get(&[from, to]);
                // The search from the other end finds the same way backwards.
                if from < to && known.is_none_or(|known| walk.length < known.length) {
                    found.insert([from, to], walk);
                }
                continue;
            }
            budget.spend(pieces.len())?;
            let before = open.len();
            for (place, piece) in pieces.iter().enumerate() {
                if !is_on(walk.at, piece.curve.start(), tolerance) {
                    continue;
                }
                budget.spend(walk.taken.len())?;
                let is_taken = |place: &usize| {
                    let taken = pieces.get(*place);
                    taken.is_some_and(|taken| taken.number == piece.number)
                };
                if !walk.taken.iter().any(is_taken) {
                    open.push(Walk {
                        at: piece.curve.end(),
                        length: walk.length + piece.curve.length(),
                        taken: walk.taken.iter().copied().chain([place]).collect(),
                    });
                }
            }
            let is_longest = stubs
                .get(&from)
                .is_none_or(|known| known.length < walk.length);
            if open.len() == before && is_longest {
                stubs.insert(from, walk);
            }
        }
    }
    let way = |ends, walk: Walk| {
        let taken = walk.taken.iter();
        let curves = taken.filter_map(|place| Some(pieces.get(*place)?.curve));
        Way {
            ends,
            curves: curves.collect(),
        }
    };
    let is_met = |end: &usize| found.keys().any(|ends| ends.contains(end));
    let stubs = stubs.into_iter().filter(|(end, _)| !is_met(end));
    let stubs = stubs.map(|(end, walk)| way([Some(end), None], walk));
    let stubs: Vec<_> = stubs.filter(|way| !way.curves.is_empty()).collect();
    let whole = found.into_iter();
    let whole = whole.map(|([from, to], walk)| way([Some(from), Some(to)], walk));
    Ok(whole.chain(stubs).collect())
}

/// The lines, cut wherever another one or an end meets them.
fn pieces(lines: &[Curve], ends: &[Pose], tolerance: Length) -> Vec<Curve> {
    let tips = lines
        .iter()
        .flat_map(|line| [line.start().position, line.end().position]);
    let tips: Vec<_> = tips.chain(ends.iter().map(|end| end.position)).collect();
    let mut pieces = Vec::new();
    for line in lines {
        let near = tips.iter().map(|tip| line.nearest(*tip));
        let near = near.filter(|near| near.distance <= tolerance);
        let mut cuts: Vec<_> = near.map(|near| near.along).collect();
        cuts.extend([Length::ZERO, line.length()]);
        cuts.sort_by(Length::total_cmp);
        cuts.dedup_by(|next, before| *next - *before <= tolerance);
        // The end of the line takes the place of a cut just before it.
        if cuts.len() > 1
            && let Some(last) = cuts.last_mut()
            && line.length() - *last <= tolerance
        {
            *last = line.length();
        }
        let parts = cuts.iter().zip(cuts.iter().skip(1));
        pieces.extend(parts.filter_map(|(from, to)| line.part(*from, *to).ok()));
    }
    pieces
}

/// Whether two poses at one place look the same way.
fn is_on(one: Pose, other: Pose, tolerance: Length) -> bool {
    let kink = (one.direction - other.direction).normalised().abs();
    one.position.distance(other.position) <= tolerance.millimetres() && kink <= SMOOTH
}

#[cfg(test)]
mod tests {
    use glam::DVec2;

    use super::*;

    #[test]
    fn a_nearest_place_counts_as_much_as_it_costs() {
        let line = Curve::between(DVec2::ZERO, DVec2::new(100.0, 0.0)).unwrap();
        let ends = [line.start().reversed(), line.end()];
        let found = |comparisons: usize| {
            let mut budget = Budget::new(comparisons);
            let ways = ways(&[line], &ends, Length::from_millimetres(0.1), &mut budget);
            ways.map(|ways| ways.len())
        };
        // Both tips and both ends are looked for on the line, and the search takes 12 more.
        assert_eq!(found(4 * 20 + 12), Ok(1));
        assert_eq!(found(4 * 20 + 11), Err(Spent));
    }
}
