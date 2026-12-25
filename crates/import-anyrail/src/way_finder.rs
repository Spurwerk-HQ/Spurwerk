// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Finds the ways through a part whose file only tells its lines.

use std::collections::BTreeMap;

use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::way::Way;

/// The largest kink that a vehicle runs over.
const SMOOTH: Angle = Angle::from_degrees(2.0);
/// The most lines of a part whose ways are looked for.
const MOST_LINES: usize = 100;
/// The most steps of the search from one end.
const MOST_STEPS: usize = 1000;

/// A way in the making.
struct Walk {
    at: Pose,
    /// The numbers of the pieces that it runs over.
    taken: Vec<usize>,
    curves: Vec<Curve>,
}

impl Walk {
    fn length(&self) -> Length {
        self.curves.iter().map(Curve::length).sum()
    }
}

/// The shortest smooth way between each two of `ends`, and the longest one from an end that leads
/// to no other. Lines and ends that lie no further than `tolerance` apart belong together.
pub(crate) fn ways(lines: &[Curve], ends: &[Pose], tolerance: Length) -> Vec<Way> {
    if lines.len() > MOST_LINES || ends.len() > MOST_LINES {
        return Vec::new();
    }
    let pieces = pieces(lines, ends, tolerance);
    let mut found: BTreeMap<[usize; 2], Walk> = BTreeMap::new();
    let mut stubs: BTreeMap<usize, Walk> = BTreeMap::new();
    for (from, start) in ends.iter().enumerate() {
        let mut open = vec![Walk {
            at: start.reversed(),
            taken: Vec::new(),
            curves: Vec::new(),
        }];
        for _step in 0..MOST_STEPS {
            let Some(walk) = open.pop() else {
                break;
            };
            let to = ends.iter().position(|end| is_on(walk.at, *end, tolerance));
            if let Some(to) = to.filter(|to| *to != from) {
                let known = found.get(&[from, to]);
                // The search from the other end finds the same way backwards.
                if from < to && known.is_none_or(|known| walk.length() < known.length()) {
                    found.insert([from, to], walk);
                }
                continue;
            }
            let before = open.len();
            open.extend(going_on(&walk, &pieces, tolerance));
            let is_longest = stubs
                .get(&from)
                .is_none_or(|known| known.length() < walk.length());
            if open.len() == before && is_longest {
                stubs.insert(from, walk);
            }
        }
    }
    let is_met = |end: &usize| found.keys().any(|ends| ends.contains(end));
    let stubs = stubs.into_iter().filter(|(end, _)| !is_met(end));
    let stubs = stubs.map(|(end, walk)| Way {
        ends: [Some(end), None],
        curves: walk.curves,
    });
    let stubs: Vec<_> = stubs.filter(|way| !way.curves.is_empty()).collect();
    let whole = found.into_iter().map(|([from, to], walk)| Way {
        ends: [Some(from), Some(to)],
        curves: walk.curves,
    });
    whole.chain(stubs).collect()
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

/// The walk after each piece that goes on from its end.
fn going_on(walk: &Walk, pieces: &[Curve], tolerance: Length) -> Vec<Walk> {
    let free = pieces.iter().enumerate();
    let free = free.filter(|(number, _)| !walk.taken.contains(number));
    let next = free.flat_map(|(number, piece)| {
        let both = [*piece, piece.reversed()].into_iter();
        let fitting = both.filter(|piece| is_on(walk.at, piece.start(), tolerance));
        fitting.map(move |piece| Walk {
            at: piece.end(),
            taken: walk.taken.iter().copied().chain([number]).collect(),
            curves: walk.curves.iter().copied().chain([piece]).collect(),
        })
    });
    next.collect()
}
