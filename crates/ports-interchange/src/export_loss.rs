// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a Project holds and a format has no place for.

use spwk_project::api::Project;
use spwk_project::api::ProjectSettings;
use spwk_track::api::EndpointRef;
use spwk_track::api::Insulation;
use spwk_track::api::Sleepers;
use spwk_track::api::Support;

/// Something that a file cannot keep.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExportLoss {
    /// The articles of the pieces; at most their brand and number are kept as words.
    Articles,
    /// Pieces whose shape is not known on this computer.
    UnknownShapes,
    /// Ends whose height is not known beside others whose height is.
    UnknownHeights,
    /// Roadbed and track without visible sleepers.
    TrackBeds,
    /// Joints of which one rail alone is insulated.
    SingleRails,
    /// The layers.
    Layers,
    /// Drawings, texts and notes.
    Drawings,
    /// The files of the notes.
    Attachments,
    /// The name of the layout, its scale and its other settings.
    Settings,
}

impl ExportLoss {
    /// How many of them `project` holds.
    #[must_use]
    pub fn count(self, project: &Project) -> usize {
        let track = project.track();
        match self {
            Self::Articles => {
                let articles = track.pieces().filter_map(|piece| piece.source.article());
                articles.count()
            }
            Self::UnknownShapes => {
                let pieces = track.pieces();
                pieces.filter(|piece| piece.geometry.is_none()).count()
            }
            Self::UnknownHeights => unknown_heights(project),
            Self::TrackBeds => {
                let beds = track.pieces().map(|piece| piece.bed);
                let is_lost = |sleepers, support| {
                    sleepers != Sleepers::Visible || support == Support::Roadbed
                };
                beds.filter(|bed| is_lost(bed.sleepers, bed.support))
                    .count()
            }
            Self::SingleRails => {
                let joints = track.connections();
                let insulations = joints.map(|joint| track.insulation(joint.ends()[0]));
                insulations
                    .filter(|one| matches!(one, Insulation::Left | Insulation::Right))
                    .count()
            }
            Self::Layers => match track.layers().len() {
                // A plan always has one, which says nothing.
                0 | 1 => 0,
                count => count,
            },
            Self::Drawings => track.drawings().len(),
            Self::Attachments => project.used_attachments().count(),
            Self::Settings => usize::from(*project.settings() != ProjectSettings::default()),
        }
    }
}

fn unknown_heights(project: &Project) -> usize {
    let track = project.track();
    let heights = track.heights();
    if heights.is_empty() {
        return 0;
    }
    let ends = track.pieces().flat_map(|piece| {
        let ends = piece.endpoints();
        ends.map(|(index, _)| EndpointRef {
            piece: piece.id,
            index,
        })
    });
    ends.filter(|end| heights.at(*end).is_none()).count()
}
