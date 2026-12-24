// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A Project with two layers and with articles of another tool.

#![expect(clippy::unwrap_used, reason = "the values are fixed and valid")]

use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_geometry::api::Placement;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Piece;
use spwk_track::api::TrackPlan;

use crate::sample_project::straight;

/// The length of the pieces in millimetres.
const LENGTH: f64 = 200.0;
/// How far the layers lie apart in millimetres.
const LAYER_GAP: f64 = 100.0;

/// Three joined straight pieces of 200 mm on the layer "Station", of which the last two are
/// articles of the "Example tool" and the very last is missing, and one on the layer "Yard".
///
/// # Panics
///
/// Panics if the domain refuses one of the fixed values.
#[must_use]
pub fn sample_layers() -> Project {
    let mut editor = Editor::new(Project::default());
    let title = ProjectSettings::default().with_title("Harbour".to_owned());
    let mut station = editor.project().track().layers().first().cloned().unwrap();
    "Station".clone_into(&mut station.name);
    for command in [
        Command::ChangeSettings(title.unwrap()),
        Command::ChangeLayer(station.clone()),
        Command::AddLayer("Yard".to_owned()),
    ] {
        editor.execute(command).unwrap();
    }
    let yard = editor.project().track().layers().last().unwrap().id;
    let (own, other) = (straight(1, LENGTH), third_party(2));
    for (article, x, layer) in [
        (&own, 0.0, station.id),
        (&other, LENGTH, station.id),
        (&other, 2.0 * LENGTH, station.id),
        (&own, 0.0, yard),
    ] {
        let y = if layer == yard { LAYER_GAP } else { 0.0 };
        let place = Command::PlaceArticle {
            article: Arc::clone(article),
            placement: Placement::new(DVec2::new(x, y), Angle::ZERO),
            layer,
        };
        editor.execute(place).unwrap();
    }
    let project = editor.project();
    let mut pieces = project.track().pieces().rev();
    let missing = pieces.find(|piece| piece.layer == station.id);
    without_shape(project, missing.unwrap().id)
}

/// `project` as it is on a computer that lacks the article of `missing`.
fn without_shape(project: &Project, missing: ObjectId) -> Project {
    let track = project.track();
    let pieces = track.pieces().map(|piece| {
        let mut piece = Piece::clone(piece);
        if piece.id == missing {
            piece.geometry = None;
        }
        piece
    });
    let connections: Vec<_> = track.connections().collect();
    let track = TrackPlan::from_parts(track.layers().to_vec(), pieces, connections).unwrap();
    let articles = project.used_articles().cloned().collect::<Vec<_>>();
    Project::from_parts(project.settings().clone(), articles, track).unwrap()
}

fn third_party(key: u8) -> Arc<Article> {
    let origin = Origin::ThirdParty(ThirdPartySource {
        tool: "Example tool".to_owned(),
        collection: "Example H0, a collection with a name that needs more than a column".to_owned(),
        licence: None,
        version: "1".to_owned(),
    });
    let article = straight(key, LENGTH);
    Arc::new(Article {
        origin,
        ..Article::clone(&article)
    })
}
