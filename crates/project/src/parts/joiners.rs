// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The joiners that the joints of a layout need (ADR-0030 rule 4).

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::TrackSystem;
use spwk_catalogue::api::TrackSystemId;
use spwk_catalogue::api::Value;
use spwk_track::api::Connection;
use spwk_track::api::Piece;

use crate::article_use::ArticleUse;
use crate::parts::Part;
use crate::parts::PartKind;
use crate::project::Project;

/// The running rails of every track that the Catalogue describes, whatever carries the current.
const RAILS: usize = 2;

/// The joints of one track system.
#[derive(Debug, Default)]
struct Joints {
    system: Option<Arc<TrackSystem>>,
    connected_rails: usize,
    interrupted_rails: usize,
}

/// The joiners between the pieces that `takes` accepts, by track system; those of joints whose
/// system is not known come last.
pub(super) fn joiners(
    project: &Project,
    catalogue: &Catalogue,
    takes: impl Fn(&Piece) -> bool,
) -> impl Iterator<Item = Part> {
    let mut known: BTreeMap<TrackSystemId, Joints> = BTreeMap::new();
    let mut unknown = Joints::default();
    for connection in project.track().connections() {
        let pieces = connection
            .ends()
            .map(|end| project.track().piece(end.piece));
        let [Some(one), Some(other)] = pieces else {
            continue;
        };
        if !takes(one) || !takes(other) {
            continue;
        }
        let system = common_system(project, [one, other]);
        let system = system.and_then(|id| catalogue.system(id));
        let joints = system.map_or(&mut unknown, |system| {
            let joints = known.entry(system.id).or_default();
            joints.system = Some(Arc::clone(system));
            joints
        });
        joints.add(connection);
    }
    let mut known: Vec<_> = known.into_values().collect();
    known.sort_by(|one, other| one.brand().cmp(&other.brand()));
    known.into_iter().chain([unknown]).flat_map(Joints::parts)
}

/// The track system to which both pieces belong.
fn common_system(project: &Project, pieces: [&Arc<Piece>; 2]) -> Option<TrackSystemId> {
    let [one, other] = pieces.map(|piece| systems(project, piece));
    let mut one = one.iter().copied();
    one.find(|system| other.contains(system))
}

fn systems<'a>(project: &'a Project, piece: &Piece) -> &'a [TrackSystemId] {
    let article = piece.source.article().and_then(|id| project.article(id));
    match article {
        Some(ArticleUse::Embedded(article)) => &article.track.systems,
        Some(ArticleUse::Referenced(_) | ArticleUse::Lost(_)) | None => &[],
    }
}

impl Joints {
    fn brand(&self) -> Option<&str> {
        self.system.as_ref().map(|system| system.brand.as_str())
    }

    fn add(&mut self, connection: Connection) {
        let insulation = connection.insulation();
        let interrupted = [insulation.interrupts_left(), insulation.interrupts_right()];
        let interrupted = interrupted.into_iter().filter(|rail| *rail).count();
        self.interrupted_rails += interrupted;
        self.connected_rails += RAILS - interrupted;
    }

    /// The joiners, without those that the track of the system has built in.
    fn parts(self) -> impl Iterator<Item = Part> {
        let number = |of: fn(&TrackSystem) -> &Value<String>| self.system.as_deref().map(of);
        let needs = |number| number != Some(&Value::Inapplicable);
        let is_needed = [
            needs(number(|system| &system.rail_joiner)),
            needs(number(|system| &system.insulated_rail_joiner)),
        ];
        let kinds = [
            PartKind::RailJoiner(self.system.clone()),
            PartKind::InsulatedRailJoiner(self.system),
        ];
        let quantities = [self.connected_rails, self.interrupted_rails];
        let parts = kinds.into_iter().zip(quantities).zip(is_needed);
        parts
            .filter(|((_, quantity), is_needed)| *quantity > 0 && *is_needed)
            .map(|((kind, quantity), _)| Part {
                kind,
                quantity: Some(quantity),
                length: None,
            })
    }
}
