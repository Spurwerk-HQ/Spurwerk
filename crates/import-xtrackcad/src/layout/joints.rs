// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The joints between the track objects of a layout file.

use std::collections::BTreeMap;

use spwk_ports_interchange::api::ImportedEnd;
use spwk_ports_interchange::api::ImportedJoint;
use spwk_ports_interchange::api::LayoutProblem;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_shared_kernel::api::Length;
use spwk_track::api::Insulation;

use super::track_object::TrackObject;
use crate::shape::REACH;

/// Joins the ends that name each other, and tells the others.
pub(super) fn joints(tracks: &[TrackObject]) -> (Vec<ImportedJoint>, Vec<LayoutProblem>) {
    let places: BTreeMap<u32, usize> = (0..)
        .zip(tracks)
        .map(|(place, track)| (track.number, place))
        .collect();
    let mut partners = BTreeMap::new();
    let mut joints = Vec::new();
    let mut problems = Vec::new();
    for (piece, track) in tracks.iter().enumerate() {
        for (end, joining) in track.joining.iter().enumerate() {
            let Some(neighbour) = joining.neighbour else {
                continue;
            };
            let end = ImportedEnd { piece, end };
            if partners.contains_key(&end) {
                continue;
            }
            let place = places.get(&neighbour).copied();
            let partner = place.and_then(|place| {
                nearest(tracks, end, place, |candidate| {
                    candidate != end && !partners.contains_key(&candidate)
                })
            });
            let mut tell = |kind| {
                problems.push(LayoutProblem {
                    line: Some(track.line),
                    kind,
                });
            };
            let Some((partner, gap)) = partner else {
                tell(LayoutProblemKind::LooseEnd);
                continue;
            };
            partners.insert(end, partner);
            partners.insert(partner, end);
            joints.push(ImportedJoint {
                ends: [end, partner],
                insulation: insulation([end, partner].map(|end| is_gapped(tracks, end))),
            });
            if gap > REACH {
                tell(LayoutProblemKind::Gap(gap));
            }
        }
    }
    (joints, problems)
}

fn is_gapped(tracks: &[TrackObject], end: ImportedEnd) -> bool {
    let track = tracks.get(end.piece);
    let joining = track.and_then(|track| track.joining.get(end.end));
    joining.is_some_and(|joining| joining.is_gapped)
}

/// The insulation seen from the first of two ends that are gapped or not. A gap interrupts the rail
/// on the right, looking away from the track of its end.
const fn insulation(are_gapped: [bool; 2]) -> Insulation {
    match are_gapped {
        [false, false] => Insulation::None,
        [true, false] => Insulation::Right,
        [false, true] => Insulation::Left,
        [true, true] => Insulation::Both,
    }
}

/// The free end of the track at `place` that names the piece of `end` and lies nearest to it.
fn nearest(
    tracks: &[TrackObject],
    end: ImportedEnd,
    place: usize,
    is_free: impl Fn(ImportedEnd) -> bool,
) -> Option<(ImportedEnd, Length)> {
    let own = tracks.get(end.piece)?;
    let position = own.shape.ends().get(end.end)?.position;
    let other = tracks.get(place)?;
    let candidates = other.joining.iter().zip(other.shape.ends()).enumerate();
    candidates
        .filter(|(_, (joining, _))| joining.neighbour == Some(own.number))
        .map(|(index, (_, pose))| {
            let candidate = ImportedEnd {
                piece: place,
                end: index,
            };
            let gap = Length::from_millimetres(pose.position.distance(position));
            (candidate, gap)
        })
        .filter(|(candidate, _)| is_free(*candidate))
        .min_by(|(_, one), (_, other)| one.total_cmp(other))
}
