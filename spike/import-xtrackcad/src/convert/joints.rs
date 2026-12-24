// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::collections::BTreeMap;

use crate::finding::{Finding, FindingReason};
use crate::plan::{EndRef, ImportPlan, Joint, Track};
use crate::source::{Content, Layout};

use super::JOIN_TOLERANCE_MM;

/// The index of a track object in the file and, per end, the index of the object joined there.
type Neighbours = (u32, Vec<Option<u32>>);

/// Joins the ends that name each other.
///
/// The tracks of the plan stand in the order of the track objects of the layout.
pub(super) fn add(plan: &mut ImportPlan, layout: &Layout) {
    let neighbours: Vec<Neighbours> = layout
        .objects
        .iter()
        .filter_map(|object| match &object.content {
            Content::Track(track) => {
                Some((object.index, track.ends.iter().map(|end| end.joined_to).collect()))
            }
            Content::Structure(_)
            | Content::Drawing { .. }
            | Content::Note(_)
            | Content::Vehicle(_)
            | Content::Other(_) => None,
        })
        .collect();
    let numbers: BTreeMap<u32, usize> =
        neighbours.iter().enumerate().map(|(number, (index, _))| (*index, number)).collect();
    for (track, (index, ends)) in neighbours.iter().enumerate() {
        for (end, neighbour) in ends.iter().enumerate() {
            let Some(neighbour) = *neighbour else {
                continue;
            };
            let first = EndRef { track, end };
            let second = numbers.get(&neighbour).and_then(|&number| {
                let (_, back) = neighbours.get(number)?;
                partner(&plan.tracks, first, *index, number, back)
            });
            match second {
                Some((second, gap_mm)) => {
                    // Both ends name the connection; the piece with the lower number adds it.
                    if first < second {
                        plan.joints.push(Joint { first, second });
                        report_gap(plan, first, gap_mm);
                    }
                }
                None => report(plan, track, FindingReason::LooseEnd { end, neighbour }),
            }
        }
    }
}

/// The end of the track `number` that names the object `index` and lies nearest to `first`.
fn partner(
    tracks: &[Track],
    first: EndRef,
    index: u32,
    number: usize,
    back: &[Option<u32>],
) -> Option<(EndRef, f64)> {
    let position = tracks.get(first.track)?.ends.get(first.end)?.position;
    let ends = &tracks.get(number)?.ends;
    back.iter()
        .zip(ends)
        .enumerate()
        .filter(|(end, (joined_to, _))| {
            **joined_to == Some(index) && first != EndRef { track: number, end: *end }
        })
        .map(|(end, (_, candidate))| {
            (EndRef { track: number, end }, candidate.position.distance_mm(position))
        })
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
}

fn report_gap(plan: &mut ImportPlan, first: EndRef, gap_mm: f64) {
    if gap_mm > JOIN_TOLERANCE_MM {
        report(plan, first.track, FindingReason::Gap { end: first.end, gap_mm });
    }
}

fn report(plan: &mut ImportPlan, track: usize, reason: FindingReason) {
    let line = plan.tracks.get(track).map_or(0, |track| track.line);
    plan.findings.push(Finding { line, reason });
}
