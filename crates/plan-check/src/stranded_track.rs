// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The check of track that no train of the rest of the layout reaches (R-CHK-5).

use std::collections::BTreeSet;

use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::TrackPlan;

use crate::finding::Finding;
use crate::finding::Severity;
use crate::report::Report;
use crate::rule::CheckRule;

const ID: ComponentId = ComponentId::new("check-stranded-track");

/// Finds every part of the track that is not joined to the longest one.
#[derive(Clone, Copy, Debug, Default)]
pub struct StrandedTrack;

impl CheckRule for StrandedTrack {
    fn descriptor(&self) -> ComponentDescriptor {
        ComponentDescriptor {
            id: ID,
            name: MessageId::new("check-stranded-track-name"),
            description: MessageId::new("check-stranded-track-description"),
            extension_point: ExtensionPoint::CheckRule,
            origin: Origin::BuiltIn,
        }
    }

    fn check(&self, project: &Project, report: &mut Report<'_>) {
        let track = project.track();
        let pieces = track.pieces().map(|piece| piece.id).collect();
        let groups = track.groups(&pieces).into_iter();
        let mut parts: Vec<_> = groups.map(|group| (length(track, &group), group)).collect();
        // Among equally long parts, the oldest one counts as the layout.
        let longest = parts
            .iter()
            .enumerate()
            .rev()
            .max_by(|(_, (one, _)), (_, (other, _))| one.total_cmp(other))
            .map(|(index, _)| index);
        if let Some(longest) = longest {
            parts.remove(longest);
        }
        for (length, group) in parts {
            let mut known = group.iter().filter_map(|id| track.piece(*id));
            let place = known.find_map(|piece| Some((piece.id, piece.curves().first()?.start())));
            if let Some((piece, start)) = place {
                report.add(Finding {
                    rule: ID,
                    severity: Severity::Note,
                    message: MessageId::new("finding-stranded"),
                    lengths: vec![("length", length)],
                    piece,
                    other: None,
                    place: start.position,
                });
            }
        }
    }
}

fn length(track: &TrackPlan, group: &BTreeSet<ObjectId>) -> Length {
    let pieces = group.iter().filter_map(|id| track.piece(*id));
    pieces.fold(Length::ZERO, |sum, piece| sum + piece.length())
}
