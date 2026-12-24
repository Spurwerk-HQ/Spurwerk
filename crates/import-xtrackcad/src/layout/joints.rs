// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The joints between the track objects of a layout file.

use std::collections::BTreeMap;

use spwk_ports_interchange::api::ImportedEnd;
use spwk_ports_interchange::api::LayoutProblem;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_shared_kernel::api::Length;

use super::track_object::REACH;
use super::track_object::TrackObject;

/// Joins the ends that name each other, and tells the others.
pub(super) fn joints(tracks: &[TrackObject]) -> (Vec<[ImportedEnd; 2]>, Vec<LayoutProblem>) {
    let places: BTreeMap<u32, usize> = (0..)
        .zip(tracks)
        .map(|(place, track)| (track.number, place))
        .collect();
    let mut partners = BTreeMap::new();
    let mut joints = Vec::new();
    let mut problems = Vec::new();
    for (piece, track) in tracks.iter().enumerate() {
        for (end, neighbour) in track.joined.iter().enumerate() {
            let Some(neighbour) = neighbour else {
                continue;
            };
            let end = ImportedEnd { piece, end };
            if partners.contains_key(&end) {
                continue;
            }
            let place = places.get(neighbour).copied();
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
            joints.push([end, partner]);
            if gap > REACH {
                tell(LayoutProblemKind::Gap(gap));
            }
        }
    }
    (joints, problems)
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
    let candidates = other.joined.iter().zip(other.shape.ends()).enumerate();
    candidates
        .filter(|(_, (joined, _))| **joined == Some(own.number))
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
