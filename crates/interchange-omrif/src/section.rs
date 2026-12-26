// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The insulated sections of a plan.

use std::collections::BTreeMap;

use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Insulation;
use spwk_track::api::TrackPlan;

/// The section of each piece, numbered from 1 in the order of the pieces; empty if no insulated
/// joint parts the track.
pub(crate) fn sections(track: &TrackPlan) -> BTreeMap<ObjectId, u64> {
    let mut neighbours: BTreeMap<ObjectId, Vec<ObjectId>> = BTreeMap::new();
    let mut insulated = Vec::new();
    for joint in track.connections() {
        let ends = joint.ends();
        let [one, other] = ends.map(|end| end.piece);
        if track.insulation(ends[0]) == Insulation::None {
            neighbours.entry(one).or_default().push(other);
            neighbours.entry(other).or_default().push(one);
        } else {
            insulated.push([one, other]);
        }
    }
    let mut sections = BTreeMap::new();
    let mut number = 0;
    for piece in track.pieces() {
        if sections.contains_key(&piece.id) {
            continue;
        }
        number += 1;
        let mut waiting = vec![piece.id];
        while let Some(id) = waiting.pop() {
            if sections.insert(id, number).is_none() {
                waiting.extend(neighbours.get(&id).into_iter().flatten());
            }
        }
    }
    let parts = insulated
        .iter()
        .any(|[one, other]| sections.get(one) != sections.get(other));
    if parts { sections } else { BTreeMap::new() }
}
