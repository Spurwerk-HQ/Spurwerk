// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::collections::BTreeMap;

use crate::plan::{EndRef, ImportPlan, Label};
use crate::source::{Content, Elevation, Layout};

/// Adds the names of the stations as labels, once where two joined ends both name one.
///
/// The tracks of the plan stand in the order of the track objects of the layout.
pub(super) fn add(plan: &mut ImportPlan, layout: &Layout) {
    let tracks = layout.objects.iter().filter_map(|object| match &object.content {
        Content::Track(track) => Some(track),
        Content::Structure(_)
        | Content::Drawing { .. }
        | Content::Note(_)
        | Content::Vehicle(_)
        | Content::Other(_) => None,
    });
    let mut names: BTreeMap<EndRef, &str> = BTreeMap::new();
    for (track, object) in tracks.enumerate() {
        for (end, endpoint) in object.ends.iter().enumerate() {
            if let Elevation::Station(name) = &endpoint.elevation {
                names.insert(EndRef { track, end }, name);
            }
        }
    }
    for joint in &plan.joints {
        if names.get(&joint.first) == names.get(&joint.second) {
            names.remove(&joint.second);
        }
    }
    for (EndRef { track, end }, name) in names {
        if let Some(track) = plan.tracks.get(track)
            && let Some(end) = track.ends.get(end)
        {
            plan.labels.push(Label {
                layer: track.layer,
                position: end.position,
                text: name.to_owned(),
                style: None,
                attachment: None,
            });
        }
    }
}
